use crate::state::OperationState;

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum DomainError {
    #[error("caminho vazio")]
    EmptyPath,
    #[error("caminho absoluto não é permitido: {0}")]
    AbsolutePath(String),
    #[error("travessia com '..' não é permitida: {0}")]
    ParentTraversal(String),
    #[error("caminho contém byte NUL")]
    NulByte,
    #[error("nome de arquivo excede o limite de {0} bytes")]
    NameTooLong(usize),
    #[error("regra inválida: {0}")]
    InvalidRule(String),
    #[error("transição de estado inválida: {from:?} -> {to:?}")]
    InvalidTransition {
        from: OperationState,
        to: OperationState,
    },
    #[error("payload inválido: {0}")]
    InvalidPayload(String),
}
