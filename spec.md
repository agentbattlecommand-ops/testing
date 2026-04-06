**1. Project Name**
`p2psync` - Minimal LAN-only peer-to-peer file sync tool with UDP discovery, X25519+ChaCha20Poly1305 E2E encryption, and vector clocks.

**2. Architecture Overview**

**Modules & Responsibilities**
- `cli` – Clap argument parsing and subcommand dispatch
- `config` – Initialization and loading of persistent configuration
- `error` – Unified error type
- `types` – Core type definitions (PeerId, FileInfo, etc.)
- `crypto` – Key generation, X25519 exchange, session key derivation, AEAD
- `discovery` – UDP broadcast discovery on port 57891
- `protocol` – All wire messages (postcard serialized)
- `vector_clock` – Vector clock implementation with comparison logic
- `watcher` – notify-based filesystem watcher
- `sync` – Manifest exchange, conflict detection, encrypted file transfer over TCP
- `main` – Binary entry point

**Text Data Flow Diagram**
```
CLI (init/daemon/sync)
    ↓
Config::load() / Config::initialize()
    ↓
Daemon mode:
    ├─→ UDP Discovery (broadcast + listener) → Peer discovered
    │       ↓
    │   Crypto::perform_handshake() → EncryptedChannel
    │       ↓
    └─→ SyncEngine (TCP 57892) ↔ Manifest exchange (vector clocks)
                ↓
          VectorClock::compare() → normal transfer OR conflict rename
                ↓
          Watcher (notify) → local change → increment clock → trigger sync
```

**Key Abstractions**
- `PeerId = [u8; 32]` (blake3 of public key)
- `VectorClock` (BTreeMap<PeerId, u64>)
- `FileInfo` – path, blake3 hash, modified time, vector clock
- `EncryptedChannel` – owns ChaCha20Poly1305 key + monotonic nonce
- `Message` enum (postcard serialized)

**3. Tech Stack** (exact Cargo.toml entries)

```toml
tokio = { version = "1.35", features = ["full"] }
clap = { version = "4.5", features = ["derive"] }
serde = { version = "1.0", features = ["derive"] }
postcard = "1.0"
chacha20poly1305 = "0.10"
x25519-dalek = "2.0"
sha2 = "0.10"
blake3 = "1.5"
notify = "6.1"
local-ip-address = "0.6"
socket2 = "0.5"
chrono = { version = "0.4", features = ["serde"] }
thiserror = "1.0"
rand = "0.8"
```

**4. Module Structure** (exact file paths – this is the SINGLE SOURCE OF TRUTH)

```
src/lib.rs
src/main.rs
src/cli.rs
src/config.rs
src/error.rs
src/types.rs
src/crypto.rs
src/discovery.rs
src/protocol.rs
src/vector_clock.rs
src/watcher.rs
src/sync.rs
tests/integration_test.rs
```

`src/lib.rs` MUST contain exactly these declarations (in this order):

```rust
pub mod cli;
pub mod config;
pub mod error;
pub mod types;
pub mod crypto;
pub mod discovery;
pub mod protocol;
pub mod vector_clock;
pub mod watcher;
pub mod sync;

pub use error::P2pSyncError;
pub use types::*;
pub use config::Config;
pub use crypto::EncryptedChannel;
pub use vector_clock::VectorClock;
```

**5. Public API** (exact signatures that MUST exist)

```rust
// src/lib.rs
pub async fn initialize(dir: std::path::PathBuf) -> Result<(), P2pSyncError>;
pub async fn start_daemon(config_path: std::path::PathBuf) -> Result<(), P2pSyncError>;
pub async fn run_oneshot_sync(config_path: std::path::PathBuf) -> Result<(), P2pSyncError>;

// src/config.rs
#[derive(serde::Serialize, serde::Deserialize)]
pub struct Config { /* ... */ }
impl Config {
    pub fn load(path: &std::path::Path) -> Result<Config, P2pSyncError>;
    pub fn initialize(dir: &std::path::Path) -> Result<Config, P2pSyncError>;
    pub fn save(&self, path: &std::path::Path) -> Result<(), P2pSyncError>;
}

// src/vector_clock.rs
#[derive(serde::Serialize, serde::Deserialize, PartialEq, Eq, Clone, Debug)]
pub struct VectorClock { /* BTreeMap<PeerId, u64> */ }
impl VectorClock {
    pub fn new() -> Self;
    pub fn increment(&mut self, peer: PeerId);
    pub fn merge(&mut self, other: &VectorClock);
    pub fn happens_before(&self, other: &VectorClock) -> bool;
    pub fn is_concurrent(&self, other: &VectorClock) -> bool;
}

// src/crypto.rs
pub fn generate_keypair() -> (x25519_dalek::StaticSecret, x25519_dalek::PublicKey);
pub fn derive_session_key(
    our_secret: &x25519_dalek::StaticSecret,
    their_public: &x25519_dalek::PublicKey,
    psk: &[u8; 32],
) -> [u8; 32];
pub struct EncryptedChannel { /* ... */ }
impl EncryptedChannel {
    pub fn encrypt_msg(&mut self, msg: &impl serde::Serialize) -> Result<Vec<u8>, P2pSyncError>;
    pub fn decrypt_msg<T: serde::de::DeserializeOwned>(&mut self, ciphertext: &[u8]) -> Result<T, P2pSyncError>;
}
```

**6. Error Handling**

All public functions and most internal functions return `Result<T, P2pSyncError>`.

```rust
// src/error.rs
#[derive(thiserror::Error, Debug)]
pub enum P2pSyncError {
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
    #[error("Crypto error: {0}")]
    Crypto(String),
    #[error("Serialization error: {0}")]
    Serialization(String),
    #[error("Discovery error: {0}")]
    Discovery(String),
    #[error("Conflict detected for file: {0}")]
    Conflict(String),
    #[error("Watcher error: {0}")]
    Watcher(String),
    #[error("Config error: {0}")]
    Config(String),
    #[error("Protocol error: {0}")]
    Protocol(String),
}
```

**7. Success Criteria** (concrete acceptance tests)

1. `p2psync init ./testdir` creates `./testdir/.p2psync/config.toml` containing a 32-byte PSK and serialized X25519 keypair.
2. Two `p2psync daemon` instances on the same LAN discover each other via UDP broadcast within 3 seconds and complete X25519 handshake.
3. Modifying a file on instance A causes instance B to receive it (encrypted) and write it with matching blake3 hash within 2 seconds (files < 10MB).
4. Concurrent modification of the same file results in the incoming file being renamed to `filename.conflict.<first-8-bytes-of-peerid>`.
5. `p2psync sync` performs a one-shot manifest exchange and file transfer without starting a long-running watcher or UDP broadcaster.
6. All `Message` variants round-trip through `postcard` serialization/deserialization (structs must derive `PartialEq, Eq` for tests).

**8. Edge Cases** (MUST be handled)

1. No peers present on the network (daemon must start cleanly).
2. PSK mismatch between peers (handshake must fail with `P2pSyncError::Crypto`).
3. Malformed or tampered UDP/TCP messages (must be rejected by AEAD decryption or postcard).
4. Concurrent modifications from >2 peers (vector clock must correctly detect concurrency).
5. File watcher receiving multiple events for the same file in quick succession (must deduplicate and send only latest version).
6. TCP connection dropped mid-transfer (partial file must be deleted, error logged, retry attempted once).
7. Filename that would collide with an existing `.conflict.*` file (must append numeric suffix).

This specification is the single source of truth. The Coder MUST implement exactly the modules, function signatures, error variants, and behavior described above. No additional modules may be created without updating this spec.