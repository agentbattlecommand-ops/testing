//! Integration tests for p2psync.
//!
//! These tests exercise the full public API across multiple modules.

use p2psync::{
    Config, EncryptedChannel, P2pSyncError, VectorClock,
    crypto::{derive_session_key, generate_keypair},
    protocol::Message,
    sync::{build_manifest, conflict_path, write_received_file},
    types::{FileInfo, PeerId, peer_id_from_public_key},
};
use std::path::{Path, PathBuf};
use tempfile::tempdir;

// ─── Vector Clock Integration ─────────────────────────────────────────────────

#[test]
fn integration_vector_clock_causal_chain() {
    let peer_a: PeerId = [1u8; 32];
    let peer_b: PeerId = [2u8; 32];

    // Simulate: A writes file (clock_a_v1), sends to B, B modifies (clock_b_v1)
    let mut clock_a = VectorClock::new();
    clock_a.increment(peer_a);
    // A → B: B merges A's clock then increments its own
    let mut clock_b = clock_a.clone();
    clock_b.merge(&clock_a);
    clock_b.increment(peer_b);

    assert!(
        clock_a.happens_before(&clock_b),
        "A's modification happens-before B's"
    );
    assert!(!clock_b.happens_before(&clock_a));
    assert!(!clock_a.is_concurrent(&clock_b));
}

#[test]
fn integration_vector_clock_concurrent_modifications() {
    let peer_a: PeerId = [10u8; 32];
    let peer_b: PeerId = [20u8; 32];

    // Both start from the same base clock
    let mut base = VectorClock::new();
    base.increment(peer_a);

    let mut clock_a = base.clone();
    clock_a.increment(peer_a); // A modifies independently: {a:2}

    let mut clock_b = base.clone();
    clock_b.increment(peer_b); // B modifies independently: {a:1, b:1}

    assert!(
        clock_a.is_concurrent(&clock_b),
        "Independent modifications from same base are concurrent"
    );
}

// ─── Crypto Integration ───────────────────────────────────────────────────────

#[test]
fn integration_crypto_full_handshake_and_message_exchange() {
    // Simulate Alice and Bob performing a DH handshake and exchanging messages
    let (alice_secret, alice_pub) = generate_keypair();
    let (bob_secret, bob_pub) = generate_keypair();
    let psk = [0xDEu8; 32];

    // Both derive the same session key
    let alice_key = derive_session_key(&alice_secret, &bob_pub, &psk);
    let bob_key = derive_session_key(&bob_secret, &alice_pub, &psk);
    assert_eq!(alice_key, bob_key, "Session keys must match");

    let mut alice_enc = EncryptedChannel::new(&alice_key).unwrap();
    let mut bob_dec = EncryptedChannel::new(&bob_key).unwrap();

    // Alice sends manifest
    let manifest = Message::Manifest { files: vec![] };
    let ct = alice_enc.encrypt_msg(&manifest).unwrap();
    let decrypted: Message = bob_dec.decrypt_msg(&ct).unwrap();
    assert_eq!(decrypted, manifest);

    // Bob responds with Goodbye
    let mut bob_enc = EncryptedChannel::new(&bob_key).unwrap();
    let mut alice_dec = EncryptedChannel::new(&alice_key).unwrap();

    // Advance nonce counters: bob_enc starts at 0 for his sending channel
    let goodbye = Message::Goodbye;
    let ct2 = bob_enc.encrypt_msg(&goodbye).unwrap();
    let decrypted2: Message = alice_dec.decrypt_msg(&ct2).unwrap();
    assert_eq!(decrypted2, goodbye);
}

#[test]
fn integration_crypto_peer_id_from_public_key() {
    let (_secret, pub_key) = generate_keypair();
    let id1 = peer_id_from_public_key(pub_key.as_bytes());
    let id2 = peer_id_from_public_key(pub_key.as_bytes());
    assert_eq!(id1, id2, "PeerId derivation must be deterministic");
    assert_ne!(id1, [0u8; 32], "PeerId must not be all zeros");
}

// ─── Config Integration ───────────────────────────────────────────────────────

#[test]
fn integration_config_init_load_roundtrip() {
    let tmp = tempdir().unwrap();
    let config = Config::initialize(tmp.path()).expect("initialize");

    let config_path = p2psync::config::Config::config_path(tmp.path());
    let loaded = Config::load(&config_path).expect("load");

    assert_eq!(config.psk, loaded.psk);
    assert_eq!(config.public_key_bytes, loaded.public_key_bytes);
    assert_eq!(config.secret_key_bytes, loaded.secret_key_bytes);
    assert_eq!(config.sync_dir, loaded.sync_dir);
    assert_eq!(config.tcp_port, loaded.tcp_port);
}

#[test]
fn integration_config_psk_is_random() {
    let tmp1 = tempdir().unwrap();
    let tmp2 = tempdir().unwrap();

    let c1 = Config::initialize(tmp1.path()).unwrap();
    let c2 = Config::initialize(tmp2.path()).unwrap();

    assert_ne!(c1.psk, c2.psk, "Each init should produce a unique PSK");
    assert_ne!(
        c1.public_key_bytes, c2.public_key_bytes,
        "Each init should produce a unique keypair"
    );
}

// ─── Protocol Integration ─────────────────────────────────────────────────────

#[test]
fn integration_protocol_all_variants_roundtrip() {
    let mut clock = VectorClock::new();
    clock.increment([1u8; 32]);

    let variants: Vec<Message> = vec![
        Message::DiscoveryAnnounce {
            peer_id: [0xABu8; 32],
            public_key_bytes: [0xCDu8; 32],
            tcp_port: 57892,
        },
        Message::Handshake {
            public_key_bytes: [0xEFu8; 32],
            peer_id: [0x01u8; 32],
        },
        Message::Manifest {
            files: vec![FileInfo {
                path: PathBuf::from("integration_test.rs"),
                hash: *blake3::hash(b"integration").as_bytes(),
                modified: chrono::Utc::now(),
                clock: clock.clone(),
            }],
        },
        Message::FileRequest {
            path: "some/path.txt".to_string(),
        },
        Message::FileData {
            path: "some/path.txt".to_string(),
            data: vec![0u8; 512],
            clock: clock.clone(),
            hash: *blake3::hash(&[0u8; 512]).as_bytes(),
        },
        Message::Ack {
            path: "some/path.txt".to_string(),
        },
        Message::Goodbye,
    ];

    for msg in &variants {
        let bytes = postcard::to_allocvec(msg).expect("serialize");
        let decoded: Message = postcard::from_bytes(&bytes).expect("deserialize");
        assert_eq!(msg, &decoded, "Round-trip failed for {:?}", msg);
    }
}

#[test]
fn integration_protocol_encrypted_manifest_exchange() {
    let (s1, p1) = generate_keypair();
    let (s2, p2) = generate_keypair();
    let psk = [0x99u8; 32];

    let key = derive_session_key(&s1, &p2, &psk);
    assert_eq!(key, derive_session_key(&s2, &p1, &psk));

    let mut sender = EncryptedChannel::new(&key).unwrap();
    let mut receiver = EncryptedChannel::new(&key).unwrap();

    let manifest = Message::Manifest {
        files: vec![
            FileInfo {
                path: PathBuf::from("a.txt"),
                hash: [1u8; 32],
                modified: chrono::Utc::now(),
                clock: VectorClock::new(),
            },
            FileInfo {
                path: PathBuf::from("b.txt"),
                hash: [2u8; 32],
                modified: chrono::Utc::now(),
                clock: VectorClock::new(),
            },
        ],
    };

    let ciphertext = sender.encrypt_msg(&manifest).unwrap();
    let decrypted: Message = receiver.decrypt_msg(&ciphertext).unwrap();
    assert_eq!(manifest, decrypted);
}

// ─── Sync Engine Integration ──────────────────────────────────────────────────

#[tokio::test]
async fn integration_sync_build_manifest_empty_dir() {
    let tmp = tempdir().unwrap();
    let manifest = build_manifest(tmp.path()).await.unwrap();
    assert!(manifest.is_empty());
}

#[tokio::test]
async fn integration_sync_build_manifest_with_files() {
    let tmp = tempdir().unwrap();
    std::fs::write(tmp.path().join("alpha.txt"), b"alpha content").unwrap();
    std::fs::write(tmp.path().join("beta.txt"), b"beta content").unwrap();

    let sub = tmp.path().join("subdir");
    std::fs::create_dir(&sub).unwrap();
    std::fs::write(sub.join("gamma.txt"), b"gamma content").unwrap();

    let manifest = build_manifest(tmp.path()).await.unwrap();

    assert_eq!(manifest.len(), 3);
    assert!(manifest.contains_key(Path::new("alpha.txt")));
    assert!(manifest.contains_key(Path::new("beta.txt")));
    assert!(manifest.contains_key(Path::new("subdir/gamma.txt")));
}

#[tokio::test]
async fn integration_sync_conflict_detection_and_rename() {
    let tmp = tempdir().unwrap();
    let rel = PathBuf::from("document.txt");

    // Write local version
    let local_data = b"local edit";
    std::fs::write(tmp.path().join(&rel), local_data).unwrap();

    let mut local_clock = VectorClock::new();
    local_clock.increment([1u8; 32]);

    let local_info = FileInfo {
        path: rel.clone(),
        hash: *blake3::hash(local_data).as_bytes(),
        modified: chrono::Utc::now(),
        clock: local_clock,
    };

    // Concurrent incoming version
    let mut remote_clock = VectorClock::new();
    remote_clock.increment([2u8; 32]);

    let remote_data = b"remote edit";
    let remote_hash = *blake3::hash(remote_data).as_bytes();
    let peer_id = [0xCCu8; 32];

    let written = write_received_file(
        tmp.path(),
        &rel,
        remote_data,
        &remote_hash,
        &remote_clock,
        Some(&local_info),
        &peer_id,
    )
    .await
    .unwrap();

    // Must be a conflict file
    assert!(
        written
            .file_name()
            .unwrap()
            .to_string_lossy()
            .contains(".conflict."),
        "Expected conflict rename, got {:?}",
        written
    );

    // Local file untouched
    let local_content = std::fs::read(tmp.path().join(&rel)).unwrap();
    assert_eq!(local_content, local_data);
}

#[test]
fn integration_sync_conflict_path_uniqueness() {
    let tmp = tempdir().unwrap();
    let base = tmp.path().join("file.txt");
    let peer_id = [0x11u8; 32];

    // Generate several conflict paths and verify uniqueness
    let p1 = conflict_path(&base, &peer_id);
    std::fs::write(&p1, b"v1").unwrap();

    let p2 = conflict_path(&base, &peer_id);
    std::fs::write(&p2, b"v2").unwrap();

    let p3 = conflict_path(&base, &peer_id);

    assert_ne!(p1, p2);
    assert_ne!(p2, p3);
    assert_ne!(p1, p3);
}

// ─── Error Handling Integration ───────────────────────────────────────────────

#[test]
fn integration_error_tampered_encrypted_message() {
    let (s1, p2) = generate_keypair();
    let psk = [0xFEu8; 32];
    let key = derive_session_key(&s1, &p2, &psk);

    let mut enc = EncryptedChannel::new(&key).unwrap();
    let mut dec = EncryptedChannel::new(&key).unwrap();

    let ct = enc.encrypt_msg(&Message::Goodbye).unwrap();

    // Tamper with the ciphertext
    let mut tampered = ct.clone();
    if !tampered.is_empty() {
        tampered[0] ^= 0xFF;
    }

    let result = dec.decrypt_msg::<Message>(&tampered);
    assert!(
        matches!(result, Err(P2pSyncError::Crypto(_))),
        "Tampered ciphertext must fail decryption"
    );
}

#[test]
fn integration_error_wrong_session_key() {
    let (s1, p2) = generate_keypair();
    let psk_alice = [0x01u8; 32];
    let psk_bob = [0x02u8; 32]; // Different PSK!

    let alice_key = derive_session_key(&s1, &p2, &psk_alice);
    let bob_key = derive_session_key(&s1, &p2, &psk_bob);

    let mut enc = EncryptedChannel::new(&alice_key).unwrap();
    let mut dec = EncryptedChannel::new(&bob_key).unwrap();

    let ct = enc.encrypt_msg(&"secret message".to_string()).unwrap();
    let result = dec.decrypt_msg::<String>(&ct);

    assert!(
        matches!(result, Err(P2pSyncError::Crypto(_))),
        "Wrong key must fail decryption"
    );
}

#[test]
fn integration_error_type_conversions() {
    // IO error converts correctly
    let io_err = std::io::Error::new(std::io::ErrorKind::ConnectionRefused, "refused");
    let p2p_err: P2pSyncError = io_err.into();
    assert!(matches!(p2p_err, P2pSyncError::Io(_)));

    // String formatting works
    let crypto_err = P2pSyncError::Crypto("bad mac".to_string());
    assert!(crypto_err.to_string().contains("bad mac") || crypto_err.to_string().contains("Crypto"));

    let conflict_err = P2pSyncError::Conflict("important.txt".to_string());
    assert!(conflict_err.to_string().contains("important.txt"));
}

// ─── End-to-End: Init then verify structure ───────────────────────────────────

#[test]
fn integration_e2e_init_creates_valid_structure() {
    let tmp = tempdir().unwrap();
    let config = Config::initialize(tmp.path()).expect("init should succeed");

    // Config file must exist
    let config_path = Config::config_path(tmp.path());
    assert!(config_path.exists());

    // Can be loaded back
    let loaded = Config::load(&config_path).expect("load should succeed");
    assert_eq!(config.psk, loaded.psk);

    // PSK is not all zeros (random)
    assert_ne!(config.psk, [0u8; 32]);

    // Public key is valid (not all zeros)
    assert_ne!(config.public_key_bytes, [0u8; 32]);

    // Can derive a PeerId from the public key
    let peer_id = peer_id_from_public_key(&config.public_key_bytes);
    assert_ne!(peer_id, [0u8; 32]);

    // PeerId is deterministic
    assert_eq!(
        peer_id,
        peer_id_from_public_key(&config.public_key_bytes)
    );
}

#[test]
fn integration_e2e_double_init_safe() {
    let tmp = tempdir().unwrap();
    let c1 = Config::initialize(tmp.path()).expect("first init");

    match Config::initialize(tmp.path()) {
        Err(P2pSyncError::Config(_)) => {
            // Correctly rejected second initialization
        }
        Ok(c2) => {
            // Idempotent: must have same keys
            assert_eq!(c1.psk, c2.psk, "PSK must not change on second init");
            assert_eq!(c1.public_key_bytes, c2.public_key_bytes);
        }
        Err(e) => panic!("Unexpected error on second init: {:?}", e),
    }
}