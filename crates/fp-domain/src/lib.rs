#![deny(unsafe_code)]
//! Núcleo de domínio do FilePilot (codinome interno).
//!
//! Este crate é independente de UI, de Tauri e de qualquer plataforma. Ele define
//! as identidades, estados, planos e regras que o restante do sistema deve
//! respeitar. A lógica de segurança nunca depende da interface gráfica.

pub mod error;
pub mod identity;
pub mod path;
pub mod plan;
pub mod rule;
pub mod state;

pub use error::DomainError;
pub use identity::{ContentHash, FileFingerprint, FileIdentity, HashAlgorithm};
pub use path::{RelPath, RootId, ScopedPath};
pub use plan::{OperationKind, PlanItem, PlanStatus, RiskLevel};
pub use rule::{Action, Condition, Decision, EntryKind, Rule, RuleSet};
pub use state::OperationState;
