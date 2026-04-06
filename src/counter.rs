//! Pure counting logic — reads from any [`std::io::Read`] source.

use std::io::Read;

use crate::{AppError, Stats};

/// Count lines, words, and Unicode chars from any [`Read`] source.
///
/// * `name` — display name attached to the returned [`Stats`] (e.g. a file
///   path or `"-"` for stdin).
///
/// Returns [`AppError::InvalidUtf8`] when the stream cannot be decoded as
/// valid UTF-8.
pub fn count_from_reader<R: Read>(mut reader: R, name: String) -> Result<Stats, AppError> {
    let mut raw = Vec::new();
    reader.read_to_end(&mut raw).map_err(AppError::Io)?;

    let text = std::str::from_utf8(&raw).map_err(|_| AppError::InvalidUtf8(name.clone()))?;

    let lines = text.chars().filter(|&c| c == '\n').count() as u64;
    let words = text.split_whitespace().count() as u64;
    let chars = text.chars().count() as u64;

    Ok(Stats::new(lines, words, chars, name))
}

/// Open the file at `path` and count its lines, words, and chars.
///
/// Returns [`AppError::FileNotFound`] when the path does not exist,
/// and [`AppError::Io`] for other I/O failures.
pub fn count_from_path(path: &str) -> Result<Stats, AppError> {
    let file = std::fs::File::open(path).map_err(|e| {
        if e.kind() == std::io::ErrorKind::NotFound {
            AppError::FileNotFound(path.to_string())
        } else {
            AppError::Io(e)
        }
    })?;
    count_from_reader(file, path.to_string())
}