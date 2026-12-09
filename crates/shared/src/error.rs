//! Satu tipe error untuk seluruh aplikasi.
//!
//! Setiap error yang keluar dari handler HTTP harus berupa `AppError` agar
//! bentuk response konsisten. `anyhow` hanya dipakai sebagai sumber error
//! internal, bukan di signature handler.

use axum::{
    Json,
    http::StatusCode,
    response::{IntoResponse, Response},
};

use crate::response::ApiResponse;

#[derive(Debug, thiserror::Error)]
pub enum AppError {
    #[error("{0}")]
    Validation(String),
    #[error("{0}")]
    Unauthorized(String),
    #[error("{0}")]
    Forbidden(String),
    #[error("{0}")]
    NotFound(String),
    #[error("{0}")]
    Conflict(String),
    #[error("{0}")]
    RateLimited(String),
    #[error("kesalahan internal")]
    Internal(#[source] anyhow::Error),
}

impl AppError {
    pub fn validation(msg: impl Into<String>) -> Self {
        Self::Validation(msg.into())
    }

    pub fn unauthorized(msg: impl Into<String>) -> Self {
        Self::Unauthorized(msg.into())
    }

    pub fn forbidden(msg: impl Into<String>) -> Self {
        Self::Forbidden(msg.into())
    }

    pub fn not_found(msg: impl Into<String>) -> Self {
        Self::NotFound(msg.into())
    }

    pub fn conflict(msg: impl Into<String>) -> Self {
        Self::Conflict(msg.into())
    }

    pub fn rate_limited(msg: impl Into<String>) -> Self {
        Self::RateLimited(msg.into())
    }

    pub fn status(&self) -> StatusCode {
        match self {
            Self::Validation(_) => StatusCode::UNPROCESSABLE_ENTITY,
            Self::Unauthorized(_) => StatusCode::UNAUTHORIZED,
            Self::Forbidden(_) => StatusCode::FORBIDDEN,
            Self::NotFound(_) => StatusCode::NOT_FOUND,
            Self::Conflict(_) => StatusCode::CONFLICT,
            Self::RateLimited(_) => StatusCode::TOO_MANY_REQUESTS,
            Self::Internal(_) => StatusCode::INTERNAL_SERVER_ERROR,
        }
    }

    pub fn code(&self) -> &'static str {
        match self {
            Self::Validation(_) => "ERR_VALIDATION",
            Self::Unauthorized(_) => "ERR_UNAUTHORIZED",
            Self::Forbidden(_) => "ERR_FORBIDDEN",
            Self::NotFound(_) => "ERR_NOT_FOUND",
            Self::Conflict(_) => "ERR_CONFLICT",
            Self::RateLimited(_) => "ERR_RATE_LIMITED",
            Self::Internal(_) => "ERR_INTERNAL",
        }
    }
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        // Detail error internal hanya masuk log, tidak pernah ke klien.
        if let Self::Internal(err) = &self {
            tracing::error!(error = ?err, "internal error");
        }

        let body = ApiResponse::<()>::error(self.code(), self.to_string());

        (self.status(), Json(body)).into_response()
    }
}

/// Petakan pelanggaran foreign key menjadi error validasi (422).
///
/// Dipakai repository pada operasi create agar id relasi yang tidak ada
/// memberi pesan jelas, bukan error internal 500.
pub fn map_foreign_key_violation(err: sqlx::Error, message: &str) -> AppError {
    if err
        .as_database_error()
        .is_some_and(|error| error.is_foreign_key_violation())
    {
        AppError::validation(message)
    } else {
        err.into()
    }
}

/// Petakan pelanggaran unique key menjadi error konflik (409).
///
/// Dipakai repository pada operasi create dan update agar kode duplikat
/// memberi pesan jelas, bukan error internal 500.
pub fn map_unique_violation(err: sqlx::Error, message: &str) -> AppError {
    if err
        .as_database_error()
        .is_some_and(|error| error.is_unique_violation())
    {
        AppError::conflict(message)
    } else {
        err.into()
    }
}

/// Petakan pelanggaran unique key menjadi 409 dan pelanggaran foreign key
/// menjadi 422. Error lain diteruskan sebagai error internal.
pub fn map_write_violation(
    err: sqlx::Error,
    conflict_message: &str,
    foreign_key_message: &str,
) -> AppError {
    if err
        .as_database_error()
        .is_some_and(|error| error.is_unique_violation())
    {
        AppError::conflict(conflict_message)
    } else {
        map_foreign_key_violation(err, foreign_key_message)
    }
}

impl From<sqlx::Error> for AppError {
    fn from(err: sqlx::Error) -> Self {
        match err {
            sqlx::Error::RowNotFound => Self::not_found("data tidak ditemukan"),
            other => Self::Internal(anyhow::Error::new(other)),
        }
    }
}
