//! The [`Stats`] value type that carries per-file counts.

/// Counts for a single file or stream.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct Stats {
    /// Number of newline characters (`\n`) encountered.
    pub lines: u64,
    /// Number of whitespace-delimited tokens.
    pub words: u64,
    /// Number of Unicode scalar values (chars).
    pub chars: u64,
    /// Human-readable source name (file path or `"-"` for stdin).
    pub name: String,
}

impl Stats {
    /// Create a new [`Stats`] with explicit field values.
    pub fn new(lines: u64, words: u64, chars: u64, name: String) -> Self {
        Self {
            lines,
            words,
            chars,
            name,
        }
    }

    /// Produce a `"total"` [`Stats`] that sums all entries in `stats`.
    ///
    /// Returns zero counts when `stats` is empty.
    pub fn total(stats: &[Stats]) -> Self {
        let mut lines = 0u64;
        let mut words = 0u64;
        let mut chars = 0u64;
        for s in stats {
            lines = lines.saturating_add(s.lines);
            words = words.saturating_add(s.words);
            chars = chars.saturating_add(s.chars);
        }
        Self {
            lines,
            words,
            chars,
            name: "total".to_string(),
        }
    }
}