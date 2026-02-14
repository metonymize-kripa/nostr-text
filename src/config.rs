use anyhow::Result;
use nostr_sdk::prelude::*;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;
use std::sync::OnceLock;

static PROFILE: OnceLock<Option<String>> = OnceLock::new();

pub fn set_profile(profile: Option<String>) {
    PROFILE.set(profile).ok();
}

fn get_profile() -> Option<&'static String> {
    PROFILE.get().and_then(|p| p.as_ref())
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Config {
    /// Secret key in hex format
    pub secret_key: String,
    /// Friendly name -> npub/hex pubkey mapping
    pub contacts: HashMap<String, String>,
    /// Relays to connect to
    pub relays: Vec<String>,
}

impl Config {
    pub fn config_path() -> PathBuf {
        let base_dir = dirs::config_dir()
            .unwrap_or_else(|| PathBuf::from("."));
        
        let config_dir = match get_profile() {
            Some(profile) => base_dir.join(format!("nostr-chat-{}", profile)),
            None => base_dir.join("nostr-chat"),
        };
        
        fs::create_dir_all(&config_dir).ok();
        config_dir.join("config.json")
    }

    pub fn load_or_create() -> Result<Self> {
        let path = Self::config_path();
        
        if path.exists() {
            let data = fs::read_to_string(&path)?;
            let config: Config = serde_json::from_str(&data)?;
            Ok(config)
        } else {
            // Generate new keys
            let keys = Keys::generate();
            let secret_key = keys.secret_key().to_secret_hex();
            
            let config = Config {
                secret_key,
                contacts: HashMap::new(),
                relays: vec![
                    "wss://relay.damus.io".to_string(),
                    "wss://nos.lol".to_string(),
                    "wss://relay.nostr.band".to_string(),
                ],
            };
            
            config.save()?;
            Ok(config)
        }
    }

    pub fn save(&self) -> Result<()> {
        let path = Self::config_path();
        let data = serde_json::to_string_pretty(self)?;
        fs::write(path, data)?;
        Ok(())
    }

    pub fn get_keys(&self) -> Result<Keys> {
        let secret_key = SecretKey::from_hex(&self.secret_key)?;
        Ok(Keys::new(secret_key))
    }

    pub fn add_contact(&mut self, name: String, pubkey: String) -> Result<()> {
        self.contacts.insert(name, pubkey);
        self.save()?;
        Ok(())
    }

    /// Get pubkey from name or direct pubkey/npub input
    pub fn resolve_contact(&self, input: &str) -> Result<PublicKey> {
        // First check if it's a contact name
        if let Some(pubkey_str) = self.contacts.get(input) {
            return Self::parse_pubkey(pubkey_str);
        }
        
        // Otherwise try to parse as pubkey directly
        Self::parse_pubkey(input)
    }

    pub fn parse_pubkey(input: &str) -> Result<PublicKey> {
        // Try npub first
        if input.starts_with("npub") {
            Ok(PublicKey::from_bech32(input)?)
        } else {
            // Try hex
            Ok(PublicKey::from_hex(input)?)
        }
    }
}
