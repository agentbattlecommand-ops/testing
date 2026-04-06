

# StealthForge V1 — Complete Test Specification

This document is the binding contract. Every test listed below MUST pass before the implementation is considered complete.

---

## Unit Tests — Module: `crypto`

### 1. `test_derive_key_produces_32_byte_key`
- **Setup:** `password = b"correct-horse-battery-staple"`, `salt = [0xAA; 16]`
- **Action:** `crypto::derive_key(password, &salt)`
- **Assertion:** Returns `Ok(key)` where `key.len() == 32`. Key is not all zeros.

### 2. `test_derive_key_deterministic_same_inputs`
- **Setup:** `password = b"test-password-123"`, `salt = [0x01; 16]`
- **Action:** Call `crypto::derive_key(password, &salt)` twice.
- **Assertion:** Both returned keys are byte-for-byte identical.

### 3. `test_derive_key_different_salt_produces_different_key`
- **Setup:** `password = b"same-password"`, `salt_a = [0x01; 16]`, `salt_b = [0x02; 16]`
- **Action:** `crypto::derive_key(password, &salt_a)` and `crypto::derive_key(password, &salt_b)`
- **Assertion:** The two 32-byte keys are NOT equal.

### 4. `test_derive_key_different_password_produces_different_key`
- **Setup:** `salt = [0xFF; 16]`, `pw_a = b"password-alpha"`, `pw_b = b"password-bravo"`
- **Action:** `crypto::derive_key(pw_a, &salt)` and `crypto::derive_key(pw_b, &salt)`
- **Assertion:** The two 32-byte keys are NOT equal.

### 5. `test_derive_key_empty_password`
- **Setup:** `password = b""`, `salt = [0x42; 16]`
- **Action:** `crypto::derive_key(password, &salt)`
- **Assertion:** Returns `Ok(key)` with a valid 32-byte key (Argon2 accepts empty passwords). Key is not all zeros.

### 6. `test_encrypt_returns_ciphertext_nonce_tag`
- **Setup:** `plaintext = b"hello world"`, `key = [0xAB; 32]` (derive a real key via `derive_key` with a fixed salt to avoid confusion, OR use a fixed 32-byte array — the function takes `&[u8; 32]` directly)
- **Action:** `crypto::encrypt(plaintext, &key)`
- **Assertion:** Returns `Ok((ciphertext, nonce, tag))` where `ciphertext.len() == plaintext.len()`, `nonce.len() == 12`, `tag.len() == 16`. Ciphertext differs from plaintext bytes.

### 7. `test_encrypt_produces_unique_nonce_each_call`
- **Setup:** `plaintext = b"repeat me"`, derive a key via `derive_key(b"pw", &[0x00; 16]).unwrap()`
- **Action:** Call `crypto::encrypt(plaintext, &key)` twice.
- **Assertion:** The two returned nonces are NOT equal (random generation).

### 8. `test_encrypt_empty_plaintext`
- **Setup:** `plaintext = b""`, derive a key via `derive_key(b"pw", &[0x00; 16]).unwrap()`
- **Action:** `crypto::encrypt(plaintext, &key)`
- **Assertion:** Returns `Ok((ciphertext, nonce, tag))` where `ciphertext.is_empty()` (ChaCha20-Poly1305 with empty plaintext yields empty ciphertext + 16-byte tag). Nonce is 12 bytes, tag is 16 bytes.

### 9. `test_decrypt_roundtrip_basic`
- **Setup:** `plaintext = b"the quick brown fox jumps over the lazy dog"`, derive key from `derive_key(b"roundtrip", &[0x11; 16]).unwrap()`
- **Action:** `let (ct, nonce, tag) = crypto::encrypt(plaintext, &key).unwrap();` then `crypto::decrypt(&ct, &tag, &key, &nonce)`
- **Assertion:** Returns `Ok(recovered)` where `recovered == plaintext`.

### 10. `test_decrypt_wrong_key_fails`
- **Setup:** Encrypt `b"secret data"` with `key_a` derived from `(b"password-a", &[0x01; 16])`. Derive `key_b` from `(b"password-b", &[0x01; 16])`.
- **Action:** `crypto::decrypt(&ct, &tag, &key_b, &nonce)`
- **Assertion:** Returns `Err(e)` where `matches!(e, StealthForgeError::AuthenticationFailed)`.

### 11. `test_decrypt_tampered_ciphertext_fails`
- **Setup:** Encrypt `b"integrity check"` with a valid key. Flip the first byte of the ciphertext: `ct[0] ^= 0xFF`.
- **Action:** `crypto::decrypt(&tampered_ct, &tag, &key, &nonce)`
- **Assertion:** Returns `Err(e)` where `matches!(e, StealthForgeError::AuthenticationFailed)`.

### 12. `test_decrypt_tampered_tag_fails`
- **Setup:** Encrypt `b"tag verification"` with a valid key. Flip the first byte of the tag: `tag[0] ^= 0xFF`.
- **Action:** `crypto::decrypt(&ct, &tampered_tag, &key, &nonce)`
- **Assertion:** Returns `Err(e)` where `matches!(e, StealthForgeError::AuthenticationFailed)`.

### 13. `test_decrypt_wrong_nonce_fails`
- **Setup:** Encrypt `b"nonce matters"` with a valid key. Create `bad_nonce = [0x00; 12]` (different from the real one, unless by astronomical coincidence — assert they differ first).
- **Action:** `crypto::decrypt(&ct, &tag, &key, &bad_nonce)`
- **Assertion:** Returns `Err(e)` where `matches!(e, StealthForgeError::AuthenticationFailed)`.

### 14. `test_decrypt_empty_ciphertext_roundtrip`
- **Setup:** Encrypt `b""` with a valid key.
- **Action:** `crypto::decrypt(&ct, &tag, &key, &nonce)`
- **Assertion:** Returns `Ok(recovered)` where `recovered.is_empty()`.

---

## Unit Tests — Module: `format`

### 15. `test_write_and_read_encrypted_roundtrip`
- **Setup:** Create a `tempfile::NamedTempFile`. Define `salt = [0xCA; 16]`, `nonce = [0xFE; 12]`, `ciphertext = vec![0xDE, 0xAD, 0xBE, 0xEF]`, `tag = [0x99; 16]`.
- **Action:** `format::write_encrypted(path, &salt, &nonce, &ciphertext, &tag, false).unwrap();` then `format::read_encrypted(path)`
- **Assertion:** Returns `Ok((r_salt, r_nonce, r_ct, r_tag))` where `r_salt == salt`, `r_nonce == nonce`, `r_ct == ciphertext`, `r_tag == tag`.

### 16. `test_write_encrypted_refuses_overwrite_without_force`
- **Setup:** Create a `tempfile::NamedTempFile` (file already exists on disk).
- **Action:** `format::write_encrypted(path, &[0; 16], &[0; 12], b"data", &[0; 16], false)`
- **Assertion:** Returns `Err(e)` where `matches!(e, StealthForgeError::OutputFileExists)`.

### 17. `test_write_encrypted_allows_overwrite_with_force`
- **Setup:** Create a `tempfile::NamedTempFile`, write some garbage bytes to it. Define valid salt, nonce, ciphertext, tag.
- **Action:** `format::write_encrypted(path, &salt, &nonce, &ciphertext, &tag, true)`
- **Assertion:** Returns `Ok(())`. Read back with `read_encrypted` and verify all fields match.

### 18. `test_read_encrypted_file_too_small`
- **Setup:** Create a tempfile containing only 43 bytes (one less than minimum: 16 + 12 + 0 + 16 = 44 for empty ciphertext). Write exactly 43 arbitrary bytes.
- **Action:** `format::read_encrypted(path)`
- **Assertion:** Returns `Err(e)` where `matches!(e, StealthForgeError::InvalidFileFormat)`.

### 19. `test_read_encrypted_exact_minimum_size`
- **Setup:** Create a tempfile containing exactly 44 bytes: `[salt:16][nonce:12][tag:16]` (empty ciphertext). Write known values.
- **Action:** `format::read_encrypted(path)`
- **Assertion:** Returns `Ok((salt, nonce, ciphertext, tag))` where `ciphertext.is_empty()` and salt/nonce/tag match the written values.

### 20. `test_read_encrypted_nonexistent_file`
- **Setup:** `path = Path::new("/tmp/stealthforge_nonexistent_test_file_xyz987")`; ensure file does NOT exist.
- **Action:** `format::read_encrypted(path)`
- **Assertion:** Returns `Err(e)` where `matches!(e, StealthForgeError::Io(_))` or `matches!(e, StealthForgeError::InputFileNotFound)`. The `Display` output contains a useful message (not empty).

### 21. `test_write_encrypted_to_nonexistent_directory`
- **Setup:** `path = Path::new("/tmp/stealthforge_no_such_dir_abc/output.enc")`; ensure parent directory does NOT exist.
- **Action:** `format::write_encrypted(path, &[0;16], &[0;12], b"x", &[0;16], false)`
- **Assertion:** Returns `Err(e)` where `matches!(e, StealthForgeError::Io(_))`.

### 22. `test_format_constants`
- **Setup:** None.
- **Action:** Read `format::SALT_LEN`, `format::NONCE_LEN`, `format::TAG_LEN`.
- **Assertion:** `SALT_LEN == 16`, `NONCE_LEN == 12`, `TAG_LEN == 16`.

---

## Unit Tests — Module: `error`

### 23. `test_error_display_authentication_failed`
- **Setup:** `let e = StealthForgeError::AuthenticationFailed;`
- **Action:** `format!("{}", e)`
- **Assertion:** The string contains `"uthentication failed"` (case-insensitive match OK, but must convey the concept).

### 24. `test_error_display_output_file_exists`
- **Setup:** `let e = StealthForgeError::OutputFileExists;`
- **Action:** `format!("{}", e)`
- **Assertion:** The string contains `"exists"` or `"overwrite"` (must be actionable — user should understand they need `--force`).

### 25. `test_error_display_invalid_file_format`
- **Setup:** `let e = StealthForgeError::InvalidFileFormat;`
- **Action:** `format!("{}", e)`
- **Assertion:** The string contains `"format"` or `"invalid"` (user must understand the file is malformed).

### 26. `test_error_display_input_file_not_found`
- **Setup:** `let e = StealthForgeError::InputFileNotFound;`
- **Action:** `format!("{}", e)`
- **Assertion:** The string contains `"not found"` or `"does not exist"`.

### 27. `test_error_display_password_required`
- **Setup:** `let e = StealthForgeError::PasswordRequired;`
- **Action:** `format!("{}", e)`
- **Assertion:** The string contains `"password"`.

### 28. `test_error_from_io_error`
- **Setup:** `let io_err = std::io::Error::new(std::io::ErrorKind::PermissionDenied, "access denied");`
- **Action:** `let e: StealthForgeError = io_err.into();`
- **Assertion:** `matches!(e, StealthForgeError::Io(_))`. Display output contains `"denied"` or `"permission"`.

### 29. `test_error_debug_impl`
- **Setup:** `let e = StealthForgeError::AuthenticationFailed;`
- **Action:** `format!("{:?}", e)`
- **Assertion:** Result is non-empty (Debug is derived/implemented).

### 30. `test_error_is_std_error`
- **Setup:** `let e = StealthForgeError::AuthenticationFailed;`
- **Action:** `let _: &dyn std::error::Error = &e;`
- **Assertion:** Compiles and does not panic. This verifies the `std::error::Error` impl exists.

---

## Unit Tests — Top-Level Functions (`encrypt_file`, `decrypt_file`)

### 31. `test_encrypt_file_creates_output`
- **Setup:** Create a tempfile `input.txt` with content `b"encrypt me please"`. Define `output` path in a temp dir (does not exist yet). Password `"strong-password-42!"`.
- **Action:** `encrypt_file(input_path, output_path, "strong-password-42!", false)`
- **Assertion:** Returns `Ok(())`. Output file exists. Output file size is `16 + 12 + 17 + 16 = 61` bytes (plaintext len = 17). First 16 bytes (salt) are not all zeros (with overwhelming probability).

### 32. `test_encrypt_file_input_not_found`
- **Setup:** `input_path` points to a file that does not exist. `output_path` in temp dir.
- **Action:** `encrypt_file(input_path, output_path, "pw", false)`
- **Assertion:** Returns `Err(e)` where `matches!(e, StealthForgeError::InputFileNotFound)` or matches `StealthForgeError::Io(_)` with `ErrorKind::NotFound`.

### 33. `test_encrypt_file_output_exists_no_force`
- **Setup:** Create input tempfile with content. Create output tempfile (already exists).
- **Action:** `encrypt_file(input_path, output_path, "pw", false)`
- **Assertion:** Returns `Err(e)` where `matches!(e, StealthForgeError::OutputFileExists)`.

### 34. `test_encrypt_file_output_exists_with_force`
- **Setup:** Create input tempfile with `b"data"`. Create output tempfile with `b"old content"`.
- **Action:** `encrypt_file(input_path, output_path, "pw", true)`
- **Assertion:** Returns `Ok(())`. Output file content has changed (not equal to `b"old content"`).

### 35. `test_decrypt_file_wrong_password_no_output`
- **Setup:** Create input tempfile, encrypt it with password `"correct"`. Define `decrypted_path` (does not exist).
- **Action:** `decrypt_file(encrypted_path, decrypted_path, "wrong-password", false)`
- **Assertion:** Returns `Err(e)` where `matches!(e, StealthForgeError::AuthenticationFailed)`. `decrypted_path` does NOT exist on disk (no partial output left behind).

### 36. `test_decrypt_file_invalid_format`
- **Setup:** Create a tempfile containing `b"too short to be valid"` (20 bytes < 44 minimum).
- **Action:** `decrypt_file(path, output_path, "pw", false)`
- **Assertion:** Returns `Err(e)