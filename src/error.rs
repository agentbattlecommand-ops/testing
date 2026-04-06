//! Custom error types for StealthForge.
//!
//! Provides [`StealthForgeError`], a unified error enum covering all failure
//! modes of the encryption/decryption pipeline.

use std::fmt;

/// All error conditions that can arise in StealthForge operations.
#[derive(Debug)]
pub enum StealthForgeError {
    /// An I/O error occurred (file read, write, permissions, etc.).
    Io(std::io::Error),
    /// Argon2 key derivation failed.
    Argon2(argon2::Error),
    /// AEAD authentication or encryption failed.
    Aead(chacha20poly1305::aead::Error),
    /// The encrypted file does not match the expected binary format.
    InvalidFileFormat,
    /// Decryption authentication tag verification failed (wrong password or tampered data).
    AuthenticationFailed,
    /// The output file already exists and `--force` was not specified.
    OutputFileExists,
    /// No password was provided and interactive input is unavailable.
    PasswordRequired,
    /// The input file does not exist.
    InputFileNotFound,
}

impl fmt::Display for StealthForgeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            StealthForgeError::Io(e) => write!(f, "I/O error: {}", e),
            StealthForgeError::Argon2(e) => write!(f, "Key derivation error: {}", e),
            StealthForgeError::Aead(e) => write!(f, "AEAD error: {}", e),
            StealthForgeError::InvalidFileFormat => {
                write!(
                    f,
                    "Invalid file format: the file does not appear to be a valid StealthForge \
                     encrypted file (too small or corrupt)"
                )
            }
            StealthForgeError::AuthenticationFailed => {
                write!(
                    f,
                    "Authentication failed: wrong password or the file has been tampered with"
                )
            }
            StealthForgeError::OutputFileExists => {
                write!(
                    f,
                    "Output file already exists: use --force to overwrite"
                )
            }
            StealthForgeError::PasswordRequired => {
                write!(
                    f,
                    "Password required: provide a password via --password or enter it interactively"
                )
            }
            StealthForgeError::InputFileNotFound => {
                write!(f, "Input file not found: the specified file does not exist")
            }
        }
    }
}

impl std::error::Error for StealthForgeError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            StealthForgeError::Io(e) => Some(e),
            StealthForgeError::Argon2(e) => Some(e),
            _ => None,
        }
    }
}

impl From<std::io::Error> for StealthForgeError {
    fn from(e: std::io::Error) -> Self {
        StealthForgeError::Io(e)
    }
}

impl From<argon2::Error> for StealthForgeError {
    fn from(e: argon2::Error) -> Self {
        StealthForgeError::Argon2(e)
    }
}

impl From<chacha20poly1305::aead::Error> for StealthForgeError {
    fn from(e: chacha20poly1305::aead::Error) -> Self {
        StealthForgeError::Aead(e)
    }
}