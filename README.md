# nostr-chat

A terminal-based encrypted messenger using the Nostr protocol.

## Features

- **End-to-end encrypted** - Uses NIP-17 private direct messages with NIP-59 gift wrapping
- **Simple contact management** - Add contacts by friendly name, no need to manage keys manually
- **Automatic key generation** - Creates your Nostr identity on first run
- **Multi-relay** - Connects to multiple relays for reliability
- **Lightweight** - Single binary, no external dependencies

## Build

```bash
cargo build --release
```

Binary will be at `target/release/nostr-chat`.

## Quick Start

```bash
./nostr-chat
```

On first run, a new Nostr keypair is generated and stored in `~/.config/nostr-chat/config.json`.

Your public key (npub) is shown in the status bar - share this with people who want to message you.

## Usage

### Key Bindings

| Key | Action |
|-----|--------|
| `i` | Enter message input mode |
| `c` | Add a new contact |
| `Tab` | Switch between contacts |
| `j` / `↓` | Scroll down |
| `k` / `↑` | Scroll up |
| `q` | Quit |
| `Esc` | Cancel current input |
| `Enter` | Send message / confirm |

### Adding Contacts

1. Press `c`
2. Enter in format: `name:npub1...`
3. Press Enter

Example:
```
alice:npub1abc123...
```

### Sending Messages

1. Select contact with `Tab`
2. Press `i` to type
3. Write your message
4. Press `Enter` to send

## Testing Locally

Run two instances with separate identities using profiles:

```bash
# Generate pre-configured test profiles
./setup_test

# Terminal 1
./nostr-chat --profile test-alice

# Terminal 2  
./nostr-chat --profile test-bob
```

Alice and Bob are pre-configured as contacts for each other. Just press `i`, type a message, and hit Enter.

## Configuration

Config location: `~/.config/nostr-chat/config.json`

With `--profile NAME`: `~/.config/nostr-chat-NAME/config.json`

```json
{
  "secret_key": "hex_private_key",
  "contacts": {
    "alice": "npub1...",
    "bob": "npub1..."
  },
  "relays": [
    "wss://relay.damus.io",
    "wss://nos.lol"
  ]
}
```

## Command Line Options

```
./nostr-chat [OPTIONS]

Options:
  -p, --profile <NAME>  Use a named profile (separate identity)
  -h, --help            Show help
```

## How It Works

1. Messages are encrypted using NIP-17 (Private Direct Messages)
2. NIP-17 uses NIP-59 "gift wrapping" - the message is encrypted, then wrapped in another encrypted envelope
3. This hides both content AND metadata (who is talking to whom) from relay operators
4. All signing and encryption happens automatically

## Privacy Notes

- **NIP-17 gift wrap** hides sender/recipient metadata from relays
- **Your secret key** never leaves your machine
- **Relay operators** cannot read message content or see who you're talking to
- Messages are ephemeral - only fetches last 24 hours on startup

## Dependencies

- [nostr-sdk](https://github.com/rust-nostr/nostr) - Nostr protocol
- [ratatui](https://github.com/ratatui-org/ratatui) - Terminal UI
- [crossterm](https://github.com/crossterm-rs/crossterm) - Terminal handling
- [tokio](https://github.com/tokio-rs/tokio) - Async runtime

## License

MIT
