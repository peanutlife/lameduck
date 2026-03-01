pub mod claims;

use jsonwebtoken::{decode, encode, Algorithm, DecodingKey, EncodingKey, Header, Validation};
use thiserror::Error;

pub use claims::ProxyClaims;

#[derive(Error, Debug)]
pub enum JwtError {
    #[error("JWT encoding failed: {0}")]
    EncodingFailed(#[from] jsonwebtoken::errors::Error),
    #[error("JWT validation failed: {0}")]
    ValidationFailed(String),
}

pub struct JwtManager {
    secret: Vec<u8>,
}

impl JwtManager {
    pub fn new(secret: &[u8]) -> Self {
        Self {
            secret: secret.to_vec(),
        }
    }

    pub fn generate(&self, claims: &ProxyClaims) -> Result<String, JwtError> {
        let token = encode(
            &Header::new(Algorithm::HS256),
            claims,
            &EncodingKey::from_secret(&self.secret),
        )?;
        Ok(token)
    }

    pub fn validate(&self, token: &str) -> Result<ProxyClaims, JwtError> {
        let mut validation = Validation::new(Algorithm::HS256);
        validation.set_issuer(&["lameduck"]);
        validation.set_audience(&["http://localhost:9147"]);

        let token_data =
            decode::<ProxyClaims>(token, &DecodingKey::from_secret(&self.secret), &validation)
                .map_err(|e| JwtError::ValidationFailed(e.to_string()))?;

        Ok(token_data.claims)
    }

    pub fn extract_agent_id(&self, token: &str) -> Result<String, JwtError> {
        let claims = self.validate(token)?;
        Ok(claims.sub)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_manager() -> JwtManager {
        JwtManager::new(b"test-secret-key-for-lameduck-proxy")
    }

    fn test_claims() -> ProxyClaims {
        ProxyClaims::new(
            "openclaw-main",
            "OpenClaw Agent",
            vec!["gmail".to_string(), "drive".to_string()],
            24,
        )
    }

    #[test]
    fn generate_and_validate_roundtrip() {
        let mgr = test_manager();
        let claims = test_claims();
        let token = mgr.generate(&claims).unwrap();
        let validated = mgr.validate(&token).unwrap();
        assert_eq!(validated.sub, "openclaw-main");
        assert_eq!(validated.agent_name, "OpenClaw Agent");
        assert_eq!(validated.services, vec!["gmail", "drive"]);
        assert_eq!(validated.iss, "lameduck");
    }

    #[test]
    fn extract_agent_id() {
        let mgr = test_manager();
        let claims = test_claims();
        let token = mgr.generate(&claims).unwrap();
        let agent_id = mgr.extract_agent_id(&token).unwrap();
        assert_eq!(agent_id, "openclaw-main");
    }

    #[test]
    fn wrong_secret_rejects() {
        let mgr1 = JwtManager::new(b"secret-one");
        let mgr2 = JwtManager::new(b"secret-two");
        let claims = test_claims();
        let token = mgr1.generate(&claims).unwrap();
        let result = mgr2.validate(&token);
        assert!(result.is_err());
    }

    #[test]
    fn tampered_token_rejects() {
        let mgr = test_manager();
        let claims = test_claims();
        let mut token = mgr.generate(&claims).unwrap();
        // Tamper with the payload
        let bytes = unsafe { token.as_bytes_mut() };
        if bytes.len() > 20 {
            bytes[20] ^= 0xFF;
        }
        let result = mgr.validate(&token);
        assert!(result.is_err());
    }

    #[test]
    fn expired_token_rejects() {
        let mgr = test_manager();
        let claims = ProxyClaims {
            sub: "test".to_string(),
            iss: "lameduck".to_string(),
            aud: "http://localhost:9147".to_string(),
            iat: 1000,
            exp: 1001, // expired long ago
            agent_name: "Test".to_string(),
            services: vec![],
        };
        let token = mgr.generate(&claims).unwrap();
        let result = mgr.validate(&token);
        assert!(result.is_err());
    }

    #[test]
    fn wrong_issuer_rejects() {
        let mgr = test_manager();
        let claims = ProxyClaims {
            sub: "test".to_string(),
            iss: "not-lameduck".to_string(),
            aud: "http://localhost:9147".to_string(),
            iat: chrono::Utc::now().timestamp(),
            exp: (chrono::Utc::now() + chrono::Duration::hours(1)).timestamp(),
            agent_name: "Test".to_string(),
            services: vec![],
        };
        let token = mgr.generate(&claims).unwrap();
        let result = mgr.validate(&token);
        assert!(result.is_err());
    }
}
