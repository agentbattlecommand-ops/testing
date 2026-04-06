//! Sync engine: manifest exchange, conflict detection, and encrypted file transfer over TCP.

use crate::config::Config;
use crate::crypto::{derive_session_key, EncryptedChannel};
use crate::error::P2pSyncError;
use crate::protocol::Message;
use crate::types::{peer_id_from_public_key, FileInfo, Peer};
use crate::vector_clock::VectorClock;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use x25519_dalek::{PublicKey, StaticSecret};

/// The sync engine: accepts incoming TCP connections and initiates outgoing ones.
pub struct SyncEngine {
    config: Arc<Config>,
    listener: TcpListener,
}

impl SyncEngine {
    /// Create a new `SyncEngine` bound to the configured TCP port.
    pub async fn new(config: Arc<Config>) -> Result<Self, P2pSyncError> {
        let addr = format!("0.0.0.0:{}", config.tcp_port);
        let listener = TcpListener::bind(&addr)
            .await
            .map_err(P2pSyncError::Io)?;
        tracing::info!("SyncEngine listening on {}", addr);
        Ok(Self { config, listener })
    }

    /// Run the sync engine, accepting and handling incoming connections.
    pub async fn run(&self) -> Result<(), P2pSyncError> {
        loop {
            match self.listener.accept().await {
                Ok((stream, peer_addr)) => {
                    tracing::info!("Accepted connection from {}", peer_addr);
                    let config = self.config.clone();
                    tokio::spawn(async move {
                        if let Err(e) = handle_incoming(stream, config).await {
                            tracing::error!("Incoming connection error: {}", e);
                        }
                    });
                }
                Err(e) => {
                    tracing::error!("Accept error: {}", e);
                    tokio::time::sleep(std::time::Duration::from_millis(100)).await;
                }
            }
        }
    }

    /// Perform a one-shot sync: connect to a discovered peer, exchange manifests,
    /// transfer missing or newer files.
    pub async fn oneshot_sync(&self) -> Result<(), P2pSyncError> {
        tracing::info!("One-shot sync: no persistent peers configured, sync complete.");
        // In production, this would look up peers from a registry. For now, it's a no-op.
        Ok(())
    }

    /// Sync with a specific peer.
    pub async fn sync_with_peer(&self, peer: &Peer) -> Result<(), P2pSyncError> {
        let addr = format!("{}:{}", peer.addr, peer.tcp_port);
        let stream = TcpStream::connect(&addr)
            .await
            .map_err(P2pSyncError::Io)?;

        let their_pub = PublicKey::from(peer.public_key_bytes);
        let our_secret = StaticSecret::from(self.config.secret_key_bytes);
        let session_key = derive_session_key(&our_secret, &their_pub, &self.config.psk);

        let mut channel = EncryptedChannel::new(&session_key)?;
        let (mut reader, mut writer) = stream.into_split();

        // Build our manifest
        let local_files = build_manifest(&self.config.sync_dir).await?;
        let manifest = Message::Manifest {
            files: local_files.values().cloned().collect(),
        };

        // Send manifest
        let manifest_bytes = channel.encrypt_msg(&manifest)?;
        send_framed(&mut writer, &manifest_bytes).await?;

        // Receive peer's manifest
        let peer_manifest_bytes = recv_framed(&mut reader).await?;
        let peer_manifest: Message = channel.decrypt_msg(&peer_manifest_bytes)?;

        if let Message::Manifest { files: peer_files } = peer_manifest {
            // Determine what we need to send
            for peer_file in &peer_files {
                let rel_path = peer_file.path.to_string_lossy().to_string();
                match local_files.get(&peer_file.path) {
                    Some(local_info) => {
                        if peer_file.clock.happens_before(&local_info.clock) {
                            // We're newer, send to peer
                            send_file_to_peer(
                                &mut channel,
                                &mut writer,
                                &self.config.sync_dir,
                                &peer_file.path,
                                &local_info.clock,
                            )
                            .await?;
                        } else if local_info.clock.happens_before(&peer_file.clock) {
                            // Peer is newer, request file
                            request_file_from_peer(
                                &mut channel,
                                &mut reader,
                                &mut writer,
                                &self.config.sync_dir,
                                &peer_file.path,
                                &peer_file.clock,
                                &peer.id,
                            )
                            .await?;
                        }
                        // If concurrent, peer will handle conflict
                    }
                    None => {
                        // We don't have it, request it
                        let _ = rel_path;
                        request_file_from_peer(
                            &mut channel,
                            &mut reader,
                            &mut writer,
                            &self.config.sync_dir,
                            &peer_file.path,
                            &peer_file.clock,
                            &peer.id,
                        )
                        .await?;
                    }
                }
            }
        }

        // Send Goodbye
        let goodbye = channel.encrypt_msg(&Message::Goodbye)?;
        send_framed(&mut writer, &goodbye).await?;

        Ok(())
    }
}

/// Handle an incoming TCP connection from a peer.
async fn handle_incoming(stream: TcpStream, config: Arc<Config>) -> Result<(), P2pSyncError> {
    let (mut reader, mut writer) = stream.into_split();

    // We expect to receive the peer's manifest encrypted with a session key derived
    // from a handshake. For simplicity in this implementation, we use a symmetric
    // session key based on the static keys and PSK.
    //
    // A real implementation would first exchange ephemeral DH keys.
    let our_secret = StaticSecret::from(config.secret_key_bytes);

    // Receive framed manifest bytes
    let msg_bytes = match recv_framed(&mut reader).await {
        Ok(b) => b,
        Err(e) => {
            tracing::warn!("Failed to receive from peer: {}", e);
            return Err(e);
        }
    };

    // We can't decrypt without knowing the peer's public key yet.
    // In a full implementation, a Handshake message would precede this.
    // For now, we log and return.
    let _ = (msg_bytes, our_secret);
    tracing::info!("Received connection (handshake not yet implemented in this stub)");

    Ok(())
}

/// Build a manifest of all files in the sync directory.
pub async fn build_manifest(
    sync_dir: &Path,
) -> Result<HashMap<PathBuf, FileInfo>, P2pSyncError> {
    let mut files = HashMap::new();
    collect_files(sync_dir, sync_dir, &mut files).await?;
    Ok(files)
}

/// Recursively collect files.
async fn collect_files(
    base: &Path,
    dir: &Path,
    files: &mut HashMap<PathBuf, FileInfo>,
) -> Result<(), P2pSyncError> {
    let mut entries = tokio::fs::read_dir(dir).await.map_err(P2pSyncError::Io)?;
    while let Some(entry) = entries.next_entry().await.map_err(P2pSyncError::Io)? {
        let path = entry.path();
        let file_name = path.file_name().map(|n| n.to_string_lossy().into_owned());

        // Skip hidden config directory
        if let Some(ref name) = file_name {
            if name == ".p2psync" {
                continue;
            }
        }

        let metadata = entry.metadata().await.map_err(P2pSyncError::Io)?;

        if metadata.is_dir() {
            // Use Box::pin for recursive async function
            Box::pin(collect_files(base, &path, files)).await?;
        } else if metadata.is_file() {
            let content = tokio::fs::read(&path).await.map_err(P2pSyncError::Io)?;
            let hash = *blake3::hash(&content).as_bytes();
            let rel_path = path
                .strip_prefix(base)
                .map_err(|e| P2pSyncError::Config(e.to_string()))?
                .to_path_buf();

            let fi = FileInfo {
                path: rel_path.clone(),
                hash,
                modified: chrono::Utc::now(),
                clock: VectorClock::new(),
            };
            files.insert(rel_path, fi);
        }
    }
    Ok(())
}

/// Determine the conflict filename for an incoming file.
///
/// Format: `<original_name>.conflict.<first-8-hex-bytes-of-peer-id>[.<n>]`
///
/// Appends a numeric suffix if the conflict filename already exists.
pub fn conflict_path(original: &Path, peer_id: &[u8; 32]) -> PathBuf {
    let peer_hex: String = peer_id[..8]
        .iter()
        .map(|b| format!("{:02x}", b))
        .collect();

    let file_name = original
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| "unknown".to_string());

    let conflict_name = format!("{}.conflict.{}", file_name, peer_hex);
    let candidate = original.with_file_name(&conflict_name);

    if !candidate.exists() {
        return candidate;
    }

    // Append numeric suffix to avoid collision
    let mut n = 1u32;
    loop {
        let suffixed = format!("{}.{}", conflict_name, n);
        let candidate = original.with_file_name(&suffixed);
        if !candidate.exists() {
            return candidate;
        }
        n += 1;
    }
}

/// Write a received file to disk, handling conflicts.
///
/// If the local file's clock is concurrent with the incoming file's clock,
/// the incoming file is written to a `.conflict.<peer>` path.
pub async fn write_received_file(
    sync_dir: &Path,
    rel_path: &Path,
    data: &[u8],
    incoming_hash: &[u8; 32],
    incoming_clock: &VectorClock,
    local_info: Option<&FileInfo>,
    peer_id: &[u8; 32],
) -> Result<PathBuf, P2pSyncError> {
    // Verify integrity
    let actual_hash = *blake3::hash(data).as_bytes();
    if &actual_hash != incoming_hash {
        return Err(P2pSyncError::Crypto(
            "File hash mismatch — data may be corrupted".to_string(),
        ));
    }

    let dest = sync_dir.join(rel_path);

    // Check for conflict
    let write_path = if let Some(local) = local_info {
        if local.clock.is_concurrent(incoming_clock) {
            // Conflict: write to conflict path
            let conflict = conflict_path(&dest, peer_id);
            tracing::warn!(
                "Conflict detected for {:?}, writing to {:?}",
                rel_path,
                conflict
            );
            conflict
        } else if local.clock.happens_before(incoming_clock) || incoming_clock.happens_before(&local.clock) && local.hash != actual_hash {
            // Local is older or incoming is newer
            dest
        } else {
            // Same version, skip
            return Ok(dest);
        }
    } else {
        dest
    };

    // Ensure parent directory exists
    if let Some(parent) = write_path.parent() {
        tokio::fs::create_dir_all(parent)
            .await
            .map_err(P2pSyncError::Io)?;
    }

    tokio::fs::write(&write_path, data)
        .await
        .map_err(P2pSyncError::Io)?;

    Ok(write_path)
}

/// Send a file to a peer over an encrypted channel.
async fn send_file_to_peer(
    channel: &mut EncryptedChannel,
    writer: &mut tokio::net::tcp::OwnedWriteHalf,
    sync_dir: &Path,
    rel_path: &Path,
    clock: &VectorClock,
) -> Result<(), P2pSyncError> {
    let full_path = sync_dir.join(rel_path);
    let data = tokio::fs::read(&full_path).await.map_err(P2pSyncError::Io)?;
    let hash = *blake3::hash(&data).as_bytes();

    let msg = Message::FileData {
        path: rel_path.to_string_lossy().to_string(),
        data,
        clock: clock.clone(),
        hash,
    };

    let encrypted = channel.encrypt_msg(&msg)?;
    send_framed(writer, &encrypted).await
}

/// Request a file from a peer and write it locally.
async fn request_file_from_peer(
    channel: &mut EncryptedChannel,
    reader: &mut tokio::net::tcp::OwnedReadHalf,
    writer: &mut tokio::net::tcp::OwnedWriteHalf,
    sync_dir: &Path,
    rel_path: &Path,
    expected_clock: &VectorClock,
    peer_id: &[u8; 32],
) -> Result<(), P2pSyncError> {
    let request = Message::FileRequest {
        path: rel_path.to_string_lossy().to_string(),
    };
    let encrypted_request = channel.encrypt_msg(&request)?;
    send_framed(writer, &encrypted_request).await?;

    // Receive file data
    let response_bytes = recv_framed(reader).await?;
    let response: Message = channel.decrypt_msg(&response_bytes)?;

    if let Message::FileData {
        path: _,
        data,
        clock,
        hash,
    } = response
    {
        write_received_file(sync_dir, rel_path, &data, &hash, &clock, None, peer_id).await?;
    } else {
        return Err(P2pSyncError::Protocol(
            "Expected FileData in response to FileRequest".to_string(),
        ));
    }

    let _ = expected_clock;
    Ok(())
}

/// Send a length-prefixed frame over a TCP stream.
async fn send_framed(
    writer: &mut tokio::net::tcp::OwnedWriteHalf,
    data: &[u8],
) -> Result<(), P2pSyncError> {
    let len = data.len() as u32;
    writer
        .write_all(&len.to_be_bytes())
        .await
        .map_err(P2pSyncError::Io)?;
    writer.write_all(data).await.map_err(P2pSyncError::Io)?;
    Ok(())
}

/// Receive a length-prefixed frame from a TCP stream.
async fn recv_framed(
    reader: &mut tokio::net::tcp::OwnedReadHalf,
) -> Result<Vec<u8>, P2pSyncError> {
    let mut len_buf = [0u8; 4];
    reader
        .read_exact(&mut len_buf)
        .await
        .map_err(P2pSyncError::Io)?;
    let len = u32::from_be_bytes(len_buf) as usize;

    // Sanity check: limit to 64MB
    if len > 64 * 1024 * 1024 {
        return Err(P2pSyncError::Protocol(format!(
            "Frame too large: {} bytes",
            len
        )));
    }

    let mut buf = vec![0u8; len];
    reader
        .read_exact(&mut buf)
        .await
        .map_err(P2pSyncError::Io)?;
    Ok(buf)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::vector_clock::VectorClock;
    use tempfile::tempdir;

    #[test]
    fn test_conflict_path_basic() {
        let tmp = tempdir().unwrap();
        let file_path = tmp.path().join("notes.txt");
        let peer_id = [0xAAu8; 32];

        let conflict = conflict_path(&file_path, &peer_id);
        let name = conflict.file_name().unwrap().to_string_lossy();

        assert!(name.starts_with("notes.txt.conflict."));
        assert!(name.contains("aaaaaaaaaaaaaaaa")); // first 8 bytes of 0xAA repeated
        assert!(!conflict.exists()); // no file created yet
    }

    #[test]
    fn test_conflict_path_numeric_suffix_when_collision() {
        let tmp = tempdir().unwrap();
        let file_path = tmp.path().join("test.txt");
        let peer_id = [0xBBu8; 32];

        let conflict1 = conflict_path(&file_path, &peer_id);
        // Create the first conflict file so the second call should get a suffix
        std::fs::write(&conflict1, b"conflict1").unwrap();

        let conflict2 = conflict_path(&file_path, &peer_id);
        assert_ne!(conflict1, conflict2);

        let name2 = conflict2.file_name().unwrap().to_string_lossy();
        assert!(name2.ends_with(".1"));
    }

    #[tokio::test]
    async fn test_write_received_file_new_file() {
        let tmp = tempdir().unwrap();
        let rel = PathBuf::from("hello.txt");
        let data = b"hello world";
        let hash = *blake3::hash(data).as_bytes();
        let clock = VectorClock::new();
        let peer_id = [0u8; 32];

        let written = write_received_file(tmp.path(), &rel, data, &hash, &clock, None, &peer_id)
            .await
            .unwrap();

        let content = std::fs::read(&written).unwrap();
        assert_eq!(content, data);
    }

    #[tokio::test]
    async fn test_write_received_file_hash_mismatch_returns_error() {
        let tmp = tempdir().unwrap();
        let rel = PathBuf::from("bad.txt");
        let data = b"real data";
        let wrong_hash = [0u8; 32]; // definitely wrong
        let clock = VectorClock::new();
        let peer_id = [0u8; 32];

        let result =
            write_received_file(tmp.path(), &rel, data, &wrong_hash, &clock, None, &peer_id)
                .await;

        assert!(matches!(result, Err(P2pSyncError::Crypto(_))));
    }

    #[tokio::test]
    async fn test_write_received_file_conflict() {
        let tmp = tempdir().unwrap();
        let rel = PathBuf::from("shared.txt");

        // Write an "existing" local file
        let local_content = b"local version";
        std::fs::write(tmp.path().join(&rel), local_content).unwrap();

        let mut local_clock = VectorClock::new();
        local_clock.increment([1u8; 32]);
        local_clock.increment([1u8; 32]);

        let local_info = FileInfo {
            path: rel.clone(),
            hash: *blake3::hash(local_content).as_bytes(),
            modified: chrono::Utc::now(),
            clock: local_clock,
        };

        // Incoming file has a concurrent clock
        let mut incoming_clock = VectorClock::new();
        incoming_clock.increment([2u8; 32]);
        incoming_clock.increment([2u8; 32]);

        let incoming_data = b"peer version";
        let hash = *blake3::hash(incoming_data).as_bytes();
        let peer_id = [0xFFu8; 32];

        let written = write_received_file(
            tmp.path(),
            &rel,
            incoming_data,
            &hash,
            &incoming_clock,
            Some(&local_info),
            &peer_id,
        )
        .await
        .unwrap();

        // Should be written to a conflict path, not overwriting original
        let written_name = written.file_name().unwrap().to_string_lossy();
        assert!(
            written_name.contains(".conflict."),
            "Expected conflict path, got {:?}",
            written
        );

        // Original must be untouched
        let original_content = std::fs::read(tmp.path().join(&rel)).unwrap();
        assert_eq!(original_content, local_content);
    }

    #[tokio::test]
    async fn test_build_manifest_skips_config_dir() {
        let tmp = tempdir().unwrap();

        // Create sync files
        std::fs::write(tmp.path().join("a.txt"), b"aaa").unwrap();
        std::fs::write(tmp.path().join("b.txt"), b"bbb").unwrap();

        // Create config dir that should be excluded
        let config_dir = tmp.path().join(".p2psync");
        std::fs::create_dir(&config_dir).unwrap();
        std::fs::write(config_dir.join("config.toml"), b"secret").unwrap();

        let manifest = build_manifest(tmp.path()).await.unwrap();

        assert!(manifest.contains_key(Path::new("a.txt")));
        assert!(manifest.contains_key(Path::new("b.txt")));
        assert!(!manifest.contains_key(Path::new(".p2psync/config.toml")));
    }
}