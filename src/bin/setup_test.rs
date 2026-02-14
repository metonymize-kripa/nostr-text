//! Generate test profiles with pre-configured contacts

use nostr_sdk::prelude::*;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Serialize, Deserialize)]
struct Config {
    secret_key: String,
    contacts: HashMap<String, String>,
    relays: Vec<String>,
}

fn main() {
    // Generate keys for Alice and Bob
    let alice_keys = Keys::generate();
    let bob_keys = Keys::generate();

    let alice_npub = alice_keys.public_key().to_bech32().unwrap();
    let bob_npub = bob_keys.public_key().to_bech32().unwrap();

    let relays = vec![
        "wss://relay.damus.io".to_string(),
        "wss://nos.lol".to_string(),
        "wss://relay.nostr.band".to_string(),
    ];

    // Alice's config - has Bob as contact
    let alice_config = Config {
        secret_key: alice_keys.secret_key().to_secret_hex(),
        contacts: HashMap::from([("bob".to_string(), bob_npub.clone())]),
        relays: relays.clone(),
    };

    // Bob's config - has Alice as contact
    let bob_config = Config {
        secret_key: bob_keys.secret_key().to_secret_hex(),
        contacts: HashMap::from([("alice".to_string(), alice_npub.clone())]),
        relays: relays.clone(),
    };

    // Create config directories
    let config_base = dirs::config_dir().unwrap_or_else(|| PathBuf::from("."));

    let alice_dir = config_base.join("nostr-chat-test-alice");
    let bob_dir = config_base.join("nostr-chat-test-bob");

    fs::create_dir_all(&alice_dir).unwrap();
    fs::create_dir_all(&bob_dir).unwrap();

    fs::write(
        alice_dir.join("config.json"),
        serde_json::to_string_pretty(&alice_config).unwrap(),
    )
    .unwrap();

    fs::write(
        bob_dir.join("config.json"),
        serde_json::to_string_pretty(&bob_config).unwrap(),
    )
    .unwrap();

    println!("✓ Created test profiles!");
    println!();
    println!("Alice's npub: {}", alice_npub);
    println!("Bob's npub:   {}", bob_npub);
    println!();
    println!("Run in separate terminals:");
    println!("  ./nostr-chat --profile test-alice");
    println!("  ./nostr-chat --profile test-bob");
    println!();
    println!("They are pre-configured as contacts for each other.");
}
