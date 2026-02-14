use crate::config::Config;
use crate::nostr_client::{ChatMessage, NostrClient};
use anyhow::Result;
use nostr_sdk::prelude::*;
use std::collections::HashMap;
use tokio::sync::mpsc;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Mode {
    Normal,
    Input,
    SetContact,
}

pub struct App {
    pub config: Config,
    pub client: NostrClient,
    pub mode: Mode,
    pub input: String,
    pub contact_input: String,
    pub messages: HashMap<PublicKey, Vec<ChatMessage>>,
    pub current_contact: Option<(String, PublicKey)>,
    pub contacts_list: Vec<(String, PublicKey)>,
    pub contact_index: usize,
    pub scroll: usize,
    pub status: String,
    pub status_rx: mpsc::Receiver<String>,
}

impl App {
    pub async fn new() -> Result<Self> {
        let config = Config::load_or_create()?;
        let keys = config.get_keys()?;
        
        let (status_tx, status_rx) = mpsc::channel(10);
        let client = NostrClient::new(keys, config.relays.clone(), status_tx).await?;
        
        // Build contacts list
        let mut contacts_list = Vec::new();
        for (name, pubkey_str) in &config.contacts {
            if let Ok(pubkey) = Config::parse_pubkey(pubkey_str) {
                contacts_list.push((name.clone(), pubkey));
            }
        }
        contacts_list.sort_by(|a, b| a.0.cmp(&b.0));
        
        let current_contact = contacts_list.first().cloned();
        
        let status = format!("Your npub: {}", client.npub());
        
        Ok(Self {
            config,
            client,
            mode: Mode::Normal,
            input: String::new(),
            contact_input: String::new(),
            messages: HashMap::new(),
            current_contact,
            contacts_list,
            contact_index: 0,
            scroll: 0,
            status,
            status_rx,
        })
    }

    pub async fn check_status_update(&mut self) {
        if let Ok(status) = self.status_rx.try_recv() {
            self.status = status;
        }
    }

    pub async fn recv_message(&mut self) -> Option<ChatMessage> {
        self.client.recv_message().recv().await
    }

    pub fn add_message(&mut self, msg: ChatMessage) {
        let key = if msg.is_outgoing {
            // For outgoing, we need to know who we sent to - use current contact
            self.current_contact.as_ref().map(|(_, pk)| *pk).unwrap_or(msg.from)
        } else {
            msg.from
        };
        
        self.messages.entry(key).or_default().push(msg);
        
        // Auto-scroll to bottom
        if let Some(msgs) = self.messages.get(&key) {
            self.scroll = msgs.len().saturating_sub(1);
        }
    }

    pub async fn send_message(&mut self) -> Result<()> {
        if self.input.is_empty() {
            return Ok(());
        }
        
        let Some((_, pubkey)) = &self.current_contact else {
            self.status = "No contact selected! Press 'c' to add one.".to_string();
            return Ok(());
        };
        
        let content = self.input.clone();
        self.input.clear();
        
        match self.client.send_dm(*pubkey, &content).await {
            Ok(_) => {
                // Add to our message list
                let msg = ChatMessage {
                    from: self.client.public_key(),
                    content,
                    timestamp: nostr_sdk::Timestamp::now(),
                    is_outgoing: true,
                };
                self.add_message(msg);
                self.status = "Message sent!".to_string();
            }
            Err(e) => {
                self.status = format!("Failed to send: {}", e);
            }
        }
        
        Ok(())
    }

    pub async fn add_contact_from_input(&mut self) -> Result<()> {
        let input = self.contact_input.trim().to_string();
        self.contact_input.clear();
        
        if input.is_empty() {
            return Ok(());
        }
        
        // Parse "name:npub" or "name:hex" format
        let parts: Vec<&str> = input.splitn(2, ':').collect();
        if parts.len() != 2 {
            self.status = "Format: name:npub1... or name:hex".to_string();
            return Ok(());
        }
        
        let name = parts[0].trim().to_string();
        let pubkey_str = parts[1].trim();
        
        match Config::parse_pubkey(pubkey_str) {
            Ok(pubkey) => {
                self.config.add_contact(name.clone(), pubkey_str.to_string())?;
                self.contacts_list.push((name.clone(), pubkey));
                self.contacts_list.sort_by(|a, b| a.0.cmp(&b.0));
                
                // Select the new contact
                self.current_contact = Some((name.clone(), pubkey));
                self.contact_index = self.contacts_list.iter().position(|(n, _)| n == &name).unwrap_or(0);
                
                self.status = format!("Added contact: {}", name);
            }
            Err(_) => {
                self.status = "Invalid pubkey format".to_string();
            }
        }
        
        Ok(())
    }

    pub fn next_contact(&mut self) {
        if self.contacts_list.is_empty() {
            return;
        }
        self.contact_index = (self.contact_index + 1) % self.contacts_list.len();
        self.current_contact = Some(self.contacts_list[self.contact_index].clone());
        self.scroll = 0;
    }

    pub fn scroll_up(&mut self) {
        self.scroll = self.scroll.saturating_sub(1);
    }

    pub fn scroll_down(&mut self) {
        if let Some((_, pk)) = &self.current_contact {
            if let Some(msgs) = self.messages.get(pk) {
                if self.scroll < msgs.len().saturating_sub(1) {
                    self.scroll += 1;
                }
            }
        }
    }

    pub fn current_messages(&self) -> Vec<&ChatMessage> {
        self.current_contact
            .as_ref()
            .and_then(|(_, pk)| self.messages.get(pk))
            .map(|msgs| msgs.iter().collect())
            .unwrap_or_default()
    }

    pub fn get_contact_name(&self, pubkey: &PublicKey) -> String {
        for (name, pk) in &self.contacts_list {
            if pk == pubkey {
                return name.clone();
            }
        }
        // Return shortened npub
        let npub = pubkey.to_bech32().unwrap_or_default();
        format!("{}...", &npub[..12.min(npub.len())])
    }
}
