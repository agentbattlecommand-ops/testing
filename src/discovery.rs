//! UDP broadcast-based peer discovery on port 57891.

use crate::config::Config;
use crate::error::P2pSyncError;
use crate::protocol::Message;
use crate::types::{peer_id_from_public_key, Peer};
use socket2::{Domain, Protocol, Socket, Type};
use std::net::{IpAddr, Ipv4Addr, SocketAddr, SocketAddrV4};
use std::sync::Arc;
use std::time::Duration;
use tokio::net::UdpSocket;

/// UDP port used for LAN discovery broadcasts.
pub const DISCOVERY_PORT: u16 = 57891;
/// How often to send discovery announcements.
pub const ANNOUNCE_INTERVAL: Duration = Duration::from_secs(2);
/// How long to wait for a UDP response.
pub const RECV_TIMEOUT: Duration = Duration::from_secs(5);

/// Run the full discovery loop: broadcast announcements and listen for peers.
///
/// This function runs indefinitely until cancelled.
pub async fn run_discovery(config: Arc<Config>) -> Result<(), P2pSyncError> {
    let sock = create_broadcast_socket().await?;
    let sock = Arc::new(sock);

    let peer_id = peer_id_from_public_key(&config.public_key_bytes);

    let announce_msg = Message::DiscoveryAnnounce {
        peer_id,
        public_key_bytes: config.public_key_bytes,
        tcp_port: config.tcp_port,
    };

    let announce_bytes = postcard::to_allocvec(&announce_msg)
        .map_err(|e| P2pSyncError::Serialization(e.to_string()))?;

    let send_sock = sock.clone();
    let send_bytes = announce_bytes.clone();

    // Announcement task
    let announce_task = tokio::spawn(async move {
        let broadcast_addr = SocketAddr::new(
            IpAddr::V4(Ipv4Addr::BROADCAST),
            DISCOVERY_PORT,
        );
        loop {
            if let Err(e) = send_sock.send_to(&send_bytes, broadcast_addr).await {
                tracing::warn!("Discovery announce failed: {}", e);
            }
            tokio::time::sleep(ANNOUNCE_INTERVAL).await;
        }
    });

    // Listen task
    let listen_sock = sock.clone();
    let listen_task = tokio::spawn(async move {
        let mut buf = vec![0u8; 65535];
        loop {
            match listen_sock.recv_from(&mut buf).await {
                Ok((len, src)) => {
                    match postcard::from_bytes::<Message>(&buf[..len]) {
                        Ok(Message::DiscoveryAnnounce {
                            peer_id,
                            public_key_bytes,
                            tcp_port,
                        }) => {
                            tracing::info!(
                                "Discovered peer {:?} at {}:{}",
                                peer_id,
                                src.ip(),
                                tcp_port
                            );
                            let peer = Peer {
                                id: peer_id,
                                public_key_bytes,
                                addr: src.ip(),
                                tcp_port,
                            };
                            // In a real implementation, this would be sent to a channel
                            let _ = peer;
                        }
                        Ok(_) => {} // Ignore non-announce messages on discovery port
                        Err(e) => {
                            tracing::debug!("Malformed discovery packet from {}: {}", src, e);
                        }
                    }
                }
                Err(e) => {
                    tracing::warn!("Discovery recv error: {}", e);
                    tokio::time::sleep(Duration::from_millis(100)).await;
                }
            }
        }
    });

    tokio::select! {
        _ = announce_task => {},
        _ = listen_task => {},
    }

    Ok(())
}

/// Attempt to discover a peer at a known address (one-shot for sync subcommand).
pub async fn discover_peer_at(
    addr: SocketAddr,
    config: &Config,
) -> Result<Option<Peer>, P2pSyncError> {
    let sock = create_broadcast_socket().await?;
    let peer_id = peer_id_from_public_key(&config.public_key_bytes);

    let announce = Message::DiscoveryAnnounce {
        peer_id,
        public_key_bytes: config.public_key_bytes,
        tcp_port: config.tcp_port,
    };

    let bytes = postcard::to_allocvec(&announce)
        .map_err(|e| P2pSyncError::Serialization(e.to_string()))?;
    sock.send_to(&bytes, addr).await?;

    let mut buf = vec![0u8; 65535];
    sock.set_broadcast(true)?;

    // Wait briefly for a response
    match tokio::time::timeout(Duration::from_secs(3), sock.recv_from(&mut buf)).await {
        Ok(Ok((len, src))) => {
            if let Ok(Message::DiscoveryAnnounce {
                peer_id,
                public_key_bytes,
                tcp_port,
            }) = postcard::from_bytes(&buf[..len])
            {
                return Ok(Some(Peer {
                    id: peer_id,
                    public_key_bytes,
                    addr: src.ip(),
                    tcp_port,
                }));
            }
        }
        _ => {}
    }

    Ok(None)
}

/// Create a UDP socket configured for broadcast.
async fn create_broadcast_socket() -> Result<UdpSocket, P2pSyncError> {
    // Use socket2 to set SO_BROADCAST and SO_REUSEADDR before binding
    let socket = Socket::new(Domain::IPV4, Type::DGRAM, Some(Protocol::UDP))
        .map_err(P2pSyncError::Io)?;

    socket.set_reuse_address(true).map_err(P2pSyncError::Io)?;
    socket.set_broadcast(true).map_err(P2pSyncError::Io)?;
    socket.set_nonblocking(true).map_err(P2pSyncError::Io)?;

    let addr = SocketAddrV4::new(Ipv4Addr::UNSPECIFIED, DISCOVERY_PORT);
    socket
        .bind(&addr.into())
        .map_err(P2pSyncError::Io)?;

    let std_socket: std::net::UdpSocket = socket.into();
    let tokio_socket = UdpSocket::from_std(std_socket)
        .map_err(P2pSyncError::Io)?;

    Ok(tokio_socket)
}