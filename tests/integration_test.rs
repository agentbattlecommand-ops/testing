//! Integration + unit tests for mq-forge.
//!
//! Covers all 42 test cases from the test plan plus additional edge cases.

use std::sync::Arc;
use std::time::Duration;

use tempfile::TempDir;
use uuid::Uuid;

use mq_forge::config::Config;
use mq_forge::error::Error;
use mq_forge::storage::Storage;
use mq_forge::types::{ConsumedMessage, Message};
use mq_forge::{Broker, MessageId};

// ── Helpers ────────────────────────────────────────────────────────────────────

fn temp_config() -> (TempDir, Config) {
    let dir = tempfile::tempdir().expect("failed to create tempdir");
    let config = Config::new(dir.path(), 30);
    (dir, config)
}

fn open_storage(config: &Config) -> Storage {
    Storage::open(config).expect("failed to open storage")
}

fn make_message(queue: &str, created_at: u64) -> Message {
    Message {
        id: Uuid::now_v7(),
        queue: queue.to_string(),
        payload: format!("payload-{created_at}").into_bytes(),
        idempotency_key: None,
        created_at,
    }
}

// ── Storage unit tests ────────────────────────────────────────────────────────

/// TEST 1: Storage::open creates all required sled trees.
#[test]
fn test_storage_open_creates_sled_trees() {
    let (_dir, config) = temp_config();
    let storage = Storage::open(&config).expect("open should succeed");
    let names = storage.db.tree_names();
    assert!(
        names.iter().any(|n| n.as_ref() == b"msgs"),
        "missing 'msgs' tree"
    );
    assert!(
        names.iter().any(|n| n.as_ref() == b"idx"),
        "missing 'idx' tree"
    );
    assert!(
        names.iter().any(|n| n.as_ref() == b"inflight"),
        "missing 'inflight' tree"
    );
}

/// TEST 2: Write a message and read it back.
#[test]
fn test_storage_write_message_and_read_back() {
    let (_dir, config) = temp_config();
    let storage = open_storage(&config);

    let msg = Message {
        id: Uuid::now_v7(),
        queue: "orders".to_string(),
        payload: b"hello".to_vec(),
        idempotency_key: None,
        created_at: 1000,
    };

    storage.write_message(&msg).expect("write should succeed");
    let read_back = storage
        .read_message(&msg.queue, msg.id)
        .expect("read should succeed");

    assert_eq!(read_back, Some(msg));
}

/// TEST 3: Reading a non-existent message returns None.
#[test]
fn test_storage_read_nonexistent_message_returns_none() {
    let (_dir, config) = temp_config();
    let storage = open_storage(&config);
    let result = storage
        .read_message("somequeue", Uuid::now_v7())
        .expect("read should not error");
    assert_eq!(result, None);
}

/// TEST 4: check_idempotency returns None for a new key.
#[test]
fn test_storage_check_idempotency_returns_none_for_new_key() {
    let (_dir, config) = temp_config();
    let storage = open_storage(&config);
    let result = storage
        .check_idempotency("queue1", "key-abc")
        .expect("check should succeed");
    assert_eq!(result, None);
}

/// TEST 5: set_idempotency then check_idempotency returns the stored UUID.
#[test]
fn test_storage_set_and_check_idempotency_key() {
    let (_dir, config) = temp_config();
    let storage = open_storage(&config);
    let msg_id = Uuid::now_v7();
    storage
        .set_idempotency("queue1", "key-abc", msg_id)
        .expect("set should succeed");
    let result = storage
        .check_idempotency("queue1", "key-abc")
        .expect("check should succeed");
    assert_eq!(result, Some(msg_id));
}

/// TEST 6: mark_inflight then get_inflight returns the expiry timestamp.
#[test]
fn test_storage_mark_inflight_and_get_inflight_expiry() {
    let (_dir, config) = temp_config();
    let storage = open_storage(&config);
    let msg_id = Uuid::now_v7();
    let expiry_ts = 9999u64;

    storage
        .mark_inflight("queue1", msg_id, expiry_ts)
        .expect("mark_inflight should succeed");

    let result = storage
        .get_inflight("queue1", msg_id)
        .expect("get_inflight should succeed");
    assert_eq!(result, Some(9999u64));
}

/// TEST 7: remove_inflight then get_inflight returns None.
#[test]
fn test_storage_remove_inflight() {
    let (_dir, config) = temp_config();
    let storage = open_storage(&config);
    let msg_id = Uuid::now_v7();

    storage
        .mark_inflight("queue1", msg_id, 5000)
        .expect("mark should succeed");
    storage
        .remove_inflight("queue1", msg_id)
        .expect("remove should succeed");

    let result = storage
        .get_inflight("queue1", msg_id)
        .expect("get should succeed");
    assert_eq!(result, None);
}

/// TEST 8: get_next_visible skips inflight messages and returns the oldest visible.
#[test]
fn test_storage_get_next_visible_returns_oldest_non_inflight() {
    let (_dir, config) = temp_config();
    let storage = open_storage(&config);

    let queue = "tasks";
    let now = 1_000_000u64;

    // We use manually specified created_at values. Because UUIDv7 encodes time,
    // we create three distinct messages and write them with known created_at values.
    // The scan order is by key (which includes UUID bytes sorted by time), so we
    // produce them in the correct time order.
    let id1 = Uuid::now_v7();
    std::thread::sleep(Duration::from_millis(2));
    let id2 = Uuid::now_v7();
    std::thread::sleep(Duration::from_millis(2));
    let id3 = Uuid::now_v7();

    let msg1 = Message {
        id: id1,
        queue: queue.to_string(),
        payload: b"first".to_vec(),
        idempotency_key: None,
        created_at: 100,
    };
    let msg2 = Message {
        id: id2,
        queue: queue.to_string(),
        payload: b"second".to_vec(),
        idempotency_key: None,
        created_at: 200,
    };
    let msg3 = Message {
        id: id3,
        queue: queue.to_string(),
        payload: b"third".to_vec(),
        idempotency_key: None,
        created_at: 300,
    };

    storage.write_message(&msg1).unwrap();
    storage.write_message(&msg2).unwrap();
    storage.write_message(&msg3).unwrap();

    // Mark msg1 as inflight with far-future expiry
    storage.mark_inflight(queue, id1, now + 3600).unwrap();

    let visible = storage
        .get_next_visible(queue, now)
        .expect("should succeed")
        .expect("should return a message");

    assert_eq!(visible.id, id2, "should skip inflight msg1 and return msg2");
}

/// TEST 9: get_next_visible on an empty / nonexistent queue returns None.
#[test]
fn test_storage_get_next_visible_empty_queue_returns_none() {
    let (_dir, config) = temp_config();
    let storage = open_storage(&config);
    let result = storage
        .get_next_visible("nonexistent_queue", 12345)
        .expect("should not error");
    assert_eq!(result, None);
}

/// TEST 10: Expired inflight message is redelivered.
#[test]
fn test_storage_get_next_visible_redelivers_expired_inflight() {
    let (_dir, config) = temp_config();
    let storage = open_storage(&config);

    let queue = "retry";
    let msg = make_message(queue, 500);
    storage.write_message(&msg).unwrap();

    // Mark inflight with past expiry
    storage.mark_inflight(queue, msg.id, 1000).unwrap();

    // Current time is beyond expiry
    let result = storage
        .get_next_visible(queue, 2000)
        .expect("should succeed");

    assert!(result.is_some(), "expired inflight message should be redelivered");
    assert_eq!(result.unwrap().id, msg.id);
}

/// TEST 11: Data persists after storage is dropped and reopened.
#[test]
fn test_storage_persistence_across_reopen() {
    let dir = tempfile::tempdir().unwrap();
    let config = Config::new(dir.path(), 30);

    let msg = Message {
        id: Uuid::now_v7(),
        queue: "persist_q".to_string(),
        payload: b"durable".to_vec(),
        idempotency_key: Some("persist-key".to_string()),
        created_at: 42,
    };

    // Write and drop
    {
        let storage = Storage::open(&config).unwrap();
        storage.write_message(&msg).unwrap();
        // storage dropped here, sled flushed
    }

    // Reopen
    let storage2 = Storage::open(&config).unwrap();
    let read_back = storage2.read_message(&msg.queue, msg.id).unwrap();
    assert_eq!(read_back, Some(msg));
}

/// TEST 12: Opening storage on a corrupted path returns Error::Storage.
#[test]
fn test_storage_corrupted_data_dir_returns_storage_error() {
    let dir = tempfile::tempdir().unwrap();
    // Write a regular FILE at the path where sled expects a DIRECTORY
    let corrupted_path = dir.path().join("bad_db");
    std::fs::write(&corrupted_path, b"this is not a sled db\n").unwrap();

    let config = Config::new(&corrupted_path, 30);
    // sled will fail because the path is a file, not a directory
    let result = Storage::open(&config);
    // sled may return an IO error (which maps to Error::Storage) or an error directly
    assert!(result.is_err(), "should fail on corrupted/file path");
    match result.unwrap_err() {
        Error::Storage(_) | Error::Io(_) => { /* expected */ }
        other => panic!("unexpected error variant: {other}"),
    }
}

// ── Queue unit tests ───────────────────────────────────────────────────────────

fn make_broker(config: Config) -> Broker {
    Broker::new(config).expect("broker creation should succeed")
}

/// TEST 13: produce returns a valid MessageId.
#[tokio::test]
async fn test_queue_produce_returns_message_id() {
    let (_dir, config) = temp_config();
    let broker = make_broker(config);
    let id = broker
        .produce("test_q".to_string(), b"payload-1".to_vec(), None)
        .await
        .expect("produce should succeed");
    // Should be a valid UUIDv7
    assert_eq!(id.get_version_num(), 7);
}

/// TEST 14: Producing with the same idempotency key twice returns the same MessageId.
#[tokio::test]
async fn test_queue_produce_idempotent_same_key_returns_same_id() {
    let (_dir, config) = temp_config();
    let broker = make_broker(config);

    let id1 = broker
        .produce(
            "dedup_q".to_string(),
            b"data".to_vec(),
            Some("idem-key-1".into()),
        )
        .await
        .expect("first produce should succeed");

    let id2 = broker
        .produce(
            "dedup_q".to_string(),
            b"data".to_vec(),
            Some("idem-key-1".into()),
        )
        .await
        .expect("second produce should succeed");

    assert_eq!(id1, id2, "same idempotency key must return same message id");

    // Only one message should be in the queue
    let m1 = broker.consume("dedup_q".to_string(), 30).await.unwrap();
    let m2 = broker.consume("dedup_q".to_string(), 30).await.unwrap();
    assert!(m1.is_some(), "first consume should return a message");
    assert!(m2.is_none(), "second consume should return None (only one message)");
}

/// TEST 15: Different idempotency keys produce different messages.
#[tokio::test]
async fn test_queue_produce_different_keys_create_different_messages() {
    let (_dir, config) = temp_config();
    let broker = make_broker(config);

    let id1 = broker
        .produce("q".to_string(), b"a".to_vec(), Some("k1".into()))
        .await
        .unwrap();
    let id2 = broker
        .produce("q".to_string(), b"b".to_vec(), Some("k2".into()))
        .await
        .unwrap();

    assert_ne!(id1, id2);
}

/// TEST 16: Messages are consumed in FIFO order.
#[tokio::test]
async fn test_queue_consume_fifo_order() {
    let (_dir, config) = temp_config();
    let broker = make_broker(config);

    // Produce with small sleep to ensure UUIDv7 time ordering
    broker
        .produce("fifo_q".to_string(), b"first".to_vec(), None)
        .await
        .unwrap();
    tokio::time::sleep(Duration::from_millis(5)).await;
    broker
        .produce("fifo_q".to_string(), b"second".to_vec(), None)
        .await
        .unwrap();
    tokio::time::sleep(Duration::from_millis(5)).await;
    broker
        .produce("fifo_q".to_string(), b"third".to_vec(), None)
        .await
        .unwrap();

    let m1 = broker.consume("fifo_q".to_string(), 30).await.unwrap().unwrap();
    let m2 = broker.consume("fifo_q".to_string(), 30).await.unwrap().unwrap();
    let m3 = broker.consume("fifo_q".to_string(), 30).await.unwrap().unwrap();

    assert_eq!(m1.payload, b"first");
    assert_eq!(m2.payload, b"second");
    assert_eq!(m3.payload, b"third");
}

/// TEST 17: Consuming from an empty queue returns None.
#[tokio::test]
async fn test_queue_consume_empty_returns_none() {
    let (_dir, config) = temp_config();
    let broker = make_broker(config);
    let result = broker.consume("empty_q".to_string(), 30).await.unwrap();
    assert_eq!(result, None);
}

/// TEST 18: ack returns true for an inflight message.
#[tokio::test]
async fn test_queue_ack_returns_true_for_inflight_message() {
    let (_dir, config) = temp_config();
    let broker = make_broker(config);

    broker
        .produce("ack_q".to_string(), b"msg".to_vec(), None)
        .await
        .unwrap();
    let consumed = broker
        .consume("ack_q".to_string(), 30)
        .await
        .unwrap()
        .unwrap();

    let acked = broker
        .ack("ack_q".to_string(), consumed.id)
        .await
        .unwrap();
    assert!(acked, "ack should return true for inflight message");
}

/// TEST 19: ack returns false for a non-existent message ID.
#[tokio::test]
async fn test_queue_ack_nonexistent_id_returns_false() {
    let (_dir, config) = temp_config();
    let broker = make_broker(config);

    let result = broker
        .ack("q".to_string(), Uuid::now_v7())
        .await
        .unwrap();
    assert!(!result, "ack should return false for unknown message id");
}

/// TEST 20: Double-acking a message returns false the second time.
#[tokio::test]
async fn test_queue_ack_already_acked_message_returns_false() {
    let (_dir, config) = temp_config();
    let broker = make_broker(config);

    broker
        .produce("dbl_ack_q".to_string(), b"x".to_vec(), None)
        .await
        .unwrap();
    let msg = broker
        .consume("dbl_ack_q".to_string(), 30)
        .await
        .unwrap()
        .unwrap();

    let first = broker
        .ack("dbl_ack_q".to_string(), msg.id)
        .await
        .unwrap();
    assert!(first);

    let second = broker
        .ack("dbl_ack_q".to_string(), msg.id)
        .await
        .unwrap();
    assert!(!second, "double ack should return false");
}

/// TEST 21: After ack, the message is never delivered again.
#[tokio::test]
async fn test_queue_message_not_redelivered_after_ack() {
    let (_dir, config) = temp_config();
    let broker = make_broker(config);

    broker
        .produce("gone_q".to_string(), b"one-time".to_vec(), None)
        .await
        .unwrap();
    let msg = broker
        .consume("gone_q".to_string(), 30)
        .await
        .unwrap()
        .unwrap();
    broker.ack("gone_q".to_string(), msg.id).await.unwrap();

    let result = broker.consume("gone_q".to_string(), 30).await.unwrap();
    assert_eq!(result, None, "acked message must never be delivered again");
}

/// TEST 22: Expired inflight message is redelivered.
#[tokio::test]
async fn test_queue_visibility_timeout_redelivery() {
    let (_dir, config) = temp_config();
    let broker = make_broker(config);

    broker
        .produce("redeliver_q".to_string(), b"redeliver-me".to_vec(), None)
        .await
        .unwrap();

    let first = broker
        .consume("redeliver_q".to_string(), 1)
        .await
        .unwrap()
        .unwrap();

    // Wait for visibility timeout to expire
    tokio::time::sleep(Duration::from_secs(2)).await;

    let second = broker
        .consume("redeliver_q".to_string(), 30)
        .await
        .unwrap();

    assert!(
        second.is_some(),
        "message should be redelivered after visibility timeout"
    );
    let second = second.unwrap();
    assert_eq!(first.id, second.id, "redelivered message must have same id");
    assert_eq!(first.payload, second.payload);
}

/// TEST 23: Inflight message is invisible before timeout expires.
#[tokio::test]
async fn test_queue_inflight_message_invisible_before_timeout() {
    let (_dir, config) = temp_config();
    let broker = make_broker(config);

    broker
        .produce("invisible_q".to_string(), b"hide-me".to_vec(), None)
        .await
        .unwrap();

    // Consume with very long timeout (1 hour)
    let _consumed = broker
        .consume("invisible_q".to_string(), 3600)
        .await
        .unwrap()
        .unwrap();

    // Immediately try to consume again
    let result = broker
        .consume("invisible_q".to_string(), 3600)
        .await
        .unwrap();

    assert_eq!(result, None, "inflight message must be invisible before timeout");
}

// ── Broker unit tests ─────────────────────────────────────────────────────────

/// TEST 24: Broker::new with valid config succeeds.
#[test]
fn test_broker_new_creates_successfully() {
    let (_dir, config) = temp_config();
    assert!(Broker::new(config).is_ok());
}

/// TEST 25: produce auto-creates a queue.
#[tokio::test]
async fn test_broker_produce_auto_creates_queue() {
    let (_dir, config) = temp_config();
    let broker = make_broker(config);

    let id = broker
        .produce("auto_q".to_string(), b"msg".to_vec(), None)
        .await
        .unwrap();

    let consumed = broker
        .consume("auto_q".to_string(), 30)
        .await
        .unwrap()
        .unwrap();

    assert_eq!(consumed.id, id);
}

/// TEST 26: consume on a non-existent queue auto-creates it and returns None.
#[tokio::test]
async fn test_broker_consume_auto_creates_queue() {
    let (_dir, config) = temp_config();
    let broker = make_broker(config);

    let result = broker.consume("ghost_q".to_string(), 30).await;
    assert!(result.is_ok(), "consume on missing queue should not error");
    assert_eq!(result.unwrap(), None);
}

/// TEST 27: Messages in different queues do not interfere.
#[tokio::test]
async fn test_broker_multiple_queues_isolation() {
    let (_dir, config) = temp_config();
    let broker = make_broker(config);

    let _id_a = broker
        .produce("q1".to_string(), b"message-A".to_vec(), None)
        .await
        .unwrap();
    let _id_b = broker
        .produce("q2".to_string(), b"message-B".to_vec(), None)
        .await
        .unwrap();

    let from_q1 = broker
        .consume("q1".to_string(), 30)
        .await
        .unwrap()
        .unwrap();
    let from_q2 = broker
        .consume("q2".to_string(), 30)
        .await
        .unwrap()
        .unwrap();

    assert_eq!(from_q1.payload, b"message-A");
    assert_eq!(from_q2.payload, b"message-B");
}

/// TEST 28: Concurrent produce with the same idempotency key produces exactly one message.
#[tokio::test]
async fn test_broker_concurrent_produce_same_idempotency_key() {
    let (_dir, config) = temp_config();
    let broker = Arc::new(make_broker(config));

    let mut handles = Vec::new();
    for _ in 0..10 {
        let b = Arc::clone(&broker);
        handles.push(tokio::spawn(async move {
            b.produce(
                "race_q".to_string(),
                b"data".to_vec(),
                Some("race-key".to_string()),
            )
            .await
        }));
    }

    let mut ids: Vec<MessageId> = Vec::new();
    for h in handles {
        let id = h.await.expect("task panicked").expect("produce failed");
        ids.push(id);
    }

    // All returned IDs must be identical
    let first = ids[0];
    assert!(
        ids.iter().all(|&id| id == first),
        "all concurrent produce calls with same key must return same id"
    );

    // Exactly one message in the queue
    let m1 = broker.consume("race_q".to_string(), 30).await.unwrap();
    let m2 = broker.consume("race_q".to_string(), 30).await.unwrap();
    assert!(m1.is_some());
    assert!(m2.is_none(), "only one message should exist");
}

// ── Config tests ───────────────────────────────────────────────────────────────

/// TEST 29: Default visibility timeout is 30.
#[test]
fn test_config_default_visibility_timeout_is_30() {
    let config = Config::default();
    assert_eq!(config.default_visibility_timeout_secs, 30);
}

/// TEST 30: Custom config values are stored correctly.
#[test]
fn test_config_custom_values() {
    let config = Config::new("/tmp/mq", 60u64);
    assert_eq!(config.data_dir.to_string_lossy(), "/tmp/mq");
    assert_eq!(config.default_visibility_timeout_secs, 60);
}

// ── Types serialization tests ─────────────────────────────────────────────────

fn bincode_roundtrip_message(msg: &Message) -> Message {
    let encoded =
        bincode::serde::encode_to_vec(msg, bincode::config::standard()).expect("encode failed");
    let (decoded, _): (Message, _) =
        bincode::serde::decode_from_slice(&encoded, bincode::config::standard())
            .expect("decode failed");
    decoded
}

fn bincode_roundtrip_consumed(msg: &ConsumedMessage) -> ConsumedMessage {
    let encoded =
        bincode::serde::encode_to_vec(msg, bincode::config::standard()).expect("encode failed");
    let (decoded, _): (ConsumedMessage, _) =
        bincode::serde::decode_from_slice(&encoded, bincode::config::standard())
            .expect("decode failed");
    decoded
}

/// TEST 31: Message with idempotency_key survives bincode roundtrip.
#[test]
fn test_message_serialization_roundtrip() {
    let msg = Message {
        id: Uuid::now_v7(),
        queue: "test".to_string(),
        payload: b"test-payload".to_vec(),
        idempotency_key: Some("k".to_string()),
        created_at: 1_700_000_000,
    };
    assert_eq!(bincode_roundtrip_message(&msg), msg);
}

/// TEST 32: Message with None idempotency_key survives bincode roundtrip.
#[test]
fn test_message_serialization_with_none_idempotency_key() {
    let msg = Message {
        id: Uuid::now_v7(),
        queue: "q".to_string(),
        payload: b"data".to_vec(),
        idempotency_key: None,
        created_at: 0,
    };
    let rt = bincode_roundtrip_message(&msg);
    assert_eq!(rt.idempotency_key, None);
    assert_eq!(rt, msg);
}

/// TEST 33: ConsumedMessage survives bincode roundtrip.
#[test]
fn test_consumed_message_serialization_roundtrip() {
    let msg = ConsumedMessage {
        id: Uuid::now_v7(),
        payload: b"test".to_vec(),
    };
    assert_eq!(bincode_roundtrip_consumed(&msg), msg);
}

/// TEST 34: Message with empty payload survives bincode roundtrip.
#[test]
fn test_message_with_empty_payload() {
    let msg = Message {
        id: Uuid::now_v7(),
        queue: "empty".to_string(),
        payload: vec![],
        idempotency_key: None,
        created_at: 1,
    };
    let rt = bincode_roundtrip_message(&msg);
    assert!(rt.payload.is_empty());
    assert_eq!(rt, msg);
}

/// TEST 35: Message with 1 MB payload survives bincode roundtrip.
#[test]
fn test_message_with_large_payload() {
    let msg = Message {
        id: Uuid::now_v7(),
        queue: "large".to_string(),
        payload: vec![0xAB; 1_000_000],
        idempotency_key: None,
        created_at: 99,
    };
    let rt = bincode_roundtrip_message(&msg);
    assert_eq!(rt.payload.len(), 1_000_000);
    assert_eq!(rt, msg);
}

// ── Error handling tests ───────────────────────────────────────────────────────

/// TEST 36: Error::Storage comes from sled errors.
#[test]
fn test_error_storage_variant_from_sled() {
    let dir = tempfile::tempdir().unwrap();
    let corrupted = dir.path().join("file_not_dir");
    std::fs::write(&corrupted, b"garbage").unwrap();

    let config = Config::new(&corrupted, 30);
    let result = Storage::open(&config);
    assert!(result.is_err());
    let err = result.unwrap_err();
    let msg = format!("{err}");
    // The display should contain either "storage error" or "I/O error"
    assert!(
        msg.contains("storage error") || msg.contains("I/O error"),
        "unexpected error message: {msg}"
    );
}

/// TEST 37: Corrupt bytes in msgs tree return Error::Serialization.
#[test]
fn test_error_serialization_variant() {
    let (_dir, config) = temp_config();
    let storage = Storage::open(&config).unwrap();

    let fake_id = Uuid::now_v7();
    // Write garbage directly into the msgs tree
    let key = {
        let mut k = b"corrupt_q\0".to_vec();
        k.extend_from_slice(fake_id.as_bytes());
        k
    };
    storage.db.open_tree(b"msgs").unwrap().insert(key, b"not-valid-bincode").unwrap();

    let result = storage.read_message("corrupt_q", fake_id);
    assert!(result.is_err());
    let err = result.unwrap_err();
    let msg = format!("{err}");
    assert!(
        msg.contains("serialization error"),
        "expected serialization error, got: {msg}"
    );
}

/// TEST 38: Empty data_dir in config causes Error::Config.
#[test]
fn test_error_config_variant_invalid_data_dir() {
    use std::path::PathBuf;
    let config = Config {
        data_dir: PathBuf::from(""),
        default_visibility_timeout_secs: 30,
    };
    let result = Broker::new(config);
    assert!(result.is_err());
    let err = result.unwrap_err();
    let msg = format!("{err}");
    assert!(
        msg.contains("configuration error"),
        "expected configuration error, got: {msg}"
    );
}

/// TEST 39: QueueNotFound displays correctly.
#[test]
fn test_error_queue_not_found_display() {
    let err = Error::QueueNotFound("test_q".to_string());
    assert_eq!(format!("{err}"), "queue not found: test_q");
}

/// TEST 40: DuplicateIdempotency displays correctly.
#[test]
fn test_error_duplicate_idempotency_display() {
    let err = Error::DuplicateIdempotency("dup-key".to_string());
    assert_eq!(
        format!("{err}"),
        "idempotency key already used: dup-key"
    );
}

/// TEST 41: InvalidMessageId displays correctly.
#[test]
fn test_error_invalid_message_id_display() {
    let err = Error::InvalidMessageId;
    assert_eq!(format!("{err}"), "invalid message id");
}

/// TEST 42: Internal error displays correctly.
#[test]
fn test_error_internal_display() {
    let err = Error::Internal("something broke".to_string());
    assert_eq!(format!("{err}"), "internal error: something broke");
}

// ── Additional edge-case tests ─────────────────────────────────────────────────

/// EXTRA 1: Queue name with null byte is rejected.
#[tokio::test]
async fn test_broker_queue_name_with_null_byte_rejected() {
    let (_dir, config) = temp_config();
    let broker = make_broker(config);
    let result = broker
        .produce("bad\0name".to_string(), b"x".to_vec(), None)
        .await;
    assert!(result.is_err());
    let err = result.unwrap_err();
    let msg = format!("{err}");
    assert!(msg.contains("configuration error"), "got: {msg}");
}

/// EXTRA 2: Empty queue name is rejected.
#[tokio::test]
async fn test_broker_empty_queue_name_rejected() {
    let (_dir, config) = temp_config();
    let broker = make_broker(config);
    let result = broker
        .produce(String::new(), b"x".to_vec(), None)
        .await;
    assert!(result.is_err());
}

/// EXTRA 3: End-to-end: 1000 messages produced, consumed, and acked exactly once.
#[tokio::test]
async fn test_e2e_1000_messages_exactly_once() {
    let (_dir, config) = temp_config();
    let broker = Arc::new(make_broker(config));

    let count = 1000usize;
    let queue = "e2e_q";

    // Produce 1000 messages with unique idempotency keys
    for i in 0..count {
        broker
            .produce(
                queue.to_string(),
                format!("msg-{i}").into_bytes(),
                Some(format!("key-{i}")),
            )
            .await
            .expect("produce should succeed");
    }

    // Consume and ack all 1000 messages
    let mut acked = 0usize;
    let mut seen_ids = std::collections::HashSet::new();
    loop {
        match broker.consume(queue.to_string(), 60).await.unwrap() {
            None => break,
            Some(msg) => {
                assert!(seen_ids.insert(msg.id), "message delivered twice!");
                let ok = broker.ack(queue.to_string(), msg.id).await.unwrap();
                assert!(ok, "ack should succeed for inflight message");
                acked += 1;
            }
        }
    }

    assert_eq!(acked, count, "all 1000 messages should be acked exactly once");
}

/// EXTRA 4: Produce with idempotency key, restart, idempotency still enforced.
#[test]
fn test_persistence_idempotency_across_restart() {
    let dir = tempfile::tempdir().unwrap();
    let config = Config::new(dir.path(), 30);

    let key = "persist-idem-key";
    let original_id;

    // Phase 1: produce
    {
        let storage = Storage::open(&config).unwrap();
        let msg = Message {
            id: Uuid::now_v7(),
            queue: "p_q".to_string(),
            payload: b"hello".to_vec(),
            idempotency_key: Some(key.to_string()),
            created_at: 1,
        };
        original_id = msg.id;
        storage.write_message(&msg).unwrap();
        storage.set_idempotency("p_q", key, msg.id).unwrap();
    }

    // Phase 2: reopen and check idempotency
    {
        let storage = Storage::open(&config).unwrap();
        let found = storage.check_idempotency("p_q", key).unwrap();
        assert_eq!(found, Some(original_id));
    }
}

/// EXTRA 5: Acking a non-inflight (but existing) message returns false.
#[tokio::test]
async fn test_ack_non_inflight_existing_message_returns_false() {
    let (_dir, config) = temp_config();
    let broker = make_broker(config);

    let id = broker
        .produce("q".to_string(), b"x".to_vec(), None)
        .await
        .unwrap();

    // Message exists but was never consumed (not inflight)
    let result = broker.ack("q".to_string(), id).await.unwrap();
    assert!(!result, "acking non-inflight message should return false");
}