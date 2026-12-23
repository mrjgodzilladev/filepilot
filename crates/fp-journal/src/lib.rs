#![deny(unsafe_code)]
//! Journal durável e máquina de estados de operações.
//!
//! O journal é um **log de intenção e de evidência**, não uma transação
//! distribuída com o filesystem. Entre um `COMMIT` no SQLite e um `rename(2)`
//! não existe atomicidade global; a recuperação reconcilia os dois lados.

pub mod error;
pub mod journal;
pub mod model;
pub mod recovery;

pub use error::JournalError;
pub use journal::{CheckpointResult, Journal};
pub use model::{EventRow, ExpectedEffect, NewOperation, OperationRow, SessionRow};
pub use recovery::{FsProbe, Observation, RecoveryAction, recover, recover_with_limit};
