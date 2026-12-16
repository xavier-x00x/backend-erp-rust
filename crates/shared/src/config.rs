//! Pembacaan konfigurasi aplikasi dari environment variable.
//!
//! `DATABASE_URL` dan `JWT_SECRET` sengaja tidak punya nilai default: aplikasi
//! harus gagal start dengan pesan jelas jika keduanya belum diisi.

/// Konfigurasi SMTP untuk pengiriman email notifikasi.
#[derive(Debug, Clone)]
pub struct SmtpConfig {
    pub host: String,
    pub port: u16,
    pub username: String,
    pub password: String,
    pub from_name: String,
    pub from_email: String,
}

/// Konfigurasi runtime yang dibaca sekali saat aplikasi start.
#[derive(Debug, Clone)]
pub struct Config {
    pub app_port: u16,
    pub database_url: String,
    pub jwt_secret: String,
    pub jwt_expiry_seconds: i64,
    /// `None` berarti SMTP belum dikonfigurasi; email hanya dicatat ke log.
    pub smtp: Option<SmtpConfig>,
}

#[derive(Debug, thiserror::Error)]
pub enum ConfigError {
    #[error("environment variable {0} wajib diisi")]
    Missing(&'static str),
    #[error("environment variable {0} tidak valid")]
    Invalid(&'static str),
}

impl Config {
    /// Membaca konfigurasi dari environment variable.
    ///
    /// Panggil `dotenvy::dotenv()` lebih dulu jika nilai berasal dari file `.env`.
    pub fn from_env() -> Result<Self, ConfigError> {
        let app_port = std::env::var("APP_PORT")
            .unwrap_or_else(|_| "8080".to_string())
            .parse()
            .map_err(|_| ConfigError::Invalid("APP_PORT"))?;

        Ok(Self {
            app_port,
            database_url: required("DATABASE_URL")?,
            jwt_secret: {
                let secret = required("JWT_SECRET")?;
                if secret.len() < 32 {
                    return Err(ConfigError::Invalid("JWT_SECRET"));
                }
                secret
            },
            jwt_expiry_seconds: {
                let ttl = std::env::var("JWT_EXPIRY_SECONDS")
                    .unwrap_or_else(|_| "3600".to_string())
                    .parse::<i64>()
                    .map_err(|_| ConfigError::Invalid("JWT_EXPIRY_SECONDS"))?;
                if ttl <= 0 {
                    return Err(ConfigError::Invalid("JWT_EXPIRY_SECONDS"));
                }
                ttl
            },
            smtp: parse_smtp(|key| std::env::var(key).ok())?,
        })
    }
}

/// Susun konfigurasi SMTP dari pasangan env; dipisah agar bisa diuji tanpa env.
fn parse_smtp(get: impl Fn(&str) -> Option<String>) -> Result<Option<SmtpConfig>, ConfigError> {
    let read = |key: &str| {
        get(key)
            .map(|value| value.trim().to_string())
            .filter(|value| !value.is_empty())
    };

    let Some(host) = read("SMTP_HOST") else {
        return Ok(None);
    };
    if host.chars().any(char::is_whitespace) {
        return Err(ConfigError::Invalid("SMTP_HOST"));
    }
    let from_email = read("SMTP_FROM_EMAIL").ok_or(ConfigError::Missing("SMTP_FROM_EMAIL"))?;
    let valid_email = from_email.split_once('@').is_some_and(|(local, domain)| {
        !local.is_empty() && !domain.is_empty() && !domain.contains('@')
    }) && !from_email.chars().any(char::is_whitespace);
    if !valid_email {
        return Err(ConfigError::Invalid("SMTP_FROM_EMAIL"));
    }
    let port = match read("SMTP_PORT") {
        Some(value) => value
            .parse::<u16>()
            .ok()
            .filter(|port| *port > 0)
            .ok_or(ConfigError::Invalid("SMTP_PORT"))?,
        None => 587,
    };

    Ok(Some(SmtpConfig {
        host,
        port,
        username: read("SMTP_USERNAME").unwrap_or_default(),
        password: get("SMTP_PASSWORD").unwrap_or_default(),
        from_name: read("SMTP_FROM_NAME").unwrap_or_default(),
        from_email,
    }))
}

fn required(key: &'static str) -> Result<String, ConfigError> {
    std::env::var(key)
        .ok()
        .filter(|v| !v.trim().is_empty())
        .ok_or(ConfigError::Missing(key))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn smtp_with(pairs: &[(&str, &str)]) -> Result<Option<SmtpConfig>, ConfigError> {
        parse_smtp(|key| {
            pairs
                .iter()
                .find(|(name, _)| *name == key)
                .map(|(_, value)| value.to_string())
        })
    }

    #[test]
    fn smtp_kosong_tidak_aktif() {
        assert!(smtp_with(&[]).expect("valid").is_none());
        assert!(smtp_with(&[("SMTP_HOST", "   ")]).expect("valid").is_none());
        assert!(
            smtp_with(&[("SMTP_FROM_EMAIL", "no-reply@example.com")])
                .expect("valid")
                .is_none()
        );
    }

    #[test]
    fn smtp_terbaca_dengan_port_bawaan() {
        let config = smtp_with(&[
            ("SMTP_HOST", "smtp.example.com"),
            ("SMTP_FROM_EMAIL", "no-reply@example.com"),
            ("SMTP_FROM_NAME", "Noto"),
            ("SMTP_USERNAME", "user"),
            ("SMTP_PASSWORD", "rahasia"),
        ])
        .expect("valid")
        .expect("aktif");

        assert_eq!(config.host, "smtp.example.com");
        assert_eq!(config.port, 587);
        assert_eq!(config.from_name, "Noto");
        assert_eq!(config.username, "user");
        assert_eq!(config.password, "rahasia");
        assert_eq!(config.from_email, "no-reply@example.com");

        let port_465 = smtp_with(&[
            ("SMTP_HOST", " smtp.example.com "),
            ("SMTP_PORT", "465"),
            ("SMTP_FROM_EMAIL", "no-reply@example.com"),
        ])
        .expect("valid")
        .expect("aktif");
        assert_eq!(port_465.host, "smtp.example.com");
        assert_eq!(port_465.port, 465);
        assert_eq!(port_465.username, "");
    }

    #[test]
    fn smtp_menolak_port_atau_email_tidak_valid() {
        assert!(matches!(
            smtp_with(&[
                ("SMTP_HOST", "smtp.example.com"),
                ("SMTP_FROM_EMAIL", "bukan-email"),
            ]),
            Err(ConfigError::Invalid("SMTP_FROM_EMAIL"))
        ));
        assert!(matches!(
            smtp_with(&[
                ("SMTP_HOST", "smtp.example.com"),
                ("SMTP_FROM_EMAIL", "no-reply@example.com"),
                ("SMTP_PORT", "bukan-angka"),
            ]),
            Err(ConfigError::Invalid("SMTP_PORT"))
        ));
        assert!(matches!(
            smtp_with(&[("SMTP_HOST", "smtp.example.com")]),
            Err(ConfigError::Missing("SMTP_FROM_EMAIL"))
        ));
        assert!(matches!(
            smtp_with(&[
                ("SMTP_HOST", "smtp.example.com"),
                ("SMTP_FROM_EMAIL", "no-reply@example.com"),
                ("SMTP_PORT", "0"),
            ]),
            Err(ConfigError::Invalid("SMTP_PORT"))
        ));
        assert!(matches!(
            smtp_with(&[
                ("SMTP_HOST", "smtp example com"),
                ("SMTP_FROM_EMAIL", "no-reply@example.com"),
            ]),
            Err(ConfigError::Invalid("SMTP_HOST"))
        ));
        assert!(matches!(
            smtp_with(&[
                ("SMTP_HOST", "smtp.example.com"),
                ("SMTP_FROM_EMAIL", "a@b@c"),
            ]),
            Err(ConfigError::Invalid("SMTP_FROM_EMAIL"))
        ));
    }
}
