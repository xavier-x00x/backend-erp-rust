//! Implementasi port dengan sqlx.

pub mod number_sequence_repository;
pub mod proposal_repository;

pub use number_sequence_repository::SqlxNumberSequenceRepository;
pub use proposal_repository::SqlxProposalRepository;
