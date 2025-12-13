use crate::errors::InfraError;
use jsonwebtoken::{Algorithm, DecodingKey, Validation, decode};

pub const LONG_LIVED_SECONDS: i64 = 1800;
pub const SHORT_LIVED_SECONDS: i64 = 300;
pub const APP_JWT_COOKIE: &str = "app_jwt";
pub const OIDC_PKCE_COOKIE: &str = "oidc_pkce";
pub const OIDC_STATE_COOKIE: &str = "oidc_state";
pub const OIDC_NONCE_COOKIE: &str = "oidc_nonce";

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Claims {
    pub sub: String,
    pub email: String,
    pub name: String,
    pub exp: i64,
}
impl Claims {
    pub fn new(sub: String, name: String, email: String, age_seconds: i64) -> Self {
        let now = time::OffsetDateTime::now_utc().unix_timestamp();
        Self {
            sub,
            email,
            name,
            exp: now + age_seconds,
        }
    }
}

pub fn verify_jwt(public_key: &Vec<u8>, token: &str) -> Result<Claims, InfraError> {
    let key = DecodingKey::from_rsa_pem(public_key)?;
    let valid = Validation::new(Algorithm::RS256);
    let token_data = decode::<Claims>(token, &key, &valid)?;
    Ok(token_data.claims)
}
