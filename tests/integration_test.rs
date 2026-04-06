//! Integration tests for StealthForge.
//!
//! Covers all success criteria and edge cases from the test plan.

use std::io::Write;
use std::path::Path;

use stealthforge_crypt::crypto::{decrypt, derive_key, encrypt};
use stealthforge_crypt::error::StealthForgeError;
use stealthforge_crypt::format::{self, read_encrypted, write_encrypted, NONCE_LEN, SALT_LEN, TAG_LEN};
use stealthforge_crypt::{decrypt_file, encrypt_file};

// ─── Helper ──────────────────────────────────────────────────────────────────

/// Create a named temp file containing `data` and return it.
fn temp_file_with(data: &[u8]) -> tempfile::NamedTempFile {
    let mut f = tempfile::NamedTempFile::new().expect("tempfile");
    f.write_all(data).expect("write tempfile");
    f.flush().expect("flush tempfile");
    f
}

/// Return a path inside the system temp dir that does NOT exist yet.
fn nonexistent_temp_path() -> std::path::PathBuf {
    let dir = tempfile::tempdir().expect("tempdir");
    let p = dir.path().join("nonexistent_output.enc");
    // Keep `dir` alive by leaking it (acceptable in tests)
    let _ = std::mem::ManuallyDrop::new(dir);
    p
}

// ─── Unit Tests: crypto::derive_key ──────────────────────────────────────────

#[test]
fn test_derive_key_produces_32_byte_key() {
    let password = b"correct-horse-battery-staple";
    let salt = [0xAAu8; 16];
    let key = derive_key(password, &salt).expect("derive_key failed");
    assert_eq!(key.len(), 32);
    assert_ne!(*key, [0u8; 32], "key must not be all zeros");
}

#[test]
fn test_derive_key_deterministic_same_inputs() {
    let password = b"test-password-123";
    let salt = [0x01u8; 16];
    let key1 = derive_key(password, &salt).expect("first derive");
    let key2 = derive_key(password, &salt).expect("second derive");
    assert_eq!(*key1, *key2, "same inputs must produce same key");
}

#[test]
fn test_derive_key_different_salt_produces_different_key() {
    let password = b"same-password";
    let salt_a = [0x01u8; 16];
    let salt_b = [0x02u8; 16];
    let key_a = derive_key(password, &salt_a).expect("key_a");
    let key_b = derive_key(password, &salt_b).expect("key_b");
    assert_ne!(*key_a, *key_b, "different salts must produce different keys");
}

#[test]
fn test_derive_key_different_password_produces_different_key() {
    let salt = [0xFFu8; 16];
    let pw_a = b"password-alpha";
    let pw_b = b"password-bravo";
    let key_a = derive_key(pw_a, &salt).expect("key_a");
    let key_b = derive_key(pw_b, &salt).expect("key_b");
    assert_ne!(*key_a, *key_b, "different passwords must produce different keys");
}

#[test]
fn test_derive_key_empty_password() {
    let password = b"";
    let salt = [0x42u8; 16];
    let key = derive_key(password, &salt).expect("derive_key with empty password");
    assert_eq!(key.len(), 32);
    assert_ne!(*key, [0u8; 32], "key must not be all zeros");
}

// ─── Unit Tests: crypto::encrypt ─────────────────────────────────────────────

#[test]
fn test_encrypt_returns_ciphertext_nonce_tag() {
    let plaintext = b"hello world";
    let key = [0xABu8; 32];
    let (ciphertext, nonce, tag) = encrypt(plaintext, &key).expect("encrypt failed");
    assert_eq!(
        ciphertext.len(),
        plaintext.len(),
        "ciphertext len must equal plaintext len"
    );
    assert_eq!(nonce.len(), NONCE_LEN);
    assert_eq!(tag.len(), TAG_LEN);
    // Ciphertext should differ from plaintext (astronomically unlikely to match)
    assert_ne!(ciphertext.as_slice(), plaintext.as_ref());
}

#[test]
fn test_encrypt_produces_unique_nonce_each_call() {
    let plaintext = b"repeat me";
    let key = *derive_key(b"pw", &[0x00u8; 16]).expect("derive").as_ref();
    let (_, nonce1, _) = encrypt(plaintext, &key).expect("first encrypt");
    let (_, nonce2, _) = encrypt(plaintext, &key).expect("second encrypt");
    // With a 96-bit random nonce the probability of collision is negligible
    assert_ne!(nonce1, nonce2, "nonces should differ across calls");
}

#[test]
fn test_encrypt_empty_plaintext() {
    let plaintext = b"";
    let key = *derive_key(b"pw", &[0x00u8; 16]).expect("derive").as_ref();
    let (ciphertext, nonce, tag) = encrypt(plaintext, &key).expect("encrypt empty");
    assert!(ciphertext.is_empty(), "ciphertext of empty plaintext must be empty");
    assert_eq!(nonce.len(), NONCE_LEN);
    assert_eq!(tag.len(), TAG_LEN);
}

// ─── Unit Tests: crypto::decrypt ─────────────────────────────────────────────

#[test]
fn test_decrypt_roundtrip_basic() {
    let plaintext = b"the quick brown fox jumps over the lazy dog";
    let key = *derive_key(b"roundtrip", &[0x11u8; 16]).expect("derive").as_ref();
    let (ct, nonce, tag) = encrypt(plaintext, &key).expect("encrypt");
    let recovered = decrypt(&ct, &tag, &key, &nonce).expect("decrypt");
    assert_eq!(recovered, plaintext);
}

#[test]
fn test_decrypt_wrong_key_fails() {
    let plaintext = b"secret data";
    let key_a = *derive_key(b"password-a", &[0x01u8; 16]).expect("key_a").as_ref();
    let key_b = *derive_key(b"password-b", &[0x01u8; 16]).expect("key_b").as_ref();
    let (ct, nonce, tag) = encrypt(plaintext, &key_a).expect("encrypt");
    let result = decrypt(&ct, &tag, &key_b, &nonce);
    assert!(
        matches!(result, Err(StealthForgeError::AuthenticationFailed)),
        "wrong key must produce AuthenticationFailed, got {:?}",
        result
    );
}

#[test]
fn test_decrypt_tampered_ciphertext_fails() {
    let plaintext = b"integrity check";
    let key = *derive_key(b"key", &[0x22u8; 16]).expect("derive").as_ref();
    let (mut ct, nonce, tag) = encrypt(plaintext, &key).expect("encrypt");
    if ct.is_empty() {
        // If ciphertext is empty there's nothing to tamper — skip
        return;
    }
    ct[0] ^= 0xFF;
    let result = decrypt(&ct, &tag, &key, &nonce);
    assert!(
        matches!(result, Err(StealthForgeError::AuthenticationFailed)),
        "tampered ciphertext must fail, got {:?}",
        result
    );
}

#[test]
fn test_decrypt_tampered_tag_fails() {
    let plaintext = b"tag verification";
    let key = *derive_key(b"key", &[0x33u8; 16]).expect("derive").as_ref();
    let (ct, nonce, mut tag) = encrypt(plaintext, &key).expect("encrypt");
    tag[0] ^= 0xFF;
    let result = decrypt(&ct, &tag, &key, &nonce);
    assert!(
        matches!(result, Err(StealthForgeError::AuthenticationFailed)),
        "tampered tag must fail, got {:?}",
        result
    );
}

#[test]
fn test_decrypt_wrong_nonce_fails() {
    let plaintext = b"nonce matters";
    let key = *derive_key(b"key", &[0x44u8; 16]).expect("derive").as_ref();
    let (ct, real_nonce, tag) = encrypt(plaintext, &key).expect("encrypt");
    let bad_nonce = [0x00u8; NONCE_LEN];
    // Ensure bad_nonce actually differs from the real one
    if real_nonce == bad_nonce {
        // Astronomically unlikely; skip rather than false-fail
        return;
    }
    let result = decrypt(&ct, &tag, &key, &bad_nonce);
    assert!(
        matches!(result, Err(StealthForgeError::AuthenticationFailed)),
        "wrong nonce must fail, got {:?}",
        result
    );
}

#[test]
fn test_decrypt_empty_ciphertext_roundtrip() {
    let plaintext = b"";
    let key = *derive_key(b"key", &[0x55u8; 16]).expect("derive").as_ref();
    let (ct, nonce, tag) = encrypt(plaintext, &key).expect("encrypt empty");
    let recovered = decrypt(&ct, &tag, &key, &nonce).expect("decrypt empty");
    assert!(recovered.is_empty(), "recovered plaintext must be empty");
}

// ─── Unit Tests: format ───────────────────────────────────────────────────────

#[test]
fn test_write_and_read_encrypted_roundtrip() {
    let file = tempfile::NamedTempFile::new().expect("tempfile");
    let path = file.path();

    let salt = [0xCAu8; SALT_LEN];
    let nonce = [0xFEu8; NONCE_LEN];
    let ciphertext = vec![0xDE, 0xAD, 0xBE, 0xEF];
    let tag = [0x99u8; TAG_LEN];

    // Write to an already-existing temp file requires force=true
    write_encrypted(path, &salt, &nonce, &ciphertext, &tag, true).expect("write");

    let (r_salt, r_nonce, r_ct, r_tag) = read_encrypted(path).expect("read");

    assert_eq!(r_salt, salt);
    assert_eq!(r_nonce, nonce);
    assert_eq!(r_ct, ciphertext);
    assert_eq!(r_tag, tag);
}

#[test]
fn test_write_encrypted_refuses_overwrite_without_force() {
    let file = tempfile::NamedTempFile::new().expect("tempfile");
    let path = file.path();
    let result = write_encrypted(path, &[0u8; 16], &[0u8; 12], b"data", &[0u8; 16], false);
    assert!(
        matches!(result, Err(StealthForgeError::OutputFileExists)),
        "expected OutputFileExists, got {:?}",
        result
    );
}

#[test]
fn test_write_encrypted_allows_overwrite_with_force() {
    let mut file = tempfile::NamedTempFile::new().expect("tempfile");
    file.write_all(b"garbage content").expect("write garbage");
    let path = file.path().to_path_buf();

    let salt = [0x11u8; SALT_LEN];
    let nonce = [0x22u8; NONCE_LEN];
    let ciphertext = vec![0xAA, 0xBB, 0xCC];
    let tag = [0x33u8; TAG_LEN];

    write_encrypted(&path, &salt, &nonce, &ciphertext, &tag, true).expect("overwrite");

    let (r_salt, r_nonce, r_ct, r_tag) = read_encrypted(&path).expect("read");
    assert_eq!(r_salt, salt);
    assert_eq!(r_nonce, nonce);
    assert_eq!(r_ct, ciphertext);
    assert_eq!(r_tag, tag);
}

#[test]
fn test_read_encrypted_file_too_small() {
    let file = temp_file_with(&[0xAAu8; 43]);
    let result = read_encrypted(file.path());
    assert!(
        matches!(result, Err(StealthForgeError::InvalidFileFormat)),
        "expected InvalidFileFormat, got {:?}",
        result
    );
}

#[test]
fn test_read_encrypted_exact_minimum_size() {
    // 44 bytes: [salt:16][nonce:12][tag:16] with empty ciphertext
    let mut data = Vec::with_capacity(44);
    data.extend_from_slice(&[0xAAu8; SALT_LEN]); // salt
    data.extend_from_slice(&[0xBBu8; NONCE_LEN]); // nonce
    // no ciphertext
    data.extend_from_slice(&[0xCCu8; TAG_LEN]); // tag
    assert_eq!(data.len(), 44);

    let file = temp_file_with(&data);
    let (salt, nonce, ct, tag) = read_encrypted(file.path()).expect("read minimum");

    assert_eq!(salt, [0xAAu8; SALT_LEN]);
    assert_eq!(nonce, [0xBBu8; NONCE_LEN]);
    assert!(ct.is_empty(), "ciphertext must be empty at minimum size");
    assert_eq!(tag, [0xCCu8; TAG_LEN]);
}

#[test]
fn test_read_encrypted_nonexistent_file() {
    let path = Path::new("/tmp/stealthforge_nonexistent_test_file_xyz987");
    // Ensure it doesn't exist
    let _ = std::fs::remove_file(path);

    let result = read_encrypted(path);
    let is_expected = matches!(result, Err(StealthForgeError::Io(_)))
        || matches!(result, Err(StealthForgeError::InputFileNotFound));
    assert!(is_expected, "expected Io or InputFileNotFound, got {:?}", result);

    if let Err(e) = result {
        let msg = format!("{}", e);
        assert!(!msg.is_empty(), "error message must not be empty");
    }
}

#[test]
fn test_write_encrypted_to_nonexistent_directory() {
    let path = Path::new("/tmp/stealthforge_no_such_dir_abc/output.enc");
    // Ensure parent doesn't exist
    let _ = std::fs::remove_dir_all("/tmp/stealthforge_no_such_dir_abc");

    let result = write_encrypted(path, &[0u8; 16], &[0u8; 12], b"x", &[0u8; 16], false);
    assert!(
        matches!(result, Err(StealthForgeError::Io(_))),
        "expected Io error for missing directory, got {:?}",
        result
    );
}

#[test]
fn test_format_constants() {
    assert_eq!(SALT_LEN, 16);
    assert_eq!(NONCE_LEN, 12);
    assert_eq!(TAG_LEN, 16);
    assert_eq!(format::MIN_FILE_SIZE, 44);
}

// ─── Unit Tests: error ────────────────────────────────────────────────────────

#[test]
fn test_error_display_authentication_failed() {
    let e = StealthForgeError::AuthenticationFailed;
    let msg = format!("{}", e);
    let lower = msg.to_lowercase();
    assert!(
        lower.contains("authentication failed") || lower.contains("uthentication failed"),
        "Display must mention authentication failure, got: {}",
        msg
    );
}

#[test]
fn test_error_display_output_file_exists() {
    let e = StealthForgeError::OutputFileExists;
    let msg = format!("{}", e);
    let lower = msg.to_lowercase();
    assert!(
        lower.contains("exists") || lower.contains("overwrite"),
        "Display must mention exists/overwrite, got: {}",
        msg
    );
}

#[test]
fn test_error_display_invalid_file_format() {
    let e = StealthForgeError::InvalidFileFormat;
    let msg = format!("{}", e);
    let lower = msg.to_lowercase();
    assert!(
        lower.contains("format") || lower.contains("invalid"),
        "Display must mention format/invalid, got: {}",
        msg
    );
}

#[test]
fn test_error_display_input_file_not_found() {
    let e = StealthForgeError::InputFileNotFound;
    let msg = format!("{}", e);
    let lower = msg.to_lowercase();
    assert!(
        lower.contains("not found") || lower.contains("does not exist"),
        "Display must mention not found/does not exist, got: {}",
        msg
    );
}

#[test]
fn test_error_display_password_required() {
    let e = StealthForgeError::PasswordRequired;
    let msg = format!("{}", e);
    assert!(
        msg.to_lowercase().contains("password"),
        "Display must mention password, got: {}",
        msg
    );
}

#[test]
fn test_error_from_io_error() {
    let io_err = std::io::Error::new(std::io::ErrorKind::PermissionDenied, "access denied");
    let e: StealthForgeError = io_err.into();
    assert!(
        matches!(e, StealthForgeError::Io(_)),
        "expected Io variant"
    );
    let msg = format!("{}", e).to_lowercase();
    assert!(
        msg.contains("denied") || msg.contains("permission"),
        "Display must mention permission/denied, got: {}",
        msg
    );
}

#[test]
fn test_error_debug_impl() {
    let e = StealthForgeError::AuthenticationFailed;
    let s = format!("{:?}", e);
    assert!(!s.is_empty(), "Debug output must not be empty");
}

#[test]
fn test_error_is_std_error() {
    let e = StealthForgeError::AuthenticationFailed;
    let _: &dyn std::error::Error = &e;
    // Compiles → std::error::Error is implemented
}

// ─── Unit Tests: encrypt_file / decrypt_file ─────────────────────────────────

#[test]
fn test_encrypt_file_creates_output() {
    let input = temp_file_with(b"encrypt me please");
    let dir = tempfile::tempdir().expect("tempdir");
    let output_path = dir.path().join("output.enc");

    encrypt_file(input.path(), &output_path, "strong-password-42!", false).expect("encrypt_file");

    assert!(output_path.exists(), "output file must exist");

    let metadata = std::fs::metadata(&output_path).expect("metadata");
    // plaintext len = 17, expected file size = 16 + 12 + 17 + 16 = 61
    assert_eq!(
        metadata.len(),
        61,
        "output file size must be 61 bytes"
    );

    // Salt should not be all zeros (with overwhelming probability)
    let (salt, _, _, _) = read_encrypted(&output_path).expect("read back");
    assert_ne!(salt, [0u8; SALT_LEN], "salt must be randomly generated");
}

#[test]
fn test_encrypt_file_input_not_found() {
    let dir = tempfile::tempdir().expect("tempdir");
    let missing = dir.path().join("no_such_file.txt");
    let output = dir.path().join("out.enc");

    let result = encrypt_file(&missing, &output, "pw", false);
    let is_expected = matches!(result, Err(StealthForgeError::InputFileNotFound))
        || matches!(result, Err(StealthForgeError::Io(_)));
    assert!(is_expected, "expected InputFileNotFound or Io, got {:?}", result);
}

#[test]
fn test_encrypt_file_output_exists_no_force() {
    let input = temp_file_with(b"some content");
    let output = tempfile::NamedTempFile::new().expect("tempfile");

    let result = encrypt_file(input.path(), output.path(), "pw", false);
    assert!(
        matches!(result, Err(StealthForgeError::OutputFileExists)),
        "expected OutputFileExists, got {:?}",
        result
    );
}

#[test]
fn test_encrypt_file_output_exists_with_force() {
    let input = temp_file_with(b"data");
    let mut output = tempfile::NamedTempFile::new().expect("tempfile");
    output.write_all(b"old content").expect("write old");

    encrypt_file(input.path(), output.path(), "pw", true).expect("force encrypt");

    let new_content = std::fs::read(output.path()).expect("read new content");
    assert_ne!(
        new_content, b"old content",
        "output must have been overwritten"
    );
}

#[test]
fn test_decrypt_file_wrong_password_no_output() {
    let input = temp_file_with(b"some plaintext content for test");
    let dir = tempfile::tempdir().expect("tempdir");
    let encrypted_path = dir.path().join("enc.bin");
    let decrypted_path = dir.path().join("dec.txt");

    encrypt_file(input.path(), &encrypted_path, "correct", false).expect("encrypt");

    let result = decrypt_file(&encrypted_path, &decrypted_path, "wrong-password", false);
    assert!(
        matches!(result, Err(StealthForgeError::AuthenticationFailed)),
        "expected AuthenticationFailed, got {:?}",
        result
    );
    assert!(
        !decrypted_path.exists(),
        "no partial output must exist after failed decryption"
    );
}

#[test]
fn test_decrypt_file_invalid_format() {
    let input = temp_file_with(b"too short to be valid");
    let dir = tempfile::tempdir().expect("tempdir");
    let output = dir.path().join("dec.txt");

    let result = decrypt_file(input.path(), &output, "pw", false);
    assert!(
        matches!(result, Err(StealthForgeError::InvalidFileFormat)),
        "expected InvalidFileFormat, got {:?}",
        result
    );
}

// ─── Integration Tests: Full Round-Trip ──────────────────────────────────────

#[test]
fn test_roundtrip_10mb_binary_file() {
    use rand::RngCore;

    let mut data = vec![0u8; 10 * 1024 * 1024]; // 10 MiB
    rand::thread_rng().fill_bytes(&mut data);

    let input = temp_file_with(&data);
    let dir = tempfile::tempdir().expect("tempdir");
    let encrypted = dir.path().join("big.enc");
    let decrypted = dir.path().join("big.dec");

    encrypt_file(input.path(), &encrypted, "round-trip-password!", false).expect("encrypt 10mb");
    decrypt_file(&encrypted, &decrypted, "round-trip-password!", false).expect("decrypt 10mb");

    let recovered = std::fs::read(&decrypted).expect("read decrypted");
    assert_eq!(recovered, data, "10 MiB round-trip must be byte-for-byte identical");
}

#[test]
fn test_roundtrip_empty_file() {
    let input = temp_file_with(b"");
    let dir = tempfile::tempdir().expect("tempdir");
    let encrypted = dir.path().join("empty.enc");
    let decrypted = dir.path().join("empty.dec");

    encrypt_file(input.path(), &encrypted, "empty-password", false).expect("encrypt empty");
    decrypt_file(&encrypted, &decrypted, "empty-password", false).expect("decrypt empty");

    let recovered = std::fs::read(&decrypted).expect("read decrypted");
    assert!(recovered.is_empty(), "empty file round-trip must preserve emptiness");
}

#[test]
fn test_fresh_randomness_two_encryptions() {
    let input = temp_file_with(b"same content for both encryptions");
    let dir = tempfile::tempdir().expect("tempdir");
    let enc1 = dir.path().join("enc1.bin");
    let enc2 = dir.path().join("enc2.bin");

    encrypt_file(input.path(), &enc1, "same-password", false).expect("first encrypt");
    encrypt_file(input.path(), &enc2, "same-password", false).expect("second encrypt");

    let (salt1, nonce1, ct1, _) = read_encrypted(&enc1).expect("read enc1");
    let (salt2, nonce2, ct2, _) = read_encrypted(&enc2).expect("read enc2");

    assert_ne!(salt1, salt2, "salts must differ between encryptions");
    assert_ne!(nonce1, nonce2, "nonces must differ between encryptions");
    assert_ne!(ct1, ct2, "ciphertexts must differ between encryptions");
}

#[test]
fn test_overwrite_protection_decrypt() {
    let input = temp_file_with(b"overwrite protection test");
    let dir = tempfile::tempdir().expect("tempdir");
    let encrypted = dir.path().join("enc.bin");
    let existing_output = tempfile::NamedTempFile::new().expect("tempfile");

    encrypt_file(input.path(), &encrypted, "pw", false).expect("encrypt");

    let result = decrypt_file(&encrypted, existing_output.path(), "pw", false);
    assert!(
        matches!(result, Err(StealthForgeError::OutputFileExists)),
        "expected OutputFileExists without --force, got {:?}",
        result
    );
}

#[test]
fn test_tag_validation_tampered_ciphertext() {
    let input = temp_file_with(b"tamper me if you dare");
    let dir = tempfile::tempdir().expect("tempdir");
    let encrypted = dir.path().join("enc.bin");
    let decrypted = dir.path().join("dec.txt");

    encrypt_file(input.path(), &encrypted, "tamper-test", false).expect("encrypt");

    // Tamper with the ciphertext portion (byte at offset SALT_LEN + NONCE_LEN)
    let mut raw = std::fs::read(&encrypted).expect("read encrypted");
    let tamper_offset = SALT_LEN + NONCE_LEN;
    if raw.len() > tamper_offset {
        raw[tamper_offset] ^= 0xFF;
        std::fs::write(&encrypted, &raw).expect("write tampered");
    }

    let result = decrypt_file(&encrypted, &decrypted, "tamper-test", false);
    assert!(
        matches!(result, Err(StealthForgeError::AuthenticationFailed)),
        "tampered ciphertext must cause AuthenticationFailed, got {:?}",
        result
    );
    assert!(!decrypted.exists(), "no output must exist after failed decryption");
}

#[test]
fn test_roundtrip_various_sizes() {
    let dir = tempfile::tempdir().expect("tempdir");

    for size in [0, 1, 15, 16, 17, 255, 256, 1024, 65536] {
        let data = vec![0xABu8; size];
        let input = temp_file_with(&data);
        let enc = dir.path().join(format!("enc_{}.bin", size));
        let dec = dir.path().join(format!("dec_{}.txt", size));

        encrypt_file(input.path(), &enc, "multi-size-test", false)
            .unwrap_or_else(|e| panic!("encrypt size {}: {}", size, e));
        decrypt_file(&enc, &dec, "multi-size-test", false)
            .unwrap_or_else(|e| panic!("decrypt size {}: {}", size, e));

        let recovered = std::fs::read(&dec).expect("read");
        assert_eq!(recovered, data, "round-trip failed for size {}", size);
    }
}