# Nostr Chat TUI

A terminal-based encrypted messaging app using the Nostr protocol.

## Features

- **End-to-end encryption**: Uses NIP-17 (Private Direct Messages) with NIP-59 gift wrap for maximum privacy
- **Simple ID interface**: Add contacts by friendly name, manage keys under the hood
- **Automatic key generation**: Keys are generated on first run and stored securely
- **Multiple relay support**: Connects to multiple Nostr relays for redundancy
- **Legacy support**: Also supports NIP-04 encrypted DMs for compatibility

## Usage

```bash
cargo run --release
```

### Key Bindings

**Normal Mode:**
- `q` - Quit
- `i` - Enter input mode to type a message
- `c` - Add a new contact
- `Tab` - Switch between contacts
- `j`/`k` or `↑`/`↓` - Scroll messages

**Input Mode:**
- `Enter` - Send message
- `Esc` - Cancel

**Add Contact Mode:**
- Enter contact in format: `name:npub1...` or `name:hex_pubkey`
- `Enter` - Add contact
- `Esc` - Cancel

## Configuration

Config is stored at `~/.config/nostr-chat/config.json`:

```json
{
  "secret_key": "your_hex_secret_key",
  "contacts": {
    "alice": "npub1...",
    "bob": "npub1..."
  },
  "relays": [
    "wss://relay.damus.io",
    "wss://nos.lol",
    "wss://relay.nostr.band"
  ]
}
```

## How It Works

1. On first run, a new Nostr keypair is generated
2. Your npub (public key) is displayed - share this with contacts
3. Add contacts using their npub with a friendly name
4. Messages are encrypted using NIP-17/NIP-59 (gift-wrapped private DMs)
5. All encryption/signing happens automatically

## Architecture

- `main.rs` - TUI event loop and terminal setup
- `app.rs` - Application state and logic
- `config.rs` - Configuration loading/saving and key management
- `nostr_client.rs` - Nostr protocol handling (connections, encryption, messaging)
- `ui.rs` - Terminal UI rendering with ratatui

## Dependencies

- `nostr-sdk` - Nostr protocol implementation
- `ratatui` - Terminal UI framework
- `crossterm` - Cross-platform terminal handling
- `tokio` - Async runtime
