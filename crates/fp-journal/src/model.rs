use fp_domain::{FileFingerprint, OperationKind, OperationState, RelPath};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

/// Efeito esperado registrado no journal **antes** de qualquer ação.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExpectedEffect {
    /// Impressão digital da origem no momento do planejamento.
    pub src: FileFingerprint,
    /// O destino deve estar ausente. O MVP nunca planeja substituição.
    pub dst_absent: bool,
}

/// Operação a inserir no journal.
#[derive(Debug, Clone)]
pub struct NewOperation {
    pub kind: OperationKind,
    pub src_root: PathBuf,
    pub src_rel: RelPath,
    pub dst_root: PathBuf,
    pub dst_rel: RelPath,
    pub expected: ExpectedEffect,
}

/// Linha materializada de uma operação.
#[derive(Debug, Clone)]
pub struct OperationRow {
    pub id: i64,
    pub session_id: String,
    pub seq: u32,
    pub kind: String,
    pub src_root: PathBuf,
    pub src_rel: RelPath,
    pub dst_root: PathBuf,
    pub dst_rel: RelPath,
    pub expected: ExpectedEffect,
    pub state: OperationState,
    pub worker: Option<String>,
    pub result: Option<serde_json::Value>,
    pub error: Option<String>,
}

#[derive(Debug, Clone)]
pub struct EventRow {
    pub id: i64,
    pub operation_id: i64,
    pub state: String,
    pub at: i64,
    pub detail: Option<String>,
}

#[derive(Debug, Clone)]
pub struct SessionRow {
    pub id: String,
    pub mode: String,
    pub note: String,
    pub created_at: i64,
}
