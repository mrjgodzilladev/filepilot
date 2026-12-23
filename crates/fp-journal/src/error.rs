use fp_domain::OperationState;

#[derive(Debug, thiserror::Error)]
pub enum JournalError {
    #[error("SQLite: {0}")]
    Sqlite(#[from] rusqlite::Error),
    #[error("serialização JSON: {0}")]
    Json(#[from] serde_json::Error),
    #[error("domínio: {0}")]
    Domain(#[from] fp_domain::DomainError),
    #[error("transição inválida: {from:?} -> {to:?}")]
    InvalidTransition {
        from: OperationState,
        to: OperationState,
    },
    #[error("falha de journal injetada no estado {0:?}")]
    InjectedFault(OperationState),
    #[error("operação {0} não encontrada")]
    NotFound(i64),
    #[error("operação {0} não é recuperável a partir de {1:?}")]
    NotRecoverable(i64, OperationState),
    #[error("schema incompatível: encontrado {found}, esperado {expected}")]
    SchemaVersion { found: u32, expected: u32 },
    #[error("journal corrompido: {0}")]
    Corrupt(String),
    #[error("operação {0} não é terminal após recuperação: {1:?}")]
    RecoveryIncomplete(i64, OperationState),
}
