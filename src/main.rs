//! StealthForge binary entry point.

use anyhow::Context;
use clap::Parser;

use stealthforge_crypt::cli::{acquire_password, Cli, Commands};
use stealthforge_crypt::{decrypt_file, encrypt_file};

fn main() {
    if let Err(e) = run() {
        eprintln!("Error: {}", e);
        std::process::exit(1);
    }
}

fn run() -> anyhow::Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Commands::Encrypt {
            input,
            output,
            password,
            force,
        } => {
            let pw =
                acquire_password(password, "Encryption password: ").context("Password required")?;

            encrypt_file(&input, &output, &pw, force).context("Encryption failed")?;

            eprintln!(
                "Encrypted: {} → {}",
                input.display(),
                output.display()
            );
        }
        Commands::Decrypt {
            input,
            output,
            password,
            force,
        } => {
            let pw =
                acquire_password(password, "Decryption password: ").context("Password required")?;

            decrypt_file(&input, &output, &pw, force).context("Decryption failed")?;

            eprintln!(
                "Decrypted: {} → {}",
                input.display(),
                output.display()
            );
        }
    }

    Ok(())
}