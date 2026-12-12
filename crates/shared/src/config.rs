//! Pembacaan konfigurasi aplikasi dari environment variable.
//!
//! `DATABASE_URL` dan `JWT_SECRET` sengaja tidak punya nilai default: aplikasi
//! harus gagal start dengan pesan jelas jika keduanya belum diisi.

/// Konfigurasi runtime yang dibaca sekali saat aplikasi start.
#[derive(Debug, Clone)]
pub struct Config {
    pub app_port: u16,
    pub database_url: String,
    pub jwt_secret: String,
    pub jwt_expiry_seconds: i64,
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
        })
    }
}

fn required(key: &'static str) -> Result<String, ConfigError> {
    std::env::var(key)
        .ok()
        .filter(|v| !v.trim().is_empty())
        .ok_or(ConfigError::Missing(key))
}
