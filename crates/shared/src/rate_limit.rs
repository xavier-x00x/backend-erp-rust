//! Pembatas laju sederhana berbasis memori proses.
//!
//! Dipakai `/identity/login` (maksimum 5 percobaan per menit per email+IP).
//! Tidak memakai Redis karena proyek ini tanpa layanan tambahan; konsekuensinya
//! hitungan terpisah per proses dan hilang saat aplikasi restart.

use std::{
    collections::HashMap,
    sync::Mutex,
    time::{Duration, Instant},
};

use crate::error::AppError;

/// Batas jumlah entri sebelum peta dibersihkan dari entri kedaluwarsa.
const MAX_ENTRIES: usize = 10_000;

/// Penghitung percobaan dengan jendela waktu tetap.
pub struct RateLimiter {
    max_attempts: u32,
    window: Duration,
    hits: Mutex<HashMap<String, (Instant, u32)>>,
}

impl RateLimiter {
    /// Membuat pembatas dengan kuota `max_attempts` per `window`.
    pub fn new(max_attempts: u32, window: Duration) -> Self {
        Self {
            max_attempts,
            window,
            hits: Mutex::new(HashMap::new()),
        }
    }

    /// Mencatat satu percobaan untuk `key`.
    ///
    /// Mengembalikan `429` bila kuota pada jendela berjalan sudah habis.
    pub fn check(&self, key: &str) -> Result<(), AppError> {
        let now = Instant::now();

        // Lock hanya dipegang di dalam fungsi sinkron ini, tidak melewati await
        // (aturan 16.2).
        let mut hits = self
            .hits
            .lock()
            .map_err(|_| AppError::Internal(anyhow::anyhow!("lock rate limiter rusak")))?;

        if hits.len() > MAX_ENTRIES {
            hits.retain(|_, (start, _)| now.duration_since(*start) < self.window);
        }

        let entry = hits.entry(key.to_string()).or_insert((now, 0));
        if now.duration_since(entry.0) >= self.window {
            *entry = (now, 0);
        }

        if entry.1 >= self.max_attempts {
            return Err(AppError::rate_limited(
                "terlalu banyak percobaan login, coba lagi dalam satu menit",
            ));
        }

        entry.1 += 1;
        Ok(())
    }

    /// Menghapus hitungan `key`, dipanggil setelah login berhasil agar pengguna
    /// sah tidak ikut terkena batas.
    pub fn reset(&self, key: &str) {
        if let Ok(mut hits) = self.hits.lock() {
            hits.remove(key);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn percobaan_keenam_ditolak() {
        let limiter = RateLimiter::new(5, Duration::from_secs(60));

        for _ in 0..5 {
            limiter.check("email:127.0.0.1").expect("masih dalam kuota");
        }

        let err = limiter
            .check("email:127.0.0.1")
            .expect_err("percobaan keenam harus ditolak");

        assert!(matches!(err, AppError::RateLimited(_)));
    }

    #[test]
    fn reset_membuka_kuota_kembali() {
        let limiter = RateLimiter::new(1, Duration::from_secs(60));

        limiter.check("email:127.0.0.1").expect("percobaan pertama");
        limiter.reset("email:127.0.0.1");

        limiter
            .check("email:127.0.0.1")
            .expect("setelah reset boleh lagi");
    }

    #[test]
    fn kunci_berbeda_tidak_saling_memengaruhi() {
        let limiter = RateLimiter::new(1, Duration::from_secs(60));

        limiter.check("a").expect("kuota kunci a");
        limiter.check("b").expect("kuota kunci b");
    }
}
