//! Cryptographic primitives for StealthForge.
//!
//! Provides Argon2id key derivation and ChaCha20-Poly1305 AEAD encryption/decryption,
//! as well as the top-level [`encrypt_file`] and [`decrypt_file`] orchestration functions.

use std::path::Path;

use argon2::{Algorithm, Argon2, Params, Version};
use chacha20poly1305::aead::{Aead, KeyInit};
use chacha20poly1305::{ChaCha20Poly1305, Key, Nonce};
use rand::RngCore;
use zeroize::Zeroizing;

use crate::error::StealthForgeError;
use crate::format::{read_encrypted, write_encrypted, NONCE_LEN, SALT_LEN, TAG_LEN};

// Argon2id parameters: 19 MiB memory, 2 iterations, 1 thread.
const ARGON2_M_COST: u32 = 19 * 1024; // 19 MiB in KiB
const ARGON2_T_COST: u32 = 2;
const ARGON2_P_COST: u32 = 1;

/// Derive a 32-byte key from `password` and `salt` using Argon2id.
///
/// Uses fixed parameters: 19 MiB memory, 2 iterations, 1 thread (parallelism).
///
/// # Errors
/// Returns [`StealthForgeError::Argon2`] if key derivation fails.
pub fn derive_key(
    password: &[u8],
    salt: &[u8; SALT_LEN],
) -> Result<Zeroizing<[u8; 32]>, StealthForgeError> {
    let params = Params::new(ARGON2_M_COST, ARGON2_T_COST, ARGON2_P_COST, Some(32))
        .map_err(StealthForgeError::Argon2)?;

    let argon2 = Argon2::new(Algorithm::Argon2id, Version::V0x13, params);

    let mut key_bytes = Zeroizing::new([0u8; 32]);
    argon2
        .hash_password_into(password, salt, key_bytes.as_mut())
        .map_err(StealthForgeError::Argon2)?;

    Ok(key_bytes)
}

/// Encrypt `plaintext` with ChaCha20-Poly1305 using the provided `key`.
///
/// A fresh random 12-byte nonce is generated per call.
///
/// Returns `(ciphertext, nonce, tag)` where `ciphertext.len() == plaintext.len()`.
///
/// # Errors
/// Returns [`StealthForgeError::Aead`] if encryption fails.
pub fn encrypt(
    plaintext: &[u8],
    key: &[u8; 32],
) -> Result<(Vec<u8>, [u8; NONCE_LEN], [u8; TAG_LEN]), StealthForgeError> {
    let chacha_key = Key::from_slice(key);
    let cipher = ChaCha20Poly1305::new(chacha_key);

    let mut nonce_bytes = [0u8; NONCE_LEN];
    rand::thread_rng().fill_bytes(&mut nonce_bytes);
    let nonce = Nonce::from_slice(&nonce_bytes);

    // ChaCha20Poly1305::encrypt returns ciphertext || tag (tag appended at end)
    let mut encrypted = cipher
        .encrypt(nonce, plaintext)
        .map_err(|e| StealthForgeError::Aead(e))?;

    // The last TAG_LEN bytes are the authentication tag
    let total_len = encrypted.len();
    if total_len < TAG_LEN {
        // This should never happen with a valid AEAD implementation, but handle defensively
        return Err(StealthForgeError::Aead(chacha20poly1305::aead::Error));
    }

    let mut tag = [0u8; TAG_LEN];
    tag.copy_from_slice(&encrypted[total_len - TAG_LEN..]);
    encrypted.truncate(total_len - TAG_LEN);

    Ok((encrypted, nonce_bytes, tag))
}

/// Decrypt `ciphertext` authenticated by `tag` using ChaCha20-Poly1305.
///
/// # Errors
/// - [`StealthForgeError::AuthenticationFailed`] if authentication fails (wrong key, nonce, or tampered data).
/// - [`StealthForgeError::Aead`] on other AEAD errors.
pub fn decrypt(
    ciphertext: &[u8],
    tag: &[u8; TAG_LEN],
    key: &[u8; 32],
    nonce: &[u8; NONCE_LEN],
) -> Result<Vec<u8>, StealthForgeError> {
    let chacha_key = Key::from_slice(key);
    let cipher = ChaCha20Poly1305::new(chacha_key);
    let chacha_nonce = Nonce::from_slice(nonce);

    // Reconstruct the ciphertext+tag buffer that the AEAD library expects
    let mut ct_with_tag = Vec::with_capacity(ciphertext.len() + TAG_LEN);
    ct_with_tag.extend_from_slice(ciphertext);
    ct_with_tag.extend_from_slice(tag);

    let plaintext = cipher
        .decrypt(chacha_nonce, ct_with_tag.as_slice())
        .map_err(|_| StealthForgeError::AuthenticationFailed)?;

    Ok(plaintext)
}

/// Encrypt a file at `input_path`, writing the result to `output_path`.
///
/// The output format is `[salt:16][nonce:12][ciphertext:N][tag:16]`.
///
/// # Errors
/// - [`StealthForgeError::InputFileNotFound`] if the input file does not exist.
/// - [`StealthForgeError::OutputFileExists`] if the output file exists and `force` is `false`.
/// - [`StealthForgeError::Io`] on I/O failures.
/// - [`StealthForgeError::Argon2`] on key derivation failure.
/// - [`StealthForgeError::Aead`] on encryption failure.
pub fn encrypt_file(
    input_path: &Path,
    output_path: &Path,
    password: &str,
    force: bool,
) -> Result<(), StealthForgeError> {
    // Check input existence first
    if !input_path.exists() {
        return Err(StealthForgeError::InputFileNotFound);
    }

    // Check output overwrite protection before doing expensive crypto work
    if !force && output_path.exists() {
        return Err(StealthForgeError::OutputFileExists);
    }

    // Read plaintext into a zeroizing buffer
    let plaintext_raw = std::fs::read(input_path)?;
    let plaintext = Zeroizing::new(plaintext_raw);

    // Generate a fresh random salt
    let mut salt = [0u8; SALT_LEN];
    rand::thread_rng().fill_bytes(&mut salt);

    // Derive key
    let key = derive_key(password.as_bytes(), &salt)?;

    // Encrypt
    let (ciphertext, nonce, tag) = encrypt(&plaintext, &key)?;

    // Write output
    write_encrypted(output_path, &salt, &nonce, &ciphertext, &tag, force)?;

    Ok(())
}

/// Decrypt a file at `input_path`, writing plaintext to `output_path`.
///
/// If authentication fails, no output file is written (or any partial file is removed).
///
/// # Errors
/// - [`StealthForgeError::InputFileNotFound`] if the input file does not exist.
/// - [`StealthForgeError::OutputFileExists`] if the output file exists and `force` is `false`.
/// - [`StealthForgeError::InvalidFileFormat`] if the input file is too small or malformed.
/// - [`StealthForgeError::AuthenticationFailed`] if decryption authentication fails.
/// - [`StealthForgeError::Io`] on I/O failures.
pub fn decrypt_file(
    input_path: &Path,
    output_path: &Path,
    password: &str,
    force: bool,
) -> Result<(), StealthForgeError> {
    // Check output overwrite protection early
    if !force && output_path.exists() {
        return Err(StealthForgeError::OutputFileExists);
    }

    // Read and parse the encrypted file
    let (salt, nonce, ciphertext, tag) = read_encrypted(input_path)?;

    // Derive key
    let key = derive_key(password.as_bytes(), &salt)?;

    // Decrypt — on failure, do NOT write any output
    let plaintext_raw = decrypt(&ciphertext, &tag, &key, &nonce)?;
    let plaintext = Zeroizing::new(plaintext_raw);

    // Write plaintext to output
    let result = write_output(output_path, &plaintext, force);

    // If writing failed after we successfully decrypted, try to clean up partial output
    if result.is_err() {
        let _ = std::fs::remove_file(output_path);
    }

    result
}

/// Write plaintext bytes to a file, respecting the force flag.
fn write_output(path: &Path, data: &[u8], force: bool) -> Result<(), StealthForgeError> {
    if !force && path.exists() {
        return Err(StealthForgeError::OutputFileExists);
    }
    let mut file = std::fs::File::create(path)?;
    use std::io::Write;
    file.write_all(data)?;
    file.flush()?;
    Ok(())
}