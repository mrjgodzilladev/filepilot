//! Executor **experimental** do harness. Só opera em fixtures permitidas.
//! O produto M0 não expõe executor utilizável sobre arquivos reais.

use std::io::ErrorKind;
use std::os::fd::AsFd;

use fp_domain::{OperationState, RelPath};
use fp_fs::{
    FsError, RootHandle,
    identity::{identify_at, identity_of, lstat_at, open_verified_source, revalidate_source},
    rename::rename_noreplace,
    resolve::resolve_parent,
    sync::fsync_dir,
};
use fp_journal::{ExpectedEffect, Journal, JournalError, NewOperation, OperationRow};
use serde_json::json;

use crate::fixture::assert_fixture_path;

#[derive(Debug, thiserror::Error)]
pub enum HarnessError {
    #[error("filesystem: {0}")]
    Fs(#[from] FsError),
    #[error("journal: {0}")]
    Journal(#[from] JournalError),
    #[error("I/O: {0}")]
    Io(#[from] std::io::Error),
    #[error("recusado: {0}")]
    Refused(String),
    #[error("bloqueado pela política: {0}")]
    Blocked(String),
    #[error("pós-verificação falhou: {0}")]
    PostCheck(String),
    #[error("fixture inválida: {0}")]
    UnsafeFixture(String),
}

#[derive(Debug, Default)]
pub struct ExecReport {
    pub committed: usize,
    pub failed: usize,
    pub errors: Vec<String>,
}

fn crash(point: &str) {
    if std::env::var("FP_CRASH_AT").ok().as_deref() == Some(point) {
        eprintln!("CRASH injetado em {point}");
        std::process::exit(42);
    }
}

fn not_found(err: &FsError) -> bool {
    matches!(err, FsError::Io(io) if io.kind() == ErrorKind::NotFound)
}

/// Registra a falha de `renameat2` de forma durável: o rename é atômico e não
/// deixou efeito, então a operação pode ir para `FAILED` com o motivo gravado
/// (antes ficava presa em `EXECUTING` sem erro).
fn mark_rename_failure(
    journal: &mut Journal,
    op_id: i64,
    err: &FsError,
) -> Result<(), HarnessError> {
    journal.set_error(op_id, &format!("RENAME_FAILED: {err}"))?;
    journal.transition(op_id, OperationState::Failed)?;
    Ok(())
}

/// Executa todos os itens reivindicáveis de uma sessão.
pub fn execute_session(
    journal: &mut Journal,
    session: &str,
    worker: &str,
) -> Result<ExecReport, HarnessError> {
    let mut report = ExecReport::default();
    while let Some(op) = journal.claim_next(session, worker)? {
        match execute_one(journal, &op) {
            Ok(()) => report.committed += 1,
            Err(HarnessError::Journal(err)) => {
                report.failed += 1;
                report.errors.push(format!("#{}: {err}", op.id));
                return Err(HarnessError::Journal(err));
            }
            Err(err) => {
                report.failed += 1;
                report.errors.push(format!("#{}: {err}", op.id));
            }
        }
    }
    Ok(report)
}

/// Executa um item já reivindicado, com journal em cada fronteira.
pub fn execute_one(journal: &mut Journal, op: &OperationRow) -> Result<(), HarnessError> {
    assert_fixture_path(&op.src_root).map_err(HarnessError::UnsafeFixture)?;
    assert_fixture_path(&op.dst_root).map_err(HarnessError::UnsafeFixture)?;
    let src_root = RootHandle::open(&op.src_root)?;
    let dst_root = RootHandle::open(&op.dst_root)?;
    let src = resolve_parent(&src_root, &op.src_rel)?;
    let dst = resolve_parent(&dst_root, &op.dst_rel)?;

    match lstat_at(&dst.parent, &dst.name) {
        Ok(_) => {
            journal.transition(op.id, OperationState::Failed)?;
            journal.set_error(op.id, "CONFLICT_DEST_EXISTS")?;
            return Err(HarnessError::Refused("destino já existe".into()));
        }
        Err(err) if not_found(&err) => {}
        Err(err) => {
            journal.transition(op.id, OperationState::Failed)?;
            journal.set_error(op.id, &format!("destino inacessível: {err}"))?;
            return Err(err.into());
        }
    }

    let (file, current) = match open_verified_source(&src.parent, &src.name, &op.expected.src) {
        Ok(value) => value,
        Err(err) => {
            journal.transition(op.id, OperationState::Failed)?;
            journal.set_error(op.id, &err.to_string())?;
            return Err(err.into());
        }
    };

    journal.transition(op.id, OperationState::Validated)?;
    journal.transition(op.id, OperationState::Prepared)?;
    crash("PREPARED");
    journal.transition(op.id, OperationState::Executing)?;
    crash("EXECUTING");

    let src_dev = fp_sys::linux::fstat(src.parent.as_fd())?.dev;
    let dst_dev = fp_sys::linux::fstat(dst.parent.as_fd())?.dev;
    if src_dev != dst_dev {
        journal.transition(op.id, OperationState::Failed)?;
        journal.set_error(op.id, "CROSS_FILESYSTEM_BLOCKED")?;
        return Err(HarnessError::Blocked(
            "movimento entre sistemas de arquivos bloqueado no MVP".into(),
        ));
    }

    // Revalida o nome imediatamente antes do efeito por nome. Reduz a janela
    // TOCTOU; não a elimina (ver docs/governance/fp-gov-002b/03-TOCTOU.md).
    if let Err(err) = revalidate_source(&src.parent, &src.name, &file) {
        journal.set_error(op.id, &format!("SOURCE_REVALIDATION_FAILED: {err}"))?;
        journal.transition(op.id, OperationState::RecoveryRequired)?;
        return Err(err.into());
    }

    match rename_noreplace(&src.parent, &src.name, &dst.parent, &dst.name) {
        Ok(()) => {}
        Err(err) => {
            mark_rename_failure(journal, op.id, &err)?;
            return Err(err.into());
        }
    }
    crash("AFTER_RENAME");

    let moved = match lstat_at(&dst.parent, &dst.name) {
        Ok(moved) => moved,
        Err(err) => {
            journal.set_error(op.id, &format!("POST_RENAME_LSTAT_FAILED: {err}"))?;
            journal.transition(op.id, OperationState::RecoveryRequired)?;
            return Err(err.into());
        }
    };
    let opened = identity_of(&file)?;
    if !moved.same_object(&opened) {
        journal.transition(op.id, OperationState::RecoveryRequired)?;
        return Err(HarnessError::PostCheck(
            "destino não corresponde ao descritor aberto".into(),
        ));
    }
    fsync_dir(&src.parent)?;
    fsync_dir(&dst.parent)?;
    journal.set_result(
        op.id,
        &json!({
            "dst_dev": moved.dev,
            "dst_ino": moved.ino,
            "dst_size": moved.size,
            "dst_sha256_blake3": current.content.map(|c| c.hex),
        }),
    )?;
    journal.transition(op.id, OperationState::Applied)?;
    journal.transition(op.id, OperationState::Verified)?;
    journal.transition(op.id, OperationState::Committed)?;
    Ok(())
}

/// Prepara o undo somente se o destino ainda confere e a origem não foi recriada.
/// Retorna o id da nova sessão de undo (o chamador a executa).
pub fn plan_undo(journal: &mut Journal, op_id: i64) -> Result<String, HarnessError> {
    let op = journal
        .operation(op_id)?
        .ok_or_else(|| HarnessError::Refused("operação inexistente".into()))?;
    if op.state != OperationState::Committed {
        return Err(HarnessError::Refused(format!(
            "operação não está COMMITTED: {:?}",
            op.state
        )));
    }
    assert_fixture_path(&op.dst_root).map_err(HarnessError::UnsafeFixture)?;
    assert_fixture_path(&op.src_root).map_err(HarnessError::UnsafeFixture)?;
    let dst_root = RootHandle::open(&op.dst_root)?;
    let dst = resolve_parent(&dst_root, &op.dst_rel)?;
    let current = match identify_at(&dst.parent, &dst.name, true) {
        Ok(fingerprint) => fingerprint,
        Err(err) => {
            journal.record_note(
                op_id,
                "UNDO_REFUSED",
                &format!("destino inacessível ou ausente: {err}"),
            )?;
            return Err(HarnessError::Refused(
                "destino inacessível ou ausente".into(),
            ));
        }
    };
    if !current.same_content(&op.expected.src) {
        journal.record_note(op_id, "UNDO_REFUSED", "destino modificado desde a operação")?;
        return Err(HarnessError::Refused("destino modificado".into()));
    }
    let src_root = RootHandle::open(&op.src_root)?;
    let src = resolve_parent(&src_root, &op.src_rel)?;
    match lstat_at(&src.parent, &src.name) {
        Ok(_) => {
            journal.record_note(op_id, "UNDO_REFUSED", "caminho de origem recriado")?;
            return Err(HarnessError::Refused("origem recriada".into()));
        }
        Err(err) if not_found(&err) => {}
        Err(err) => return Err(err.into()),
    }
    let inverse = NewOperation {
        kind: fp_domain::OperationKind::Undo,
        src_root: op.dst_root.clone(),
        src_rel: op.dst_rel.clone(),
        dst_root: op.src_root.clone(),
        dst_rel: op.src_rel.clone(),
        expected: ExpectedEffect {
            src: current,
            dst_absent: true,
        },
    };
    Ok(journal.create_session("undo", &format!("inverso da operação {op_id}"), &[inverse])?)
}

/// Cria uma sessão de execução a partir de pares (origem, destino) já validados
/// pelo caller. O harness recalcula as impressões digitais no momento da criação.
pub fn plan_move(
    journal: &mut Journal,
    root_a: &std::path::Path,
    root_b: &std::path::Path,
    pairs: &[(RelPath, RelPath)],
) -> Result<String, HarnessError> {
    let a = RootHandle::open(root_a)?;
    let b = RootHandle::open(root_b)?;
    let mut ops = Vec::new();
    for (src_rel, dst_rel) in pairs {
        let src = resolve_parent(&a, src_rel)?;
        let _dst = resolve_parent(&b, dst_rel)?;
        let fingerprint = identify_at(&src.parent, &src.name, true)?;
        ops.push(NewOperation {
            kind: fp_domain::OperationKind::Move,
            src_root: root_a.to_path_buf(),
            src_rel: src_rel.clone(),
            dst_root: root_b.to_path_buf(),
            dst_rel: dst_rel.clone(),
            expected: ExpectedEffect {
                src: fingerprint,
                dst_absent: true,
            },
        });
    }
    Ok(journal.create_session("move", "harness M0", &ops)?)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fixture::Fixture;
    use fp_domain::{ContentHash, FileFingerprint, FileIdentity};
    use fp_journal::{ExpectedEffect, NewOperation};

    #[test]
    fn falha_de_rename_registra_erro_e_estado_final() {
        let f = Fixture::new("rename-failure");
        let mut journal = Journal::open(&f.journal_path()).unwrap();
        let op = NewOperation {
            kind: fp_domain::OperationKind::Move,
            src_root: f.a(),
            src_rel: RelPath::new("x.txt").unwrap(),
            dst_root: f.b(),
            dst_rel: RelPath::new("y.txt").unwrap(),
            expected: ExpectedEffect {
                src: FileFingerprint {
                    identity: FileIdentity {
                        dev: 1,
                        ino: 2,
                        size: 3,
                        mtime_ns: 4,
                        ctime_ns: 5,
                        mode: 0o100_644,
                        nlink: 1,
                    },
                    content: Some(ContentHash::blake3("aa", 3)),
                },
                dst_absent: true,
            },
        };
        let sid = journal.create_session("move", "", &[op]).unwrap();
        let claimed = journal.claim_next(&sid, "w").unwrap().unwrap();
        for state in [
            OperationState::Validated,
            OperationState::Prepared,
            OperationState::Executing,
        ] {
            journal.transition(claimed.id, state).unwrap();
        }
        let err = FsError::Io(std::io::Error::from_raw_os_error(fp_sys::linux::EEXIST));
        mark_rename_failure(&mut journal, claimed.id, &err).unwrap();
        let row = journal.operation(claimed.id).unwrap().unwrap();
        assert_eq!(row.state, OperationState::Failed);
        assert!(row.error.unwrap().contains("RENAME_FAILED"));
    }
}
