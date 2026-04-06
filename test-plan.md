

# P2PSync TDD Test Plan — Complete Specification

This document is the **binding test contract**. The Coder MUST write code that passes every test specified below. Tests are organized by module and category.

---

## Unit Tests

### Module: `vector_clock`

```rust
// Located in: src/vector_clock.rs (mod tests)
```

#### `test_vector_clock_new_is_empty`
- **Setup:** None.
- **Action:** Call `VectorClock::new()`.
- **Assertion:** The returned clock compares equal to another `VectorClock::new()`. Internal map is empty (calling `happens_before` against another empty clock returns `false`, and `is_concurrent` returns `false` — two empty clocks are equal, not concurrent).

#### `test_vector_clock_increment_single_peer`
- **Setup:** Create `VectorClock::new()`. Create a `PeerId` = `[1u8; 32]`.
- **Action:** Call `vc.increment(peer_id)` three times.
- **Assertion:** After 3 increments, the internal counter for that peer is exactly `3`. Verify by creating a second clock, incrementing it twice for the same peer, and confirming `vc2.happens_before(&vc)` is `true` and `vc.happens_before(&vc2)` is `false`.

#### `test_vector_clock_increment_multiple_peers`
- **Setup:** Create `VectorClock::new()`. Create `peer_a = [1u8; 32]`, `peer_b = [2u8; 32]`.
- **Action:** `vc.increment(peer_a)` once, `vc.increment(peer_b)` twice.
- **Assertion:** A second clock with `peer_a=1, peer_b=1` should satisfy `vc2.happens_before(&vc)` is `true`. A clock with `peer_a=2, peer_b=0` should satisfy `vc.is_concurrent(&vc3)` is `true`.

#### `test_vector_clock_merge_disjoint`
- **Setup:** `vc1` with `peer_a=3`. `vc2` with `peer_b=5`.
- **Action:** `vc1.merge(&vc2)`.
- **Assertion:** After merge, `vc1` has `peer_a=3` AND `peer_b=5`. `vc2` is unchanged (it was passed by reference).

#### `test_vector_clock_merge_overlapping`
- **Setup:** `vc1` with `peer_a=3, peer_b=1`. `vc2` with `peer_a=1, peer_b=7`.
- **Action:** `vc1.merge(&vc2)`.
- **Assertion:** After merge, `vc1` has `peer_a=3` (max of 3,1) and `peer_b=7` (max of 1,7).

#### `test_vector_clock_happens_before_true`
- **Setup:** `vc1` with `peer_a=1, peer_b=2`. `vc2` with `peer_a=2, peer_b=3`.
- **Action:** `vc1.happens_before(&vc2)`.
- **Assertion:** Returns `true`. Every entry in `vc1` is ≤ the corresponding entry in `vc2`, and at least one is strictly less.

#### `test_vector_clock_happens_before_false_when_equal`
- **Setup:** `vc1` with `peer_a=2, peer_b=3`. `vc2` cloned from `vc1`.
- **Action:** `vc1.happens_before(&vc2)`.
- **Assertion:** Returns `false`. Equal clocks do NOT have a happens-before relationship.

#### `test_vector_clock_happens_before_false_when_greater`
- **Setup:** `vc1` with `peer_a=5`. `vc2` with `peer_a=3`.
- **Action:** `vc1.happens_before(&vc2)`.
- **Assertion:** Returns `false`.

#### `test_vector_clock_is_concurrent_true`
- **Setup:** `vc1` with `peer_a=2, peer_b=1`. `vc2` with `peer_a=1, peer_b=2`.
- **Action:** `vc1.is_concurrent(&vc2)`.
- **Assertion:** Returns `true`. Neither clock happens-before the other. Also verify symmetry: `vc2.is_concurrent(&vc1)` is also `true`.

#### `test_vector_clock_is_concurrent_false_when_ordered`
- **Setup:** `vc1` with `peer_a=1`. `vc2` with `peer_a=2`.
- **Action:** `vc1.is_concurrent(&vc2)`.
- **Assertion:** Returns `false`.

#### `test_vector_clock_is_concurrent_three_peers`
- **Setup:** `peer_a=[1u8;32]`, `peer_b=[2u8;32]`, `peer_c=[3u8;32]`. `vc1` = `{a:3, b:1, c:2}`. `vc2` = `{a:1, b:4, c:1}`.
- **Action:** `vc1.is_concurrent(&vc2)`.
- **Assertion:** Returns `true`. `vc1` dominates on `a` and `c`, `vc2` dominates on `b`.

#### `test_vector_clock_happens_before_missing_key_treated_as_zero`
- **Setup:** `vc1` with `peer_a=1` (no entry for `peer_b`). `vc2` with `peer_a=1, peer_b=1`.
- **Action:** `vc1.happens_before(&vc2)`.
- **Assertion:** Returns `true`. Missing keys are implicitly 0.

#### `test_vector_clock_serde_roundtrip`
- **Setup:** `vc` with `peer_a=42, peer_b=99`.
- **Action:** Serialize with `postcard::to_allocvec(&vc)`, then deserialize with `postcard::from_bytes::<VectorClock>(&bytes)`.
- **Assertion:** Deserialized clock equals original (`PartialEq`).

---

### Module: `crypto`

```rust
// Located in: src/crypto.rs (mod tests)
```

#### `test_generate_keypair_returns_valid_pair`
- **Setup:** None.
- **Action:** Call `generate_keypair()` twice to get `(secret1, pub1)` and `(secret2, pub2)`.
- **Assertion:** `pub1 != pub2` (different keypairs). Both public keys are 32 bytes. Neither public key is all zeros.

#### `test_derive_session_key_deterministic`
- **Setup:** Generate two keypairs. Create `psk = [0xABu8; 32]`.
- **Action:** Call `derive_session_key(&secret1, &pub2, &psk)` and `derive_session_key(&secret2, &pub1, &psk)`.
- **Assertion:** Both calls return the **same** 32-byte session key (DH symmetry property).

#### `test_derive_session_key_different_psk_yields_different_key`
- **Setup:** Generate two keypairs. `psk1 = [0x01u8; 32]`. `psk2 = [0x02u8; 32]`.
- **Action:** `key1 = derive_session_key(&s1, &p2, &psk1)`. `key2 = derive_session_key(&s1, &p2, &psk2)`.
- **Assertion:** `key1 != key2`.

#### `test_encrypted_channel_roundtrip_simple_string`
- **Setup:** Derive a session key from a keypair + PSK. Create two `EncryptedChannel` instances with the same session key — one for "sender", one for "receiver".
- **Action:** Sender calls `encrypt_msg(&"hello world".to_string())`. Receiver calls `decrypt_msg::<String>(&ciphertext)`.
- **Assertion:** Decrypted value equals `"hello world"`.

#### `test_encrypted_channel_roundtrip_complex_struct`
- **Setup:** Define a `#[derive(Serialize, Deserialize, PartialEq, Debug)]` struct `TestPayload { id: u64, data: Vec<u8> }`. Create sender and receiver channels with same key.
- **Action:** Encrypt `TestPayload { id: 42, data: vec![1,2,3,4,5] }` with sender, decrypt with receiver.
- **Assertion:** Deserialized struct equals original.

#### `test_encrypted_channel_tampered_ciphertext_fails`
- **Setup:** Create sender channel. Encrypt any message.
- **Action:** Flip one bit in the middle of the ciphertext bytes. Create receiver channel with same key, call `decrypt_msg::<String>(&tampered)`.
- **Assertion:** Returns `Err(P2pSyncError::Crypto(_))`.

#### `test_encrypted_channel_wrong_key_fails`
- **Setup:** Create sender with `key_a`. Encrypt a message. Create receiver with different `key_b`.
- **Action:** Receiver calls `decrypt_msg::<String>(&ciphertext)`.
- **Assertion:** Returns `Err(P2pSyncError::Crypto(_))`.

#### `test_encrypted_channel_multiple_messages_distinct_ciphertexts`
- **Setup:** Create a sender channel.
- **Action:** Encrypt the same message `"repeat"` twice with two successive calls to `encrypt_msg`.
- **Assertion:** The two ciphertexts are **not** byte-identical (nonce must be incremented).

#### `test_encrypted_channel_empty_payload`
- **Setup:** Sender and receiver channels with same key.
- **Action:** Encrypt `Vec::<u8>::new()`, decrypt on receiver side.
- **Assertion:** Returns `Ok(Vec::<u8>::new())`.

---

### Module: `config`

```rust
// Located in: src/config.rs (mod tests)
```

#### `test_config_initialize_creates_directory_and_file`
- **Setup:** Create a temporary directory via `tempfile::tempdir()`.
- **Action:** Call `Config::initialize(tmpdir.path())`.
- **Assertion:**
  - Returns `Ok(config)`.
  - The path `tmpdir/.p2psync/config.toml` exists on disk.
  - `config` contains a non-zero-length PSK field (32 bytes, not all zeros).
  - `config` contains a serialized keypair (public key is 32 bytes).

#### `test_config_save_and_load_roundtrip`
- **Setup:** Call `Config::initialize(tmpdir.path())` to create a config.
- **Action:** Call `config.save(&config_path)` then `Config::load(&config_path)`.
- **Assertion:** Loaded config has identical PSK, identical public key, identical sync directory path.

#### `test_config_load_nonexistent_file_returns_error`
- **Setup:** A path that does not exist: `/tmp/nonexistent_29384712/config.toml`.
- **Action:** Call `Config::load(Path::new("/tmp/nonexistent_29384712/config.toml"))`.
- **Assertion:** Returns `Err(P2pSyncError::Config(_))` or `Err(P2pSyncError::Io(_))`.

#### `test_config_load_corrupt_file_returns_error`
- **Setup:** Write garbage bytes `b"not valid toml {{{{"` to a file at a known path.
- **Action:** Call `Config::load(&that_path)`.
- **Assertion:** Returns `Err` — either `P2pSyncError::Config(_)` or `P2pSyncError::Serialization(_)`.

#### `test_config_initialize_already_initialized_returns_error_or_idempotent`
- **Setup:** Call `Config::initialize(tmpdir.path())` once.
- **Action:** Call `Config::initialize(tmpdir.path())` again.
- **Assertion:** Either returns `Err(P2pSyncError::Config(_))` indicating already initialized, OR returns `Ok` with the **same** config (idempotent — does not overwrite keys). The PSK and keypair MUST NOT change between calls.

---

### Module: `protocol`

```rust
// Located in: src/protocol.rs (mod tests)
```

#### `test_message_discovery_announce_roundtrip`
- **Setup:** Construct a `Message::DiscoveryAnnounce { peer_id: [7u8; 32], public_key_bytes: [8u8; 32], tcp_port: 57892 }` (or whatever the exact variant names are — must match spec's Message enum).
- **Action:** Serialize with `postcard::to_allocvec(&msg)`, deserialize with `postcard::from_bytes::<Message>(&bytes)`.
- **Assertion:** Deserialized message `== ` original.

#### `test_message_manifest_roundtrip`
- **Setup:** Construct a `Message::Manifest` containing a vec of `FileInfo` with at least 2 entries: one with a non-trivial path, blake3 hash, and vector clock.
- **Action:** Postcard round-trip.
- **Assertion:** All fields match exactly.

#### `test_message_file_data_roundtrip`
- **Setup:** Construct a `Message::FileData` (or equivalent) with `path: "subdir/test.txt"`, `data: vec![0u8; 1024]`, and a vector clock.
- **Action:** Postcard round-trip.
- **Assertion:** Byte-exact equality.

#### `test_message_handshake_roundtrip`
- **Setup:** Construct a `Message::Handshake` (or the handshake variant) with a 32-byte public key.
- **Action:** Postcard round-trip.
- **Assertion:** Exact equality.

#### `test_all_message_variants_are_serializable`
- **Setup:** Construct one instance of EVERY variant in the `Message` enum.
- **Action:** For each, call `postcard::to_allocvec` then `postcard::from_bytes`.
- **Assertion:** All round-trip successfully with equality.

#### `test_deserialize_garbage_returns_error`
- **Setup:** `let garbage: &[u8] = &[0xFF, 0xFE, 0xFD, 0x00, 0x01];`
- **Action:** `postcard::from_bytes::<Message>(&garbage)`.
- **Assertion:** Returns `Err`.

---

### Module: `types`

```rust
// Located in: src/types.rs (mod tests)
```

#### `test_peer_id_is_32_bytes`
- **Setup:** A `PeerId` value.
- **Action:** Check `std::mem::size_of_val(&peer_id)`.
- **Assertion:** Equals 32.

#### `test_file_info_serde_roundtrip`
- **Setup:** Create `FileInfo` with `path: "docs/readme.md".into()`, a blake3 hash of `b"test content"`, a `VectorClock` with one entry, and a chrono timestamp.
- **Action:** Postcard round-trip.
- **Assertion:** All fields equal after deserialization.

---

## Error Handling Tests

```rust
// Located in: src/error.rs (mod tests) or distributed in respective modules
```

#### `test_error_io_variant_from_std_io_error`
- **Setup:** `let io_err = std::io::Error::new(std::io::ErrorKind::NotFound, "file gone");`
- **Action:** `let err: P2pSyncError = io_err.into();`
- **Assertion:** Matches `P2pSyncError::Io(_)`. `err.to_string()` contains `"file gone"` or `"IO error"`.

#### `test_error_crypto_variant_message`
- **Setup:** `let err = P2pSyncError::Crypto("PSK mismatch".to_string());`
- **Action:** `err.to_string