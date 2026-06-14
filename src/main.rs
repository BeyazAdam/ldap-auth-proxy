mod auth;
mod ldap;
mod proxy;

use anyhow::Result;
use clap::Parser;
use hyper_util::client::legacy::Client;
use hyper_util::rt::TokioExecutor;
use rand::RngCore;
use std::env;

#[derive(Parser, Debug)]
#[command(name = "ldap-auth-proxy")]
#[command(author = "BeyazAdam")]
#[command(version = "0.1.0")]
#[command(about = "A lightweight Active Directory/LDAP authentication reverse proxy", long_about = None)]
struct Args {
    /// Bind address for the proxy server
    #[arg(short, long, default_value = "127.0.0.1:8080")]
    listen: String,

    /// Target application URL to proxy requests to
    #[arg(short, long, default_value = "http://127.0.0.1:3000")]
    target: String,

    /// LDAP server URL (ldap:// or ldaps://)
    #[arg(short, long, default_value = "ldap://127.0.0.1:389")]
    ldap_url: String,

    /// Direct user bind DN template (e.g., "uid={},ou=users,dc=company,dc=com" or "{}@domain.local")
    #[arg(short, long)]
    bind_dn_template: Option<String>,

    /// Service account DN for Search-then-Bind (optional)
    #[arg(long)]
    service_bind_dn: Option<String>,

    /// Service account password (optional)
    #[arg(long)]
    service_bind_pw: Option<String>,

    /// LDAP base DN for user searching (e.g., "ou=users,dc=company,dc=com")
    #[arg(long)]
    user_search_base: Option<String>,

    /// LDAP user search filter (e.g., "(sAMAccountName={})" or "(uid={})")
    #[arg(long, default_value = "(sAMAccountName={})")]
    user_search_filter: String,

    /// LDAP base DN for group searching (e.g., "ou=groups,dc=company,dc=com")
    #[arg(long)]
    group_search_base: Option<String>,

    /// Session cookie name
    #[arg(long, default_value = "ldap_session")]
    cookie_name: String,

    /// Session duration in seconds
    #[arg(long, default_value = "3600")]
    session_duration: u64,

    /// JWT secret key. If not provided, JWT_SECRET env var will be checked. If empty, a random secret will be generated.
    #[arg(long)]
    jwt_secret: Option<String>,
}

/// Resolves the JWT secret from command arguments, env var, or generates a random key on startup
fn resolve_jwt_secret(explicit: Option<&str>) -> Vec<u8> {
    if let Some(secret) = explicit {
        return secret.as_bytes().to_vec();
    }
    if let Ok(secret) = env::var("JWT_SECRET") {
        if !secret.is_empty() {
            return secret.as_bytes().to_vec();
        }
    }

    // Fallback: Generate a random 32-byte secret
    let mut secret = vec![0u8; 32];
    rand::thread_rng().fill_bytes(&mut secret);
    eprintln!("ℹ No JWT secret key provided. Generated a random secret for this session.");
    secret
}

#[tokio::main]
async fn main() -> Result<()> {
    let args = Args::parse();

    // 1. Resolve JWT secret
    let jwt_secret = resolve_jwt_secret(args.jwt_secret.as_deref());

    // 2. Prepare LDAP configuration
    let ldap_config = ldap::LdapConfig {
        url: args.ldap_url.clone(),
        bind_dn_template: args.bind_dn_template,
        service_bind_dn: args.service_bind_dn,
        service_bind_pw: args.service_bind_pw,
        user_search_base: args.user_search_base,
        user_search_filter: Some(args.user_search_filter),
        group_search_base: args.group_search_base,
    };

    // 3. Initialize HTTP legacy client for proxy forwarding
    let http_client = Client::builder(TokioExecutor::new()).build_http();

    // 4. Construct AppState
    let state = proxy::AppState {
        target_url: args.target.trim_end_matches('/').to_string(),
        jwt_secret,
        ldap_config,
        http_client,
        cookie_name: args.cookie_name,
        session_duration: args.session_duration,
    };

    // 5. Create Router
    let router = proxy::create_router(state);

    // 6. Bind listener and start server
    let listener = tokio::net::TcpListener::bind(&args.listen)
        .await
        .map_err(|e| anyhow::anyhow!("Failed to bind to listen address {}: {}", args.listen, e))?;

    println!("✓ LDAP Authentication Proxy started.");
    println!("✓ Listening on: http://{}", args.listen);
    println!("✓ Routing to target: {}", args.target);
    println!("✓ Connected LDAP URL: {}", args.ldap_url);

    axum::serve(listener, router)
        .await
        .map_err(|e| anyhow::anyhow!("Server runtime error: {}", e))?;

    Ok(())
}
