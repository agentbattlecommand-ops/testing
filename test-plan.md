

# MQ-Forge Complete Test Plan

## File: `src/storage.rs` — Unit Tests

---

### TEST 1: `test_storage_open_creates_sled_trees`
- **Setup:** Create a `tempdir`. Construct `Config` pointing `data_dir` to it.
- **Action:** Call `Storage::open(&config)`.
- **Assertion:** `Result` is `Ok`. The sled DB at the temp path contains trees named `"msgs"`, `"idx"`, and `"inflight"`. Verify with `sled::Db::tree_names()` containing those exact byte strings.

---

### TEST 2: `test_storage_write_message_and_read_back`
- **Setup:** Open `Storage` in a tempdir. Build a `Message { id: Uuid::now_v7(), queue: "orders".into(), payload: b"hello".to_vec(), idempotency_key: None, created_at: 1000 }`.
- **Action:** Call `storage.write_message(&msg)`. Then call `storage.read_message(msg.id)`.
- **Assertion:** Returned `Option<Message>` is `Some(m)` where `m == msg` (field-by-field equality on id, queue, payload, idempotency_key, created_at).

---

### TEST 3: `test_storage_read_nonexistent_message_returns_none`
- **Setup:** Open `Storage` in a tempdir.
- **Action:** Call `storage.read_message(Uuid::now_v7())`.
- **Assertion:** Returns `Ok(None)`.

---

### TEST 4: `test_storage_check_idempotency_returns_none_for_new_key`
- **Setup:** Open `Storage` in a tempdir.
- **Action:** Call `storage.check_idempotency("queue1", "key-abc")`.
- **Assertion:** Returns `Ok(None)`.

---

### TEST 5: `test_storage_set_and_check_idempotency_key`
- **Setup:** Open `Storage` in a tempdir. Generate `msg_id = Uuid::now_v7()`.
- **Action:** Call `storage.set_idempotency("queue1", "key-abc", msg_id)`. Then call `storage.check_idempotency("queue1", "key-abc")`.
- **Assertion:** Second call returns `Ok(Some(msg_id))` where the UUID matches exactly.

---

### TEST 6: `test_storage_mark_inflight_and_get_inflight_expiry`
- **Setup:** Open `Storage` in a tempdir. `msg_id = Uuid::now_v7()`. `expiry_ts = 9999u64`.
- **Action:** Call `storage.mark_inflight("queue1", msg_id, expiry_ts)`. Then call `storage.get_inflight("queue1", msg_id)`.
- **Assertion:** Returns `Ok(Some(9999u64))`.

---

### TEST 7: `test_storage_remove_inflight`
- **Setup:** Open `Storage`. Mark a message inflight with `expiry_ts = 5000`.
- **Action:** Call `storage.remove_inflight("queue1", msg_id)`. Then call `storage.get_inflight("queue1", msg_id)`.
- **Assertion:** `get_inflight` returns `Ok(None)`.

---

### TEST 8: `test_storage_get_next_visible_returns_oldest_non_inflight`
- **Setup:** Open `Storage`. Write 3 messages to queue `"tasks"` with `created_at` values 100, 200, 300. Mark the first message (created_at=100) as inflight with a future expiry (now + 3600s).
- **Action:** Call `storage.get_next_visible("tasks", current_timestamp)`.
- **Assertion:** Returns the message with `created_at == 200` (the oldest message that is NOT currently inflight).

---

### TEST 9: `test_storage_get_next_visible_empty_queue_returns_none`
- **Setup:** Open `Storage`.
- **Action:** Call `storage.get_next_visible("nonexistent_queue", current_timestamp)`.
- **Assertion:** Returns `Ok(None)`.

---

### TEST 10: `test_storage_get_next_visible_redelivers_expired_inflight`
- **Setup:** Open `Storage`. Write 1 message to queue `"retry"`. Mark it inflight with `expiry_ts = 1000` (a past timestamp).
- **Action:** Call `storage.get_next_visible("retry", 2000)` (current time > expiry).
- **Assertion:** Returns `Some` with that message — the expired inflight entry makes it visible again.

---

### TEST 11: `test_storage_persistence_across_reopen`
- **Setup:** Create tempdir. Open `Storage`, write a message, drop the `Storage` instance (closes sled).
- **Action:** Open a new `Storage` instance with the same tempdir path. Call `storage.read_message(msg_id)`.
- **Assertion:** Returns `Ok(Some(msg))` with identical fields. Proves durability.

---

### TEST 12: `test_storage_corrupted_data_dir_returns_storage_error`
- **Setup:** Create a tempdir. Write a regular file (not a directory) at `tempdir/db` to corrupt the expected sled location, or write garbage bytes into the sled lock file.
- **Action:** Call `Storage::open(&config)` pointing to the corrupted path.
- **Assertion:** Returns `Err(Error::Storage(_))`.

---

## File: `src/queue.rs` — Unit Tests

---

### TEST 13: `test_queue_produce_returns_message_id`
- **Setup:** Create `Broker::new` (or directly instantiate `Queue` with a `Storage`) in a tempdir.
- **Action:** Call `queue.produce(b"payload-1".to_vec(), None)`.
- **Assertion:** Returns `Ok(msg_id)` where `msg_id` is a valid UUIDv7.

---

### TEST 14: `test_queue_produce_idempotent_same_key_returns_same_id`
- **Setup:** Create a `Queue` for `"dedup_q"`.
- **Action:** Call `queue.produce(b"data".to_vec(), Some("idem-key-1".into()))` twice.
- **Assertion:** Both calls return the same `MessageId`. Only one message exists in storage for that queue (verify via count or second read).

---

### TEST 15: `test_queue_produce_different_keys_create_different_messages`
- **Setup:** Create a `Queue`.
- **Action:** Produce with `idempotency_key = Some("k1")`, then with `Some("k2")`.
- **Assertion:** Two different `MessageId`s are returned. Both messages exist in storage.

---

### TEST 16: `test_queue_consume_fifo_order`
- **Setup:** Produce 3 messages with payloads `b"first"`, `b"second"`, `b"third"` in that order (with slight timestamp separation if needed).
- **Action:** Call `queue.consume(30)` three times.
- **Assertion:** The payloads are returned in order: `b"first"`, `b"second"`, `b"third"`.

---

### TEST 17: `test_queue_consume_empty_returns_none`
- **Setup:** Create a fresh `Queue` for `"empty_q"`.
- **Action:** Call `queue.consume(30)`.
- **Assertion:** Returns `Ok(None)`.

---

### TEST 18: `test_queue_ack_returns_true_for_inflight_message`
- **Setup:** Produce a message. Consume it (making it inflight).
- **Action:** Call `queue.ack(consumed_msg.id)`.
- **Assertion:** Returns `Ok(true)`.

---

### TEST 19: `test_queue_ack_nonexistent_id_returns_false`
- **Setup:** Create a `Queue`.
- **Action:** Call `queue.ack(Uuid::now_v7())` with a random UUID that was never produced.
- **Assertion:** Returns `Ok(false)`.

---

### TEST 20: `test_queue_ack_already_acked_message_returns_false`
- **Setup:** Produce, consume, and ack a message successfully.
- **Action:** Call `queue.ack(same_msg_id)` a second time.
- **Assertion:** Returns `Ok(false)`.

---

### TEST 21: `test_queue_message_not_redelivered_after_ack`
- **Setup:** Produce exactly 1 message. Consume it. Ack it.
- **Action:** Call `queue.consume(30)`.
- **Assertion:** Returns `Ok(None)`. The acked message is gone forever.

---

### TEST 22: `test_queue_visibility_timeout_redelivery`
- **Setup:** Produce 1 message. Consume with `visibility_timeout_secs = 1`.
- **Action:** Sleep/wait 2 seconds (or use a time-mocking strategy where `get_next_visible` is called with `now + 2`). Call `queue.consume(30)` again.
- **Assertion:** The same message is returned again (redelivered) with the same `MessageId` and payload.

---

### TEST 23: `test_queue_inflight_message_invisible_before_timeout`
- **Setup:** Produce 1 message. Consume with `visibility_timeout_secs = 3600` (1 hour).
- **Action:** Immediately call `queue.consume(3600)`.
- **Assertion:** Returns `Ok(None)` — the message is still inflight and invisible.

---

## File: `src/broker.rs` — Unit Tests

---

### TEST 24: `test_broker_new_creates_successfully`
- **Setup:** `Config { data_dir: tempdir.path().into(), default_visibility_timeout_secs: 30 }`.
- **Action:** `Broker::new(config)`.
- **Assertion:** Returns `Ok(broker)`.

---

### TEST 25: `test_broker_produce_auto_creates_queue`
- **Setup:** Create a `Broker`. No queue named `"auto_q"` exists yet.
- **Action:** `broker.produce("auto_q".into(), b"msg".to_vec(), None).await`.
- **Assertion:** Returns `Ok(msg_id)`. Subsequent `consume("auto_q", 30)` returns that message.

---

### TEST 26: `test_broker_consume_auto_creates_queue`
- **Setup:** Create a `Broker`. No queue named `"ghost_q"` exists.
- **Action:** `broker.consume("ghost_q".into(), 30).await`.
- **Assertion:** Returns `Ok(None)` — no error, queue is silently created.

---

### TEST 27: `test_broker_multiple_queues_isolation`
- **Setup:** Create a `Broker`. Produce message `A` to `"q1"`, message `B` to `"q2"`.
- **Action:** Consume from `"q1"`.
- **Assertion:** Returns message `A`, not `B`. Consume from `"q2"` returns `B`.

---

### TEST 28: `test_broker_concurrent_produce_same_idempotency_key`
- **Setup:** Create a `Broker` wrapped in `Arc`.
- **Action:** Spawn 10 `tokio::spawn` tasks all calling `broker.produce("q".into(), b"data".to_vec(), Some("race-key".into()))` simultaneously. Collect all results.
- **Assertion:** All 10 results are `Ok` and contain the **exact same** `MessageId`. Consuming from `"q"` yields exactly 1 message total.

---

## File: `src/config.rs` — Unit Tests

---

### TEST 29: `test_config_default_visibility_timeout_is_30`
- **Setup:** None.
- **Action:** `Config::default()` or construct with only `data_dir`.
- **Assertion:** `config.default_visibility_timeout_secs == 30`.

---

### TEST 30: `test_config_custom_values`
- **Setup:** None.
- **Action:** Construct `Config { data_dir: "/tmp/mq".into(), default_visibility_timeout_secs: 60 }`.
- **Assertion:** Fields match exactly.

---

## File: `src/types.rs` — Unit Tests

---

### TEST 31: `test_message_serialization_roundtrip`
- **Setup:** Create a `Message` with all fields populated, including `idempotency_key: Some("k".into())`.
- **Action:** Serialize with bincode, then deserialize.
- **Assertion:** Deserialized message equals original on all fields.

---

### TEST 32: `test_message_serialization_with_none_idempotency_key`
- **Setup:** Create a `Message` with `idempotency_key: None`.
- **Action:** Serialize with bincode, then deserialize.
- **Assertion:** Roundtrip preserves `None`.

---

### TEST 33: `test_consumed_message_serialization_roundtrip`
- **Setup:** Create a `ConsumedMessage { id: Uuid::now_v7(), payload: b"test".to_vec() }`.
- **Action:** Serialize with bincode, then deserialize.
- **Assertion:** Roundtrip preserves all fields.

---

### TEST 34: `test_message_with_empty_payload`
- **Setup:** `Message { payload: vec![], .. }`.
- **Action:** Serialize and deserialize.
- **Assertion:** Roundtrip works, `payload` is empty `Vec<u8>`.

---

### TEST 35: `test_message_with_large_payload`
- **Setup:** `Message { payload: vec![0xAB; 1_000_000], .. }` (1 MB).
- **Action:** Serialize and deserialize.
- **Assertion:** Roundtrip preserves the 1MB payload exactly.

---

## Error Handling Tests

---

### TEST 36: `test_error_storage_variant_from_sled`
- **Setup:** Trigger a sled error (e.g., open storage on an invalid/corrupted path as in TEST 12).
- **Action:** Capture the `Err`.
- **Assertion:** Matches `Error::Storage(_)`. `format!("{}", err)` contains `"storage error"`.

---

### TEST 37: `test_error_serialization_variant`
- **Setup:** Write raw garbage bytes into the sled `"msgs"` tree under a known key.
- **Action:** Call `storage.read_message(that_key_as_uuid)`.
- **Assertion:** Returns `Err(Error::Serialization(_))`. Display string contains `"serialization error"`.

---

### TEST 38: `test_error_config_variant_invalid_data_dir`
- **Setup:** Construct `Config { data_dir: "".into(), .. }` (empty string).
- **Action:** `Broker::new(config)`.
- **Assertion:** Returns `Err(Error::Config(_))`. Message contains `"configuration error"`.

---

### TEST 39: `test_error_queue_not_found_display`
- **Setup:** Directly construct `Error::QueueNotFound("test_q".into())`.
- **Action:** `format!("{}", err)`.
- **Assertion:** String equals `"queue not found: test_q"`.

---

### TEST 40: `test_error_duplicate_idempotency_display`
- **Setup:** Directly construct `Error::DuplicateIdempotency("dup-key".into())`.
- **Action:** `format!("{}", err)`.
- **Assertion:** String equals `"idempotency key already used: dup-key"`.

---

### TEST 41: `test_error_invalid_message_id_display`
- **Setup:** Construct `Error::InvalidMessageId`.
- **Action:** `format!("{}", err)`.
- **Assertion:** String equals `"invalid message id"`.

---

### TEST 42: `test_error_internal_display`
- **Setup:** Construct `Error::Internal("something broke".into())`.
- **Action:** `format!("{}", err)`.
- **Assertion:** String equals `"internal error: