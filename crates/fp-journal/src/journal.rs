use std::cell::Cell;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use fp_domain::OperationState;
use fp_domain::path::{os_str_from_db_bytes, os_str_to_db_bytes};
use rusqlite::{Connection, OptionalExtension, TransactionBehavior, params};

use crate::error::JournalError;
use crate::model::{EventRow, NewOperation, OperationRow};

pub const SCHEMA_VERSION: u32 = 1;

const MIGRATION_1: &str = r#"
CREATE TABLE sessions (
    id TEXT PRIMARY KEY,
    mode TEXT NOT NULL,
    note TEXT NOT NULL DEFAULT '',
    created_at INTEGER NOT NULL
) STRICT;

CREATE TABLE operations (
    id INTEGER PRIMARY KEY,
    session_id TEXT NOT NULL REFERENCES sessions(id) ON DELETE CASCADE,
    seq INTEGER NOT NULL,
    kind TEXT NOT NULL,
    src_root BLOB NOT NULL,
    src_rel BLOB NOT NULL,
    dst_root BLOB NOT NULL,
    dst_rel BLOB NOT NULL,
    expected TEXT NOT NULL,
    state TEXT NOT NULL,
    worker TEXT,
    result TEXT,
    error TEXT,
    created_at INTEGER NOT NULL,
    updated_at INTEGER NOT NULL,
    UNIQUE(session_id, seq)
) STRICT;

CREATE TABLE events (
    id INTEGER PRIMARY KEY,
    operation_id INTEGER NOT NULL REFERENCES operations(id) ON DELETE CASCADE,
    state TEXT NOT NULL,
    at INTEGER NOT NULL,
    detail TEXT
) STRICT;

CREATE TABLE recovery_records (
    id INTEGER PRIMARY KEY,
    operation_id INTEGER NOT NULL REFERENCES operations(id) ON DELETE CASCADE,
    observed_src TEXT NOT NULL,
    observed_dst TEXT NOT NULL,
    decision TEXT NOT NULL,
    rationale TEXT NOT NULL,
    at INTEGER NOT NULL
) STRICT;

CREATE INDEX idx_operations_session_state ON operations(session_id, state, seq);
CREATE INDEX idx_events_operation ON events(operation_id, id);
"#;

fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_millis() as i64)
}

/// Resultado real de `PRAGMA wal_checkpoint(TRUNCATE)`.
///
/// `busy == true` significa que um leitor (ou outro processo) impediu o
/// checkpoint: o WAL **não** foi truncado, mesmo que a chamada não tenha erro.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CheckpointResult {
    pub busy: bool,
    /// Tamanho do WAL em páginas no início.
    pub log: i64,
    /// Páginas efetivamente checkpointadas.
    pub checkpointed: i64,
}

/// Conexão única ao journal. Não é `Sync`; cada worker/processo abre a própria.
pub struct Journal {
    conn: Connection,
    fault: Cell<Option<OperationState>>,
    path: PathBuf,
}

impl std::fmt::Debug for Journal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Journal")
            .field("path", &self.path)
            .field("fault", &self.fault.get())
            .finish_non_exhaustive()
    }
}

impl Journal {
    pub fn open(path: &Path) -> Result<Self, JournalError> {
        Self::open_with_fault(path, None)
    }

    /// `fault` injeta uma falha única na transição para o estado indicado.
    pub fn open_with_fault(
        path: &Path,
        fault: Option<OperationState>,
    ) -> Result<Self, JournalError> {
        let conn = Connection::open(path)?;
        conn.busy_timeout(Duration::from_secs(15))?;
        // Ler a versão ANTES de qualquer PRAGMA que escreva no arquivo: abrir um
        // journal de schema futuro com uma versão antiga não deve modificá-lo.
        let current: u32 = conn.pragma_query_value(None, "user_version", |row| row.get(0))?;
        if current > SCHEMA_VERSION {
            return Err(JournalError::SchemaVersion {
                found: current,
                expected: SCHEMA_VERSION,
            });
        }
        let mode: String = conn.query_row("PRAGMA journal_mode=WAL", [], |row| row.get(0))?;
        if !mode.eq_ignore_ascii_case("wal") {
            return Err(JournalError::Corrupt(format!("WAL indisponível: {mode}")));
        }
        conn.pragma_update(None, "synchronous", "FULL")?;
        conn.pragma_update(None, "foreign_keys", "ON")?;
        let mut journal = Self {
            conn,
            fault: Cell::new(fault),
            path: path.to_path_buf(),
        };
        journal.migrate_from(current)?;
        Ok(journal)
    }

    #[must_use]
    pub fn path(&self) -> &Path {
        &self.path
    }

    fn migrate_from(&mut self, current: u32) -> Result<(), JournalError> {
        if current < 1 {
            let tx = self.conn.transaction()?;
            tx.execute_batch(MIGRATION_1)?;
            tx.pragma_update(None, "user_version", 1)?;
            tx.commit()?;
        }
        Ok(())
    }

    pub fn create_session(
        &mut self,
        mode: &str,
        note: &str,
        ops: &[NewOperation],
    ) -> Result<String, JournalError> {
        let tx = self
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        let sid: String =
            tx.query_row("SELECT lower(hex(randomblob(16)))", [], |row| row.get(0))?;
        let ts = now_ms();
        tx.execute(
            "INSERT INTO sessions(id, mode, note, created_at) VALUES(?,?,?,?)",
            params![sid, mode, note, ts],
        )?;
        for (seq, op) in ops.iter().enumerate() {
            tx.execute(
                "INSERT INTO operations(session_id, seq, kind, src_root, src_rel, dst_root, dst_rel, expected, state, created_at, updated_at)
                 VALUES(?,?,?,?,?,?,?,?,?,?,?)",
                params![
                    sid,
                    seq as i64,
                    kind_str(op),
                    os_str_to_db_bytes(op.src_root.as_os_str()),
                    op.src_rel.to_db_bytes(),
                    os_str_to_db_bytes(op.dst_root.as_os_str()),
                    op.dst_rel.to_db_bytes(),
                    serde_json::to_string(&op.expected)?,
                    OperationState::Planned.as_str(),
                    ts,
                    ts,
                ],
            )?;
        }
        tx.commit()?;
        Ok(sid)
    }

    /// Reivindica o próximo item `PLANNED` não reivindicado. Transação `IMMEDIATE`
    /// garante que dois workers nunca recebam o mesmo item.
    pub fn claim_next(
        &mut self,
        session: &str,
        worker: &str,
    ) -> Result<Option<OperationRow>, JournalError> {
        let tx = self
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        let id: Option<i64> = tx
            .query_row(
                "SELECT id FROM operations WHERE session_id=? AND state=? AND worker IS NULL ORDER BY seq LIMIT 1",
                params![session, OperationState::Planned.as_str()],
                |row| row.get(0),
            )
            .optional()?;
        let Some(id) = id else {
            tx.commit()?;
            return Ok(None);
        };
        let ts = now_ms();
        let changed = tx.execute(
            "UPDATE operations SET worker=?, updated_at=? WHERE id=? AND state=? AND worker IS NULL",
            params![worker, ts, id, OperationState::Planned.as_str()],
        )?;
        if changed != 1 {
            tx.commit()?;
            return Ok(None);
        }
        tx.execute(
            "INSERT INTO events(operation_id, state, at, detail) VALUES(?,?,?,?)",
            params![id, "CLAIMED", ts, worker],
        )?;
        let row = load_operation(&tx, id)?.ok_or(JournalError::NotFound(id))?;
        tx.commit()?;
        Ok(Some(row))
    }

    /// Transição de estado com compare-and-swap e evento auditável.
    pub fn transition(
        &mut self,
        op_id: i64,
        to: OperationState,
    ) -> Result<OperationState, JournalError> {
        if self.fault.get() == Some(to) {
            self.fault.set(None);
            return Err(JournalError::InjectedFault(to));
        }
        let tx = self
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        let from = state_of(&tx, op_id)?;
        if !from.can_transition_to(to) {
            return Err(JournalError::InvalidTransition { from, to });
        }
        let ts = now_ms();
        let changed = tx.execute(
            "UPDATE operations SET state=?, updated_at=? WHERE id=? AND state=?",
            params![to.as_str(), ts, op_id, from.as_str()],
        )?;
        if changed != 1 {
            return Err(JournalError::Corrupt(format!(
                "compare-and-swap falhou para operação {op_id}"
            )));
        }
        tx.execute(
            "INSERT INTO events(operation_id, state, at) VALUES(?,?,?)",
            params![op_id, to.as_str(), ts],
        )?;
        tx.commit()?;
        Ok(from)
    }

    /// Aplica várias transições em **uma** transação, validando cada uma.
    ///
    /// Uso pretendido: estados pós-efeito (`APPLIED`, `VERIFIED`, `COMMITTED`)
    /// depois que a verificação já ocorreu. A intenção (`PREPARED`) continua
    /// durável antes de qualquer efeito. Uma falha injetada em qualquer estado do
    /// lote aborta o lote inteiro sem gravar nada.
    pub fn transition_many(
        &mut self,
        op_id: i64,
        to: &[OperationState],
    ) -> Result<(), JournalError> {
        if let Some(state) = self.fault.get()
            && to.contains(&state)
        {
            self.fault.set(None);
            return Err(JournalError::InjectedFault(state));
        }
        let tx = self
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        let mut from = state_of(&tx, op_id)?;
        for next in to {
            if !from.can_transition_to(*next) {
                return Err(JournalError::InvalidTransition { from, to: *next });
            }
            let ts = now_ms();
            let changed = tx.execute(
                "UPDATE operations SET state=?, updated_at=? WHERE id=? AND state=?",
                params![next.as_str(), ts, op_id, from.as_str()],
            )?;
            if changed != 1 {
                return Err(JournalError::Corrupt(format!(
                    "compare-and-swap falhou para operação {op_id}"
                )));
            }
            tx.execute(
                "INSERT INTO events(operation_id, state, at) VALUES(?,?,?)",
                params![op_id, next.as_str(), ts],
            )?;
            from = *next;
        }
        tx.commit()?;
        Ok(())
    }

    /// Checkpoint do WAL. Retorna o resultado real do PRAGMA: `busy` indica que
    /// um leitor ainda retém o WAL e que **nada foi truncado**, mesmo que a
    /// chamada tenha sucesso.
    #[must_use = "o chamador deve verificar busy: sucesso não significa WAL truncado"]
    pub fn checkpoint_truncate(&self) -> Result<CheckpointResult, JournalError> {
        let (busy, log, checkpointed) =
            self.conn
                .query_row("PRAGMA wal_checkpoint(TRUNCATE)", [], |row| {
                    Ok((
                        row.get::<_, i64>(0)?,
                        row.get::<_, i64>(1)?,
                        row.get::<_, i64>(2)?,
                    ))
                })?;
        Ok(CheckpointResult {
            busy: busy != 0,
            log,
            checkpointed,
        })
    }

    /// Tamanho do banco e do WAL em bytes. O caminho do WAL é derivado do nome
    /// completo do banco (`<db>-wal`), independentemente de ele ter extensão.
    pub fn storage_bytes(&self) -> Result<(u64, u64), JournalError> {
        let db = std::fs::metadata(&self.path).map(|m| m.len()).unwrap_or(0);
        let mut wal_name = self.path.as_os_str().to_os_string();
        wal_name.push("-wal");
        let wal = std::fs::metadata(PathBuf::from(wal_name))
            .map(|m| m.len())
            .unwrap_or(0);
        Ok((db, wal))
    }

    pub fn set_result(
        &mut self,
        op_id: i64,
        result: &serde_json::Value,
    ) -> Result<(), JournalError> {
        let changed = self.conn.execute(
            "UPDATE operations SET result=?, updated_at=? WHERE id=?",
            params![serde_json::to_string(result)?, now_ms(), op_id],
        )?;
        if changed != 1 {
            return Err(JournalError::NotFound(op_id));
        }
        Ok(())
    }

    pub fn set_error(&mut self, op_id: i64, error: &str) -> Result<(), JournalError> {
        let changed = self.conn.execute(
            "UPDATE operations SET error=?, updated_at=? WHERE id=?",
            params![error, now_ms(), op_id],
        )?;
        if changed != 1 {
            return Err(JournalError::NotFound(op_id));
        }
        Ok(())
    }

    /// Evento informativo sem mudança de estado (ex.: recusa de undo).
    pub fn record_note(
        &mut self,
        op_id: i64,
        label: &str,
        detail: &str,
    ) -> Result<(), JournalError> {
        self.conn.execute(
            "INSERT INTO events(operation_id, state, at, detail) VALUES(?,?,?,?)",
            params![op_id, label, now_ms(), detail],
        )?;
        Ok(())
    }

    /// Decisão de recuperação: exige estado não terminal, registra evidência
    /// observada e nunca cria efeito no filesystem.
    pub fn recover_decision(
        &mut self,
        op_id: i64,
        decision: OperationState,
        rationale: &str,
        observed_src: &str,
        observed_dst: &str,
    ) -> Result<OperationState, JournalError> {
        let tx = self
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        let from = state_of(&tx, op_id)?;
        if !from.recovery_decision_allowed(decision) {
            return Err(JournalError::NotRecoverable(op_id, from));
        }
        let ts = now_ms();
        tx.execute(
            "INSERT INTO recovery_records(operation_id, observed_src, observed_dst, decision, rationale, at)
             VALUES(?,?,?,?,?,?)",
            params![op_id, observed_src, observed_dst, decision.as_str(), rationale, ts],
        )?;
        let changed = tx.execute(
            "UPDATE operations SET state=?, updated_at=? WHERE id=? AND state=?",
            params![decision.as_str(), ts, op_id, from.as_str()],
        )?;
        if changed != 1 {
            return Err(JournalError::Corrupt(format!(
                "compare-and-swap de recuperação falhou para operação {op_id}"
            )));
        }
        tx.execute(
            "INSERT INTO events(operation_id, state, at, detail) VALUES(?,?,?,?)",
            params![
                op_id,
                "RECOVERY_DECISION",
                ts,
                format!("{decision:?}: {rationale}")
            ],
        )?;
        tx.commit()?;
        Ok(from)
    }

    pub fn operation(&self, op_id: i64) -> Result<Option<OperationRow>, JournalError> {
        Ok(load_operation(&self.conn, op_id)?)
    }

    pub fn operations(&self, session: Option<&str>) -> Result<Vec<OperationRow>, JournalError> {
        let mut out = Vec::new();
        match session {
            Some(sid) => {
                let mut stmt = self
                    .conn
                    .prepare("SELECT * FROM operations WHERE session_id=? ORDER BY seq")?;
                let rows = stmt.query_map(params![sid], row_to_operation)?;
                for row in rows {
                    out.push(row?);
                }
            }
            None => {
                let mut stmt = self.conn.prepare("SELECT * FROM operations ORDER BY id")?;
                let rows = stmt.query_map([], row_to_operation)?;
                for row in rows {
                    out.push(row?);
                }
            }
        }
        Ok(out)
    }

    pub fn nonterminal(&self) -> Result<Vec<OperationRow>, JournalError> {
        let mut stmt = self.conn.prepare(
            "SELECT * FROM operations WHERE state NOT IN ('COMMITTED','FAILED','CONFLICTED','CANCELLED') ORDER BY id",
        )?;
        let rows = stmt.query_map([], row_to_operation)?;
        rows.collect::<Result<Vec<_>, _>>().map_err(Into::into)
    }

    pub fn events(&self, op_id: i64) -> Result<Vec<EventRow>, JournalError> {
        let mut stmt = self
            .conn
            .prepare("SELECT id, operation_id, state, at, detail FROM events WHERE operation_id=? ORDER BY id")?;
        let rows = stmt.query_map(params![op_id], |row| {
            Ok(EventRow {
                id: row.get(0)?,
                operation_id: row.get(1)?,
                state: row.get(2)?,
                at: row.get(3)?,
                detail: row.get(4)?,
            })
        })?;
        rows.collect::<Result<Vec<_>, _>>().map_err(Into::into)
    }

    pub fn counts(&self) -> Result<BTreeMap<String, i64>, JournalError> {
        let mut stmt = self
            .conn
            .prepare("SELECT state, COUNT(*) FROM operations GROUP BY state")?;
        let rows = stmt.query_map([], |row| {
            Ok((row.get::<_, String>(0)?, row.get::<_, i64>(1)?))
        })?;
        let mut out = BTreeMap::new();
        for row in rows {
            let (state, count) = row?;
            out.insert(state, count);
        }
        Ok(out)
    }

    pub fn recovery_records(
        &self,
        op_id: i64,
    ) -> Result<Vec<(String, String, String)>, JournalError> {
        let mut stmt = self.conn.prepare(
            "SELECT observed_src, observed_dst, decision FROM recovery_records WHERE operation_id=? ORDER BY id",
        )?;
        let rows = stmt.query_map(params![op_id], |row| {
            Ok((row.get(0)?, row.get(1)?, row.get(2)?))
        })?;
        rows.collect::<Result<Vec<_>, _>>().map_err(Into::into)
    }

    pub fn integrity_check(&self) -> Result<String, JournalError> {
        let value: String = self
            .conn
            .query_row("PRAGMA integrity_check", [], |row| row.get(0))?;
        Ok(value)
    }

    /// Backup consistente mesmo com o banco em uso, no caminho exato pedido.
    ///
    /// Usa a API de backup online do SQLite via `rusqlite`, que recebe
    /// `AsRef<Path>`: nomes não UTF-8 são preservados (não há conversão lossy).
    pub fn backup_to(&self, destination: &Path) -> Result<(), JournalError> {
        self.conn.backup(
            rusqlite::MAIN_DB,
            destination,
            rusqlite::backup::NO_PROGRESS,
        )?;
        Ok(())
    }

    /// Operações `PLANNED` que têm worker atribuído: indício de claim órfão.
    ///
    /// Nada foi efeituado nesse estado. A liberação é explícita (`release_claim`),
    /// nunca automática por timeout: um worker vivo pode estar apenas lento.
    pub fn orphan_claims(&self) -> Result<Vec<OperationRow>, JournalError> {
        let mut stmt = self
            .conn
            .prepare("SELECT * FROM operations WHERE state=? AND worker IS NOT NULL ORDER BY id")?;
        let rows = stmt.query_map(params![OperationState::Planned.as_str()], row_to_operation)?;
        rows.collect::<Result<Vec<_>, _>>().map_err(Into::into)
    }

    /// Libera um claim **somente** se a operação ainda estiver em `PLANNED` e o
    /// worker for exatamente o informado. Retorna `false` se nada foi alterado.
    ///
    /// Esta é uma coordenação explícita: não há timeout que declare abandono.
    pub fn release_claim(&mut self, op_id: i64, worker: &str) -> Result<bool, JournalError> {
        let tx = self
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        let ts = now_ms();
        let changed = tx.execute(
            "UPDATE operations SET worker=NULL, updated_at=? WHERE id=? AND state=? AND worker=?",
            params![ts, op_id, OperationState::Planned.as_str(), worker],
        )?;
        if changed == 1 {
            tx.execute(
                "INSERT INTO events(operation_id, state, at, detail) VALUES(?,?,?,?)",
                params![op_id, "CLAIM_RELEASED", ts, worker],
            )?;
        }
        tx.commit()?;
        Ok(changed == 1)
    }
}

fn kind_str(op: &NewOperation) -> &'static str {
    match op.kind {
        fp_domain::OperationKind::Move => "move",
        fp_domain::OperationKind::Copy => "copy",
        fp_domain::OperationKind::Rename => "rename",
        fp_domain::OperationKind::Undo => "undo",
    }
}

fn state_of(conn: &Connection, op_id: i64) -> Result<OperationState, JournalError> {
    let raw: String = conn
        .query_row(
            "SELECT state FROM operations WHERE id=?",
            params![op_id],
            |row| row.get(0),
        )
        .optional()?
        .ok_or(JournalError::NotFound(op_id))?;
    raw.parse().map_err(JournalError::Domain)
}

fn load_operation(conn: &Connection, op_id: i64) -> rusqlite::Result<Option<OperationRow>> {
    conn.query_row(
        "SELECT * FROM operations WHERE id=?",
        params![op_id],
        row_to_operation,
    )
    .optional()
}

fn row_to_operation(row: &rusqlite::Row<'_>) -> rusqlite::Result<OperationRow> {
    let state_raw: String = row.get("state")?;
    let state = state_raw.parse().map_err(|err: fp_domain::DomainError| {
        rusqlite::Error::FromSqlConversionFailure(0, rusqlite::types::Type::Text, Box::new(err))
    })?;
    let expected_raw: String = row.get("expected")?;
    let expected = serde_json::from_str(&expected_raw).map_err(|err| {
        rusqlite::Error::FromSqlConversionFailure(0, rusqlite::types::Type::Text, Box::new(err))
    })?;
    let result_raw: Option<String> = row.get("result")?;
    let result = result_raw
        .map(|raw| serde_json::from_str(&raw))
        .transpose()
        .map_err(|err| {
            rusqlite::Error::FromSqlConversionFailure(0, rusqlite::types::Type::Text, Box::new(err))
        })?;
    let decode_path = |bytes: Vec<u8>| {
        os_str_from_db_bytes(&bytes)
            .map(std::path::PathBuf::from)
            .map_err(|err| {
                rusqlite::Error::FromSqlConversionFailure(
                    0,
                    rusqlite::types::Type::Blob,
                    Box::new(err),
                )
            })
    };
    let decode_rel = |bytes: Vec<u8>| {
        fp_domain::RelPath::from_db_bytes(&bytes).map_err(|err| {
            rusqlite::Error::FromSqlConversionFailure(0, rusqlite::types::Type::Blob, Box::new(err))
        })
    };
    Ok(OperationRow {
        id: row.get("id")?,
        session_id: row.get("session_id")?,
        seq: row.get::<_, i64>("seq")? as u32,
        kind: row.get("kind")?,
        src_root: decode_path(row.get("src_root")?)?,
        src_rel: decode_rel(row.get("src_rel")?)?,
        dst_root: decode_path(row.get("dst_root")?)?,
        dst_rel: decode_rel(row.get("dst_rel")?)?,
        expected,
        state,
        worker: row.get("worker")?,
        result,
        error: row.get("error")?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::ExpectedEffect;
    use fp_domain::{ContentHash, FileFingerprint, FileIdentity, OperationKind, RelPath};
    use std::path::PathBuf;
    use std::sync::{Arc, Mutex};

    fn ident(ino: u64) -> FileIdentity {
        FileIdentity {
            dev: 1,
            ino,
            size: 10,
            mtime_ns: 100,
            ctime_ns: 100,
            mode: 0o100_644,
            nlink: 1,
        }
    }

    fn new_op(i: u32) -> NewOperation {
        NewOperation {
            kind: OperationKind::Move,
            src_root: PathBuf::from("/tmp/fp-fixture/src"),
            src_rel: RelPath::new(format!("arquivo-{i}.txt")).unwrap(),
            dst_root: PathBuf::from("/tmp/fp-fixture/dst"),
            dst_rel: RelPath::new(format!("organizado/arquivo-{i}.txt")).unwrap(),
            expected: ExpectedEffect {
                src: FileFingerprint {
                    identity: ident(u64::from(i) + 1),
                    content: Some(ContentHash::blake3(format!("hash-{i}"), 10)),
                },
                dst_absent: true,
            },
        }
    }

    fn open_temp() -> (tempfile::TempDir, Journal) {
        let dir = tempfile::tempdir().unwrap();
        let journal = Journal::open(&dir.path().join("journal.db")).unwrap();
        (dir, journal)
    }

    #[test]
    fn configura_wal_full_e_schema() {
        let (_dir, j) = open_temp();
        let mode: String = j
            .conn
            .query_row("PRAGMA journal_mode", [], |r| r.get(0))
            .unwrap();
        assert_eq!(mode, "wal");
        let sync: i64 = j
            .conn
            .query_row("PRAGMA synchronous", [], |r| r.get(0))
            .unwrap();
        assert_eq!(sync, 2, "synchronous deveria ser FULL (2)");
        let version: u32 = j
            .conn
            .pragma_query_value(None, "user_version", |r| r.get(0))
            .unwrap();
        assert_eq!(version, SCHEMA_VERSION);
        assert_eq!(j.integrity_check().unwrap(), "ok");
    }

    #[test]
    fn persiste_caminhos_nao_utf8() {
        #[cfg(unix)]
        {
            use std::ffi::OsString;
            use std::os::unix::ffi::OsStringExt;

            let (_dir, mut j) = open_temp();
            let rel = RelPath::from_db_bytes(b"caf\xe9-\xff.txt").unwrap();
            let root = PathBuf::from(OsString::from_vec(b"/tmp/raiz-\xff".to_vec()));
            let op = NewOperation {
                src_root: root.clone(),
                src_rel: rel.clone(),
                ..new_op(0)
            };
            let sid = j.create_session("move", "não-utf8", &[op]).unwrap();
            let stored = j.operations(Some(&sid)).unwrap();
            assert_eq!(stored.len(), 1);
            assert_eq!(stored[0].src_rel.to_db_bytes(), b"caf\xe9-\xff.txt");
            assert_eq!(stored[0].src_root, root);
        }
    }

    #[test]
    fn dois_workers_nunca_reivindicam_o_mesmo_item() {
        let dir = tempfile::tempdir().unwrap();
        let db = dir.path().join("journal.db");
        let mut main = Journal::open(&db).unwrap();
        let ops: Vec<NewOperation> = (0..40).map(new_op).collect();
        let sid = main.create_session("move", "concorrência", &ops).unwrap();
        let claimed = Arc::new(Mutex::new(Vec::new()));
        std::thread::scope(|scope| {
            for w in 0..2 {
                let db = db.clone();
                let sid = sid.clone();
                let claimed = Arc::clone(&claimed);
                scope.spawn(move || {
                    let mut journal = Journal::open(&db).unwrap();
                    while let Some(op) = journal.claim_next(&sid, &format!("w{w}")).unwrap() {
                        claimed.lock().unwrap().push(op.id);
                        std::thread::sleep(Duration::from_millis(1));
                    }
                });
            }
        });
        let ids = claimed.lock().unwrap();
        assert_eq!(ids.len(), 40, "todos os itens devem ser reivindicados");
        let unique: std::collections::BTreeSet<_> = ids.iter().collect();
        assert_eq!(
            unique.len(),
            40,
            "nenhum item pode ser reivindicado duas vezes"
        );
    }

    #[test]
    fn transicao_invalida_rejeitada() {
        let (_dir, mut j) = open_temp();
        let sid = j.create_session("move", "", &[new_op(0)]).unwrap();
        let op = j.claim_next(&sid, "w").unwrap().unwrap();
        let err = j.transition(op.id, OperationState::Committed).unwrap_err();
        assert!(matches!(err, JournalError::InvalidTransition { .. }));
        assert_eq!(
            j.operation(op.id).unwrap().unwrap().state,
            OperationState::Planned
        );
    }

    #[test]
    fn caminho_feliz_persistido() {
        let (_dir, mut j) = open_temp();
        let sid = j.create_session("move", "", &[new_op(0)]).unwrap();
        let op = j.claim_next(&sid, "w").unwrap().unwrap();
        for next in [
            OperationState::Validated,
            OperationState::Prepared,
            OperationState::Executing,
            OperationState::Applied,
            OperationState::Verified,
            OperationState::Committed,
        ] {
            j.transition(op.id, next).unwrap();
        }
        assert_eq!(
            j.operation(op.id).unwrap().unwrap().state,
            OperationState::Committed
        );
        let states: Vec<String> = j
            .events(op.id)
            .unwrap()
            .into_iter()
            .map(|e| e.state)
            .collect();
        assert!(states.contains(&"COMMITTED".to_string()));
        assert!(states.contains(&"PREPARED".to_string()));
    }

    #[test]
    fn falha_injetada_nao_grava_estado() {
        let dir = tempfile::tempdir().unwrap();
        let db = dir.path().join("journal.db");
        let mut j = Journal::open_with_fault(&db, Some(OperationState::Prepared)).unwrap();
        let sid = j.create_session("move", "", &[new_op(0)]).unwrap();
        let op = j.claim_next(&sid, "w").unwrap().unwrap();
        j.transition(op.id, OperationState::Validated).unwrap();
        let err = j.transition(op.id, OperationState::Prepared).unwrap_err();
        assert!(matches!(
            err,
            JournalError::InjectedFault(OperationState::Prepared)
        ));
        assert_eq!(
            j.operation(op.id).unwrap().unwrap().state,
            OperationState::Validated
        );
        // a falha é única: a próxima tentativa funciona
        j.transition(op.id, OperationState::Prepared).unwrap();
    }

    #[test]
    fn decisao_de_recuperacao_e_auditada() {
        let (_dir, mut j) = open_temp();
        let sid = j.create_session("move", "", &[new_op(0)]).unwrap();
        let op = j.claim_next(&sid, "w").unwrap().unwrap();
        for next in [
            OperationState::Validated,
            OperationState::Prepared,
            OperationState::Executing,
            OperationState::Applied,
        ] {
            j.transition(op.id, next).unwrap();
        }
        j.recover_decision(
            op.id,
            OperationState::Committed,
            "destino verificado por conteúdo",
            "ausente",
            "presente(hash=abc)",
        )
        .unwrap();
        let records = j.recovery_records(op.id).unwrap();
        assert_eq!(records.len(), 1);
        assert_eq!(records[0].2, "COMMITTED");
        let err = j
            .recover_decision(op.id, OperationState::Committed, "de novo", "-", "-")
            .unwrap_err();
        assert!(matches!(err, JournalError::NotRecoverable(_, _)));
    }

    #[test]
    fn planejado_nao_pode_ser_decidido_pela_recuperacao() {
        let (_dir, mut j) = open_temp();
        let sid = j.create_session("move", "", &[new_op(0)]).unwrap();
        let op = j.claim_next(&sid, "w").unwrap().unwrap();
        let err = j
            .recover_decision(op.id, OperationState::Committed, "x", "-", "-")
            .unwrap_err();
        assert!(matches!(
            err,
            JournalError::NotRecoverable(_, OperationState::Planned)
        ));
    }

    #[test]
    fn schema_futuro_e_rejeitado() {
        let dir = tempfile::tempdir().unwrap();
        let db = dir.path().join("futuro.db");
        let conn = Connection::open(&db).unwrap();
        conn.pragma_update(None, "user_version", 99).unwrap();
        drop(conn);
        let err = Journal::open(&db).unwrap_err();
        assert!(matches!(err, JournalError::SchemaVersion { found: 99, .. }));
    }

    #[test]
    fn abrir_schema_futuro_nao_altera_o_arquivo() {
        let dir = tempfile::tempdir().unwrap();
        let db = dir.path().join("futuro2.db");
        {
            let conn = Connection::open(&db).unwrap();
            conn.pragma_update(None, "user_version", 99).unwrap();
            let mode: String = conn
                .query_row("PRAGMA journal_mode", [], |r| r.get(0))
                .unwrap();
            assert_eq!(mode, "delete");
        }
        let before = std::fs::read(&db).unwrap();
        assert!(Journal::open(&db).is_err());
        let after = std::fs::read(&db).unwrap();
        assert_eq!(
            before, after,
            "abrir schema futuro não deve modificar o arquivo"
        );
        let conn = Connection::open(&db).unwrap();
        let mode: String = conn
            .query_row("PRAGMA journal_mode", [], |r| r.get(0))
            .unwrap();
        assert_eq!(mode, "delete");
    }

    #[test]
    fn arquivo_corrompido_falha_sem_panic() {
        let dir = tempfile::tempdir().unwrap();
        let db = dir.path().join("corrompido.db");
        std::fs::write(&db, b"isto nao e um banco sqlite valido").unwrap();
        assert!(Journal::open(&db).is_err());
    }

    #[test]
    fn backup_restauravel_e_consistente() {
        let (dir, mut j) = open_temp();
        let sid = j
            .create_session("move", "", &[new_op(0), new_op(1)])
            .unwrap();
        let backup = dir.path().join("backup.db");
        j.backup_to(&backup).unwrap();
        let restored = Journal::open(&backup).unwrap();
        assert_eq!(restored.operations(Some(&sid)).unwrap().len(), 2);
        assert_eq!(restored.integrity_check().unwrap(), "ok");
    }

    #[test]
    fn persiste_entre_aberturas() {
        let dir = tempfile::tempdir().unwrap();
        let db = dir.path().join("journal.db");
        let sid = {
            let mut j = Journal::open(&db).unwrap();
            j.create_session("move", "", &[new_op(0)]).unwrap()
        };
        let j = Journal::open(&db).unwrap();
        assert_eq!(j.operations(Some(&sid)).unwrap().len(), 1);
    }

    #[test]
    fn transicao_em_lote_valida_tudo_ou_nada() {
        let (_dir, mut j) = open_temp();
        let sid = j.create_session("move", "", &[new_op(0)]).unwrap();
        let op = j.claim_next(&sid, "w").unwrap().unwrap();
        for next in [
            OperationState::Validated,
            OperationState::Prepared,
            OperationState::Executing,
        ] {
            j.transition(op.id, next).unwrap();
        }
        // Lote inválido: PREPARED/EXECUTING não pode pular para COMMITTED.
        let err = j
            .transition_many(op.id, &[OperationState::Applied, OperationState::Committed])
            .unwrap_err();
        assert!(matches!(err, JournalError::InvalidTransition { .. }));
        assert_eq!(
            j.operation(op.id).unwrap().unwrap().state,
            OperationState::Executing,
            "lote inválido não pode gravar nada"
        );
        // Lote válido.
        j.transition_many(
            op.id,
            &[
                OperationState::Applied,
                OperationState::Verified,
                OperationState::Committed,
            ],
        )
        .unwrap();
        assert_eq!(
            j.operation(op.id).unwrap().unwrap().state,
            OperationState::Committed
        );
    }

    #[test]
    fn transicao_em_lote_respeita_falha_injetada() {
        let dir = tempfile::tempdir().unwrap();
        let db = dir.path().join("journal.db");
        let mut j = Journal::open_with_fault(&db, Some(OperationState::Verified)).unwrap();
        let sid = j.create_session("move", "", &[new_op(0)]).unwrap();
        let op = j.claim_next(&sid, "w").unwrap().unwrap();
        for next in [
            OperationState::Validated,
            OperationState::Prepared,
            OperationState::Executing,
        ] {
            j.transition(op.id, next).unwrap();
        }
        let err = j
            .transition_many(
                op.id,
                &[
                    OperationState::Applied,
                    OperationState::Verified,
                    OperationState::Committed,
                ],
            )
            .unwrap_err();
        assert!(matches!(
            err,
            JournalError::InjectedFault(OperationState::Verified)
        ));
        assert_eq!(
            j.operation(op.id).unwrap().unwrap().state,
            OperationState::Executing
        );
    }

    #[test]
    fn resultado_e_erro_persistidos() {
        let (_dir, mut j) = open_temp();
        let sid = j.create_session("move", "", &[new_op(0)]).unwrap();
        let op = j.claim_next(&sid, "w").unwrap().unwrap();
        let value = serde_json::json!({"dst_hash": "abc", "cross_fs": false});
        j.set_result(op.id, &value).unwrap();
        j.set_error(op.id, "exemplo").unwrap();
        let stored = j.operation(op.id).unwrap().unwrap();
        assert_eq!(stored.result, Some(value));
        assert_eq!(stored.error.as_deref(), Some("exemplo"));
    }

    #[test]
    fn storage_bytes_encontra_wal_sem_extensao() {
        let dir = tempfile::tempdir().unwrap();
        let db = dir.path().join("journal");
        let mut j = Journal::open(&db).unwrap();
        j.create_session("move", "", &[new_op(0)]).unwrap();
        let (_, wal) = j.storage_bytes().unwrap();
        assert!(
            wal > 0,
            "WAL de journal sem extensão deve ser contabilizado"
        );
        assert!(db.with_file_name("journal-wal").exists());
    }

    #[test]
    fn checkpoint_reporta_busy_com_leitor_e_trunca_depois() {
        let dir = tempfile::tempdir().unwrap();
        let db = dir.path().join("journal.db");
        let mut j = Journal::open(&db).unwrap();
        let sid = j.create_session("move", "", &[new_op(0)]).unwrap();
        let op = j.claim_next(&sid, "w").unwrap().unwrap();
        j.transition(op.id, OperationState::Validated).unwrap();

        let reader = rusqlite::Connection::open(&db).unwrap();
        reader
            .execute_batch("BEGIN; SELECT COUNT(*) FROM operations;")
            .unwrap();
        // O busy_timeout padrão (15 s) faria o checkpoint esperar o leitor antes
        // de retornar busy; aqui ele é reduzido só para o teste ser rápido.
        j.conn
            .busy_timeout(std::time::Duration::from_millis(50))
            .unwrap();
        let before = j.storage_bytes().unwrap().1;
        let blocked = j.checkpoint_truncate().unwrap();
        assert!(blocked.busy, "leitor deveria impedir o checkpoint");
        assert_eq!(
            j.storage_bytes().unwrap().1,
            before,
            "busy não pode ser reportado como WAL liberado"
        );
        reader.execute_batch("COMMIT;").unwrap();
        drop(reader);
        let after = j.checkpoint_truncate().unwrap();
        assert!(!after.busy);
        assert_eq!(j.storage_bytes().unwrap().1, 0);
    }

    #[test]
    fn backup_preserva_caminho_nao_utf8() {
        use std::ffi::OsString;
        use std::os::unix::ffi::OsStringExt;

        let (dir, mut j) = open_temp();
        j.create_session("move", "", &[new_op(0)]).unwrap();
        let dest = dir
            .path()
            .join(OsString::from_vec(b"backup-\xff.db".to_vec()));
        j.backup_to(&dest).unwrap();
        assert!(dest.exists(), "backup deve estar no caminho exato");
        let restored = Journal::open(&dest).unwrap();
        assert_eq!(restored.counts().unwrap().get("PLANNED"), Some(&1));
    }

    #[test]
    fn claim_orfao_e_listado_e_liberado_so_com_identidade_correta() {
        let (_dir, mut j) = open_temp();
        let sid = j.create_session("move", "", &[new_op(0)]).unwrap();
        let op = j.claim_next(&sid, "w-morto").unwrap().unwrap();
        assert_eq!(j.orphan_claims().unwrap().len(), 1);
        assert!(!j.release_claim(op.id, "outro").unwrap());
        assert_eq!(j.orphan_claims().unwrap().len(), 1);
        assert!(j.release_claim(op.id, "w-morto").unwrap());
        assert!(j.orphan_claims().unwrap().is_empty());
        let claimed = j.claim_next(&sid, "novo").unwrap().unwrap();
        assert_eq!(claimed.id, op.id);
    }

    #[test]
    fn release_claim_recusa_operacao_com_efeito_iniciado() {
        let (_dir, mut j) = open_temp();
        let sid = j.create_session("move", "", &[new_op(0)]).unwrap();
        let op = j.claim_next(&sid, "w").unwrap().unwrap();
        j.transition(op.id, OperationState::Validated).unwrap();
        assert!(!j.release_claim(op.id, "w").unwrap());
        assert_eq!(
            j.operation(op.id).unwrap().unwrap().state,
            OperationState::Validated
        );
    }

    struct AbsentProbe;

    impl crate::recovery::FsProbe for AbsentProbe {
        fn observe(&self, _root: &Path, _rel: &RelPath) -> crate::recovery::Observation {
            crate::recovery::Observation::absent()
        }
    }

    #[test]
    fn recovery_nao_libera_claim_orfao_sozinho() {
        let (_dir, mut j) = open_temp();
        let sid = j.create_session("move", "", &[new_op(0)]).unwrap();
        let _op = j.claim_next(&sid, "w-morto").unwrap().unwrap();
        let actions = crate::recovery::recover(&mut j, &AbsentProbe).unwrap();
        assert!(actions.is_empty());
        assert_eq!(
            j.orphan_claims().unwrap().len(),
            1,
            "recovery não pode declarar abandono por conta própria"
        );
    }
}
