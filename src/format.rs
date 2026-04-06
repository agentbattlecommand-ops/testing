//! Binary file format I/O for StealthForge encrypted files.
//!
//! The on-disk format is: `[salt: 16 bytes][nonce: 12 bytes][ciphertext: N bytes][tag: 16 bytes]`
//!
//! Minimum valid file size is 44 bytes (empty plaintext → empty ciphertext).

use std::io::{Read, Write};
use std::path::Path;

use crate::error::StealthForgeError;

/// Length of the Argon2id salt in bytes.
pub const SALT_LEN: usize = 16;
/// Length of the ChaCha20-Poly1305 nonce in bytes.
pub const NONCE_LEN: usize = 12;
/// Length of the ChaCha20-Poly1305 authentication tag in bytes.
pub const TAG_LEN: usize = 16;

/// Minimum valid encrypted file size (salt + nonce + tag, with empty ciphertext).
pub const MIN_FILE_SIZE: usize = SALT_LEN + NONCE_LEN + TAG_LEN;

/// Write an encrypted file in the StealthForge binary format.
///
/// Layout: `[salt:16][nonce:12][ciphertext:N][tag:16]`
///
/// # Errors
/// - [`StealthForgeError::OutputFileExists`] if the file exists and `force` is `false`.
/// - [`StealthForgeError::Io`] on any I/O failure.
pub fn write_encrypted(
    path: &Path,
    salt: &[u8; SALT_LEN],
    nonce: &[u8; NONCE_LEN],
    ciphertext: &[u8],
    tag: &[u8; TAG_LEN],
    force: bool,
) -> Result<(), StealthForgeError> {
    if !force && path.exists() {
        return Err(StealthForgeError::OutputFileExists);
    }

    let mut file = std::fs::File::create(path)?;
    file.write_all(salt)?;
    file.write_all(nonce)?;
    file.write_all(ciphertext)?;
    file.write_all(tag)?;
    file.flush()?;

    Ok(())
}

/// Read and parse an encrypted file in the StealthForge binary format.
///
/// Returns `(salt, nonce, ciphertext, tag)`.
///
/// # Errors
/// - [`StealthForgeError::InputFileNotFound`] if the file does not exist.
/// - [`StealthForgeError::InvalidFileFormat`] if the file is too small.
/// - [`StealthForgeError::Io`] on any other I/O failure.
pub fn read_encrypted(
    path: &Path,
) -> Result<([u8; SALT_LEN], [u8; NONCE_LEN], Vec<u8>, [u8; TAG_LEN]), StealthForgeError> {
    if !path.exists() {
        return Err(StealthForgeError::InputFileNotFound);
    }

    let raw = std::fs::read(path)?;

    if raw.len() < MIN_FILE_SIZE {
        return Err(StealthForgeError::InvalidFileFormat);
    }

    let mut salt = [0u8; SALT_LEN];
    let mut nonce = [0u8; NONCE_LEN];
    let mut tag = [0u8; TAG_LEN];

    salt.copy_from_slice(&raw[..SALT_LEN]);
    nonce.copy_from_slice(&raw[SALT_LEN..SALT_LEN + NONCE_LEN]);

    let ct_end = raw.len() - TAG_LEN;
    let ciphertext = raw[SALT_LEN + NONCE_LEN..ct_end].to_vec();

    tag.copy_from_slice(&raw[ct_end..]);

    Ok((salt, nonce, ciphertext, tag))
}