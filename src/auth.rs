use anyhow::{anyhow, Result};
use jsonwebtoken::{decode, encode, DecodingKey, EncodingKey, Header, Validation};
use serde::{Deserialize, Serialize};
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Debug, Serialize, Deserialize)]
pub struct Claims {
    pub sub: String,          // Username
    pub groups: Vec<String>,  // LDAP Groups
    pub exp: usize,           // Expiration timestamp
}

/// Generates a signed JWT session token
pub fn generate_token(
    username: &str,
    groups: &[String],
    secret: &[u8],
    duration_secs: u64,
) -> Result<String> {
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|e| anyhow!("System time error: {}", e))?
        .as_secs();

    let claims = Claims {
        sub: username.to_string(),
        groups: groups.to_vec(),
        exp: (now + duration_secs) as usize,
    };

    encode(
        &Header::default(),
        &claims,
        &EncodingKey::from_secret(secret),
    )
    .map_err(|e| anyhow!("Failed to generate JWT: {}", e))
}

/// Decodes and validates a JWT session token
pub fn verify_token(token: &str, secret: &[u8]) -> Result<Claims> {
    decode::<Claims>(
        token,
        &DecodingKey::from_secret(secret),
        &Validation::default(),
    )
    .map(|token_data| token_data.claims)
    .map_err(|e| anyhow!("Invalid session token: {}", e))
}

/// Returns the beautiful embedded HTML login page with an optional error message
pub fn get_login_page(error_msg: Option<&str>) -> String {
    let error_html = match error_msg {
        Some(msg) => format!(
            r#"<div class="error-box">
                <strong>Hata:</strong> {}
               </div>"#,
            msg
        ),
        None => "".to_string(),
    };

    format!(
        r#"<!DOCTYPE html>
<html lang="tr">
<head>
    <meta charset="UTF-8">
    <meta name="viewport" content="width=device-width, initial-scale=1.0">
    <title>LDAP Gateway - Giriş</title>
    <link href="https://fonts.googleapis.com/css2?family=Inter:wght@300;400;500;600&display=swap" rel="stylesheet">
    <style>
        :root {{
            --bg-color: #0b0f19;
            --box-bg: rgba(17, 24, 39, 0.7);
            --primary: #4f46e5;
            --primary-hover: #4338ca;
            --text-main: #f3f4f6;
            --text-muted: #9ca3af;
            --border: rgba(255, 255, 255, 0.08);
            --error: #ef4444;
        }}
        * {{
            box-sizing: border-box;
            margin: 0;
            padding: 0;
        }}
        body {{
            font-family: 'Inter', sans-serif;
            background-color: var(--bg-color);
            color: var(--text-main);
            height: 100vh;
            display: flex;
            align-items: center;
            justify-content: center;
            overflow: hidden;
            position: relative;
        }}
        body::before {{
            content: '';
            position: absolute;
            width: 300px;
            height: 300px;
            background: radial-gradient(circle, var(--primary) 0%, transparent 70%);
            top: 20%;
            left: 20%;
            opacity: 0.15;
            z-index: 0;
            filter: blur(50px);
        }}
        body::after {{
            content: '';
            position: absolute;
            width: 350px;
            height: 350px;
            background: radial-gradient(circle, #818cf8 0%, transparent 70%);
            bottom: 20%;
            right: 20%;
            opacity: 0.12;
            z-index: 0;
            filter: blur(60px);
        }}
        .container {{
            position: relative;
            z-index: 10;
            width: 100%;
            max-width: 420px;
            padding: 40px 30px;
            background: var(--box-bg);
            backdrop-filter: blur(16px);
            border: 1px solid var(--border);
            border-radius: 16px;
            box-shadow: 0 20px 25px -5px rgba(0, 0, 0, 0.3), 0 10px 10px -5px rgba(0, 0, 0, 0.2);
            transition: transform 0.3s ease;
        }}
        .container:hover {{
            transform: translateY(-2px);
        }}
        .header {{
            text-align: center;
            margin-bottom: 30px;
        }}
        .logo {{
            font-size: 24px;
            font-weight: 600;
            background: linear-gradient(135deg, #a5b4fc 0%, var(--primary) 100%);
            -webkit-background-clip: text;
            -webkit-text-fill-color: transparent;
            margin-bottom: 8px;
        }}
        .subtitle {{
            font-size: 14px;
            color: var(--text-muted);
        }}
        .form-group {{
            margin-bottom: 20px;
        }}
        label {{
            display: block;
            font-size: 12px;
            font-weight: 500;
            color: var(--text-muted);
            margin-bottom: 6px;
            text-transform: uppercase;
            letter-spacing: 0.05em;
        }}
        input {{
            width: 100%;
            padding: 12px 16px;
            background: rgba(31, 41, 55, 0.5);
            border: 1px solid var(--border);
            border-radius: 8px;
            color: var(--text-main);
            font-size: 14px;
            transition: all 0.2s;
            outline: none;
        }}
        input:focus {{
            border-color: var(--primary);
            box-shadow: 0 0 0 2px rgba(79, 70, 229, 0.2);
            background: rgba(31, 41, 55, 0.8);
        }}
        button {{
            width: 100%;
            padding: 12px;
            background: var(--primary);
            border: none;
            border-radius: 8px;
            color: white;
            font-size: 15px;
            font-weight: 500;
            cursor: pointer;
            transition: background-color 0.2s, transform 0.1s;
            margin-top: 10px;
        }}
        button:hover {{
            background-color: var(--primary-hover);
        }}
        button:active {{
            transform: scale(0.98);
        }}
        .error-box {{
            background: rgba(239, 68, 68, 0.1);
            border: 1px solid rgba(239, 68, 68, 0.2);
            color: var(--error);
            font-size: 13px;
            padding: 12px;
            border-radius: 8px;
            margin-bottom: 20px;
            line-height: 1.4;
        }}
        .footer-text {{
            text-align: center;
            font-size: 11px;
            color: var(--text-muted);
            margin-top: 30px;
        }}
    </style>
</head>
<body>
    <div class="container">
        <div class="header">
            <div class="logo">LDAP Gateway</div>
            <div class="subtitle">Kurumsal Kimlik Doğrulama Servisi</div>
        </div>
        
        {}
        
        <form method="POST" action="/login">
            <div class="form-group">
                <label for="username">Kullanıcı Adı</label>
                <input type="text" id="username" name="username" placeholder="kullanici.adi" required autofocus>
            </div>
            <div class="form-group">
                <label for="password">Şifre</label>
                <input type="password" id="password" name="password" placeholder="••••••••" required>
            </div>
            <button type="submit">Giriş Yap</button>
        </form>
        <div class="footer-text">
            Protected by BeyazAdam LDAP Auth Proxy
        </div>
    </div>
</body>
</html>"#,
        error_html
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_jwt_encode_decode_roundtrip() {
        let secret = b"secret_key_123456789_secret_key_123456789";
        let username = "john.doe";
        let groups = vec!["IT-Admins".to_string(), "DevOps".to_string()];

        let token = generate_token(username, &groups, secret, 3600).unwrap();
        let claims = verify_token(&token, secret).unwrap();

        assert_eq!(claims.sub, username);
        assert_eq!(claims.groups, groups);
    }

    #[test]
    fn test_jwt_expiration() {
        let secret = b"secret_key_123456789_secret_key_123456789";
        let username = "john.doe";
        let groups = vec![];

        // Generate token expired immediately
        let token = generate_token(username, &groups, secret, 0).unwrap();
        
        // Wait a tiny bit (1 sec) to guarantee expiration
        std::thread::sleep(std::time::Duration::from_secs(1));
        
        let result = verify_token(&token, secret);
        assert!(result.is_err());
    }

    #[test]
    fn test_invalid_secret_fails() {
        let secret_a = b"secret_a_123456789_secret_a_123456789";
        let secret_b = b"secret_b_123456789_secret_b_123456789";
        let username = "john.doe";
        let groups = vec![];

        let token = generate_token(username, &groups, secret_a, 3600).unwrap();
        let result = verify_token(&token, secret_b);
        assert!(result.is_err());
    }

    #[test]
    fn test_login_page_renders_error() {
        let html_no_error = get_login_page(None);
        let html_error = get_login_page(Some("Invalid LDAP credentials"));

        assert!(!html_no_error.contains("error-box"));
        assert!(html_error.contains("error-box"));
        assert!(html_error.contains("Invalid LDAP credentials"));
    }
}

