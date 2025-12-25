use crate::errors::InfraError;
use jsonwebtoken::{Algorithm, DecodingKey, EncodingKey, Header, Validation, decode, encode};

pub const APP_JWT_COOKIE: &str = "app_jwt";
const ISSUER: &str = "auth-service";
const AUDIENCE: &str = "gateway-service";
const KEY_ID: &str = "auth-key-v1";

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct AppClaims {
    pub id: String,
    pub sub: String,
    pub email: String,
    pub nickname: Option<String>,
    pub avatar: Option<String>,
    pub iss: String,
    pub aud: Vec<String>,
    pub iat: i64,
    pub exp: i64,
}
impl AppClaims {
    pub fn new(
        id: &str,
        sub: &str,
        email: &str,
        nickname: Option<&str>,
        avatar: Option<&str>,
        exp_secs: i64,
    ) -> Self {
        let now = time::OffsetDateTime::now_utc().unix_timestamp();
        Self {
            id: id.into(),
            sub: sub.into(),
            email: email.into(),
            nickname: nickname.map(|s| s.into()),
            avatar: avatar.map(|s| s.into()),
            iss: ISSUER.into(),
            aud: vec![AUDIENCE.into()],
            iat: now,
            exp: now + exp_secs,
        }
    }
}

pub fn generate_jwt(private_key: &Vec<u8>, c: AppClaims) -> Result<String, InfraError> {
    let mut header = Header::new(Algorithm::RS256);
    header.kid = Some(KEY_ID.into());
    let key = EncodingKey::from_rsa_pem(private_key)?;
    Ok(encode(&header, &c, &key)?)
}

pub fn verify_jwt(public_key: &Vec<u8>, token: &str) -> Result<AppClaims, InfraError> {
    let key = DecodingKey::from_rsa_pem(public_key)?;
    let mut valid = Validation::new(Algorithm::RS256);
    valid.set_required_spec_claims(&["exp", "iat", "sub", "iss", "aud"]);
    valid.set_issuer(&[ISSUER]);
    valid.set_audience(&[AUDIENCE]);
    valid.leeway = 10;
    let token_data = decode::<AppClaims>(token, &key, &valid)?;
    Ok(token_data.claims)
}
