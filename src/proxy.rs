use anyhow::{anyhow, Result};
use axum::{
    body::Body,
    extract::{Form, State},
    http::{Request, Response, StatusCode, Uri},
    response::{Html, IntoResponse, Redirect},
    routing::get,
    Router,
};
use hyper_util::client::legacy::connect::HttpConnector;
use hyper_util::client::legacy::Client;
use serde::Deserialize;

pub type HttpClient = Client<HttpConnector, Body>;

#[derive(Clone)]
pub struct AppState {
    pub target_url: String,
    pub jwt_secret: Vec<u8>,
    pub ldap_config: super::ldap::LdapConfig,
    pub http_client: HttpClient,
    pub cookie_name: String,
    pub session_duration: u64,
}

#[derive(Deserialize)]
pub struct LoginPayload {
    username: String,
    password: String,
}

/// Helper function to check if the request is authenticated via session cookie
fn check_auth(req: &Request<Body>, jwt_secret: &[u8], cookie_name: &str) -> Result<super::auth::Claims> {
    let cookie_header = req
        .headers()
        .get("Cookie")
        .ok_or_else(|| anyhow!("No cookies found in request"))?;
    
    let cookie_str = cookie_header
        .to_str()
        .map_err(|_| anyhow!("Invalid cookie header format"))?;

    for cookie in cookie_str.split(';') {
        let parts: Vec<&str> = cookie.split('=').map(|s| s.trim()).collect();
        if parts.len() == 2 && parts[0] == cookie_name {
            let token = parts[1];
            return super::auth::verify_token(token, jwt_secret);
        }
    }
    
    Err(anyhow!("LDAP session cookie not found"))
}

/// local GET /login: Shows the login page
async fn show_login() -> impl IntoResponse {
    Html(super::auth::get_login_page(None))
}

/// local POST /login: Processes LDAP auth, issues JWT in a cookie
async fn handle_login(
    State(state): State<AppState>,
    Form(payload): Form<LoginPayload>,
) -> impl IntoResponse {
    match super::ldap::authenticate(&payload.username, &payload.password, &state.ldap_config).await {
        Ok(groups) => {
            match super::auth::generate_token(
                &payload.username,
                &groups,
                &state.jwt_secret,
                state.session_duration,
            ) {
                Ok(token) => {
                    let cookie = format!(
                        "{}={}; Path=/; HttpOnly; SameSite=Lax; Max-Age={}",
                        state.cookie_name, token, state.session_duration
                    );

                    Response::builder()
                        .status(StatusCode::FOUND)
                        .header("Location", "/")
                        .header("Set-Cookie", cookie)
                        .body(Body::empty())
                        .unwrap()
                        .into_response()
                }
                Err(_) => {
                    Html(super::auth::get_login_page(Some("Sistem Hatası: JWT oluşturulamadı.")))
                        .into_response()
                }
            }
        }
        Err(e) => {
            let error_msg = format!("{}", e);
            Html(super::auth::get_login_page(Some(&error_msg))).into_response()
        }
    }
}

/// local GET /logout: Clears session cookie and redirects to login
async fn handle_logout(State(state): State<AppState>) -> impl IntoResponse {
    let cookie = format!(
        "{}=; Path=/; HttpOnly; SameSite=Lax; Max-Age=0",
        state.cookie_name
    );

    Response::builder()
        .status(StatusCode::FOUND)
        .header("Location", "/login")
        .header("Set-Cookie", cookie)
        .body(Body::empty())
        .unwrap()
}

/// Fallback route: Main reverse proxy engine
async fn proxy_handler(
    State(state): State<AppState>,
    mut req: Request<Body>,
) -> Result<Response<Body>, StatusCode> {
    // 1. Authenticate the request
    let claims = match check_auth(&req, &state.jwt_secret, &state.cookie_name) {
        Ok(claims) => claims,
        Err(_) => {
            // Redirect to login page on auth failure
            let redirect = Redirect::temporary("/login");
            return Ok(redirect.into_response());
        }
    };

    // 2. Format target URI
    let path_and_query = req
        .uri()
        .path_and_query()
        .map(|pq| pq.as_str())
        .unwrap_or("");
    let target_uri = format!("{}{}", state.target_url, path_and_query);

    let uri: Uri = target_uri.parse().map_err(|_| StatusCode::BAD_REQUEST)?;
    *req.uri_mut() = uri;

    // Remove original Host header so the proxy behaves correctly
    req.headers_mut().remove("Host");

    // 3. Inject identity headers
    req.headers_mut().insert(
        "X-Auth-User",
        claims.sub.parse().map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?,
    );
    
    let groups_str = claims.groups.join(",");
    req.headers_mut().insert(
        "X-Auth-Groups",
        groups_str.parse().map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?,
    );

    // 4. Forward the request
    let client = state.http_client.clone();
    let resp = client.request(req).await.map_err(|e| {
        eprintln!("Proxy request execution failed: {}", e);
        StatusCode::BAD_GATEWAY
    })?;

    Ok(resp.into_response())
}

/// Creates the routing map for the application
pub fn create_router(state: AppState) -> Router {
    Router::new()
        .route("/login", get(show_login).post(handle_login))
        .route("/logout", get(handle_logout))
        .fallback(proxy_handler)
        .with_state(state)
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::http::Request;

    #[test]
    fn test_check_auth_missing_cookie() {
        let req = Request::builder()
            .uri("/")
            .body(Body::empty())
            .unwrap();

        let secret = b"my_secret";
        let result = check_auth(&req, secret, "ldap_session");
        assert!(result.is_err());
        assert_eq!(result.unwrap_err().to_string(), "No cookies found in request");
    }

    #[test]
    fn test_check_auth_valid_cookie() {
        let secret = b"my_secret_key_123456789_my_secret_key_123456789";
        let token = crate::auth::generate_token("john", &vec!["admins".to_string()], secret, 3600).unwrap();

        let req = Request::builder()
            .uri("/")
            .header("Cookie", format!("other_cookie=value; ldap_session={}", token))
            .body(Body::empty())
            .unwrap();

        let claims = check_auth(&req, secret, "ldap_session").unwrap();
        assert_eq!(claims.sub, "john");
        assert_eq!(claims.groups, vec!["admins".to_string()]);
    }
}

