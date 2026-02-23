use rand::rngs::OsRng;
use x25519_dalek::{PublicKey, SharedSecret, StaticSecret};
use zeroize::ZeroizeOnDrop;

#[derive(ZeroizeOnDrop)]
pub struct E2ePrivateKey {
    secret: StaticSecret,
}

pub struct E2ePublicKey {
    key: PublicKey,
}

impl E2ePrivateKey {
    pub fn generate() -> Self {
        let secret = StaticSecret::random_from_rng(OsRng);
        Self { secret }
    }

    pub fn from_bytes(bytes: [u8; 32]) -> Self {
        Self {
            secret: StaticSecret::from(bytes),
        }
    }

    pub fn public_key(&self) -> E2ePublicKey {
        E2ePublicKey {
            key: PublicKey::from(&self.secret),
        }
    }

    pub fn diffie_hellman(&self, their_public: &E2ePublicKey) -> E2eSharedSecret {
        let shared = self.secret.diffie_hellman(&their_public.key);
        E2eSharedSecret { secret: shared }
    }

    pub fn to_bytes(&self) -> [u8; 32] {
        self.secret.to_bytes()
    }
}

impl E2ePublicKey {
    pub fn from_bytes(bytes: [u8; 32]) -> Self {
        Self {
            key: PublicKey::from(bytes),
        }
    }

    pub fn as_bytes(&self) -> &[u8; 32] {
        self.key.as_bytes()
    }
}

impl Clone for E2ePublicKey {
    fn clone(&self) -> Self {
        Self {
            key: PublicKey::from(*self.key.as_bytes()),
        }
    }
}

pub struct E2eSharedSecret {
    secret: SharedSecret,
}

impl E2eSharedSecret {
    pub fn as_bytes(&self) -> &[u8; 32] {
        self.secret.as_bytes()
    }
}

impl Drop for E2eSharedSecret {
    fn drop(&mut self) {
        let bytes = self.secret.as_bytes();
        let ptr = bytes.as_ptr() as *mut u8;
        unsafe {
            // SAFETY: zeroizing the shared secret memory on drop to prevent key material leakage
            std::ptr::write_bytes(ptr, 0, 32);
        }
    }
}

pub fn generate_keypair() -> (E2ePrivateKey, E2ePublicKey) {
    let private = E2ePrivateKey::generate();
    let public = private.public_key();
    (private, public)
}

pub fn derive_shared_secret(
    my_private: &E2ePrivateKey,
    their_public: &E2ePublicKey,
) -> E2eSharedSecret {
    my_private.diffie_hellman(their_public)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keypair_generates_valid_32_byte_keys() {
        let (private, public) = generate_keypair();
        assert_eq!(private.to_bytes().len(), 32);
        assert_eq!(public.as_bytes().len(), 32);
    }

    #[test]
    fn shared_secrets_match_on_both_sides() {
        let (alice_private, alice_public) = generate_keypair();
        let (bob_private, bob_public) = generate_keypair();

        let alice_shared = derive_shared_secret(&alice_private, &bob_public);
        let bob_shared = derive_shared_secret(&bob_private, &alice_public);

        assert_eq!(alice_shared.as_bytes(), bob_shared.as_bytes());
    }

    #[test]
    fn different_keypairs_produce_different_shared_secrets() {
        let (alice_private, _alice_public) = generate_keypair();
        let (_bob_private, bob_public) = generate_keypair();
        let (_charlie_private, charlie_public) = generate_keypair();

        let shared_ab = derive_shared_secret(&alice_private, &bob_public);
        let shared_ac = derive_shared_secret(&alice_private, &charlie_public);

        assert_ne!(shared_ab.as_bytes(), shared_ac.as_bytes());
    }

    #[test]
    fn roundtrip_private_key_bytes() {
        let private = E2ePrivateKey::generate();
        let bytes = private.to_bytes();
        let restored = E2ePrivateKey::from_bytes(bytes);

        let (_, test_public) = generate_keypair();

        let shared1 = private.diffie_hellman(&test_public);
        let shared2 = restored.diffie_hellman(&test_public);

        assert_eq!(shared1.as_bytes(), shared2.as_bytes());
    }

    #[test]
    fn roundtrip_public_key_bytes() {
        let (_, public) = generate_keypair();
        let bytes = *public.as_bytes();
        let restored = E2ePublicKey::from_bytes(bytes);
        assert_eq!(public.as_bytes(), restored.as_bytes());
    }
}
