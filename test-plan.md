

# StealthForge V1 — Complete Test Specification

## Test Contract for `realtime-task-api`

---

## UNIT TESTS — `src/models.rs`

### Test 1: `test_task_status_serialize_pending`
- **Setup:** `TaskStatus::Pending`
- **Action:** `serde_json::to_string(&status)`
- **Assertion:** Result is `"\"Pending\""`. Round-trip via `serde_json::from_str` yields `TaskStatus::Pending`.

### Test 2: `test_task_status_serialize_in_progress`
- **Setup:** `TaskStatus::InProgress`
- **Action:** `serde_json::to_string(&status)`
- **Assertion:** Result is `"\"InProgress\""`. Round-trip yields `TaskStatus::InProgress`.

### Test 3: `test_task_status_serialize_completed`
- **Setup:** `TaskStatus::Completed`
- **Action:** `serde_json::to_string(&status)`
- **Assertion:** Result is `"\"Completed\""`. Round-trip yields `TaskStatus::Completed`.

### Test 4: `test_task_status_deserialize_invalid`
- **Setup:** JSON string `"\"Unknown\""`
- **Action:** `serde_json::from_str::<TaskStatus>(input)`
- **Assertion:** Returns `Err`. The string `"Unknown"` is not a valid variant.

### Test 5: `test_create_task_deserialize`
- **Setup:** JSON `{"title": "Buy milk"}`
- **Action:** `serde_json::from_str::<CreateTask>(json)`
- **Assertion:** `result.title == "Buy milk"`.

### Test 6: `test_create_task_missing_title`
- **Setup:** JSON `{}`
- **Action:** `serde_json::from_str::<CreateTask>(json)`
- **Assertion:** Returns `Err` (missing field `title`).

### Test 7: `test_update_task_partial_status_only`
- **Setup:** JSON `{"status": "InProgress"}`
- **Action:** `serde_json::from_str::<UpdateTask>(json)`
- **Assertion:** `result.title == None`, `result.status == Some(TaskStatus::InProgress)`.

### Test 8: `test_update_task_partial_title_only`
- **Setup:** JSON `{"title": "New title"}`
- **Action:** `serde_json::from_str::<UpdateTask>(json)`
- **Assertion:** `result.title == Some("New title".to_string())`, `result.status == None`.

### Test 9: `test_update_task_empty_object`
- **Setup:** JSON `{}`
- **Action:** `serde_json::from_str::<UpdateTask>(json)`
- **Assertion:** `result.title == None`, `result.status == None`. This is valid (Default derive).

### Test 10: `test_task_event_serialize_created`
- **Setup:** Create a `Task` with known fields. Build `TaskEvent { event: "task_created".into(), task: Some(task.clone()), task_id: None }`.
- **Action:** `serde_json::to_value(&event)`
- **Assertion:** JSON object has key `"event"` with value `"task_created"`, key `"task"` containing the task object with correct `id`, `title`, `status`, `updated_at`, and key `"task_id"` with value `null`.

### Test 11: `test_task_event_serialize_deleted`
- **Setup:** A known `Uuid`. Build `TaskEvent { event: "task_deleted".into(), task: None, task_id: Some(id) }`.
- **Action:** `serde_json::to_value(&event)`
- **Assertion:** `"event"` == `"task_deleted"`, `"task"` == `null`, `"task_id"` == the UUID string.

### Test 12: `test_task_equality`
- **Setup:** Two `Task` structs with identical `id`, `title`, `status`, `updated_at`.
- **Action:** Compare with `==`.
- **Assertion:** They are equal. Change the `title` of one → they are not equal.

---

## UNIT TESTS — `src/store.rs`

All tests in this section use `#[tokio::test]`.

### Test 13: `test_app_state_new`
- **Setup:** None.
- **Action:** `AppState::new()`
- **Assertion:** `list_tasks().await` returns an empty `Vec`. State is valid and cloneable (`let s2 = state.clone(); s2.list_tasks().await` also empty).

### Test 14: `test_create_task_returns_task_with_pending_status`
- **Setup:** `AppState::new()`
- **Action:** `state.create_task(CreateTask { title: "Buy milk".into() }).await`
- **Assertion:** Returned `Task` has `title == "Buy milk"`, `status == TaskStatus::Pending`, `id` is a valid non-nil UUID, `updated_at` is within 1 second of `Utc::now()`.

### Test 15: `test_create_task_appears_in_list`
- **Setup:** `AppState::new()`
- **Action:** Create a task, then call `state.list_tasks().await`.
- **Assertion:** List has exactly 1 element. That element's `id` matches the created task's `id`.

### Test 16: `test_create_multiple_tasks_unique_ids`
- **Setup:** `AppState::new()`
- **Action:** Create 5 tasks with titles `"Task 0"` through `"Task 4"`.
- **Assertion:** All 5 tasks have distinct UUIDs. `list_tasks().await.len() == 5`.

### Test 17: `test_update_task_title`
- **Setup:** `AppState::new()`, create task with title `"Original"`.
- **Action:** `state.update_task(task.id, UpdateTask { title: Some("Updated".into()), status: None }).await`
- **Assertion:** Returns `Ok(task)` where `task.title == "Updated"`, `task.status == TaskStatus::Pending` (unchanged), `task.updated_at >= original.updated_at`.

### Test 18: `test_update_task_status`
- **Setup:** `AppState::new()`, create task.
- **Action:** `state.update_task(task.id, UpdateTask { title: None, status: Some(TaskStatus::InProgress) }).await`
- **Assertion:** Returns `Ok(task)` where `task.status == TaskStatus::InProgress`, title unchanged.

### Test 19: `test_update_task_both_fields`
- **Setup:** `AppState::new()`, create task with title `"Old"`.
- **Action:** `state.update_task(task.id, UpdateTask { title: Some("New".into()), status: Some(TaskStatus::Completed) }).await`
- **Assertion:** `Ok(task)` with `title == "New"` and `status == TaskStatus::Completed`.

### Test 20: `test_update_task_empty_payload_no_change`
- **Setup:** `AppState::new()`, create task, record original.
- **Action:** `state.update_task(task.id, UpdateTask::default()).await`
- **Assertion:** `Ok(task)` with `title` and `status` identical to original. `updated_at >= original.updated_at` (timestamp refreshed or equal is acceptable).

### Test 21: `test_update_nonexistent_task_returns_not_found`
- **Setup:** `AppState::new()` (empty store). A random UUID: `Uuid::new_v4()`.
- **Action:** `state.update_task(random_id, UpdateTask { title: Some("X".into()), status: None }).await`
- **Assertion:** Returns `Err(AppError::TaskNotFound(random_id))`.

### Test 22: `test_delete_task_success`
- **Setup:** `AppState::new()`, create a task.
- **Action:** `state.delete_task(task.id).await`
- **Assertion:** Returns `Ok(())`. Subsequent `list_tasks().await` returns empty Vec.

### Test 23: `test_delete_nonexistent_task_returns_not_found`
- **Setup:** `AppState::new()`, random UUID.
- **Action:** `state.delete_task(random_id).await`
- **Assertion:** Returns `Err(AppError::TaskNotFound(random_id))`.

### Test 24: `test_delete_task_idempotency_check`
- **Setup:** `AppState::new()`, create task, delete it once (succeeds).
- **Action:** `state.delete_task(task.id).await` (second time).
- **Assertion:** Returns `Err(AppError::TaskNotFound(task.id))`.

### Test 25: `test_create_task_broadcasts_event`
- **Setup:** `AppState::new()`. Subscribe to broadcast channel via `state.subscribe()` (the test requires `AppState` to expose `pub fn subscribe(&self) -> broadcast::Receiver<TaskEvent>`).
- **Action:** `state.create_task(CreateTask { title: "Broadcast test".into() }).await`
- **Assertion:** `rx.recv().await` returns `Ok(event)` where `event.event == "task_created"`, `event.task.is_some()`, `event.task.unwrap().title == "Broadcast test"`, `event.task_id.is_none()`.

### Test 26: `test_update_task_broadcasts_event`
- **Setup:** `AppState::new()`, create task, then subscribe.
- **Action:** `state.update_task(task.id, UpdateTask { status: Some(TaskStatus::Completed), ..Default::default() }).await`
- **Assertion:** `rx.recv().await` returns `Ok(event)` where `event.event == "task_updated"`, `event.task.unwrap().status == TaskStatus::Completed`.

### Test 27: `test_delete_task_broadcasts_event`
- **Setup:** `AppState::new()`, create task, record `id`, then subscribe.
- **Action:** `state.delete_task(id).await`
- **Assertion:** `rx.recv().await` returns `Ok(event)` where `event.event == "task_deleted"`, `event.task.is_none()`, `event.task_id == Some(id)`.

### Test 28: `test_broadcast_fan_out_multiple_receivers`
- **Setup:** `AppState::new()`. Create 3 subscribers via `state.subscribe()`.
- **Action:** `state.create_task(CreateTask { title: "Fan".into() }).await`
- **Assertion:** All 3 receivers get `Ok(event)` with `event.event == "task_created"`. Each event is structurally identical (compare `event.task.unwrap().id` across all 3).

### Test 29: `test_broadcast_no_receivers_does_not_panic`
- **Setup:** `AppState::new()` with no subscribers.
- **Action:** `state.create_task(CreateTask { title: "Nobody listening".into() }).await`
- **Assertion:** Returns a valid `Task` without panicking. No error. The send may fail silently (0 receivers), but function completes.

### Test 30: `test_concurrent_creates`
- **Setup:** `AppState::new()`.
- **Action:** Spawn 50 `tokio::spawn` tasks, each calling `state.create_task(CreateTask { title: format!("Task {i}") })`.
- **Assertion:** After `join_all`, `state.list_tasks().await.len() == 50`. All IDs are unique.

---

## UNIT TESTS — `src/error.rs`

### Test 31: `test_app_error_task_not_found_into_response`
- **Setup:** `AppError::TaskNotFound(Uuid::nil())`
- **Action:** Call `.into_response()` on it.
- **Assertion:** Response status is `404`. Body (when read as string) contains the nil UUID string `"00000000-0000-0000-0000-000000000000"`.

### Test 32: `test_app_error_invalid_input_into_response`
- **Setup:** `AppError::InvalidInput("Title cannot be empty".into())`
- **Action:** `.into_response()`
- **Assertion:** Response status is `400`. Body contains `"Title cannot be empty"`.

### Test 33: `test_app_error_internal_into_response`
- **Setup:** `AppError::Internal("Something broke".into())`
- **Action:** `.into_response()`
- **Assertion:** Response status is `500`. Body contains relevant error text.

### Test 34: `test_app_error_debug_format`
- **Setup:** `AppError::TaskNotFound(Uuid::nil())`
- **Action:** `format!("{:?}", error)`
- **Assertion:** String contains `"TaskNotFound"`.

---

## ERROR HANDLING TESTS — `src/handlers.rs` (via HTTP simulation)

These tests construct requests against the axum router using `axum::Router` + `tower::ServiceExt` + `axum::body::Body` and `http::Request`.

### Test 35: `test_handler_create_task_empty_title_returns_400`
- **Setup:** Build the full router with `AppState::new()`.
- **Action:** Send `POST /tasks` with body `{"title": ""}`.
- **Assertion:** Response status is `400`. Body contains a message indicating empty/invalid title. The handler or the `AppState::create_task` must validate that title is non-empty and return `AppError::InvalidInput`.

### Test 36: `test_handler_update_nonexistent_returns_404`
- **Setup:** Full router, empty state.
- **Action:** `PATCH /tasks/00000000-0000-0000-0000-000000000001` with body `{"title": "X"}`.
- **Assertion:** Status `404`.

### Test 37: `test_handler_delete_nonexistent_returns_404`
- **Setup:** Full router, empty state.
- **Action:** `DELETE /tasks/00000000-0000-0000-0000-000000000001`.
- **Assertion:** Status `404`.

### Test 38: `test_handler_patch_invalid_uuid_returns_400`
- **Setup:** Full router.
- **Action:** `PATCH /tasks/not-a-uuid` with body `{"title": "X"}`.
- **Assertion:** Status `400` (axum's path rejection for invalid UUID parsing).

### Test 39: `test_handler_create_task_malformed_json_returns_400`
- **Setup:** Full router.
- **Action:** `POST /tasks` with body `{invalid json!!!}` and `Content-Type: application/json`.
- **Assertion:** Status `400` (axum's JSON rejection).

### Test 40: `test_handler_create_task_missing_content_type_returns_400`
- **Setup:** Full router.
- **Action:** `POST /tasks` with body `{"title":"X"}` but **no** `Content-Type` header.
- **Assertion:** Status `400` or `415` (axum rejects missing content type for `Json` extractor).

---

## HANDLER HAPPY-PATH TESTS (HTTP-level unit tests)

### Test 41: `test_handler_create_task_success`
- **Setup:** Full router with `AppState::new()`.
- **Action:** `POST /tasks` with `{"title": "Buy milk"}`, `Content-Type: application/json`.
- **Assertion:** Status `201`. Body parses to `Task` with `title == "Buy milk"`, `status == "Pending"`, valid UUID in `id`, ISO 8601 `updated_at`.

### Test 42: `test_handler_list_tasks_empty`
- **Setup:** Full router, empty state.
- **Action:** `GET /tasks`.
- **Assertion:** Status `200`. Body is `[]`.

### Test 43: `test_handler_list_tasks_after_creates`
- **Setup:** Full router. Create 3 tasks via POST.
- **Action:** `GET /tasks`.
- **Assertion:** Status `200`. Body parses to `Vec<Task>` of length 3.

### Test 44