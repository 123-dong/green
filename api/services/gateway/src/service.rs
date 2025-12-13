// use lib::jwt_util::{Claims, verify_jwt};
use lib::errors::InfraError;

async fn fetch_public_key() -> Result<Vec<u8>, InfraError> {
    let resp = reqwest::get("http://localhost:3002/auth/pk")
        .await
        .map_err(|_| InfraError::Other("Failed to fetch public key".into()))?;
    let key_pem = resp
        .text()
        .await
        .map_err(|_| InfraError::Other("Failed to read public key".into()))?;
    Ok(key_pem.into_bytes())
}
