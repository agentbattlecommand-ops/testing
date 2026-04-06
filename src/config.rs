//! Configuration loading, initialization, and persistence.

use crate::error::P2pSyncError;
use rand::RngCore;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

/// The subdirectory name within the sync root that holds config state.
pub const CONFIG_SUBDIR: &str = ".p2psync";
/// The config filename within the config subdirectory.
pub const CONFIG_FILE: &str = "config.toml";

/// Persistent configuration for a p2psync instance.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Config {
    /// Pre-shared key used during initial X25519 key exchange (32 bytes).
    pub psk: [u8; 32],
    /// Our X25519 static secret key bytes (32 bytes).
    pub secret_key_bytes: [u8; 32],
    /// Our X25519 public key bytes (32 bytes).
    pub public_key_bytes: [u8; 32],
    /// The absolute path of the directory being synced.
    pub sync_dir: PathBuf,
    /// TCP port for sync transfers.
    pub tcp_port: u16,
}

impl Config {
    /// Load a `Config` from a TOML file at `path`.
    ///
    /// # Errors
    /// Returns `P2pSyncError::Io` if the file cannot be read, or
    /// `P2pSyncError::Config` if the file is not valid TOML.
    pub fn load(path: &Path) -> Result<Config, P2pSyncError> {
        let content = std::fs::read_to_string(path).map_err(|e| {
            P2pSyncError::Config(format!("Failed to read config at {:?}: {e}", path))
        })?;
        let config: Config = toml::from_str(&content)
            .map_err(|e| P2pSyncError::Config(format!("Failed to parse config: {e}")))?;
        Ok(config)
    }

    /// Initialize a new config in `dir`, creating `<dir>/.p2psync/config.toml`.
    ///
    /// Generates a fresh PSK and X25519 keypair.  If the config file already
    /// exists, returns `Err(P2pSyncError::Config)`.
    ///
    /// # Errors
    /// Returns `P2pSyncError::Config` if already initialized, or
    /// `P2pSyncError::Io` on filesystem failure.
    pub fn initialize(dir: &Path) -> Result<Config, P2pSyncError> {
        let config_dir = dir.join(CONFIG_SUBDIR);
        let config_path = config_dir.join(CONFIG_FILE);

        if config_path.exists() {
            return Err(P2pSyncError::Config(
                "Already initialized — config file exists".to_string(),
            ));
        }

        std::fs::create_dir_all(&config_dir)?;

        // Generate random PSK
        let mut psk = [0u8; 32];
        rand::thread_rng().fill_bytes(&mut psk);

        // Generate X25519 keypair
        let (secret, public) = crate::crypto::generate_keypair();
        let secret_key_bytes = secret.to_bytes();
        let public_key_bytes = *public.as_bytes();

        let sync_dir = dir
            .canonicalize()
            .unwrap_or_else(|_| dir.to_path_buf());

        let config = Config {
            psk,
            secret_key_bytes,
            public_key_bytes,
            sync_dir,
            tcp_port: 57892,
        };

        config.save(&config_path)?;
        Ok(config)
    }

    /// Serialize and write this config to `path` as TOML.
    ///
    /// # Errors
    /// Returns `P2pSyncError::Config` on serialization failure, or
    /// `P2pSyncError::Io` on write failure.
    pub fn save(&self, path: &Path) -> Result<(), P2pSyncError> {
        let content = toml::to_string_pretty(self)
            .map_err(|e| P2pSyncError::Config(format!("Failed to serialize config: {e}")))?;
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::write(path, content)?;
        Ok(())
    }

    /// Returns the path to the config file within the given sync directory.
    pub fn config_path(sync_dir: &Path) -> PathBuf {
        sync_dir.join(CONFIG_SUBDIR).join(CONFIG_FILE)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn test_config_initialize_creates_directory_and_file() {
        let tmp = tempdir().unwrap();
        let config = Config::initialize(tmp.path()).expect("initialize should succeed");

        let config_path = tmp.path().join(CONFIG_SUBDIR).join(CONFIG_FILE);
        assert!(config_path.exists(), "config file must exist");

        // PSK must not be all zeros
        assert_ne!(config.psk, [0u8; 32], "PSK must be random (non-zero)");
        // Public key must be 32 bytes (it always is by type, but check content)
        assert_eq!(config.public_key_bytes.len(), 32);
    }

    #[test]
    fn test_config_save_and_load_roundtrip() {
        let tmp = tempdir().unwrap();
        let config = Config::initialize(tmp.path()).expect("initialize");
        let config_path = tmp.path().join(CONFIG_SUBDIR).join(CONFIG_FILE);

        config.save(&config_path).expect("save");
        let loaded = Config::load(&config_path).expect("load");

        assert_eq!(config.psk, loaded.psk);
        assert_eq!(config.public_key_bytes, loaded.public_key_bytes);
        assert_eq!(config.sync_dir, loaded.sync_dir);
    }

    #[test]
    fn test_config_load_nonexistent_file_returns_error() {
        let result = Config::load(Path::new("/tmp/nonexistent_29384712/config.toml"));
        assert!(result.is_err());
        match result {
            Err(P2pSyncError::Config(_)) | Err(P2pSyncError::Io(_)) => {}
            other => panic!("Expected Config or Io error, got: {:?}", other),
        }
    }

    #[test]
    fn test_config_load_corrupt_file_returns_error() {
        let tmp = tempdir().unwrap();
        let path = tmp.path().join("bad_config.toml");
        std::fs::write(&path, b"not valid toml {{{{").unwrap();

        let result = Config::load(&path);
        assert!(result.is_err());
        match result {
            Err(P2pSyncError::Config(_)) | Err(P2pSyncError::Serialization(_)) => {}
            other => panic!("Expected Config or Serialization error, got: {:?}", other),
        }
    }

    #[test]
    fn test_config_initialize_already_initialized_returns_error_or_idempotent() {
        let tmp = tempdir().unwrap();
        let config1 = Config::initialize(tmp.path()).expect("first init");

        let result2 = Config::initialize(tmp.path());
        match result2 {
            Err(P2pSyncError::Config(_)) => {
                // Good: rejected second initialization
            }
            Ok(config2) => {
                // Idempotent: keys must match
                assert_eq!(config1.psk, config2.psk, "PSK must not change");
                assert_eq!(
                    config1.public_key_bytes, config2.public_key_bytes,
                    "Public key must not change"
                );
            }
            Err(e) => panic!("Unexpected error: {:?}", e),
        }
    }
}