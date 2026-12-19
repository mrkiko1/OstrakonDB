use axum::http::HeaderMap;
use axum_extra::extract::cookie::{Cookie, SameSite};

/// The session cookie: readable only by the server and sent only over HTTPS (localhost counts). The
/// site uses `Lax`, so coming back from Discord keeps the session; the console uses `Strict`. Either
/// way, state-changing requests also pass the origin check.
#[must_use]
pub fn session_cookie(
    name: &'static str,
    secret: String,
    max_age: time::Duration,
    same_site: SameSite,
) -> Cookie<'static> {
    Cookie::build((name, secret)).http_only(true).secure(true).same_site(same_site).path("/").max_age(max_age).build()
}

#[must_use]
pub fn clear_cookie(name: &'static str) -> Cookie<'static> {
    Cookie::build((name, ""))
        .http_only(true)
        .secure(true)
        .same_site(SameSite::Strict)
        .path("/")
        .max_age(time::Duration::ZERO)
        .build()
}

/// The session secret from a request's cookies, if present.
#[must_use]
pub fn session_secret(headers: &HeaderMap, name: &str) -> Option<String> {
    headers
        .get_all(axum::http::header::COOKIE)
        .iter()
        .filter_map(|v| v.to_str().ok())
        .flat_map(|v| v.split(';'))
        .filter_map(|pair| Cookie::parse(pair.trim().to_owned()).ok())
        .find(|c| c.name() == name)
        .map(|c| c.value().to_owned())
}
