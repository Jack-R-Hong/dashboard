use crate::crypto::e2e;
use crate::crypto::keys::{derive_shared_secret, E2ePrivateKey, E2ePublicKey};

pub fn encrypt_notification(
    content: &[u8],
    recipient_pubkey: &E2ePublicKey,
    my_privkey: &E2ePrivateKey,
) -> Result<Vec<u8>, e2e::E2eError> {
    let shared = derive_shared_secret(my_privkey, recipient_pubkey);
    e2e::encrypt(content, &shared)
}

pub fn decrypt_notification(
    combined: &[u8],
    sender_pubkey: &E2ePublicKey,
    my_privkey: &E2ePrivateKey,
) -> Result<Vec<u8>, e2e::E2eError> {
    let shared = derive_shared_secret(my_privkey, sender_pubkey);
    e2e::decrypt(combined, &shared)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::crypto::keys;

    #[test]
    fn notification_encryption_roundtrip() {
        let (server_priv, server_pub) = keys::generate_keypair();
        let (browser_priv, browser_pub) = keys::generate_keypair();

        let content = b"Your BTC balance: $42,069.00";

        let encrypted = encrypt_notification(content, &browser_pub, &server_priv).unwrap();
        let decrypted = decrypt_notification(&encrypted, &server_pub, &browser_priv).unwrap();

        assert_eq!(&decrypted, content);
    }

    #[test]
    fn wrong_recipient_fails() {
        let (server_priv, _server_pub) = keys::generate_keypair();
        let (_browser_priv, browser_pub) = keys::generate_keypair();
        let (wrong_priv, _wrong_pub) = keys::generate_keypair();

        let content = b"secret data";
        let encrypted = encrypt_notification(content, &browser_pub, &server_priv).unwrap();

        let (_, server_pub) = keys::generate_keypair();
        let result = decrypt_notification(&encrypted, &server_pub, &wrong_priv);
        assert!(result.is_err());
    }
}
