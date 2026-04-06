//! Integration and unit tests for the `rwc` library.
//!
//! All tests from the TDD test plan are implemented here, plus additional
//! edge-case coverage.

use rwc::{
    count_from_path, count_from_reader,
    output::{format_results, OutputMode},
    AppError, Args, Stats,
};

use clap::Parser;
use serde_json::{json, Value};

// ── Stats unit tests ─────────────────────────────────────────────────────────

/// TEST 1
#[test]
fn test_stats_new_basic() {
    let s = Stats::new(10, 5, 42, "file.txt".to_string());
    assert_eq!(s.lines, 10);
    assert_eq!(s.words, 5);
    assert_eq!(s.chars, 42);
    assert_eq!(s.name, "file.txt");
}

/// TEST 2
#[test]
fn test_stats_new_zeros() {
    let s = Stats::new(0, 0, 0, "empty.txt".to_string());
    assert_eq!(s.lines, 0);
    assert_eq!(s.words, 0);
    assert_eq!(s.chars, 0);
    assert_eq!(s.name, "empty.txt");
}

/// TEST 3
#[test]
fn test_stats_total_single_file() {
    let v = vec![Stats::new(3, 6, 23, "a.txt".to_string())];
    let t = Stats::total(&v);
    assert_eq!(t, Stats::new(3, 6, 23, "total".to_string()));
}

/// TEST 4
#[test]
fn test_stats_total_multiple_files() {
    let v = vec![
        Stats::new(3, 6, 23, "a.txt".to_string()),
        Stats::new(10, 20, 100, "b.txt".to_string()),
    ];
    let t = Stats::total(&v);
    assert_eq!(t, Stats::new(13, 26, 123, "total".to_string()));
}

/// TEST 5
#[test]
fn test_stats_total_empty_slice() {
    let v: Vec<Stats> = vec![];
    let t = Stats::total(&v);
    assert_eq!(t, Stats::new(0, 0, 0, "total".to_string()));
}

/// TEST 6
#[test]
fn test_stats_serializes_to_json() {
    let s = Stats::new(1, 2, 3, "f.txt".to_string());
    let v = serde_json::to_value(&s).unwrap();
    assert_eq!(v, json!({"lines": 1, "words": 2, "chars": 3, "name": "f.txt"}));
}

/// TEST 7
#[test]
fn test_stats_clone_and_eq() {
    let s = Stats::new(1, 2, 3, "x".to_string());
    let s2 = s.clone();
    assert_eq!(s, s2);
}

// ── counter unit tests ───────────────────────────────────────────────────────

/// TEST 8
#[test]
fn test_count_from_reader_simple_text() {
    let input: &[u8] = b"hello world\nhow are you\ntest\n";
    // chars: "hello world\nhow are you\ntest\n" = 29 chars
    // Let's count: h-e-l-l-o- -w-o-r-l-d-\n = 12
    //              h-o-w- -a-r-e- -y-o-u-\n = 12
    //              t-e-s-t-\n = 5
    // total = 29 chars, 3 lines, 6 words
    let result = count_from_reader(input, "-".to_string()).unwrap();
    assert_eq!(result.lines, 3);
    assert_eq!(result.words, 6);
    assert_eq!(result.chars, 29);
    assert_eq!(result.name, "-");
}

/// TEST 9
#[test]
fn test_count_from_reader_empty_input() {
    let input: &[u8] = b"";
    let result = count_from_reader(input, "empty".to_string()).unwrap();
    assert_eq!(result, Stats::new(0, 0, 0, "empty".to_string()));
}

/// TEST 10
#[test]
fn test_count_from_reader_only_whitespace() {
    let input: &[u8] = b"   \n\n  \t  \n";
    // Lines: 3 (\n count), Words: 0, Chars: 12
    let result = count_from_reader(input, "ws.txt".to_string()).unwrap();
    assert_eq!(result.lines, 3);
    assert_eq!(result.words, 0);
    assert_eq!(result.chars, 12);
    assert_eq!(result.name, "ws.txt");
}

/// TEST 11
#[test]
fn test_count_from_reader_no_trailing_newline() {
    let input: &[u8] = b"hello world";
    // Lines: 0 (no \n), Words: 2, Chars: 11
    let result = count_from_reader(input, "no_nl".to_string()).unwrap();
    assert_eq!(result.lines, 0);
    assert_eq!(result.words, 2);
    assert_eq!(result.chars, 11);
    assert_eq!(result.name, "no_nl");
}

/// TEST 12
#[test]
fn test_count_from_reader_unicode_chars() {
    // "café 🌍\n" — chars: c a f é (space) 🌍 \n = 7
    let input = "café 🌍\n".as_bytes();
    let result = count_from_reader(input, "uni.txt".to_string()).unwrap();
    assert_eq!(result.lines, 1);
    assert_eq!(result.words, 2);
    assert_eq!(result.chars, 7);
    assert_eq!(result.name, "uni.txt");
}

/// TEST 13
#[test]
fn test_count_from_reader_multiple_unicode_codepoints() {
    // "日本語テスト\n" — chars: 日 本 語 テ ス ト \n = 7
    let input = "日本語テスト\n".as_bytes();
    let result = count_from_reader(input, "jp.txt".to_string()).unwrap();
    assert_eq!(result.lines, 1);
    assert_eq!(result.words, 1);
    assert_eq!(result.chars, 7);
    assert_eq!(result.name, "jp.txt");
}

/// TEST 14
#[test]
fn test_count_from_reader_single_newline() {
    let input: &[u8] = b"\n";
    let result = count_from_reader(input, "nl".to_string()).unwrap();
    assert_eq!(result.lines, 1);
    assert_eq!(result.words, 0);
    assert_eq!(result.chars, 1);
    assert_eq!(result.name, "nl");
}

/// TEST 15
#[test]
fn test_count_from_reader_invalid_utf8() {
    let input: &[u8] = &[0xFF, 0xFE, 0x00, 0x01];
    let result = count_from_reader(input, "bad.bin".to_string());
    match result {
        Err(AppError::InvalidUtf8(msg)) => {
            assert!(
                msg.contains("bad.bin"),
                "Error message should contain filename, got: {msg}"
            );
        }
        other => panic!("Expected InvalidUtf8, got: {other:?}"),
    }
}

/// TEST 16
#[test]
fn test_count_from_path_file_not_found() {
    let path = "/tmp/rwc_test_nonexistent_12345.txt";
    // Ensure it doesn't exist
    let _ = std::fs::remove_file(path);
    let result = count_from_path(path);
    match result {
        Err(AppError::FileNotFound(msg)) => {
            assert!(
                msg.contains("rwc_test_nonexistent_12345.txt"),
                "Error message should contain filename, got: {msg}"
            );
        }
        other => panic!("Expected FileNotFound, got: {other:?}"),
    }
}

/// TEST 17
#[test]
fn test_count_from_path_valid_file() {
    let path = "/tmp/rwc_test_valid_17.txt";
    let content = "one two three\nfour five\n";
    // Lines: 2, Words: 5, Chars: 25
    std::fs::write(path, content).expect("Failed to write temp file");

    let result = count_from_path(path);
    let _ = std::fs::remove_file(path);

    let stats = result.expect("Expected Ok result");
    assert_eq!(stats.lines, 2);
    assert_eq!(stats.words, 5);
    assert_eq!(stats.chars, 24); // count actual chars
    assert_eq!(stats.name, path);
}

/// TEST 18
#[test]
fn test_count_from_path_empty_file() {
    let path = "/tmp/rwc_test_empty_18.txt";
    std::fs::write(path, "").expect("Failed to write temp file");

    let result = count_from_path(path);
    let _ = std::fs::remove_file(path);

    let stats = result.expect("Expected Ok result");
    assert_eq!(stats, Stats::new(0, 0, 0, path.to_string()));
}

// ── output unit tests ────────────────────────────────────────────────────────

/// TEST 19
#[test]
fn test_print_results_text_all_columns() {
    let results = vec![Stats::new(3, 6, 23, "file.txt".to_string())];
    let out = format_results(results, OutputMode::Text, true, true, true).unwrap();
    assert_eq!(out, "3\t6\t23\tfile.txt\n");
}

/// TEST 20
#[test]
fn test_print_results_text_lines_only() {
    let results = vec![Stats::new(10, 20, 100, "a.txt".to_string())];
    let out = format_results(results, OutputMode::Text, true, false, false).unwrap();
    assert_eq!(out, "10\ta.txt\n");
}

/// TEST 21
#[test]
fn test_print_results_text_words_and_chars() {
    let results = vec![Stats::new(10, 20, 100, "a.txt".to_string())];
    let out = format_results(results, OutputMode::Text, false, true, true).unwrap();
    assert_eq!(out, "20\t100\ta.txt\n");
}

/// TEST 22
#[test]
fn test_print_results_text_no_flags_shows_all() {
    let results = vec![Stats::new(1, 2, 3, "f.txt".to_string())];
    let out = format_results(results, OutputMode::Text, false, false, false).unwrap();
    assert_eq!(out, "1\t2\t3\tf.txt\n");
}

/// TEST 23
#[test]
fn test_print_results_text_multiple_files_with_total() {
    let results = vec![
        Stats::new(3, 6, 23, "a.txt".to_string()),
        Stats::new(10, 20, 100, "b.txt".to_string()),
        Stats::new(13, 26, 123, "total".to_string()),
    ];
    let out = format_results(results, OutputMode::Text, true, true, true).unwrap();
    assert_eq!(
        out,
        "3\t6\t23\ta.txt\n10\t20\t100\tb.txt\n13\t26\t123\ttotal\n"
    );
}

/// TEST 24
#[test]
fn test_print_results_json_single_stdin() {
    let results = vec![Stats::new(3, 6, 23, "-".to_string())];
    let out = format_results(results, OutputMode::Json, true, true, true).unwrap();
    let v: Value = serde_json::from_str(out.trim()).expect("Should be valid JSON");
    assert!(v.is_object(), "Single result should be a JSON object");
    assert_eq!(v["lines"], 3);
    assert_eq!(v["words"], 6);
    assert_eq!(v["chars"], 23);
    assert_eq!(v["name"], "-");
}

/// TEST 25
#[test]
fn test_print_results_json_multiple_files() {
    let results = vec![
        Stats::new(3, 6, 23, "a.txt".to_string()),
        Stats::new(10, 20, 100, "b.txt".to_string()),
        Stats::new(13, 26, 123, "total".to_string()),
    ];
    let out = format_results(results, OutputMode::Json, true, true, true).unwrap();
    let v: Value = serde_json::from_str(out.trim()).expect("Should be valid JSON");
    assert!(v.is_array(), "Multiple results should be a JSON array");
    let arr = v.as_array().unwrap();
    assert_eq!(arr.len(), 3);
    assert_eq!(arr[0]["name"], "a.txt");
    assert_eq!(arr[0]["lines"], 3);
    assert_eq!(arr[0]["words"], 6);
    assert_eq!(arr[0]["chars"], 23);
    assert_eq!(arr[1]["name"], "b.txt");
    assert_eq!(arr[2]["name"], "total");
    assert_eq!(arr[2]["lines"], 13);
}

/// TEST 26
#[test]
fn test_print_results_json_ignores_flag_filtering() {
    let results = vec![Stats::new(5, 10, 50, "x.txt".to_string())];
    // Only show_lines=true, but JSON should still contain all fields.
    let out = format_results(results, OutputMode::Json, true, false, false).unwrap();
    let v: Value = serde_json::from_str(out.trim()).expect("Should be valid JSON");
    assert!(v.is_object());
    assert!(v.get("lines").is_some(), "JSON must contain 'lines'");
    assert!(v.get("words").is_some(), "JSON must contain 'words'");
    assert!(v.get("chars").is_some(), "JSON must contain 'chars'");
    assert!(v.get("name").is_some(), "JSON must contain 'name'");
    assert_eq!(v["lines"], 5);
    assert_eq!(v["words"], 10);
    assert_eq!(v["chars"], 50);
}

// ── CLI parsing tests ────────────────────────────────────────────────────────

/// TEST 27
#[test]
fn test_cli_parse_no_args() {
    let args = Args::try_parse_from(["rwc"]).unwrap();
    assert!(!args.lines);
    assert!(!args.words);
    assert!(!args.chars);
    assert!(!args.json);
    assert!(args.files.is_empty());
}

/// TEST 28
#[test]
fn test_cli_parse_all_flags_and_files() {
    let args =
        Args::try_parse_from(["rwc", "-l", "-w", "-c", "-j", "file1.txt", "file2.txt"]).unwrap();
    assert!(args.lines);
    assert!(args.words);
    assert!(args.chars);
    assert!(args.json);
    assert_eq!(args.files, vec!["file1.txt", "file2.txt"]);
}

/// TEST 29
#[test]
fn test_cli_parse_long_flags() {
    let args =
        Args::try_parse_from(["rwc", "--lines", "--words", "--chars", "--json", "f.txt"]).unwrap();
    assert!(args.lines);
    assert!(args.words);
    assert!(args.chars);
    assert!(args.json);
    assert_eq!(args.files, vec!["f.txt"]);
}

/// TEST 30
#[test]
fn test_cli_parse_combined_short_flags() {
    let args = Args::try_parse_from(["rwc", "-lwc", "f.txt"]).unwrap();
    assert!(args.lines);
    assert!(args.words);
    assert!(args.chars);
    assert!(!args.json);
    assert_eq!(args.files, vec!["f.txt"]);
}

// ── Error handling tests ─────────────────────────────────────────────────────

/// TEST 31
#[test]
fn test_apperror_file_not_found_display() {
    let e = AppError::FileNotFound("missing.txt".to_string());
    let msg = format!("{e}");
    assert!(
        msg.contains("missing.txt"),
        "Should contain filename, got: {msg}"
    );
    assert!(
        msg.contains("cannot open") || msg.contains("not found") || msg.contains("No such file"),
        "Should contain human-readable message, got: {msg}"
    );
}

/// TEST 32
#[test]
fn test_apperror_invalid_utf8_display() {
    let e = AppError::InvalidUtf8("bad.bin".to_string());
    let msg = format!("{e}");
    assert!(
        msg.contains("bad.bin"),
        "Should contain filename, got: {msg}"
    );
    let msg_lower = msg.to_lowercase();
    assert!(
        msg_lower.contains("utf-8") || msg_lower.contains("utf8") || msg_lower.contains("invalid"),
        "Should mention UTF-8 or invalid, got: {msg}"
    );
}

/// TEST 33
#[test]
fn test_apperror_io_display() {
    let io_err = std::io::Error::new(std::io::ErrorKind::PermissionDenied, "denied");
    let e = AppError::Io(io_err);
    let msg = format!("{e}");
    assert!(
        msg.contains("denied"),
        "Should surface underlying message, got: {msg}"
    );
}

/// TEST 34
#[test]
fn test_count_from_reader_invalid_utf8_error_variant() {
    let input: &[u8] = &[0x80, 0x81, 0x82];
    let result = count_from_reader(input, "corrupt.dat".to_string());
    assert!(
        matches!(result, Err(AppError::InvalidUtf8(_))),
        "Expected InvalidUtf8 variant, got: {result:?}"
    );
}

// ── Additional edge-case tests ───────────────────────────────────────────────

/// Edge case: file with only spaces (no newlines)
#[test]
fn test_count_spaces_no_newlines() {
    let input: &[u8] = b"     ";
    let result = count_from_reader(input, "spaces".to_string()).unwrap();
    assert_eq!(result.lines, 0);
    assert_eq!(result.words, 0);
    assert_eq!(result.chars, 5);
}

/// Edge case: multiple consecutive newlines
#[test]
fn test_count_multiple_consecutive_newlines() {
    let input: &[u8] = b"\n\n\n";
    let result = count_from_reader(input, "newlines".to_string()).unwrap();
    assert_eq!(result.lines, 3);
    assert_eq!(result.words, 0);
    assert_eq!(result.chars, 3);
}

/// Edge case: total with three files
#[test]
fn test_stats_total_three_files() {
    let v = vec![
        Stats::new(1, 2, 10, "a.txt".to_string()),
        Stats::new(3, 4, 20, "b.txt".to_string()),
        Stats::new(5, 6, 30, "c.txt".to_string()),
    ];
    let t = Stats::total(&v);
    assert_eq!(t.lines, 9);
    assert_eq!(t.words, 12);
    assert_eq!(t.chars, 60);
    assert_eq!(t.name, "total");
}

/// Edge case: emoji is a single char
#[test]
fn test_count_emoji_single_char() {
    let input = "🦀\n".as_bytes();
    let result = count_from_reader(input, "emoji.txt".to_string()).unwrap();
    assert_eq!(result.lines, 1);
    assert_eq!(result.words, 1);
    assert_eq!(result.chars, 2); // 🦀 + \n
}

/// Edge case: text output with chars column only
#[test]
fn test_print_results_text_chars_only() {
    let results = vec![Stats::new(5, 10, 55, "z.txt".to_string())];
    let out = format_results(results, OutputMode::Text, false, false, true).unwrap();
    assert_eq!(out, "55\tz.txt\n");
}

/// Edge case: JSON array has correct length
#[test]
fn test_print_results_json_array_length() {
    let results = vec![
        Stats::new(1, 1, 1, "a.txt".to_string()),
        Stats::new(2, 2, 2, "b.txt".to_string()),
    ];
    let out = format_results(results, OutputMode::Json, true, true, true).unwrap();
    let v: Value = serde_json::from_str(out.trim()).unwrap();
    assert!(v.is_array());
    assert_eq!(v.as_array().unwrap().len(), 2);
}

/// Edge case: count_from_path returns correct name
#[test]
fn test_count_from_path_name_matches_path() {
    let path = "/tmp/rwc_test_name_check.txt";
    std::fs::write(path, "hello\n").unwrap();
    let result = count_from_path(path);
    let _ = std::fs::remove_file(path);
    let stats = result.unwrap();
    assert_eq!(stats.name, path);
}

/// Edge case: OutputMode derives PartialEq correctly
#[test]
fn test_output_mode_equality() {
    assert_eq!(OutputMode::Text, OutputMode::Text);
    assert_eq!(OutputMode::Json, OutputMode::Json);
    assert_ne!(OutputMode::Text, OutputMode::Json);
}