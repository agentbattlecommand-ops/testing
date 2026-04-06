//! Wire protocol message types, serialized with postcard.

use crate::types::{FileInfo, PeerId};
use crate::vector_clock::VectorClock;
use serde::{Deserialize, Serialize};

/// All messages that can be sent between p2psync peers.
///
/// Every variant must round-trip through `postcard` serialization.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum Message {
    /// Sent via UDP broadcast to announce presence on the LAN.
    DiscoveryAnnounce {
        /// The announcing peer's unique ID (blake3 of public key).
        peer_id: PeerId,
        /// The announcing peer's X25519 public key bytes.
        public_key_bytes: [u8; 32],
        /// The TCP port on which the peer's sync service listens.
        tcp_port: u16,
    },

    /// First message sent over a new TCP connection to perform key exchange.
    Handshake {
        /// Sender's X25519 public key bytes.
        public_key_bytes: [u8; 32],
        /// Sender's peer ID.
        peer_id: PeerId,
    },

    /// A list of all files the sender currently has, for manifest comparison.
    Manifest {
        /// All known files with their hashes and vector clocks.
        files: Vec<FileInfo>,
    },

    /// Request a specific file from the remote peer.
    FileRequest {
        /// Relative path of the requested file.
        path: String,
    },

    /// A file's data being transferred.
    FileData {
        /// Relative path within the sync directory.
        path: String,
        /// Raw file content bytes.
        data: Vec<u8>,
        /// Vector clock at the time of the file modification.
        clock: VectorClock,
        /// blake3 hash of `data`, for integrity verification.
        hash: [u8; 32],
    },

    /// Acknowledgement that a file was received and written successfully.
    Ack {
        /// The path that was acknowledged.
        path: String,
    },

    /// Signal that the session is over.
    Goodbye,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::FileInfo;
    use std::path::PathBuf;

    fn roundtrip(msg: &Message) -> Message {
        let bytes = postcard::to_allocvec(msg).expect("serialize");
        postcard::from_bytes::<Message>(&bytes).expect("deserialize")
    }

    #[test]
    fn test_message_discovery_announce_roundtrip() {
        let msg = Message::DiscoveryAnnounce {
            peer_id: [7u8; 32],
            public_key_bytes: [8u8; 32],
            tcp_port: 57892,
        };
        assert_eq!(roundtrip(&msg), msg);
    }

    #[test]
    fn test_message_manifest_roundtrip() {
        let mut clock1 = VectorClock::new();
        clock1.increment([1u8; 32]);
        let mut clock2 = VectorClock::new();
        clock2.increment([2u8; 32]);
        clock2.increment([2u8; 32]);

        let files = vec![
            FileInfo {
                path: PathBuf::from("docs/readme.md"),
                hash: *blake3::hash(b"readme content").as_bytes(),
                modified: chrono::Utc::now(),
                clock: clock1,
            },
            FileInfo {
                path: PathBuf::from("src/main.rs"),
                hash: *blake3::hash(b"fn main() {}").as_bytes(),
                modified: chrono::Utc::now(),
                clock: clock2,
            },
        ];

        let msg = Message::Manifest { files };
        assert_eq!(roundtrip(&msg), msg);
    }

    #[test]
    fn test_message_file_data_roundtrip() {
        let mut clock = VectorClock::new();
        clock.increment([9u8; 32]);
        let data = vec![0u8; 1024];
        let hash = *blake3::hash(&data).as_bytes();

        let msg = Message::FileData {
            path: "subdir/test.txt".to_string(),
            data,
            clock,
            hash,
        };
        assert_eq!(roundtrip(&msg), msg);
    }

    #[test]
    fn test_message_handshake_roundtrip() {
        let msg = Message::Handshake {
            public_key_bytes: [0xABu8; 32],
            peer_id: [0xCDu8; 32],
        };
        assert_eq!(roundtrip(&msg), msg);
    }

    #[test]
    fn test_all_message_variants_are_serializable() {
        let mut clock = VectorClock::new();
        clock.increment([1u8; 32]);

        let variants: Vec<Message> = vec![
            Message::DiscoveryAnnounce {
                peer_id: [1u8; 32],
                public_key_bytes: [2u8; 32],
                tcp_port: 57892,
            },
            Message::Handshake {
                public_key_bytes: [3u8; 32],
                peer_id: [4u8; 32],
            },
            Message::Manifest {
                files: vec![FileInfo {
                    path: PathBuf::from("a.txt"),
                    hash: [5u8; 32],
                    modified: chrono::Utc::now(),
                    clock: clock.clone(),
                }],
            },
            Message::FileRequest {
                path: "b.txt".to_string(),
            },
            Message::FileData {
                path: "c.txt".to_string(),
                data: vec![1, 2, 3],
                clock: clock.clone(),
                hash: [6u8; 32],
            },
            Message::Ack {
                path: "d.txt".to_string(),
            },
            Message::Goodbye,
        ];

        for variant in &variants {
            let result = roundtrip(variant);
            assert_eq!(&result, variant, "Variant failed round-trip: {:?}", variant);
        }
    }

    #[test]
    fn test_deserialize_garbage_returns_error() {
        let garbage: &[u8] = &[0xFF, 0xFE, 0xFD, 0x00, 0x01];
        let result = postcard::from_bytes::<Message>(garbage);
        assert!(result.is_err());
    }
}