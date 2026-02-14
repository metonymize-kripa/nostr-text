use anyhow::Result;
use nostr_sdk::prelude::*;
use std::time::Duration;
use tokio::sync::mpsc;

pub struct NostrClient {
    client: Client,
    keys: Keys,
    message_rx: mpsc::Receiver<ChatMessage>,
}

#[derive(Debug, Clone)]
pub struct ChatMessage {
    pub from: PublicKey,
    pub content: String,
    pub timestamp: Timestamp,
    pub is_outgoing: bool,
}

impl NostrClient {
    pub async fn new(keys: Keys, relays: Vec<String>, status_tx: mpsc::Sender<String>) -> Result<Self> {
        let client = Client::new(keys.clone());
        
        // Add relays
        for relay in &relays {
            client.add_relay(relay).await?;
        }
        
        // Connect in background (non-blocking)
        client.connect().await;
        
        // Spawn background task to monitor connection status
        let client_for_status = client.clone();
        let status_tx_clone = status_tx.clone();
        tokio::spawn(async move {
            loop {
                let relays_status = client_for_status.relays().await;
                let mut connected = 0;
                for (_, relay) in &relays_status {
                    if relay.status().await == RelayStatus::Connected {
                        connected += 1;
                    }
                }
                let _ = status_tx_clone.send(format!("Relays: {}/{}", connected, relays_status.len())).await;
                tokio::time::sleep(Duration::from_secs(5)).await;
            }
        });
        
        // Create message channel
        let (message_tx, message_rx) = mpsc::channel(100);
        
        // Subscribe to encrypted DMs (NIP-04 and NIP-44)
        let my_pubkey = keys.public_key();
        
        // Filter for messages TO us (Gift Wrap - NIP-59/NIP-17)
        let filter = Filter::new()
            .kind(Kind::GiftWrap)
            .pubkey(my_pubkey)
            .since(Timestamp::now() - Duration::from_secs(86400)); // Last 24h
        
        // Also subscribe to NIP-04 DMs for compatibility
        let dm_filter = Filter::new()
            .kind(Kind::EncryptedDirectMessage)
            .pubkey(my_pubkey)
            .since(Timestamp::now() - Duration::from_secs(86400));
        
        client.subscribe(vec![filter, dm_filter], None).await?;
        
        // Spawn notification handler
        let client_clone = client.clone();
        let keys_clone = keys.clone();
        tokio::spawn(async move {
            Self::handle_notifications(client_clone, keys_clone, message_tx).await;
        });
        
        Ok(Self {
            client,
            keys,
            message_rx,
        })
    }

    async fn handle_notifications(
        client: Client,
        keys: Keys,
        tx: mpsc::Sender<ChatMessage>,
    ) {
        let mut notifications = client.notifications();
        
        while let Ok(notification) = notifications.recv().await {
            if let RelayPoolNotification::Event { event, .. } = notification {
                // Try to decrypt the message
                let msg = match event.kind {
                    Kind::GiftWrap => {
                        // NIP-17 private direct messages
                        match nip59::extract_rumor(&keys, &event) {
                            Ok(gift) => {
                                let rumor = &gift.rumor;
                                if rumor.kind == Kind::PrivateDirectMessage {
                                    Some(ChatMessage {
                                        from: gift.sender,
                                        content: rumor.content.clone(),
                                        timestamp: rumor.created_at,
                                        is_outgoing: false,
                                    })
                                } else {
                                    None
                                }
                            }
                            Err(_) => None,
                        }
                    }
                    Kind::EncryptedDirectMessage => {
                        // NIP-04 legacy DMs
                        match nip04::decrypt(
                            keys.secret_key(),
                            &event.pubkey,
                            &event.content,
                        ) {
                            Ok(content) => Some(ChatMessage {
                                from: event.pubkey,
                                content,
                                timestamp: event.created_at,
                                is_outgoing: false,
                            }),
                            Err(_) => None,
                        }
                    }
                    _ => None,
                };
                
                if let Some(msg) = msg {
                    let _ = tx.send(msg).await;
                }
            }
        }
    }

    /// Send an encrypted DM using NIP-17 (private direct messages)
    pub async fn send_dm(&self, to: PublicKey, content: &str) -> Result<()> {
        // Use NIP-17 for private DMs (uses NIP-59 gift wrap)
        self.client.send_private_msg(to, content, None).await?;
        Ok(())
    }

    pub fn recv_message(&mut self) -> &mut mpsc::Receiver<ChatMessage> {
        &mut self.message_rx
    }

    pub fn public_key(&self) -> PublicKey {
        self.keys.public_key()
    }

    pub fn npub(&self) -> String {
        self.keys.public_key().to_bech32().unwrap_or_default()
    }
}
