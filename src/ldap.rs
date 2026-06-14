use anyhow::{anyhow, Result};
use ldap3::{LdapConnAsync, LdapConnSettings, Scope, SearchEntry};
use std::time::Duration;

#[derive(Debug, Clone)]
pub struct LdapConfig {
    pub url: String,
    pub bind_dn_template: Option<String>,      // e.g., "uid={},ou=users,dc=example,dc=com" or "{}@domain.local"
    pub service_bind_dn: Option<String>,       // Service account for Search-then-Bind
    pub service_bind_pw: Option<String>,       // Service account password
    pub user_search_base: Option<String>,      // Where to search for the user
    pub user_search_filter: Option<String>,    // e.g., "(sAMAccountName={})"
    pub group_search_base: Option<String>,     // Base for group membership queries
}

/// Authenticates a user against LDAP and returns their list of groups if successful
pub async fn authenticate(
    username: &str,
    password: &str,
    config: &LdapConfig,
) -> Result<Vec<String>> {
    // 1. Establish connection settings with timeout
    let settings = LdapConnSettings::new().set_conn_timeout(Duration::from_secs(5));
    let (conn, mut ldap) = LdapConnAsync::with_settings(settings, &config.url)
        .await
        .map_err(|e| anyhow!("Failed to connect to LDAP server ({}): {}", config.url, e))?;
    
    // Drive the connection in the background
    tokio::spawn(async move {
        if let Err(e) = conn.drive().await {
            eprintln!("LDAP connection driver error: {}", e);
        }
    });

    let mut user_dn = String::new();

    // 2. Resolve User DN and Bind (authenticate)
    if let Some(template) = &config.bind_dn_template {
        // Direct bind mode (simplest, no service account needed)
        user_dn = template.replace("{}", username);
        ldap.simple_bind(&user_dn, password)
            .await
            .map_err(|e| anyhow!("LDAP authentication failed: {}", e))?;
    } else if let (Some(srv_dn), Some(srv_pw), Some(base), Some(filter)) = (
        &config.service_bind_dn,
        &config.service_bind_pw,
        &config.user_search_base,
        &config.user_search_filter,
    ) {
        // Search-then-bind mode (often needed for AD or complex directory trees)
        ldap.simple_bind(srv_dn, srv_pw)
            .await
            .map_err(|e| anyhow!("Service account binding failed: {}", e))?;

        let search_filter = filter.replace("{}", username);
        let (rs, _res) = ldap
            .search(base, Scope::Subtree, &search_filter, vec!["dn"])
            .await
            .map_err(|e| anyhow!("LDAP user search failed: {}", e))?;

        if rs.is_empty() {
            return Err(anyhow!("User not found in LDAP directory"));
        }

        let entry = SearchEntry::construct(rs[0].clone());
        user_dn = entry.dn.clone();

        // Perform actual user authentication by binding with their credentials
        ldap.simple_bind(&user_dn, password)
            .await
            .map_err(|e| anyhow!("Authentication failed: Invalid password or credentials: {}", e))?;
    } else {
        return Err(anyhow!(
            "Invalid LDAP configuration. Provide either a bind template or search settings."
        ));
    }

    // 3. Optional: Retrieve Groups
    let mut groups = Vec::new();
    if let Some(group_base) = &config.group_search_base {
        // Search groups where the user's DN is a member
        let filter = format!("(member={})", user_dn);
        if let Ok((rs, _res)) = ldap.search(group_base, Scope::Subtree, &filter, vec!["cn"]).await {
            for result in rs {
                let entry = SearchEntry::construct(result);
                if let Some(cn_vals) = entry.attrs.get("cn") {
                    if !cn_vals.is_empty() {
                        groups.push(cn_vals[0].clone());
                    }
                }
            }
        }
    }

    // Unbind gracefully
    let _ = ldap.unbind().await;

    Ok(groups)
}
