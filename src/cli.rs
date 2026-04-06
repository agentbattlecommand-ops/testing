//! CLI argument parsing and password acquisition for StealthForge.
//!
//! Uses [`clap`] with the derive API. Passwords can be supplied via `--password`
//! for scripting or entered interactively (no echo) via `rpassword`.

use clap::{Parser, Subcommand};

use crate::error::StealthForgeError;

/// StealthForge: secure file encryption/decryption.
#[derive(Parser, Debug)]
#[command(
    name = "stealthforge-crypt",
    version,
    about = "Secure password-based file encryptor/decryptor (Argon2id + ChaCha20-Poly1305)",
    long_about = None
)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,
}

/// Available subcommands.
#[derive(Subcommand, Debug)]
pub enum Commands {
    /// Encrypt a file.
    Encrypt {
        /// Path to the plaintext input file.
        #[arg(short, long)]
        input: std::path::PathBuf,

        /// Path to write the encrypted output file.
        #[arg(short, long)]
        output: std::path::PathBuf,

        /// Password for encryption. If omitted, you will be prompted interactively.
        #[arg(short, long, env = "STEALTHFORGE_PASSWORD")]
        password: Option<String>,

        /// Overwrite the output file if it already exists.
        #[arg(short, long, default_value_t = false)]
        force: bool,
    },
    /// Decrypt a file.
    Decrypt {
        /// Path to the encrypted input file.
        #[arg(short, long)]
        input: std::path::PathBuf,

        /// Path to write the decrypted output file.
        #[arg(short, long)]
        output: std::path::PathBuf,

        /// Password for decryption. If omitted, you will be prompted interactively.
        #[arg(short, long, env = "STEALTHFORGE_PASSWORD")]
        password: Option<String>,

        /// Overwrite the output file if it already exists.
        #[arg(short, long, default_value_t = false)]
        force: bool,
    },
}

/// Acquire a password either from the CLI argument or by prompting the user.
///
/// # Errors
/// Returns [`StealthForgeError::PasswordRequired`] if no password is available
/// and interactive prompt fails.
pub fn acquire_password(
    provided: Option<String>,
    prompt: &str,
) -> Result<zeroize::Zeroizing<String>, StealthForgeError> {
    if let Some(pw) = provided {
        return Ok(zeroize::Zeroizing::new(pw));
    }

    let pw = rpassword::prompt_password(prompt)
        .map_err(|_| StealthForgeError::PasswordRequired)?;

    if pw.is_empty() {
        return Err(StealthForgeError::PasswordRequired);
    }

    Ok(zeroize::Zeroizing::new(pw))
}