# StealthForge Analysis Report

## Mode: Auto

## Codebase Analysis

🌱 Greenfield project — no legacy code to analyze.

## Refined Mission

REFINED MISSION (auto-analyzed)

Original: Implement a lightweight distributed message queue in Rust with persistent storage and exactly-once delivery

Codebase Insights:
🌱 Greenfield project — no legacy code to analyze.

Refined Scope:
**Refined Mission Specification**

**1. Output Type**  
A dual-purpose Rust project:  
- Primary: `mq-forge` library crate (embeddable queue engine)  
- Secondary: `mq-forged` binary that runs as a lightweight standalone broker exposing a REST + JSON API.

**2. Target Language & Key Crates (pinned versions)**  
- Rust 2021 edition, MSRV 1.75  
- `tokio = { version = "1.38", features = ["full"] }`  
- `axum = "0.7"` + `tower = "0.4"`  
- `sled = "0.34"` (embedded persistent KV store)  
- `serde = { version = "1.0", features = ["derive"] }` + `bincode = "2.0"`  
- `uuid = { version = "1.8", features = ["v7", "serde"] }`  
- `dashmap = "6.0"`  
- `tracing = "0.1"`, `tracing-subscriber = "0.3"`  
- `clap = { version = "4.5", features = ["derive"] }`  
- `anyhow = "1.0"`, `thiserror = "1.0"`

**3. Scope Boundaries**

**In scope:**
- Single-node persistent message queue with durable storage
- Exactly-once producer semantics via idempotency keys
- At-least-once consumer semantics with explicit ACK + redelivery timeout
- Simple FIFO queues (no topics/partitions)
- REST API (`POST /queues/{name}/produce`, `GET /queues/{name}/consume`, `POST /acks`)
- CLI to run broker (`mq-forged --data-dir ./data --port 8080`)

**Out of scope:**
- Multi-node clustering, replication, or consensus (no Raft, no gossip)
- Pub/sub or fanout patterns
- Transactions spanning multiple queues
- Authentication, rate limiting, or production security features
- Kafka/AMQP wire protocol compatibility
- In-memory-only mode (persistence is mandatory)

**4. Concrete Acceptance Criteria**
- Messages survive full process restart and OS crash (verified with `kill -9` + restart test)
- Sending the same idempotency key twice returns the same message ID and does not duplicate the message on disk
- A consumer that receives a message but never ACKs will have it redelivered after configurable visibility timeout (default 30s)
- After successful ACK, the message is never delivered again to any consumer
- End-to-end test: 1000 messages produced with unique idempotency keys → all consumed and ACKed exactly once after broker restart

**5. Explicit Assumptions**
- "Distributed" in the original request means "usable inside a distributed system" rather than "provides its own distributed consensus layer" (latter is explicitly out of scope for the lightweight mandate).
- Exactly-once delivery is achieved via producer-side deduplication + consumer-side ACK tracking (standard pragmatic approach).
- sled is used as the single source of truth for both messages and metadata (no separate SQLite/Postgres requirement).
- No performance SLA beyond "reasonable for < 10k messages/sec on a single node".

This specification is now unambiguous and ready for implementation once you explicitly confirm.