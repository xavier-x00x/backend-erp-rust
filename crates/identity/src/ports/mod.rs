//! Trait yang dibutuhkan domain dari dunia luar (repository).

pub mod pin_repository;
pub mod role_repository;
pub mod session_repository;
pub mod user_repository;

#[cfg(test)]
pub mod testing;
