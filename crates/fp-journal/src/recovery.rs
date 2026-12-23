use std::path::Path;

use fp_domain::{ContentHash, FileFingerprint, FileIdentity, OperationState, RelPath};

use crate::error::JournalError;
use crate::journal::Journal;

/// O que foi observado no filesystem para uma das pontas da operação.
#[derive(Debug, Clone, Default)]
pub struct Observation {
    /// `None` significa que a observação falhou (ver `error`).
    pub exists: Option<bool>,
    pub identity: Option<FileIdentity>,
    pub content: Option<ContentHash>,
    pub error: Option<String>,
}

impl Observation {
    #[must_use]
    pub fn absent() -> Self {
        Self {
            exists: Some(false),
            ..Self::default()
        }
    }

    #[must_use]
    pub fn present(identity: FileIdentity, content: Option<ContentHash>) -> Self {
        Self {
            exists: Some(true),
            identity: Some(identity),
            content,
            error: None,
        }
    }

    #[must_use]
    pub fn failed(message: impl Into<String>) -> Self {
        Self {
            exists: None,
            error: Some(message.into()),
            ..Self::default()
        }
    }

    fn matches_content(&self, expected: &FileFingerprint) -> bool {
        match (&self.content, &expected.content) {
            (Some(now), Some(then)) => now.hex == then.hex && now.size == then.size,
            _ => false,
        }
    }

    fn matches_object(&self, expected: &FileFingerprint) -> bool {
        self.identity
            .is_some_and(|ident| ident.same_object(&expected.identity))
    }

    #[must_use]
    pub fn describe(&self) -> String {
        if let Some(err) = &self.error {
            return format!("erro={err}");
        }
        match self.exists {
            Some(false) => "ausente".to_string(),
            Some(true) => {
                let ident = self.identity.map_or_else(
                    || "?".into(),
                    |i| format!("dev={} ino={} size={}", i.dev, i.ino, i.size),
                );
                let hash = self.content.as_ref().map_or_else(
                    || "-".into(),
                    |c| c.hex.chars().take(12).collect::<String>(),
                );
                format!("presente({ident}, hash={hash})")
            }
            None => "desconhecido".to_string(),
        }
    }
}

/// Sonda de filesystem usada pela recuperação. Implementações reais ficam no
/// harness; o núcleo só depende do contrato e nunca toca em caminho arbitrário.
pub trait FsProbe {
    fn observe(&self, root: &Path, rel: &RelPath) -> Observation;
}

#[derive(Debug, Clone)]
pub struct RecoveryAction {
    pub op_id: i64,
    pub from: OperationState,
    pub to: OperationState,
    pub rationale: String,
}

/// Reconcilia todas as operações não terminais. Cada decisão é registrada com
/// evidência (estado da origem e do destino no momento).
pub fn recover(
    journal: &mut Journal,
    probe: &dyn FsProbe,
) -> Result<Vec<RecoveryAction>, JournalError> {
    recover_with_limit(journal, probe, usize::MAX)
}

/// Igual a [`recover`], mas para após `max_decisions` decisões. Usado para
/// simular crash durante a recuperação e provar que ela é idempotente.
pub fn recover_with_limit(
    journal: &mut Journal,
    probe: &dyn FsProbe,
    max_decisions: usize,
) -> Result<Vec<RecoveryAction>, JournalError> {
    let mut actions = Vec::new();
    if max_decisions == 0 {
        return Ok(actions);
    }
    for op in journal.nonterminal()? {
        if op.state == OperationState::Planned {
            // Nada foi feito; claim órfão é liberado, sem decisão de recuperação.
            continue;
        }
        let src = probe.observe(&op.src_root, &op.src_rel);
        let dst = probe.observe(&op.dst_root, &op.dst_rel);
        let (decision, rationale) = reconcile(&op.expected.src, &src, &dst);
        let from = journal.recover_decision(
            op.id,
            decision,
            &rationale,
            &src.describe(),
            &dst.describe(),
        )?;
        actions.push(RecoveryAction {
            op_id: op.id,
            from,
            to: decision,
            rationale,
        });
        if actions.len() >= max_decisions {
            break;
        }
    }
    Ok(actions)
}

/// Regras conservadoras: na dúvida, `RECOVERY_REQUIRED`. Nunca apaga.
fn reconcile(
    expected: &FileFingerprint,
    src: &Observation,
    dst: &Observation,
) -> (OperationState, String) {
    if let Some(err) = &src.error {
        return (
            OperationState::RecoveryRequired,
            format!("erro ao observar a origem: {err}"),
        );
    }
    if let Some(err) = &dst.error {
        return (
            OperationState::RecoveryRequired,
            format!("erro ao observar o destino: {err}"),
        );
    }
    match (src.exists, dst.exists) {
        (_, Some(true)) if dst.matches_content(expected) => {
            if src.exists == Some(false) {
                (
                    OperationState::Committed,
                    "destino verificado por conteúdo; origem ausente".into(),
                )
            } else if src.matches_object(expected) || src.matches_content(expected) {
                (
                    OperationState::RecoveryRequired,
                    "origem e destino existem com o mesmo conteúdo; nenhuma remoção automática"
                        .into(),
                )
            } else {
                (
                    OperationState::RecoveryRequired,
                    "destino publicado, mas o caminho de origem está ocupado por outro arquivo"
                        .into(),
                )
            }
        }
        (_, Some(true)) => (
            OperationState::RecoveryRequired,
            "destino existe mas não confere com o conteúdo planejado".into(),
        ),
        (Some(false), Some(false)) => (
            OperationState::RecoveryRequired,
            "origem e destino ausentes; requer investigação".into(),
        ),
        (Some(true), Some(false)) => {
            if src.matches_object(expected) {
                (
                    OperationState::Failed,
                    "nada foi aplicado; origem intacta (não há retry automático)".into(),
                )
            } else {
                (
                    OperationState::Failed,
                    "nada foi aplicado, mas a origem mudou; requer revisão".into(),
                )
            }
        }
        _ => (
            OperationState::RecoveryRequired,
            "observação inconclusiva".into(),
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn expected() -> FileFingerprint {
        FileFingerprint {
            identity: FileIdentity {
                dev: 1,
                ino: 10,
                size: 5,
                mtime_ns: 100,
                ctime_ns: 100,
                mode: 0o100_644,
                nlink: 1,
            },
            content: Some(ContentHash::blake3("abc", 5)),
        }
    }

    fn present(hash: &str) -> Observation {
        Observation::present(
            FileIdentity {
                dev: 1,
                ino: 10,
                size: 5,
                mtime_ns: 100,
                ctime_ns: 100,
                mode: 0o100_644,
                nlink: 1,
            },
            Some(ContentHash::blake3(hash, 5)),
        )
    }

    #[test]
    fn destino_ok_origem_ausente_commita() {
        assert_eq!(
            reconcile(&expected(), &Observation::absent(), &present("abc")).0,
            OperationState::Committed
        );
    }

    #[test]
    fn duas_copias_exigem_revisao() {
        assert_eq!(
            reconcile(&expected(), &present("abc"), &present("abc")).0,
            OperationState::RecoveryRequired
        );
    }

    #[test]
    fn destino_divergente_exige_revisao() {
        assert_eq!(
            reconcile(&expected(), &Observation::absent(), &present("zzz")).0,
            OperationState::RecoveryRequired
        );
    }

    #[test]
    fn nada_aplicado_origem_intacta_falha_sem_retry() {
        let (state, why) = reconcile(&expected(), &present("abc"), &Observation::absent());
        assert_eq!(state, OperationState::Failed);
        assert!(why.contains("nada foi aplicado"));
    }

    #[test]
    fn ambos_ausentes_exige_revisao() {
        assert_eq!(
            reconcile(&expected(), &Observation::absent(), &Observation::absent()).0,
            OperationState::RecoveryRequired
        );
    }

    #[test]
    fn erro_de_sonda_nunca_commita() {
        assert_eq!(
            reconcile(&expected(), &Observation::failed("EACCES"), &present("abc")).0,
            OperationState::RecoveryRequired
        );
    }
}
