//! ImgForge binary entry point.

use anyhow::Context;

fn main() -> anyhow::Result<()> {
    let config = imgforge::cli::parse()
        .context("Failed to parse arguments")?;

    let stats = imgforge::process_directory(&config)
        .context("Processing failed")?;

    println!(
        "\n✓ Done in {:.2}s — processed: {}, skipped: {}, failed: {}",
        stats.duration_ms as f64 / 1000.0,
        stats.processed,
        stats.skipped,
        stats.failed,
    );

    Ok(())
}