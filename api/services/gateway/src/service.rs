// use lib::jwt_util::{Claims, verify_jwt};
use axum_extra::extract::cookie::Cookie;
// use lib::errors::InfraError;

pub fn build_cookie(name: &str, value: &str, age_secs: i64) -> Cookie<'static> {
    Cookie::build((name.to_owned(), value.to_owned()))
        .path("/")
        .secure(false) // dev only
        .same_site(axum_extra::extract::cookie::SameSite::None) // dev only
        .http_only(true)
        .max_age(time::Duration::seconds(age_secs))
        .build()
}
pub fn clear_cookie(name: &str) -> Cookie<'static> {
    build_cookie(name, "", 0)
}

// async fn fetch_public_key() -> Result<Vec<u8>, InfraError> {
//     let resp = reqwest::get("http://localhost:3002/auth/pk")
//         .await
//         .map_err(|_| InfraError::Other("Failed to fetch public key".into()))?;
//     let key_pem = resp
//         .text()
//         .await
//         .map_err(|_| InfraError::Other("Failed to read public key".into()))?;
//     Ok(key_pem.into_bytes())
// }
