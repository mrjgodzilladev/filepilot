#[derive(Debug, thiserror::Error)]
pub enum FsError {
    #[error("erro de I/O: {0}")]
    Io(#[from] std::io::Error),
    #[error("caminho rejeitado pela política: {0}")]
    PathPolicy(String),
    #[error("tipo de arquivo não suportado: {0}")]
    UnsupportedType(String),
    #[error("identidade do arquivo mudou desde a prévia")]
    IdentityChanged,
    #[error("conteúdo do arquivo mudou desde a prévia")]
    ContentChanged,
    #[error("RENAME_NOREPLACE não é suportado neste sistema de arquivos")]
    RenameNoReplaceUnsupported,
    #[error("operação não suportada nesta plataforma")]
    UnsupportedPlatform,
    #[error("volume indisponível ou desconhecido: {0}")]
    VolumeUnknown(String),
}
