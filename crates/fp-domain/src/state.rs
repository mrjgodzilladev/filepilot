use serde::{Deserialize, Serialize};

use crate::error::DomainError;

/// Estados candidatos de uma operação. Nomes são proposta de M0, não contrato
/// homologado. A semântica detalhada está em
/// `docs/governance/fp-gov-001/06-JOURNAL-STATE-MACHINE.md`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum OperationState {
    /// Item existe no plano; nada foi reivindicado.
    Planned,
    /// Reivindicado e revalidado (origem confere, destino ausente, raiz permitida).
    Validated,
    /// Intenção durável no journal; nenhum efeito irreversível iniciado.
    Prepared,
    /// Efeito em andamento (janela entre a decisão e o resultado observável).
    Executing,
    /// Efeito no filesystem ocorreu; ainda não verificado.
    Applied,
    /// Pós-condição conferida (destino íntegro; origem no estado esperado).
    Verified,
    /// Sucesso registrado de forma durável.
    Committed,
    /// Falha terminal com motivo; pode ter havido efeito parcial, sempre registrado.
    Failed,
    /// Estado não terminal que exige reconciliação humana/automática.
    RecoveryRequired,
    /// Conflito de destino; nenhum efeito foi aplicado nesta tentativa.
    Conflicted,
    /// Cancelado antes de qualquer efeito.
    Cancelled,
}

impl OperationState {
    #[must_use]
    pub fn is_terminal(self) -> bool {
        matches!(
            self,
            Self::Committed | Self::Failed | Self::Conflicted | Self::Cancelled
        )
    }

    /// Transições permitidas na execução normal. Recovery tem uma matriz
    /// separada e explícita (nunca reaproveita estas transições às cegas).
    #[must_use]
    pub fn can_transition_to(self, next: Self) -> bool {
        use OperationState::{
            Applied, Cancelled, Committed, Conflicted, Executing, Failed, Planned, Prepared,
            RecoveryRequired, Validated, Verified,
        };
        matches!(
            (self, next),
            (Planned, Validated)
                | (Planned, Conflicted)
                | (Planned, Failed)
                | (Planned, Cancelled)
                | (Validated, Prepared)
                | (Validated, Failed)
                | (Validated, Cancelled)
                | (Prepared, Executing)
                | (Prepared, Failed)
                | (Prepared, RecoveryRequired)
                | (Executing, Applied)
                | (Executing, Failed)
                | (Executing, RecoveryRequired)
                | (Applied, Verified)
                | (Applied, RecoveryRequired)
                | (Verified, Committed)
                | (RecoveryRequired, Committed)
                | (RecoveryRequired, Failed)
                | (RecoveryRequired, Conflicted)
        )
    }

    /// Transições que a recuperação pode aplicar, sempre com registro de
    /// evidência. Não cria efeitos no filesystem.
    #[must_use]
    pub fn recovery_decision_allowed(self, decision: Self) -> bool {
        !self.is_terminal()
            && self != Self::Planned
            && matches!(
                decision,
                Self::Committed | Self::Failed | Self::Conflicted | Self::RecoveryRequired
            )
    }

    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Planned => "PLANNED",
            Self::Validated => "VALIDATED",
            Self::Prepared => "PREPARED",
            Self::Executing => "EXECUTING",
            Self::Applied => "APPLIED",
            Self::Verified => "VERIFIED",
            Self::Committed => "COMMITTED",
            Self::Failed => "FAILED",
            Self::RecoveryRequired => "RECOVERY_REQUIRED",
            Self::Conflicted => "CONFLICTED",
            Self::Cancelled => "CANCELLED",
        }
    }
}

impl std::str::FromStr for OperationState {
    type Err = DomainError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(match s {
            "PLANNED" => Self::Planned,
            "VALIDATED" => Self::Validated,
            "PREPARED" => Self::Prepared,
            "EXECUTING" => Self::Executing,
            "APPLIED" => Self::Applied,
            "VERIFIED" => Self::Verified,
            "COMMITTED" => Self::Committed,
            "FAILED" => Self::Failed,
            "RECOVERY_REQUIRED" => Self::RecoveryRequired,
            "CONFLICTED" => Self::Conflicted,
            "CANCELLED" => Self::Cancelled,
            other => {
                return Err(DomainError::InvalidPayload(format!(
                    "estado desconhecido: {other}"
                )));
            }
        })
    }
}

#[cfg(test)]
mod tests {
    use super::OperationState::*;

    #[test]
    fn caminho_feliz_completo() {
        let path = [
            Planned, Validated, Prepared, Executing, Applied, Verified, Committed,
        ];
        for pair in path.windows(2) {
            assert!(
                pair[0].can_transition_to(pair[1]),
                "{:?} -> {:?}",
                pair[0],
                pair[1]
            );
        }
        assert!(Committed.is_terminal());
    }

    #[test]
    fn nao_pula_etapas() {
        assert!(!Planned.can_transition_to(Committed));
        assert!(!Validated.can_transition_to(Applied));
        assert!(!Prepared.can_transition_to(Committed));
        assert!(!Applied.can_transition_to(Committed));
    }

    #[test]
    fn terminal_nao_transiciona() {
        for t in [Committed, Failed, Conflicted, Cancelled] {
            for next in [Planned, Prepared, Committed, Failed] {
                assert!(!t.can_transition_to(next));
            }
        }
    }

    #[test]
    fn recovery_so_decide_destino_explicito() {
        assert!(Applied.recovery_decision_allowed(Committed));
        assert!(Executing.recovery_decision_allowed(RecoveryRequired));
        assert!(!Applied.recovery_decision_allowed(Applied));
        assert!(!Committed.recovery_decision_allowed(Committed));
        assert!(!Planned.recovery_decision_allowed(Committed));
    }
}
