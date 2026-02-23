use chacha20poly1305::{
    aead::{Aead, AeadCore, KeyInit, OsRng},
    XChaCha20Poly1305, XNonce,
};
use zeroize::Zeroize;

use super::keys::E2eSharedSecret;

pub const NONCE_SIZE: usize = 24;

#[derive(Debug, thiserror::Error)]
pub enum E2eError {
    #[error("Encryption failed")]
    EncryptionFailed,
    #[error("Decryption failed")]
    DecryptionFailed,
    #[error("Invalid nonce length")]
    InvalidNonce,
    #[error("Payload too short")]
    PayloadTooShort,
}

pub fn encrypt(plaintext: &[u8], shared_secret: &E2eSharedSecret) -> Result<Vec<u8>, E2eError> {
    let cipher = XChaCha20Poly1305::new(shared_secret.as_bytes().into());

    let nonce = XChaCha20Poly1305::generate_nonce(&mut OsRng);
    let ciphertext = cipher
        .encrypt(&nonce, plaintext)
        .map_err(|_| E2eError::EncryptionFailed)?;

    let mut combined = Vec::with_capacity(NONCE_SIZE + ciphertext.len());
    combined.extend_from_slice(&nonce);
    combined.extend_from_slice(&ciphertext);

    Ok(combined)
}

pub fn decrypt(combined: &[u8], shared_secret: &E2eSharedSecret) -> Result<Vec<u8>, E2eError> {
    if combined.len() < NONCE_SIZE + 16 {
        return Err(E2eError::PayloadTooShort);
    }

    let (nonce_bytes, ciphertext) = combined.split_at(NONCE_SIZE);
    let nonce = XNonce::from_slice(nonce_bytes);

    let cipher = XChaCha20Poly1305::new(shared_secret.as_bytes().into());
    let plaintext = cipher
        .decrypt(nonce, ciphertext)
        .map_err(|_| E2eError::DecryptionFailed)?;

    Ok(plaintext)
}

pub fn zeroize_vec(mut data: Vec<u8>) {
    data.zeroize();
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::crypto::keys;

    fn make_shared_secret() -> E2eSharedSecret {
        let (alice_priv, alice_pub) = keys::generate_keypair();
        let (bob_priv, bob_pub) = keys::generate_keypair();
        keys::derive_shared_secret(&alice_priv, &bob_pub)
    }

    fn make_matching_secrets() -> (E2eSharedSecret, E2eSharedSecret) {
        let (alice_priv, alice_pub) = keys::generate_keypair();
        let (bob_priv, bob_pub) = keys::generate_keypair();
        let s1 = keys::derive_shared_secret(&alice_priv, &bob_pub);
        let s2 = keys::derive_shared_secret(&bob_priv, &alice_pub);
        (s1, s2)
    }

    #[test]
    fn roundtrip_encryption_decryption() {
        let (enc_secret, dec_secret) = make_matching_secrets();
        let plaintext = b"Your BTC balance: $42,069.00";

        let combined = encrypt(plaintext, &enc_secret).unwrap();
        let decrypted = decrypt(&combined, &dec_secret).unwrap();

        assert_eq!(&decrypted, plaintext);
    }

    #[test]
    fn ciphertext_differs_from_plaintext() {
        let secret = make_shared_secret();
        let plaintext = b"sensitive data here";

        let combined = encrypt(plaintext, &secret).unwrap();
        let ciphertext = &combined[NONCE_SIZE..];

        assert_ne!(ciphertext, plaintext);
    }

    #[test]
    fn wrong_key_fails_decryption() {
        let secret1 = make_shared_secret();
        let secret2 = make_shared_secret();
        let plaintext = b"top secret";

        let combined = encrypt(plaintext, &secret1).unwrap();
        let result = decrypt(&combined, &secret2);

        assert!(result.is_err());
    }

    #[test]
    fn tampered_ciphertext_fails() {
        let (enc_secret, dec_secret) = make_matching_secrets();
        let plaintext = b"important data";

        let mut combined = encrypt(plaintext, &enc_secret).unwrap();
        let last = combined.len() - 1;
        combined[last] ^= 0xFF;

        let result = decrypt(&combined, &dec_secret);
        assert!(result.is_err());
    }

    #[test]
    fn nonce_is_24_bytes() {
        let secret = make_shared_secret();
        let combined = encrypt(b"test", &secret).unwrap();
        assert!(combined.len() >= NONCE_SIZE);
    }

    #[test]
    fn nonce_uniqueness() {
        let secret = make_shared_secret();
        let plaintext = b"test message";

        let mut nonces = std::collections::HashSet::new();
        for _ in 0..100 {
            let combined = encrypt(plaintext, &secret).unwrap();
            let nonce: [u8; NONCE_SIZE] = combined[..NONCE_SIZE].try_into().unwrap();
            assert!(nonces.insert(nonce), "Duplicate nonce detected");
        }
    }

    #[test]
    fn payload_too_short_rejected() {
        let secret = make_shared_secret();
        let short_payload = vec![0u8; NONCE_SIZE + 10];
        assert!(decrypt(&short_payload, &secret).is_err());
    }

    #[test]
    fn empty_plaintext_roundtrips() {
        let (enc_secret, dec_secret) = make_matching_secrets();
        let plaintext = b"";

        let combined = encrypt(plaintext, &enc_secret).unwrap();
        let decrypted = decrypt(&combined, &dec_secret).unwrap();
        assert_eq!(&decrypted, plaintext);
    }
}
