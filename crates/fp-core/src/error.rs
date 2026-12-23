use fp_domain::DomainError;
use fp_fs::FsError;

#[derive(Debug, thiserror::Error)]
pub enum CoreError {
    #[error("filesystem: {0}")]
    Fs(#[from] FsError),
    #[error("domínio: {0}")]
    Domain(#[from] DomainError),
    #[error("limite excedido: {0}")]
    Limit(String),
    #[error("payload inválido: {0}")]
    InvalidPayload(String),
}
