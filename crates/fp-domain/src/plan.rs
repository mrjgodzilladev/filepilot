use serde::{Deserialize, Serialize};

use crate::identity::FileFingerprint;
use crate::path::ScopedPath;

/// Tipos de operação do MVP. `Copy` é permitido; `Delete` **não existe** por
/// decisão de escopo e invariante de segurança.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OperationKind {
    Move,
    Copy,
    Rename,
    Undo,
}

/// Situação de um item no plano. Qualquer variante diferente de `Ok` exige
/// explicação na UI e nunca é executada por padrão.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum PlanStatus {
    Ok,
    ConflictDestExists,
    InvalidPath,
    SourceMissing,
    SourceSymlink,
    SourceNotRegular,
    SourceUnreadable,
    SelfMove,
    SelfNoop,
    DuplicateSource,
    DuplicateDest,
    Cycle,
    CollisionNormalized,
    CollisionCase,
    NameTooLong,
    DestinationParentMissing,
}

impl PlanStatus {
    #[must_use]
    pub fn is_ok(self) -> bool {
        self == Self::Ok
    }

    #[must_use]
    pub fn requires_human(self) -> bool {
        matches!(
            self,
            Self::ConflictDestExists
                | Self::SelfMove
                | Self::SelfNoop
                | Self::DuplicateSource
                | Self::DuplicateDest
                | Self::Cycle
                | Self::CollisionNormalized
                | Self::CollisionCase
        )
    }
}

/// Risco exibido ao usuário. Não é uma probabilidade calculada; é uma
/// classificação conservadora baseada no que a operação fará.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RiskLevel {
    Low,
    Medium,
    High,
}

/// Uma linha de plano: operação proposta + decisão + explicação.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlanItem {
    pub kind: OperationKind,
    pub src: ScopedPath,
    pub dst: ScopedPath,
    pub status: PlanStatus,
    pub reasons: Vec<String>,
    pub risk: RiskLevel,
    pub exec_order: Option<u32>,
    pub expected_src: Option<FileFingerprint>,
}

impl PlanItem {
    #[must_use]
    pub fn explanation(&self) -> String {
        if self.reasons.is_empty() {
            return match self.status {
                PlanStatus::Ok => "nenhum conflito detectado".to_string(),
                _ => format!("{:?}", self.status),
            };
        }
        self.reasons.join("; ")
    }
}
