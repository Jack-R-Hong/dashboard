use jsonwebtoken::{DecodingKey, EncodingKey, Header, TokenData, Validation};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

const ACCESS_TOKEN_EXPIRY_SECS: u64 = 3600;
const REFRESH_TOKEN_EXPIRY_SECS: u64 = 7 * 24 * 3600;

#[derive(Debug, Serialize, Deserialize)]
pub struct Claims {
    pub sub: String,
    pub exp: u64,
    pub iat: u64,
    pub token_type: String,
}

#[derive(Debug, thiserror::Error)]
pub enum AuthError {
    #[error("Token generation failed")]
    GenerationFailed(#[from] jsonwebtoken::errors::Error),
    #[error("Token expired")]
    Expired,
    #[error("Invalid token")]
    Invalid,
    #[error("Wrong token type")]
    WrongTokenType,
}

pub fn generate_jwt(device_id: &str, secret: &[u8]) -> Result<String, AuthError> {
    let now = chrono::Utc::now().timestamp() as u64;
    let claims = Claims {
        sub: device_id.to_string(),
        exp: now + ACCESS_TOKEN_EXPIRY_SECS,
        iat: now,
        token_type: "access".to_string(),
    };
    let token = jsonwebtoken::encode(
        &Header::default(),
        &claims,
        &EncodingKey::from_secret(secret),
    )?;
    Ok(token)
}

pub fn generate_refresh_token(device_id: &str, secret: &[u8]) -> Result<String, AuthError> {
    let now = chrono::Utc::now().timestamp() as u64;
    let claims = Claims {
        sub: device_id.to_string(),
        exp: now + REFRESH_TOKEN_EXPIRY_SECS,
        iat: now,
        token_type: "refresh".to_string(),
    };
    let token = jsonwebtoken::encode(
        &Header::default(),
        &claims,
        &EncodingKey::from_secret(secret),
    )?;
    Ok(token)
}

pub fn validate_jwt(token: &str, secret: &[u8]) -> Result<Claims, AuthError> {
    let validation = Validation::default();
    let token_data: TokenData<Claims> =
        jsonwebtoken::decode(token, &DecodingKey::from_secret(secret), &validation).map_err(
            |e| match e.kind() {
                jsonwebtoken::errors::ErrorKind::ExpiredSignature => AuthError::Expired,
                _ => AuthError::Invalid,
            },
        )?;

    if token_data.claims.token_type != "access" {
        return Err(AuthError::WrongTokenType);
    }

    Ok(token_data.claims)
}

pub fn validate_refresh_token(token: &str, secret: &[u8]) -> Result<Claims, AuthError> {
    let validation = Validation::default();
    let token_data: TokenData<Claims> =
        jsonwebtoken::decode(token, &DecodingKey::from_secret(secret), &validation).map_err(
            |e| match e.kind() {
                jsonwebtoken::errors::ErrorKind::ExpiredSignature => AuthError::Expired,
                _ => AuthError::Invalid,
            },
        )?;

    if token_data.claims.token_type != "refresh" {
        return Err(AuthError::WrongTokenType);
    }

    Ok(token_data.claims)
}

pub fn hash_token(token: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(token.as_bytes());
    hex::encode(hasher.finalize())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_secret() -> Vec<u8> {
        vec![42u8; 32]
    }

    #[test]
    fn jwt_roundtrip() {
        let secret = test_secret();
        let token = generate_jwt("device-1", &secret).unwrap();
        let claims = validate_jwt(&token, &secret).unwrap();
        assert_eq!(claims.sub, "device-1");
        assert_eq!(claims.token_type, "access");
    }

    #[test]
    fn refresh_token_roundtrip() {
        let secret = test_secret();
        let token = generate_refresh_token("device-1", &secret).unwrap();
        let claims = validate_refresh_token(&token, &secret).unwrap();
        assert_eq!(claims.sub, "device-1");
        assert_eq!(claims.token_type, "refresh");
    }

    #[test]
    fn wrong_secret_rejected() {
        let secret1 = vec![1u8; 32];
        let secret2 = vec![2u8; 32];
        let token = generate_jwt("device-1", &secret1).unwrap();
        assert!(validate_jwt(&token, &secret2).is_err());
    }

    #[test]
    fn access_token_rejects_refresh_validation() {
        let secret = test_secret();
        let token = generate_jwt("device-1", &secret).unwrap();
        assert!(matches!(
            validate_refresh_token(&token, &secret),
            Err(AuthError::WrongTokenType)
        ));
    }

    #[test]
    fn refresh_token_rejects_access_validation() {
        let secret = test_secret();
        let token = generate_refresh_token("device-1", &secret).unwrap();
        assert!(matches!(
            validate_jwt(&token, &secret),
            Err(AuthError::WrongTokenType)
        ));
    }

    #[test]
    fn token_hash_is_deterministic() {
        let hash1 = hash_token("test-token");
        let hash2 = hash_token("test-token");
        assert_eq!(hash1, hash2);
    }

    #[test]
    fn different_tokens_different_hashes() {
        let hash1 = hash_token("token-1");
        let hash2 = hash_token("token-2");
        assert_ne!(hash1, hash2);
    }
}
