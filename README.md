# ldap-auth-proxy

![Rust](https://img.shields.io/badge/Rust-1.70%2B-orange?logo=rust)
![License](https://img.shields.io/badge/License-MIT-blue)
![Platform](https://img.shields.io/badge/Platform-Windows%20%7C%20Linux%20%7C%20macOS-lightgrey)

> **EN** | [TR](#türkçe)

A lightweight Active Directory / LDAP authentication reverse proxy. It secures legacy or simple web applications (intranet boards, APIs, admin panels) behind corporate LDAP credentials, injecting user identity and group memberships into HTTP headers for downstream applications.

Developed and maintained by **BeyazAdam**.

---

## ✨ Features

- **AD/LDAP Authentication**: Authenticates credentials against corporate directories (LDAP/LDAPS).
- **Direct & Search-then-Bind Support**: Compatible with simple directories as well as complex AD forests.
- **Header Injection**: Automatically forwards authenticated user details downstream:
  - `X-Auth-User`: The verified username.
  - `X-Auth-Groups`: Comma-separated list of the user's LDAP groups.
- **JWT Sessions**: Uses secure, signed JWT session cookies.
- **Embedded Premium Login UI**: Beautiful, dark-themed responsive login form with smooth transition micro-animations.
- **Zero-Dependency Deployment**: Compiles to a single lightweight binary with minimal memory footprint (~8MB RAM).

---

## 🚀 Installation

From source:

```bash
git clone https://github.com/BeyazAdam/ldap-auth-proxy.git
cd ldap-auth-proxy
cargo install --path .
```

Or build manually:

```bash
cargo build --release
# Binary: ./target/release/ldap-auth-proxy
```

---

## ⚙️ Configuration & Usage

```bash
ldap-auth-proxy [OPTIONS]
```

### Options

| Parameter | Shorthand | Description | Default |
|-----------|-----------|-------------|---------|
| `--listen` | `-l` | Proxy listening address | `127.0.0.1:8080` |
| `--target` | `-t` | Downstream application destination | `http://127.0.0.1:3000` |
| `--ldap-url` | `-u` | LDAP Server URL | `ldap://127.0.0.1:389` |
| `--bind-dn-template` | `-d` | Direct bind DN format (e.g. `uid=\{\},ou=users,dc=company,dc=com` or `\{\}@domain.local`) | *None* |
| `--service-bind-dn` | | Service Account DN (Search-then-Bind mode) | *None* |
| `--service-bind-pw` | | Service Account Password (Search-then-Bind mode) | *None* |
| `--user-search-base` | | Base DN to search users under | *None* |
| `--user-search-filter`| | Filter used for searching username | `(sAMAccountName={})` |
| `--group-search-base` | | Base DN to query group membership | *None* |
| `--cookie-name` | | Session cookie name | `ldap_session` |
| `--session-duration` | | JWT session duration in seconds | `3600` (1 hour) |
| `--jwt-secret` | | Custom JWT signature key. If empty, `JWT_SECRET` env var is used or a random key is generated | *Random* |

---

## 💡 Configuration Examples

### Example 1: Direct Bind (Simple LDAP / AD)

If your users can bind directly using a fixed template (like Active Directory user principal name):

```bash
ldap-auth-proxy \
  --listen 0.0.0.0:80 \
  --target http://127.0.0.1:3000 \
  --ldap-url ldap://ad.company.local:389 \
  --bind-dn-template "{}@company.local" \
  --group-search-base "ou=groups,dc=company,dc=local"
```

### Example 2: Search-then-Bind (Standard OpenLDAP / Complex AD)

If users are in different OUs and require searching via a service account first:

```bash
ldap-auth-proxy \
  --listen 0.0.0.0:80 \
  --target http://127.0.0.1:3000 \
  --ldap-url ldaps://ldap.company.com:636 \
  --service-bind-dn "cn=ldap-reader,ou=services,dc=company,dc=com" \
  --service-bind-pw "super-secret-service-password" \
  --user-search-base "ou=users,dc=company,dc=com" \
  --user-search-filter "(uid={})" \
  --group-search-base "ou=groups,dc=company,dc=com"
```

---

## 🛡️ Security Best Practices

1. **Use HTTPS**: Use a reverse proxy (like Nginx, Caddy) in front of `ldap-auth-proxy` to enforce SSL/TLS, ensuring password submissions are fully encrypted in transit. Alternatively, connect using `ldaps://` for the directory connection.
2. **Set JWT Secret**: Do not rely on the default auto-generated random key if you are running multiple proxy instances behind a load balancer, as they must share the same key to validate sessions. Set the `JWT_SECRET` environment variable instead.
3. **Session Cookies**: The session cookie is set with `HttpOnly` and `SameSite=Lax` flags to prevent XSS-based theft.

---

## 📄 License

MIT License © 2026 **BeyazAdam**

---

<a name="türkçe"></a>

# ldap-auth-proxy (Türkçe)

Şirket içi web uygulamalarını (intranet panelleri, küçük araçlar, API'ler) kurumsal **Active Directory / LDAP** kimlik doğrulaması arkasına almak için tasarlanmış hafif bir tersine proxy (reverse proxy) aracıdır. Başarılı kimlik doğrulamanın ardından kullanıcı adı ve grup bilgilerini HTTP başlıkları (headers) üzerinden hedef uygulamaya aktarır.

**BeyazAdam** tarafından geliştirilmekte ve sürdürülmektedir.

---

## ✨ Özellikler

- **AD/LDAP Kimlik Doğrulama**: Kullanıcıları kurumsal LDAP/LDAPS sunucusu üzerinden sorgular.
- **Direct & Search-then-Bind Desteği**: Basit dizin yapılarından karmaşık Active Directory ormanlarına (AD Forest) kadar uyumludur.
- **Header Enjeksiyonu**: Doğrulanan kullanıcı bilgilerini HTTP başlıkları ile arkadaki uygulamaya iletir:
  - `X-Auth-User`: Doğrulanmış kullanıcı adı.
  - `X-Auth-Groups`: Kullanıcının dahil olduğu LDAP grupları (virgülle ayrılmış).
- **JWT Oturum Yönetimi**: İstemci tarafında güvenli ve imzalı JWT çerezleri kullanır.
- **Gömülü Premium Arayüz**: Karanlık mod odaklı, modern ve yumuşak geçiş efektli giriş sayfası.
- **Tek Dosyalık Derleme**: Sunucuya ek kütüphaneler kurmadan çalışan, çok düşük bellek tüketimli (~8MB RAM) hafif yapı.

---

## 🚀 Kurulum

Kaynaktan kurulum:

```bash
git clone https://github.com/BeyazAdam/ldap-auth-proxy.git
cd ldap-auth-proxy
cargo install --path .
```

Manuel derleme:

```bash
cargo build --release
# Derlenen dosya: ./target/release/ldap-auth-proxy
```

---

## ⚙️ Parametreler ve Kullanım

```bash
ldap-auth-proxy [SEÇENEKLER]
```

### Parametre Listesi

| Parametre | Kısa Ad | Açıklama | Varsayılan |
|-----------|---------|----------|------------|
| `--listen` | `-l` | Proxy sunucusunun dinleme adresi | `127.0.0.1:8080` |
| `--target` | `-t` | Arkadaki hedef uygulamanın adresi | `http://127.0.0.1:3000` |
| `--ldap-url` | `-u` | LDAP Sunucu URL'si | `ldap://127.0.0.1:389` |
| `--bind-dn-template` | `-d` | Doğrudan bind formatı (örn: `uid=\{\},ou=users,dc=sirket,dc=com`) | *Yok* |
| `--service-bind-dn` | | Servis hesabı DN'i (Search-then-Bind için) | *Yok* |
| `--service-bind-pw` | | Servis hesabı şifresi (Search-then-Bind için) | *Yok* |
| `--user-search-base` | | Kullanıcı aramasının yapılacağı alt kırılım | *Yok* |
| `--user-search-filter`| | Kullanıcı arama filtresi | `(sAMAccountName={})` |
| `--group-search-base` | | Grupların sorgulanacağı alt kırılım | *Yok* |
| `--cookie-name` | | Oturum çerezi adı | `ldap_session` |
| `--session-duration` | | JWT oturum süresi (saniye cinsinden) | `3600` (1 saat) |
| `--jwt-secret` | | JWT imzalama anahtarı. Boşsa rastgele üretilir veya `JWT_SECRET` env okunur | *Rastgele* |

---

## 💡 Örnek Yapılandırmalar

### Örnek 1: Direct Bind (Basit LDAP / Active Directory)

Kullanıcılar doğrudan şablon üzerinden (örn: UPN formatıyla) bağlanabiliyorsa:

```bash
ldap-auth-proxy \
  --listen 0.0.0.0:80 \
  --target http://127.0.0.1:3000 \
  --ldap-url ldap://ad.sirket.local:389 \
  --bind-dn-template "{}@sirket.local" \
  --group-search-base "ou=groups,dc=sirket,dc=local"
```

### Örnek 2: Search-then-Bind (Standart OpenLDAP / Ayrıntılı Dizinler)

Kullanıcıların DN bilgileri dağınık ise ve önce bir servis hesabı ile sorgulama yapılması gerekiyorsa:

```bash
ldap-auth-proxy \
  --listen 0.0.0.0:80 \
  --target http://127.0.0.1:3000 \
  --ldap-url ldaps://ldap.sirket.com:636 \
  --service-bind-dn "cn=ldap-reader,ou=servisler,dc=sirket,dc=com" \
  --service-bind-pw "servis-sifresi-123" \
  --user-search-base "ou=kullanicilar,dc=sirket,dc=com" \
  --user-search-filter "(uid={})" \
  --group-search-base "ou=gruplar,dc=sirket,dc=com"
```

---

## 🛡️ Güvenlik Önerileri

1. **HTTPS Kullanımı**: Şifrelerin istemciden proxy'ye açık gitmesini engellemek için `ldap-auth-proxy`'nin önüne SSL sonlandırıcı (Caddy, Nginx vb.) kurmanız önerilir. LDAP sunucusuna bağlanırken ise `ldaps://` tercih edilmelidir.
2. **Sabit JWT Anahtarı**: Eğer proxy'den birden fazla kopya çalıştırıp yük dengeleyici (load balancer) arkasına alacaksanız, tüm kopyaların aynı oturumları doğrulayabilmesi için `JWT_SECRET` ortam değişkenini mutlaka tanımlayın.
3. **Session Güvenliği**: Oturum çerezleri XSS saldırılarına karşı `HttpOnly` ve CSRF riskine karşı `SameSite=Lax` olarak işaretlenir.

---

## 📄 Lisans

MIT Lisansı © 2026 **BeyazAdam**
