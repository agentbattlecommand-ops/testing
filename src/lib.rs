//! # mq-forge
//!
//! A lightweight single-node persistent message queue with exactly-once producer
//! semantics and at-least-once consumer semantics backed by sled.

pub use crate::broker::Broker;
pub use crate::config::Config;
pub use crate::error::Error;
pub use crate::types::{ConsumedMessage, Message, MessageId};

pub mod broker;
pub mod cli;
pub mod config;
pub mod error;
pub mod handlers;
pub mod queue;
pub mod server;
pub mod storage;
pub mod types;