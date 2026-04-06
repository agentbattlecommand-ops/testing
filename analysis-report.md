# StealthForge Analysis Report

## Mode: Auto

## Codebase Analysis

🌱 Greenfield project — no legacy code to analyze.

## Refined Mission

REFINED MISSION (auto-analyzed)

Original: Build a minimal peer-to-peer file sync tool with UDP discovery, E2E encryption, and vector clocks

Codebase Insights:
🌱 Greenfield project — no legacy code to analyze.

Refined Scope:
**Refined Mission: Minimal P2P File Sync Tool**

**1. Output Type**  
CLI tool (`p2psync`) with subcommands:  
- `p2psync init` – initialize a folder  
- `p2psync daemon` – run discovery + continuous sync  
- `p2psync sync` – one-shot manual sync

**2. Target Language & Key Crates**  
- **Rust 1.75+** (2021 edition)  
- `tokio = { version = "1.35", features = ["full"] }`  
- `clap = { version = "4.5", features = ["derive"] }`  
- `serde = { version = "1.0", features = ["derive"] }`  
- `postcard = "1.0"` (no_std friendly serialization)  
- `chacha20poly1305 = "0.10"` + `x25519-dalek = "2.0"` (E2E crypto)  
- `sha2 = "0.10"` + `blake3 = "1.5"` (hashing)  
- `notify = "6.1"` (file watching)  
- `local-ip-address = "0.6"` + `socket2 = "0.5"` (UDP discovery)  
- `chrono = { version = "0.4", features = ["serde"] }` (timestamps)

**3. Scope Boundaries**

**In Scope:**
- UDP broadcast discovery on LAN (port 57891)
- X25519 + ChaCha20Poly1305 E2E encryption for all data in transit
- Vector clocks for causal ordering and conflict detection
- Bidirectional sync of a single designated directory
- Basic conflict resolution (rename to `.conflict.<peer>`)

**Out of Scope:**
- WAN/NAT traversal or relay servers
- DHT or gossip beyond LAN
- File deletions (only additions and modifications)
- GUI or TUI
- Multiple sync roots per instance
- User accounts or persistent identity store

**4. Concrete Acceptance Criteria**
- Two instances on the same LAN automatically discover each other via UDP broadcast within 3 seconds.
- They perform an X25519 key exchange and all subsequent file metadata and content is encrypted with ChaCha20Poly1305.
- Vector clocks correctly identify concurrent modifications; conflicting files are renamed rather than overwritten.
- `daemon` mode watches the directory and syncs new/changed files to all discovered peers in < 2s (files < 10MB).
- The tool works without any external dependencies or central server.

**5. Explicit Assumptions**
- All peers are on the same local network (no routing).
- Users manually start the daemon on each machine.
- A 32-byte shared secret is used only during initial key exchange (pinned via `p2psync init`).
- We only support regular files (no symlinks, no special permissions beyond basic).
- Conflicts are resolved by renaming; no automatic merge.

This specification is now unambiguous and ready for implementation once you explicitly confirm.