//! Cryptographic primitives: X25519 key exchange, HKDF session key derivation,
//! and ChaCha20Poly1305 AEAD encryption/decryption.

use crate::error::P2pSyncError;
use chacha20poly1305::{
    aead::{Aead, KeyInit},
    ChaCha20Poly1305, Nonce,
};
use hkdf::Hkdf;
use rand::rngs::OsRng;
use serde::{de::DeserializeOwned, Serialize};
use sha2::Sha256;
use x25519_dalek::{PublicKey, StaticSecret};

/// Generate a fresh X25519 keypair using the OS random number generator.
///
/// Returns `(static_secret, public_key)`.
pub fn generate_keypair() -> (StaticSecret, PublicKey) {
    let secret = StaticSecret::random_from_rng(OsRng);
    let public = PublicKey::from(&secret);
    (secret, public)
}

/// Derive a symmetric 32-byte session key from an X25519 DH exchange and a PSK.
///
/// Uses HKDF-SHA256 with the DH output as IKM and the PSK as salt.
/// This is symmetric: `derive_session_key(s1, p2, psk) == derive_session_key(s2, p1, psk)`.
pub fn derive_session_key(
    our_secret: &StaticSecret,
    their_public: &PublicKey,
    psk: &[u8; 32],
) -> [u8; 32] {
    let dh_output = our_secret.diffie_hellman(their_public);
    let hk = Hkdf::<Sha256>::new(Some(psk.as_ref()), dh_output.as_bytes());
    let mut okm = [0u8; 32];
    hk.expand(b"p2psync session key v1", &mut okm)
        .expect("HKDF expand cannot fail for 32-byte output");
    okm
}

/// An encrypted channel using ChaCha20Poly1305 with a monotonically incrementing nonce.
///
/// Messages are serialized with `postcard` before encryption, and deserialized
/// after decryption. The nonce is 12 bytes; the lower 8 bytes hold a `u64` counter.
pub struct EncryptedChannel {
    cipher: ChaCha20Poly1305,
    nonce_counter: u64,
}

impl EncryptedChannel {
    /// Create a new `EncryptedChannel` from a 32-byte session key.
    pub fn new(session_key: &[u8; 32]) -> Result<Self, P2pSyncError> {
        let cipher = ChaCha20Poly1305::new_from_slice(session_key)
            .map_err(|e| P2pSyncError::Crypto(format!("Failed to create cipher: {e}")))?;
        Ok(Self {
            cipher,
            nonce_counter: 0,
        })
    }

    /// Build a 12-byte nonce from the current counter value.
    fn build_nonce(&self) -> Nonce {
        let mut nonce_bytes = [0u8; 12];
        nonce_bytes[4..12].copy_from_slice(&self.nonce_counter.to_le_bytes());
        Nonce::from(nonce_bytes)
    }

    /// Serialize `msg` with postcard, encrypt it, and return the ciphertext.
    ///
    /// The nonce counter is incremented on every call so repeated encryptions
    /// of the same plaintext produce different ciphertexts.
    pub fn encrypt_msg(&mut self, msg: &impl Serialize) -> Result<Vec<u8>, P2pSyncError> {
        let plaintext = postcard::to_allocvec(msg)
            .map_err(|e| P2pSyncError::Serialization(format!("postcard serialize: {e}")))?;

        let nonce = self.build_nonce();
        let ciphertext = self
            .cipher
            .encrypt(&nonce, plaintext.as_ref())
            .map_err(|e| P2pSyncError::Crypto(format!("Encryption failed: {e}")))?;

        self.nonce_counter += 1;
        Ok(ciphertext)
    }

    /// Decrypt `ciphertext` and deserialize the result as type `T`.
    ///
    /// The nonce counter must be in sync with the sender's counter.
    pub fn decrypt_msg<T: DeserializeOwned>(&mut self, ciphertext: &[u8]) -> Result<T, P2pSyncError> {
        let nonce = self.build_nonce();
        let plaintext = self
            .cipher
            .decrypt(&nonce, ciphertext)
            .map_err(|e| P2pSyncError::Crypto(format!("Decryption failed: {e}")))?;

        let value = postcard::from_bytes::<T>(&plaintext)
            .map_err(|e| P2pSyncError::Serialization(format!("postcard deserialize: {e}")))?;

        self.nonce_counter += 1;
        Ok(value)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde::{Deserialize, Serialize};

    #[test]
    fn test_generate_keypair_returns_valid_pair() {
        let (_s1, pub1) = generate_keypair();
        let (_s2, pub2) = generate_keypair();

        // Public keys must differ
        assert_ne!(pub1.as_bytes(), pub2.as_bytes());
        // Neither is all zeros
        assert_ne!(pub1.as_bytes(), &[0u8; 32]);
        assert_ne!(pub2.as_bytes(), &[0u8; 32]);
        // Both are 32 bytes
        assert_eq!(pub1.as_bytes().len(), 32);
        assert_eq!(pub2.as_bytes().len(), 32);
    }

    #[test]
    fn test_derive_session_key_deterministic() {
        let (s1, p1) = generate_keypair();
        let (s2, p2) = generate_keypair();
        let psk = [0xABu8; 32];

        let key_a = derive_session_key(&s1, &p2, &psk);
        let key_b = derive_session_key(&s2, &p1, &psk);

        assert_eq!(key_a, key_b, "DH is symmetric: both sides must derive the same key");
    }

    #[test]
    fn test_derive_session_key_different_psk_yields_different_key() {
        let (s1, _p1) = generate_keypair();
        let (_s2, p2) = generate_keypair();
        let psk1 = [0x01u8; 32];
        let psk2 = [0x02u8; 32];

        let key1 = derive_session_key(&s1, &p2, &psk1);
        let key2 = derive_session_key(&s1, &p2, &psk2);

        assert_ne!(key1, key2);
    }

    #[test]
    fn test_encrypted_channel_roundtrip_simple_string() {
        let (s1, p1) = generate_keypair();
        let (s2, p2) = generate_keypair();
        let psk = [0xCDu8; 32];

        let session_key = derive_session_key(&s1, &p2, &psk);
        // Verify symmetric
        assert_eq!(session_key, derive_session_key(&s2, &p1, &psk));

        let mut sender = EncryptedChannel::new(&session_key).unwrap();
        let mut receiver = EncryptedChannel::new(&session_key).unwrap();

        let original = "hello world".to_string();
        let ciphertext = sender.encrypt_msg(&original).unwrap();
        let decrypted: String = receiver.decrypt_msg(&ciphertext).unwrap();

        assert_eq!(decrypted, original);
    }

    #[test]
    fn test_encrypted_channel_roundtrip_complex_struct() {
        #[derive(Serialize, Deserialize, PartialEq, Debug)]
        struct TestPayload {
            id: u64,
            data: Vec<u8>,
        }

        let (s1, p2_pub) = generate_keypair();
        let psk = [0x55u8; 32];
        // Use ephemeral second keypair
        let (s2, p1_pub) = generate_keypair();
        let _ = (p1_pub, p2_pub); // suppress warnings

        let session_key = derive_session_key(&s1, &PublicKey::from(&s2), &psk);

        let mut sender = EncryptedChannel::new(&session_key).unwrap();
        let mut receiver = EncryptedChannel::new(&session_key).unwrap();

        let payload = TestPayload {
            id: 42,
            data: vec![1, 2, 3, 4, 5],
        };

        let ciphertext = sender.encrypt_msg(&payload).unwrap();
        let result: TestPayload = receiver.decrypt_msg(&ciphertext).unwrap();

        assert_eq!(result, payload);
    }

    #[test]
    fn test_encrypted_channel_tampered_ciphertext_fails() {
        let (s1, p2_pub) = generate_keypair();
        let psk = [0x77u8; 32];
        let session_key = derive_session_key(&s1, &p2_pub, &psk);

        let mut sender = EncryptedChannel::new(&session_key).unwrap();
        let mut receiver = EncryptedChannel::new(&session_key).unwrap();

        let mut ciphertext = sender.encrypt_msg(&"tamper me".to_string()).unwrap();

        // Flip a bit in the middle
        let mid = ciphertext.len() / 2;
        ciphertext[mid] ^= 0xFF;

        let result = receiver.decrypt_msg::<String>(&ciphertext);
        assert!(matches!(result, Err(P2pSyncError::Crypto(_))));
    }

    #[test]
    fn test_encrypted_channel_wrong_key_fails() {
        let (s1, p2_pub) = generate_keypair();
        let psk_a = [0xAAu8; 32];
        let psk_b = [0xBBu8; 32];

        let key_a = derive_session_key(&s1, &p2_pub, &psk_a);
        let key_b = derive_session_key(&s1, &p2_pub, &psk_b);

        let mut sender = EncryptedChannel::new(&key_a).unwrap();
        let mut receiver = EncryptedChannel::new(&key_b).unwrap();

        let ciphertext = sender.encrypt_msg(&"secret".to_string()).unwrap();
        let result = receiver.decrypt_msg::<String>(&ciphertext);

        assert!(matches!(result, Err(P2pSyncError::Crypto(_))));
    }

    #[test]
    fn test_encrypted_channel_multiple_messages_distinct_ciphertexts() {
        let (s1, p2_pub) = generate_keypair();
        let psk = [0x11u8; 32];
        let session_key = derive_session_key(&s1, &p2_pub, &psk);

        let mut sender = EncryptedChannel::new(&session_key).unwrap();

        let ct1 = sender.encrypt_msg(&"repeat".to_string()).unwrap();
        let ct2 = sender.encrypt_msg(&"repeat".to_string()).unwrap();

        assert_ne!(ct1, ct2, "Nonce must be incremented between calls");
    }

    #[test]
    fn test_encrypted_channel_empty_payload() {
        let (s1, p2_pub) = generate_keypair();
        let psk = [0x22u8; 32];
        let session_key = derive_session_key(&s1, &p2_pub, &psk);

        let mut sender = EncryptedChannel::new(&session_key).unwrap();
        let mut receiver = EncryptedChannel::new(&session_key).unwrap();

        let empty: Vec<u8> = Vec::new();
        let ciphertext = sender.encrypt_msg(&empty).unwrap();
        let result: Vec<u8> = receiver.decrypt_msg(&ciphertext).unwrap();

        assert_eq!(result, empty);
    }
}