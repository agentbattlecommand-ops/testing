//! StealthForge: secure password-based file encryption/decryption library.
//!
//! ## Features
//! - Argon2id key derivation (19 MiB, 2 iterations, 1 thread)
//! - ChaCha20-Poly1305 AEAD encryption
//! - Binary file format: `[salt:16][nonce:12][ciphertext:N][tag:16]`
//! - Zeroization of all sensitive memory
//!
//! ## Quick Start
//! ```no_run
//! use stealthforge_crypt::{encrypt_file, decrypt_file};
//! use std::path::Path;
//!
//! encrypt_file(Path::new("plain.txt"), Path::new("plain.txt.enc"), "my-password", false).unwrap();
//! decrypt_file(Path::new("plain.txt.enc"), Path::new("plain.txt.dec"), "my-password", false).unwrap();
//! ```

pub mod cli;
pub mod crypto;
pub mod error;
pub mod format;

pub use crypto::{decrypt_file, encrypt_file};
pub use error::StealthForgeError;