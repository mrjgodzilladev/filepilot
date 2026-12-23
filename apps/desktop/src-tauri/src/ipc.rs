//! Erros tipados da fronteira IPC.
//!
//! Regras:
//! - o código é estável e legível por máquina; a mensagem é curta e para humano;
//! - nenhuma mensagem inclui caminho absoluto, raiz do operador ou detalhe
//!   interno que ajude a enumerar o sistema;
//! - “raiz inexistente” e “raiz não autorizada” compartilham
//!   [`IpcErrorCode::RootNotAuthorized`] de propósito: o registro de raízes é a
//!   lista de autorização e não deve virar oráculo de existência.

use serde::Serialize;

/// Códigos estáveis do contrato IPC.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum IpcErrorCode {
    /// Payload malformado, campo desconhecido ou valor fora da faixa.
    InvalidArgument,
    /// ID de raiz ausente do registro de autorização da sessão.
    RootNotAuthorized,
    /// ID de operação desconhecido (nunca existiu ou foi podado).
    OperationNotFound,
    /// Limite de varreduras simultâneas atingido.
    ConcurrencyLimit,
    /// Teto de recurso do backend atingido (itens, bytes, nomes…).
    ResourceLimit,
    /// Falha de leitura/scan no filesystem autorizado.
    ReadFailed,
    /// Falha interna (mutex envenenado, thread não iniciada).
    Internal,
}

/// Erro serializável devolvido por comandos IPC.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct IpcError {
    pub code: IpcErrorCode,
    pub message: String,
}

impl IpcError {
    #[must_use]
    pub fn new(code: IpcErrorCode, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
        }
    }

    #[must_use]
    pub fn invalid_argument(message: impl Into<String>) -> Self {
        Self::new(IpcErrorCode::InvalidArgument, message)
    }

    #[must_use]
    pub fn root_not_authorized(root_id: u64) -> Self {
        Self::new(
            IpcErrorCode::RootNotAuthorized,
            format!("raiz {root_id} não autorizada nesta sessão"),
        )
    }

    #[must_use]
    pub fn operation_not_found(operation_id: u64) -> Self {
        Self::new(
            IpcErrorCode::OperationNotFound,
            format!("operação {operation_id} não encontrada (finalizada e podada?)"),
        )
    }

    #[must_use]
    pub fn internal(message: impl Into<String>) -> Self {
        Self::new(IpcErrorCode::Internal, message)
    }
}

impl std::fmt::Display for IpcError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:?}: {}", self.code, self.message)
    }
}

impl std::error::Error for IpcError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn serializa_com_codigo_estavel_e_sem_caminho() {
        let error = IpcError::root_not_authorized(9);
        let json = serde_json::to_string(&error).unwrap();
        assert!(json.contains("ROOT_NOT_AUTHORIZED"), "{json}");
        assert!(!json.contains("/home"), "{json}");
        assert_eq!(error.code, IpcErrorCode::RootNotAuthorized);
    }

    #[test]
    fn display_nao_esconde_o_codigo() {
        let text = IpcError::invalid_argument("campo x desconhecido").to_string();
        assert!(text.contains("InvalidArgument"));
        assert!(text.contains("campo x desconhecido"));
    }
}
