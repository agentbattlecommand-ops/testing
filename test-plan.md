

# RWC Test Specification

## Unit Tests — `src/stats.rs`

### TEST 1: `test_stats_new_basic`
- **Setup:** None
- **Action:** `Stats::new(10, 5, 42, "file.txt".to_string())`
- **Assertion:** Returned struct has `lines == 10`, `words == 5`, `chars == 42`, `name == "file.txt"`

### TEST 2: `test_stats_new_zeros`
- **Setup:** None
- **Action:** `Stats::new(0, 0, 0, "empty.txt".to_string())`
- **Assertion:** All counts are `0`, `name == "empty.txt"`

### TEST 3: `test_stats_total_single_file`
- **Setup:** `let v = vec![Stats::new(3, 6, 23, "a.txt".to_string())];`
- **Action:** `Stats::total(&v)`
- **Assertion:** Returns `Stats { lines: 3, words: 6, chars: 23, name: "total".to_string() }`

### TEST 4: `test_stats_total_multiple_files`
- **Setup:**
  ```rust
  let v = vec![
      Stats::new(3, 6, 23, "a.txt".to_string()),
      Stats::new(10, 20, 100, "b.txt".to_string()),
  ];
  ```
- **Action:** `Stats::total(&v)`
- **Assertion:** Returns `Stats { lines: 13, words: 26, chars: 123, name: "total".to_string() }`

### TEST 5: `test_stats_total_empty_slice`
- **Setup:** `let v: Vec<Stats> = vec![];`
- **Action:** `Stats::total(&v)`
- **Assertion:** Returns `Stats { lines: 0, words: 0, chars: 0, name: "total".to_string() }`

### TEST 6: `test_stats_serializes_to_json`
- **Setup:** `let s = Stats::new(1, 2, 3, "f.txt".to_string());`
- **Action:** `serde_json::to_value(&s).unwrap()`
- **Assertion:** The resulting JSON value equals `json!({"lines": 1, "words": 2, "chars": 3, "name": "f.txt"})`

### TEST 7: `test_stats_clone_and_eq`
- **Setup:** `let s = Stats::new(1, 2, 3, "x".to_string());`
- **Action:** `let s2 = s.clone();`
- **Assertion:** `s == s2` is `true`

---

## Unit Tests — `src/counter.rs`

### TEST 8: `test_count_from_reader_simple_text`
- **Setup:** `let input = b"hello world\nhow are you\ntest\n" as &[u8];`
  - Lines: 3 (`\n` count), Words: 6, Chars: 28 (count every `char` in `"hello world\nhow are you\ntest\n"`)
- **Action:** `count_from_reader(input, "-".to_string())`
- **Assertion:** Returns `Ok(Stats { lines: 3, words: 6, chars: 28, name: "-" })`

### TEST 9: `test_count_from_reader_empty_input`
- **Setup:** `let input = b"" as &[u8];`
- **Action:** `count_from_reader(input, "empty".to_string())`
- **Assertion:** Returns `Ok(Stats { lines: 0, words: 0, chars: 0, name: "empty" })`

### TEST 10: `test_count_from_reader_only_whitespace`
- **Setup:** `let input = b"   \n\n  \t  \n" as &[u8];`
  - Lines: 3 (three `\n`), Words: 0, Chars: 12
- **Action:** `count_from_reader(input, "ws.txt".to_string())`
- **Assertion:** Returns `Ok(Stats { lines: 3, words: 0, chars: 12, name: "ws.txt" })`

### TEST 11: `test_count_from_reader_no_trailing_newline`
- **Setup:** `let input = b"hello world" as &[u8];`
  - Lines: 0 (no `\n`), Words: 2, Chars: 11
- **Action:** `count_from_reader(input, "no_nl".to_string())`
- **Assertion:** Returns `Ok(Stats { lines: 0, words: 2, chars: 11, name: "no_nl" })`

### TEST 12: `test_count_from_reader_unicode_chars`
- **Setup:** `let input = "café 🌍\n".as_bytes();`
  - The string `"café 🌍\n"` has chars: `c` `a` `f` `é` ` ` `🌍` `\n` = 7 chars
  - Lines: 1, Words: 2
- **Action:** `count_from_reader(input, "uni.txt".to_string())`
- **Assertion:** Returns `Ok(Stats { lines: 1, words: 2, chars: 7, name: "uni.txt" })`

### TEST 13: `test_count_from_reader_multiple_unicode_codepoints`
- **Setup:** `let input = "日本語テスト\n".as_bytes();`
  - chars: `日` `本` `語` `テ` `ス` `ト` `\n` = 7 chars
  - Lines: 1, Words: 1 (`split_whitespace` yields one token)
- **Action:** `count_from_reader(input, "jp.txt".to_string())`
- **Assertion:** Returns `Ok(Stats { lines: 1, words: 1, chars: 7, name: "jp.txt" })`

### TEST 14: `test_count_from_reader_single_newline`
- **Setup:** `let input = b"\n" as &[u8];`
  - Lines: 1, Words: 0, Chars: 1
- **Action:** `count_from_reader(input, "nl".to_string())`
- **Assertion:** Returns `Ok(Stats { lines: 1, words: 0, chars: 1, name: "nl" })`

### TEST 15: `test_count_from_reader_invalid_utf8`
- **Setup:** `let input: &[u8] = &[0xFF, 0xFE, 0x00, 0x01];`
- **Action:** `count_from_reader(input, "bad.bin".to_string())`
- **Assertion:** Returns `Err(AppError::InvalidUtf8(msg))` where `msg` contains `"bad.bin"`

### TEST 16: `test_count_from_path_file_not_found`
- **Setup:** No file created. Use path `"/tmp/rwc_test_nonexistent_12345.txt"` (guaranteed not to exist).
- **Action:** `count_from_path("/tmp/rwc_test_nonexistent_12345.txt")`
- **Assertion:** Returns `Err(AppError::FileNotFound(msg))` where `msg` contains `"rwc_test_nonexistent_12345.txt"`

### TEST 17: `test_count_from_path_valid_file`
- **Setup:** Create a temp file at a known path with content `"one two three\nfour five\n"` (Lines: 2, Words: 5, Chars: 25). Use `std::fs::write` to a `tempfile` or a known `/tmp/rwc_test_valid.txt`.
- **Action:** `count_from_path("<path>")`
- **Assertion:** Returns `Ok(Stats { lines: 2, words: 5, chars: 25, name: "<path>" })`
- **Teardown:** Delete temp file.

### TEST 18: `test_count_from_path_empty_file`
- **Setup:** Create a temp file with empty content `""`.
- **Action:** `count_from_path("<path>")`
- **Assertion:** Returns `Ok(Stats { lines: 0, words: 0, chars: 0, name: "<path>" })`
- **Teardown:** Delete temp file.

---

## Unit Tests — `src/output.rs`

### TEST 19: `test_print_results_text_all_columns`
- **Setup:** `let results = vec![Stats::new(3, 6, 23, "file.txt".to_string())];`
- **Action:** Capture stdout from `print_results(results, OutputMode::Text, true, true, true)`
  - (For unit testing, either redirect stdout or refactor to write to a `Vec<u8>`; the Coder may add an internal `format_results` helper that returns a `String`. The test MUST verify the output string.)
- **Assertion:** Output equals `"3\t6\t23\tfile.txt\n"` (tab-separated: lines, words, chars, filename)

### TEST 20: `test_print_results_text_lines_only`
- **Setup:** `let results = vec![Stats::new(10, 20, 100, "a.txt".to_string())];`
- **Action:** `print_results(results, OutputMode::Text, true, false, false)`
- **Assertion:** Output equals `"10\ta.txt\n"` (only lines column + filename)

### TEST 21: `test_print_results_text_words_and_chars`
- **Setup:** `let results = vec![Stats::new(10, 20, 100, "a.txt".to_string())];`
- **Action:** `print_results(results, OutputMode::Text, false, true, true)`
- **Assertion:** Output equals `"20\t100\ta.txt\n"`

### TEST 22: `test_print_results_text_no_flags_shows_all`
- **Setup:** `let results = vec![Stats::new(1, 2, 3, "f.txt".to_string())];`
- **Action:** `print_results(results, OutputMode::Text, false, false, false)`
- **Assertion:** When ALL three booleans are `false`, the output MUST show all three columns (same behavior as all-true): `"1\t2\t3\tf.txt\n"`

### TEST 23: `test_print_results_text_multiple_files_with_total`
- **Setup:**
  ```rust
  let results = vec![
      Stats::new(3, 6, 23, "a.txt".to_string()),
      Stats::new(10, 20, 100, "b.txt".to_string()),
      Stats::new(13, 26, 123, "total".to_string()),
  ];
  ```
- **Action:** `print_results(results, OutputMode::Text, true, true, true)`
- **Assertion:** Output equals:
  ```
  3\t6\t23\ta.txt\n10\t20\t100\tb.txt\n13\t26\t123\ttotal\n
  ```

### TEST 24: `test_print_results_json_single_stdin`
- **Setup:** `let results = vec![Stats::new(3, 6, 23, "-".to_string())];`
- **Action:** `print_results(results, OutputMode::Json, true, true, true)`
- **Assertion:** Output parses as a JSON **object** (not array): `{"lines":3,"words":6,"chars":23,"name":"-"}`. Verify by parsing with `serde_json::from_str` and comparing.

### TEST 25: `test_print_results_json_multiple_files`
- **Setup:**
  ```rust
  let results = vec![
      Stats::new(3, 6, 23, "a.txt".to_string()),
      Stats::new(10, 20, 100, "b.txt".to_string()),
      Stats::new(13, 26, 123, "total".to_string()),
  ];
  ```
- **Action:** `print_results(results, OutputMode::Json, true, true, true)`
- **Assertion:** Output parses as a JSON **array** of 3 objects. Each object has fields `lines`, `words`, `chars`, `name` with the correct values. The last object has `name == "total"`.

### TEST 26: `test_print_results_json_ignores_flag_filtering`
- **Setup:** `let results = vec![Stats::new(5, 10, 50, "x.txt".to_string())];`
- **Action:** `print_results(results, OutputMode::Json, true, false, false)`
- **Assertion:** JSON output still contains ALL fields (`lines`, `words`, `chars`, `name`) — flags only affect text output.

---

## Unit Tests — `src/cli.rs`

### TEST 27: `test_cli_parse_no_args`
- **Setup:** None
- **Action:** `Args::try_parse_from(["rwc"])`
- **Assertion:** Returns `Ok(Args)` with `lines == false`, `words == false`, `chars == false`, `json == false`, `files == vec![]`

### TEST 28: `test_cli_parse_all_flags_and_files`
- **Setup:** None
- **Action:** `Args::try_parse_from(["rwc", "-l", "-w", "-c", "-j", "file1.txt", "file2.txt"])`
- **Assertion:** Returns `Ok(Args)` with `lines == true`, `words == true`, `chars == true`, `json == true`, `files == vec!["file1.txt", "file2.txt"]`

### TEST 29: `test_cli_parse_long_flags`
- **Setup:** None
- **Action:** `Args::try_parse_from(["rwc", "--lines", "--words", "--chars", "--json", "f.txt"])`
- **Assertion:** All flag booleans `true`, `files == vec!["f.txt"]`

### TEST 30: `test_cli_parse_combined_short_flags`
- **Setup:** None
- **Action:** `Args::try_parse_from(["rwc", "-lwc", "f.txt"])`
- **Assertion:** `lines == true`, `words == true`, `chars == true`, `json == false`, `files == vec!["f.txt"]`

---

## Error Handling Tests

### TEST 31: `test_apperror_file_not_found_display`
- **Setup:** `let e = AppError::FileNotFound("missing.txt".to_string());`
- **Action:** `format!("{}", e)`
- **Assertion:** The formatted string contains both `"missing.txt"` and a human-readable message (e.g., contains `"cannot open"` or `"not found"` or `"No such file"`)

### TEST 32: `test_apperror_invalid_utf8_display`
- **Setup:** `let e = AppError::InvalidUtf8("bad.bin".to_string());`
- **Action:** `format!("{}", e)`
- **Assertion:** The formatted string contains `"bad.bin"` and mentions UTF-8 (e.g., contains `"UTF-8"` or `"utf-8"` or `"invalid"`)

### TEST 33: `test_apperror_io_display`
- **Setup:** `let io_err = std::io::Error::new(std::io::ErrorKind::PermissionDenied, "denied"); let e = AppError::Io(io_err);`
- **Action:** `format!("{}", e)`
- **Assertion:** The formatted string contains `"denied"` (underlying message is surfaced)

### TEST 34: `test_count_from_reader_invalid_utf8_error_variant`
- **Setup:** `let input: &[u8] = &[0x80, 0x81, 0x82];`
- **Action:** `count_from_reader(input, "corrupt.dat".to_string())`
- **Assertion:** Returns `Err(e)` where `matches!(e, AppError::InvalidUtf8(_))` is `true`