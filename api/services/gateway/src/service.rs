use axum_extra::extract::cookie::Cookie;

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
