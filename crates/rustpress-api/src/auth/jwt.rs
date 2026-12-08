use anyhow::{anyhow, Result};
use chrono::{Duration, Utc};
use jsonwebtoken::{decode, encode, DecodingKey, EncodingKey, Header, Validation};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Claims {
    pub sub: i64,
    pub login: String,
    pub exp: usize,
    pub iat: usize,
}

pub struct JwtConfig {
    pub secret: String,
    pub ttl_minutes: i64,
}

impl JwtConfig {
    pub fn from_env() -> Self {
        Self {
            secret: std::env::var("RUSTPRESS_JWT_SECRET")
                .unwrap_or_else(|_| "dev-only-change-me".to_string()),
            ttl_minutes: std::env::var("RUSTPRESS_JWT_TTL_MINUTES")
                .ok()
                .and_then(|v| v.parse().ok())
                .unwrap_or(60 * 24),
        }
    }
}

pub fn issue_token(user_id: i64, login: &str, cfg: &JwtConfig) -> Result<String> {
    let now = Utc::now();
    let exp = now + Duration::minutes(cfg.ttl_minutes);
    let claims = Claims {
        sub: user_id,
        login: login.to_string(),
        iat: now.timestamp() as usize,
        exp: exp.timestamp() as usize,
    };
    encode(
        &Header::default(),
        &claims,
        &EncodingKey::from_secret(cfg.secret.as_bytes()),
    )
    .map_err(|e| anyhow!("jwt encode: {e}"))
}

pub fn verify_token(token: &str, cfg: &JwtConfig) -> Result<Claims> {
    let data = decode::<Claims>(
        token,
        &DecodingKey::from_secret(cfg.secret.as_bytes()),
        &Validation::default(),
    )
    .map_err(|e| anyhow!("jwt decode: {e}"))?;
    Ok(data.claims)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn jwt_round_trip() {
        let cfg = JwtConfig {
            secret: "test-secret".to_string(),
            ttl_minutes: 60,
        };
        let token = issue_token(7, "admin", &cfg).expect("token");
        let claims = verify_token(&token, &cfg).expect("claims");
        assert_eq!(claims.sub, 7);
        assert_eq!(claims.login, "admin");
    }
}
