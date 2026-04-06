//! Entry point for the `tempconv` binary.

use colored::Colorize;
use tempconv::{cli, converter};

fn main() {
    let cli_args = match cli::parse() {
        Ok(args) => args,
        Err(e) => {
            // For Clap errors (e.g. --help, --version, missing args),
            // let clap handle the display itself.
            if let tempconv::Error::Clap(ref clap_err) = e {
                clap_err.exit();
            }
            eprintln!("{}", format!("Error: {}", e).red());
            std::process::exit(1);
        }
    };

    let result = converter::convert_temperature(cli_args.value, cli_args.from, cli_args.to);
    let output = converter::format_output(result, cli_args.to);
    println!("{}", output);
}