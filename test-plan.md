

# StealthForge V1 — Test Specification for `jp`

## Test Contract

Every test below is a binding contract. The Coder MUST produce code that passes all of them without modification to the test source.

---

## Unit Tests — `src/formatter.rs` (in-module `#[cfg(test)] mod tests`)

### 1. `test_pretty_print_simple_object_no_color`
- **Setup:** `let input = r#"{"foo":42,"bar":"baz"}"#;`
- **Action:** `pretty_print_json(input, false)`
- **Assertion:** Result is `Ok` and the string equals:
```
{
  "foo": 42,
  "bar": "baz"
}
```
(Exact 2-space indent, keys in original order preserved by serde_json is NOT guaranteed — so assert that the output, when re-parsed, equals the input when re-parsed, AND that every line starts with the correct indent. However, since serde_json `Value` does not guarantee key order, we will use a **canonical assertion**: re-parse the output with `serde_json::from_str` and assert structural equality to the input parsed, AND assert the output contains no ANSI escape codes.)

**Revised concrete assertion:**
```rust
let result = pretty_print_json(input, false).unwrap();
let reparsed: serde_json::Value = serde_json::from_str(&result).unwrap();
let original: serde_json::Value = serde_json::from_str(input).unwrap();
assert_eq!(reparsed, original);
assert!(!result.contains("\x1b["), "Must contain no ANSI escapes");
assert!(result.contains("  \""), "Must use 2-space indentation");
```

### 2. `test_pretty_print_simple_object_with_color`
- **Setup:** `let input = r#"{"key":"value","num":123,"flag":true,"nothing":null}"#;`
- **Action:** `pretty_print_json(input, true)`
- **Assertion:** Result is `Ok`. The output string MUST contain ANSI escape sequences (`\x1b[`). Additionally:
  - The output contains `\x1b[` (proves colors exist)
  - When all ANSI escapes are stripped (regex `\x1b\[[0-9;]*m` → empty), the remaining text re-parses to the same `serde_json::Value` as the input.

### 3. `test_pretty_print_empty_object`
- **Setup:** `let input = "{}";`
- **Action:** `pretty_print_json(input, false)`
- **Assertion:** `Ok("{}".to_string())`

### 4. `test_pretty_print_empty_array`
- **Setup:** `let input = "[]";`
- **Action:** `pretty_print_json(input, false)`
- **Assertion:** `Ok("[]".to_string())`

### 5. `test_pretty_print_null_root`
- **Setup:** `let input = "null";`
- **Action:** `pretty_print_json(input, false)`
- **Assertion:** `Ok("null".to_string())`

### 6. `test_pretty_print_boolean_true_root`
- **Setup:** `let input = "true";`
- **Action:** `pretty_print_json(input, false)`
- **Assertion:** `Ok("true".to_string())`

### 7. `test_pretty_print_boolean_false_root`
- **Setup:** `let input = "false";`
- **Action:** `pretty_print_json(input, false)`
- **Assertion:** `Ok("false".to_string())`

### 8. `test_pretty_print_number_root_integer`
- **Setup:** `let input = "42";`
- **Action:** `pretty_print_json(input, false)`
- **Assertion:** `Ok("42".to_string())`

### 9. `test_pretty_print_number_root_negative_float`
- **Setup:** `let input = "-3.14";`
- **Action:** `pretty_print_json(input, false)`
- **Assertion:** `Ok("-3.14".to_string())`

### 10. `test_pretty_print_number_scientific_notation`
- **Setup:** `let input = "1.5e10";`
- **Action:** `pretty_print_json(input, false)`
- **Assertion:** Result is `Ok`. The output, when parsed as `serde_json::Value`, equals `serde_json::json!(1.5e10)`. (serde_json may render this as `15000000000.0` or `1.5e10`; we accept either as long as it re-parses correctly.)

### 11. `test_pretty_print_string_root`
- **Setup:** `let input = r#""hello world""#;`
- **Action:** `pretty_print_json(input, false)`
- **Assertion:** `Ok("\"hello world\"".to_string())`

### 12. `test_pretty_print_string_with_escapes`
- **Setup:** `let input = r#"{"msg":"line1\nline2","quote":"she said \"hi\""}"#;`
- **Action:** `pretty_print_json(input, false)`
- **Assertion:** Result is `Ok`. The output re-parses to the same `Value` as the input. The output contains the literal characters `\n` and `\"` (JSON-escaped, not raw newlines).

### 13. `test_pretty_print_unicode_emoji`
- **Setup:** `let input = r#"{"emoji":"🚀🔥","jp":"日本語"}"#;`
- **Action:** `pretty_print_json(input, false)`
- **Assertion:** Result is `Ok`. The output contains the literal emoji `🚀🔥` and `日本語` (not escaped). Re-parses to same `Value`.

### 14. `test_pretty_print_nested_structure`
- **Setup:**
```rust
let input = r#"{"a":{"b":{"c":[1,2,{"d":true}]}}}"#;
```
- **Action:** `pretty_print_json(input, false)`
- **Assertion:** Result is `Ok`. Every nested level increases indent by exactly 2 spaces. Specifically:
  - Line containing `"a"` starts with 2 spaces
  - Line containing `"b"` starts with 4 spaces
  - Line containing `"c"` starts with 6 spaces
  - Line containing `1` starts with 8 spaces
  - Line containing `"d"` starts with 10 spaces
  - Re-parses to same `Value`.

### 15. `test_pretty_print_large_integer`
- **Setup:** `let input = "9007199254740993";` (larger than JS safe integer)
- **Action:** `pretty_print_json(input, false)`
- **Assertion:** Result is `Ok`. Output equals `"9007199254740993"`.

### 16. `test_pretty_print_array_of_mixed_types`
- **Setup:** `let input = r#"[1,"two",true,null,3.14,[]]"#;`
- **Action:** `pretty_print_json(input, false)`
- **Assertion:** Result is `Ok`. Each array element is on its own line, indented by 2 spaces. Output re-parses to same `Value`. No ANSI escapes present.

### 17. `test_color_keys_are_blue`
- **Setup:** `let input = r#"{"mykey":"val"}"#;`
- **Action:** `pretty_print_json(input, true)`
- **Assertion:** Result is `Ok`. The output contains the ANSI blue escape code (one of `\x1b[34m` or `\x1b[38;5;4m` or owo-colors blue variant) immediately before or wrapping the string `"mykey"`.

### 18. `test_color_strings_are_green`
- **Setup:** `let input = r#"{"k":"myvalue"}"#;`
- **Action:** `pretty_print_json(input, true)`
- **Assertion:** Result is `Ok`. The output contains a green ANSI code (`\x1b[32m` or equivalent) wrapping or preceding `"myvalue"`.

### 19. `test_color_numbers_are_yellow`
- **Setup:** `let input = r#"{"k":999}"#;`
- **Action:** `pretty_print_json(input, true)`
- **Assertion:** Result is `Ok`. The output contains a yellow ANSI code (`\x1b[33m` or equivalent) wrapping or preceding `999`.

### 20. `test_color_bool_null_are_magenta`
- **Setup:** `let input = r#"[true,false,null]"#;`
- **Action:** `pretty_print_json(input, true)`
- **Assertion:** Result is `Ok`. The output contains a magenta ANSI code (`\x1b[35m` or equivalent) wrapping or preceding each of `true`, `false`, and `null`.

### 21. `test_color_braces_brackets_default`
- **Setup:** `let input = r#"{"a":[1]}"#;`
- **Action:** `pretty_print_json(input, true)`
- **Assertion:** Result is `Ok`. The characters `{`, `}`, `[`, `]` in the output are NOT preceded by a color escape (they use default/reset color). Specifically, the character immediately before `{` at the start of output is NOT `m` from an ANSI sequence (or the opening `{` is the very first character).

---

## Unit Tests — `src/args.rs` (in-module or in `tests/`)

### 22. `test_args_no_arguments`
- **Setup:** Parse from `["jp"]`
- **Action:** `CliArgs::try_parse_from(["jp"])`
- **Assertion:** `Ok`. `input` is `None`, `no_color` is `false`.

### 23. `test_args_file_argument`
- **Setup:** Parse from `["jp", "data.json"]`
- **Action:** `CliArgs::try_parse_from(["jp", "data.json"])`
- **Assertion:** `Ok`. `input` is `Some(PathBuf::from("data.json"))`, `no_color` is `false`.

### 24. `test_args_no_color_flag`
- **Setup:** Parse from `["jp", "--no-color"]`
- **Action:** `CliArgs::try_parse_from(["jp", "--no-color"])`
- **Assertion:** `Ok`. `input` is `None`, `no_color` is `true`.

### 25. `test_args_no_color_with_file`
- **Setup:** Parse from `["jp", "--no-color", "input.json"]`
- **Action:** `CliArgs::try_parse_from(["jp", "--no-color", "input.json"])`
- **Assertion:** `Ok`. `input` is `Some(PathBuf::from("input.json"))`, `no_color` is `true`.

### 26. `test_args_file_before_flag`
- **Setup:** Parse from `["jp", "input.json", "--no-color"]`
- **Action:** `CliArgs::try_parse_from(["jp", "input.json", "--no-color"])`
- **Assertion:** `Ok`. `input` is `Some(PathBuf::from("input.json"))`, `no_color` is `true`.

### 27. `test_args_help_flag_returns_error`
- **Setup:** Parse from `["jp", "--help"]`
- **Action:** `CliArgs::try_parse_from(["jp", "--help"])`
- **Assertion:** Returns `Err` (clap exits on help). The error kind is `clap::error::ErrorKind::DisplayHelp`.

### 28. `test_args_unknown_flag_rejected`
- **Setup:** Parse from `["jp", "--compact"]`
- **Action:** `CliArgs::try_parse_from(["jp", "--compact"])`
- **Assertion:** Returns `Err`. The error kind is `clap::error::ErrorKind::UnknownArgument`.

---

## Unit Tests — `should_use_color`

### 29. `test_should_use_color_no_color_flag_true`
- **Setup:** (running in test harness — stdout is not a terminal)
- **Action:** `should_use_color(true)`
- **Assertion:** Returns `false`. The `--no-color` flag always forces no color.

### 30. `test_should_use_color_no_color_flag_false_non_terminal`
- **Setup:** Running in test harness (stdout is not a terminal, which is the case during `cargo test`)
- **Action:** `should_use_color(false)`
- **Assertion:** Returns `false`. Because stdout is not a terminal in the test environment, auto-detection disables color.

---

## Error Handling Tests

### 31. `test_invalid_json_truncated_object`
- **Setup:** `let input = "{";`
- **Action:** `pretty_print_json(input, false)`
- **Assertion:** Returns `Err`. The error's display string (via `.to_string()` or `format!("{}", err)`) contains either "Invalid JSON" or "EOF" or "expected" — it must be a human-readable parse error, not a panic.

### 32. `test_invalid_json_trailing_comma`
- **Setup:** `let input = r#"{"a": 1,}"#;`
- **Action:** `pretty_print_json(input, false)`
- **Assertion:** Returns `Err`. Error message is human-readable.

### 33. `test_invalid_json_random_text`
- **Setup:** `let input = "not json at all";`
- **Action:** `pretty_print_json(input, false)`
- **Assertion:** Returns `Err`. Error message is human-readable.

### 34. `test_invalid_json_empty_string`
- **Setup:** `let input = "";`
- **Action:** `pretty_print_json(input, false)`
- **Assertion:** Returns `Err`. Error message is human-readable.

### 35. `test_invalid_json_only_whitespace`
- **Setup:** `let input = "   \n\t  ";`
- **Action:** `pretty_print_json(input, false)`
- **Assertion:** Returns `Err`. Error message is human-readable.

### 36. `test_invalid_json_duplicate_keys_still_parses`
- **Setup:** `let input = r#"{"a":1,"a":2}"#;`
- **Action:** `pretty_print_json(input, false)`
- **Assertion:** Returns `Ok`. (serde_json accepts duplicate keys, last wins.) The output re-parses and contains key `"a"` with value `2`.

---

## Integration Tests — `tests/integration_test.rs`

These tests use `std::process::Command` to invoke the compiled binary `jp`.

### 37. `test_cli_stdin_pretty_print_no_color`
- **Setup:** Build the binary. Prepare input: `{"name":"alice","age":30}`
- **Action:**
```rust
let output = Command::new(env!("CARGO_BIN_EXE_jp"))
    .arg("--no-color")
    .stdin(Stdio::piped())
    .stdout(Stdio::piped())
    .stderr(Stdio::piped())
    .spawn()
    .unwrap();
// Write input to stdin, collect stdout
```
- **Assertion:**
  - Exit code is 0
  - stdout contains properly indented JSON (2 spaces)
  - stdout contains no ANSI escape codes
  - stdout re-parses to same `Value` as input
  - stderr is empty

### 38. `test_cli_file_input_pretty_print`
- **Setup:** Write `{"x":[1,2,3]}` to a temporary file `test_input.json`.
- **Action:**
```rust
let output = Command::new(env!("CARGO_BIN_EXE_jp"))
    .arg("--no-color")
    .arg(temp_file_path)
    .output()
    .unwrap();
```
- **Assertion:**
  - Exit code is 0
  - stdout equals