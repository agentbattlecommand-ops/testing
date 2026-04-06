//! Core type definitions for p2psync.

use crate::vector_clock::VectorClock;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

/// A 32-byte peer identifier derived from the blake3 hash of the peer's public key.
pub type PeerId = [u8; 32];

/// Metadata about a file in the sync directory.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct FileInfo {
    /// Relative path within the sync directory.
    pub path: PathBuf,
    /// blake3 hash of the file content (32 bytes).
    pub hash: [u8; 32],
    /// Last-modified timestamp.
    pub modified: DateTime<Utc>,
    /// Vector clock at the time of last modification.
    pub clock: VectorClock,
}

impl FileInfo {
    /// Create a new `FileInfo` by computing the blake3 hash of `content`.
    pub fn new(path: PathBuf, content: &[u8], clock: VectorClock) -> Self {
        let hash = *blake3::hash(content).as_bytes();
        Self {
            path,
            hash,
            modified: Utc::now(),
            clock,
        }
    }
}

/// A discovered peer on the LAN.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Peer {
    /// The peer's unique identifier.
    pub id: PeerId,
    /// The peer's X25519 public key bytes.
    pub public_key_bytes: [u8; 32],
    /// The peer's IP address.
    pub addr: std::net::IpAddr,
    /// The TCP port on which the peer's sync service listens.
    pub tcp_port: u16,
}

/// Compute a PeerId from a public key by hashing it with blake3.
pub fn peer_id_from_public_key(public_key_bytes: &[u8; 32]) -> PeerId {
    *blake3::hash(public_key_bytes).as_bytes()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_peer_id_is_32_bytes() {
        let peer_id: PeerId = [0u8; 32];
        assert_eq!(std::mem::size_of_val(&peer_id), 32);
    }

    #[test]
    fn test_file_info_serde_roundtrip() {
        let content = b"test content";
        let hash = *blake3::hash(content).as_bytes();
        let mut clock = VectorClock::new();
        let peer: PeerId = [1u8; 32];
        clock.increment(peer);

        let fi = FileInfo {
            path: PathBuf::from("docs/readme.md"),
            hash,
            modified: Utc::now(),
            clock,
        };

        let bytes = postcard::to_allocvec(&fi).expect("serialize");
        let fi2: FileInfo = postcard::from_bytes(&bytes).expect("deserialize");
        assert_eq!(fi, fi2);
    }

    #[test]
    fn test_peer_id_from_public_key_deterministic() {
        let key = [42u8; 32];
        let id1 = peer_id_from_public_key(&key);
        let id2 = peer_id_from_public_key(&key);
        assert_eq!(id1, id2);
    }

    #[test]
    fn test_file_info_new_computes_hash() {
        let content = b"hello world";
        let expected = *blake3::hash(content).as_bytes();
        let fi = FileInfo::new(PathBuf::from("test.txt"), content, VectorClock::new());
        assert_eq!(fi.hash, expected);
    }
}