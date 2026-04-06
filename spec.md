**CONFIRMED.**  
The refined mission is accepted exactly as written. No changes requested. Mission is now locked.

---

### 1. Project Name and One-Line Description

**Project Name:** `stealthforge-crypt`  
**Description:** A secure, password-based single-file encryptor/decryptor using Argon2id key derivation and ChaCha20-Poly1305 AEAD with a deterministic binary file format.

---

### 2. Architecture Overview

**Modules & Responsibilities**

- `cli` — Clap argument parsing, password acquisition (interactive or via flag), and CLI orchestration.
- `crypto` — Argon2id key derivation, ChaCha20-Poly1305 encryption/decryption, and zeroization of sensitive material.
- `format` — Reading and writing the exact binary file format `[salt:16][nonce:12][ciphertext][tag:16]`.
- `error` — Custom error enum with `std::error::Error` + `Display` implementations (no `thiserror`).
- `lib.rs` — Public API re-exports and constants.
- `main.rs` — Entrypoint that wires CLI to core functions.

**Text Data Flow Diagram**
```
CLI (main.rs + cli.rs)
    ↓ (password via rpassword or --password)
File I/O + password
    ↓
crypto::encrypt_file() / crypto::decrypt_file()
    ├── format::write_encrypted() / format::read_encrypted()
    ├── crypto::derive_key() → Argon2id (16-byte salt, 19 MiB, 2 iterations, 1 thread)
    └── ChaCha20Poly1305 (96-bit nonce, 128-bit tag)
    ↓
Zeroize all keys/passwords → write output (with --force check)
```

**Key Abstractions**
- `Zeroizing<[u8; 32]>` for derived keys
- `Zeroizing<String>` for passwords
- `FileHeader { salt: [u8; 16], nonce: [u8; 12] }`
- All sensitive memory is wrapped in `zeroize::Zeroizing`

---

### 3. Tech Stack (exact)

```toml
[package]
name = "stealthforge-crypt"
version = "0.1.0"
edition = "2021"
rust-version = "1.70"

[dependencies]
chacha20poly1305 = "0.10"
argon2 = { version = "0.5", features = ["std"] }
clap = { version = "4.5", features = ["derive", "env"] }
rand = "0.8"
anyhow = "1.0"
zeroize = "1.7"
rpassword = "7.3"

[dev-dependencies]
tempfile = "3.10"
```

---

### 4. Module Structure (exact file paths)

```
src/lib.rs
src/main.rs
src/cli.rs
src/crypto.rs
src/format.rs
src/error.rs
tests/integration_test.rs
```

**lib.rs MUST contain:**
```rust
pub mod cli;
pub mod crypto;
pub mod error;
pub mod format;

pub use crypto::{encrypt_file, decrypt_file};
pub use error::StealthForgeError;
```

---

### 5. Public API (exact signatures)

**src/lib.rs**
```rust
pub fn encrypt_file(
    input_path: &std::path::Path,
    output_path: &std::path::Path,
    password: &str,
    force: bool,
) -> Result<(), StealthForgeError>;

pub fn decrypt_file(
    input_path: &std::path::Path,
    output_path: &std::path::Path,
    password: &str,
    force: bool,
) -> Result<(), StealthForgeError>;
```

**src/crypto.rs**
```rust
pub fn derive_key(
    password: &[u8],
    salt: &[u8; 16],
) -> Result<zeroize::Zeroizing<[u8; 32]>, StealthForgeError>;

pub fn encrypt(
    plaintext: &[u8],
    key: &[u8; 32],
) -> Result<(Vec<u8>, [u8; 12], [u8; 16]), StealthForgeError>;

pub fn decrypt(
    ciphertext: &[u8],
    tag: &[u8; 16],
    key: &[u8; 32],
    nonce: &[u8; 12],
) -> Result<Vec<u8>, StealthForgeError>;
```

**src/format.rs**
```rust
pub const SALT_LEN: usize = 16;
pub const NONCE_LEN: usize = 12;
pub const TAG_LEN: usize = 16;

pub fn write_encrypted(
    path: &std::path::Path,
    salt: &[u8; 16],
    nonce: &[u8; 12],
    ciphertext: &[u8],
    tag: &[u8; 16],
    force: bool,
) -> Result<(), StealthForgeError>;

pub fn read_encrypted(
    path: &std::path::Path,
) -> Result<( [u8; 16], [u8; 12], Vec<u8>, [u8; 16] ), StealthForgeError>;
```

---

### 6. Error Handling

**src/error.rs**
```rust
#[derive(Debug)]
pub enum StealthForgeError {
    Io(std::io::Error),
    Argon2(argon2::Error),
    Aead(chacha20poly1305::aead::Error),
    InvalidFileFormat,
    AuthenticationFailed,
    OutputFileExists,
    PasswordRequired,
    InputFileNotFound,
}

impl std::fmt::Display for StealthForgeError { ... }
impl std::error::Error for StealthForgeError {}

impl From<std::io::Error> for StealthForgeError { ... }
impl From<argon2::Error> for StealthForgeError { ... }
impl From<chacha20poly1305::aead::Error> for StealthForgeError { ... }
```

All public functions (`encrypt_file`, `decrypt_file`, `derive_key`, `write_encrypted`, `read_encrypted`) return `Result<T, StealthForgeError>`.

---

### 7. Success Criteria (concrete acceptance tests)

1. **Round-trip fidelity**: Encrypt a 10 MiB random binary file, then decrypt with same password → output file is byte-for-byte identical to original.
2. **Wrong password rejection**: Decrypt with incorrect password must return `StealthForgeError::AuthenticationFailed` and produce no output file (or delete partial output).
3. **Fresh randomness**: Two encryptions of the same file with same password must produce different ciphertexts (different salt + nonce).
4. **Overwrite protection**: Without `--force`, attempting to write to an existing file returns `OutputFileExists`.
5. **Empty file support**: Encrypting and decrypting a 0-byte file succeeds and preserves emptiness.
6. **Tag validation**: Any modification to the ciphertext or tag must cause `AuthenticationFailed` on decrypt.

---

### 8. Edge Cases (must be handled)

1. Input file does not exist → `InputFileNotFound`
2. Input file is 0 bytes (must succeed)
3. Output file already exists without `--force` → `OutputFileExists`
4. File smaller than 44 bytes on decrypt → `InvalidFileFormat`
5. Permission denied on read or write → `Io` error with clear message
6. Password entered via `--password` flag (non-interactive)
7. Interactive password entry via `rpassword::prompt_password` (must not echo)
8. All sensitive buffers (`password`, `key`, temporary plaintext) are wrapped in `Zeroizing` and dropped before function exit

---

This document is the **single source of truth**. The Coder must implement the codebase to match this specification exactly. The Tester will write tests based on the Success Criteria and Edge Cases listed above.

Ready for implementation.