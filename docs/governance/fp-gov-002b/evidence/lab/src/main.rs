//! FP-GOV-002A laboratory: isolated adversarial experiments.
//! Never touches the baseline workspace; all fixtures live under /tmp/opencode.

use std::path::{Path, PathBuf};
use std::time::Instant;

use fp_domain::{ContentHash, FileFingerprint, FileIdentity, OperationKind, OperationState, RelPath};
use fp_fs::{
    RootHandle,
    identity::{identify_at, lstat_at, open_verified_source},
    rename::rename_noreplace,
    resolve::resolve_parent,
};
use fp_journal::{ExpectedEffect, FsProbe, Journal, NewOperation, Observation, recover};

fn scratch(name: &str) -> PathBuf {
    let p = PathBuf::from("/tmp/opencode/fp-gov-002a-lab-scratch").join(name);
    if p.exists() {
        std::fs::remove_dir_all(&p).unwrap();
    }
    std::fs::create_dir_all(&p).unwrap();
    p
}

fn ident(ino: u64, size: u64) -> FileIdentity {
    FileIdentity {
        dev: 1,
        ino,
        size,
        mtime_ns: 10,
        ctime_ns: 10,
        mode: 0o100_644,
        nlink: 1,
    }
}

fn new_op(i: u32) -> NewOperation {
    NewOperation {
        kind: OperationKind::Move,
        src_root: PathBuf::from("/tmp/opencode/fp-gov-002a-lab-scratch/src"),
        src_rel: RelPath::new(format!("arquivo-{i}.txt")).unwrap(),
        dst_root: PathBuf::from("/tmp/opencode/fp-gov-002a-lab-scratch/dst"),
        dst_rel: RelPath::new(format!("organizado/arquivo-{i}.txt")).unwrap(),
        expected: ExpectedEffect {
            src: FileFingerprint {
                identity: ident(u64::from(i) + 1, 10),
                content: Some(ContentHash::blake3(format!("hash-{i}"), 10)),
            },
            dst_absent: true,
        },
    }
}

struct AbsentDst;
impl FsProbe for AbsentDst {
    fn observe(&self, _root: &Path, _rel: &RelPath) -> Observation {
        Observation::absent()
    }
}

fn main() {
    let cmd = std::env::args().nth(1).unwrap_or_default();
    match cmd.as_str() {
        "l1-storage-bytes" => l1_storage_bytes(),
        "l2-nonutf8-json" => l2_nonutf8_json(),
        "l3-backup-nonutf8" => l3_backup_nonutf8(),
        "l4-orphan-claim" => l4_orphan_claim(),
        "l5-toctou-swap" => l5_toctou_swap(),
        "l6-casefold-gap" => l6_casefold_gap(),
        "l7-journal-scale" => l7_journal_scale(),
        "l8-rlimit" => l8_rlimit(),
        "l9-dst-race-state" => l9_dst_race_state(),
        "l10-reader-blocked-checkpoint" => l10_reader_blocked_checkpoint(),
        other => panic!("comando desconhecido: {other}"),
    }
}

/// L1: storage_bytes() derives the WAL path with with_extension("db-wal"),
/// which is wrong when the database path has no extension.
fn l1_storage_bytes() {
    let dir = scratch("l1");
    let db = dir.join("journal");
    let mut j = Journal::open(&db).unwrap();
    let sid = j.create_session("move", "", &[new_op(0)]).unwrap();
    let op = j.claim_next(&sid, "w").unwrap().unwrap();
    j.transition(op.id, OperationState::Validated).unwrap();
    let (computed_db, computed_wal) = j.storage_bytes().unwrap();
    let real_db = std::fs::metadata(&db).unwrap().len();
    let real_wal_path = PathBuf::from(format!("{}-wal", db.display()));
    let real_wal = std::fs::metadata(&real_wal_path).unwrap().len();
    println!("L1 db path            = {}", db.display());
    println!("L1 storage_bytes()    = db {computed_db} B, wal {computed_wal} B");
    println!("L1 real files         = db {real_db} B, wal {real_wal} B  ({} exists: {})",
        real_wal_path.display(), real_wal_path.exists());
    println!("L1 VEREDITO: wal reportado {} ao real ({} B)",
        if computed_wal == real_wal { "IGUAL" } else { "DIVERGENTE" },
        real_wal);
    assert_ne!(real_wal, 0, "WAL real deveria ser > 0 com escrita recente");
    assert_eq!(computed_wal, real_wal, "storage_bytes deve encontrar o WAL");
}

/// L2: RelPath serializes to String (lossy) for JSON DTOs.
fn l2_nonutf8_json() {
    let original = RelPath::from_db_bytes(b"caf\xe9-\xff.txt").unwrap();
    let json = serde_json::to_string(&original).unwrap();
    let back: RelPath = serde_json::from_str(&json).unwrap();
    println!("L2 original bytes = {:?}", original.to_db_bytes());
    println!("L2 JSON           = {json}");
    println!("L2 roundtrip byte = {:?}", back.to_db_bytes());
    println!("L2 PERDA SILENCIOSA = {}", original.to_db_bytes() != back.to_db_bytes());
    assert_eq!(original.to_db_bytes(), back.to_db_bytes());
}

/// L3: backup_to passes a lossy UTF-8 path to VACUUM INTO.
fn l3_backup_nonutf8() {
    use std::ffi::OsString;
    use std::os::unix::ffi::OsStringExt;
    let dir = scratch("l3");
    let mut j = Journal::open(&dir.join("journal.db")).unwrap();
    j.create_session("move", "", &[new_op(0)]).unwrap();
    let wanted = dir.join(OsString::from_vec(b"backup-\xff.db".to_vec()));
    j.backup_to(&wanted).unwrap();
    let lossy = dir.join("backup-\u{fffd}.db");
    println!("L3 backup solicitado = {:?} existe={}", wanted, wanted.exists());
    println!("L3 backup criado     = {:?} existe={}", lossy, lossy.exists());
    println!("L3 VEREDITO: backup no caminho exato, sem conversão lossy");
    assert!(wanted.exists());
    assert!(!lossy.exists());
}

/// L4: claim of a PLANNED item by a process that dies before any effect.
fn l4_orphan_claim() {
    let dir = scratch("l4");
    let db = dir.join("journal.db");
    let sid = {
        let mut j = Journal::open(&db).unwrap();
        let sid = j.create_session("move", "", &[new_op(0)]).unwrap();
        let op = j.claim_next(&sid, "morto").unwrap().unwrap();
        println!("L4 reivindicado por 'morto': op {}", op.id);
        sid
    };
    let mut j = Journal::open(&db).unwrap();
    let again = j.claim_next(&sid, "novo").unwrap();
    let actions = recover(&mut j, &AbsentDst).unwrap();
    let orphans = j.orphan_claims().unwrap();
    let released = j.release_claim(1, "morto").unwrap();
    let reclaimed = j.claim_next(&sid, "novo").unwrap();
    println!("L4 novo claim antes de liberar = {:?}", again.as_ref().map(|o| o.id));
    println!("L4 recover ações             = {}", actions.len());
    println!("L4 claims órfãos listados    = {:?}", orphans.iter().map(|o| (o.id, o.worker.clone())).collect::<Vec<_>>());
    println!("L4 release_claim(morto)      = {released}");
    println!("L4 reivindicado depois       = {:?}", reclaimed.as_ref().map(|o| (o.id, o.worker.clone())));
    println!("L4 VEREDITO: recovery não declara abandono; liberação é explícita e por identidade");
    assert!(again.is_none());
    assert!(actions.is_empty());
    assert_eq!(orphans.len(), 1);
    assert!(released);
    assert_eq!(reclaimed.unwrap().worker.as_deref(), Some("novo"));
}

/// L5: deterministic reproduction of the residual TOCTOU window: the source
/// name is swapped after the descriptor was verified but before renameat2.
fn l5_toctou_swap() {
    // Fase 1: troca ANTES da revalidação -> contida.
    let dir = scratch("l5a");
    let a = dir.join("a");
    let b = dir.join("b");
    std::fs::create_dir_all(&a).unwrap();
    std::fs::create_dir_all(&b).unwrap();
    std::fs::write(a.join("x.txt"), b"ORIGINAL-A").unwrap();
    let root_a = RootHandle::open(&a).unwrap();
    let root_b = RootHandle::open(&b).unwrap();
    let src = resolve_parent(&root_a, &RelPath::new("x.txt").unwrap()).unwrap();
    let dst = resolve_parent(&root_b, &RelPath::new("y.txt").unwrap()).unwrap();
    let fp = identify_at(&src.parent, &src.name, true).unwrap();
    let (file, _) = open_verified_source(&src.parent, &src.name, &fp).unwrap();
    std::fs::rename(a.join("x.txt"), a.join("subtraido.txt")).unwrap();
    std::fs::write(a.join("x.txt"), b"IMPOSTOR-B").unwrap();
    let contained = fp_fs::identity::revalidate_source(&src.parent, &src.name, &file);
    println!("L5 fase 1 (troca antes da revalidação): revalidação = {contained:?}");
    println!("L5 fase 1: nenhum rename executado; origem = {:?}", String::from_utf8_lossy(&std::fs::read(a.join("x.txt")).unwrap()));
    assert!(contained.is_err());

    // Fase 2: troca DEPOIS da revalidação -> janela residual.
    let dir = scratch("l5b");
    let a = dir.join("a");
    let b = dir.join("b");
    std::fs::create_dir_all(&a).unwrap();
    std::fs::create_dir_all(&b).unwrap();
    std::fs::write(a.join("x.txt"), b"ORIGINAL-A").unwrap();
    let root_a = RootHandle::open(&a).unwrap();
    let root_b = RootHandle::open(&b).unwrap();
    let src = resolve_parent(&root_a, &RelPath::new("x.txt").unwrap()).unwrap();
    let dst = resolve_parent(&root_b, &RelPath::new("y.txt").unwrap()).unwrap();
    let fp = identify_at(&src.parent, &src.name, true).unwrap();
    let (file, _) = open_verified_source(&src.parent, &src.name, &fp).unwrap();
    fp_fs::identity::revalidate_source(&src.parent, &src.name, &file).unwrap();
    // ator concorrente age imediatamente após a revalidação
    std::fs::rename(a.join("x.txt"), a.join("subtraido.txt")).unwrap();
    std::fs::write(a.join("x.txt"), b"IMPOSTOR-B").unwrap();
    rename_noreplace(&src.parent, &src.name, &dst.parent, &dst.name).unwrap();
    let moved = lstat_at(&dst.parent, &dst.name).unwrap();
    let opened = fp_fs::identity::identity_of(&file).unwrap();
    let detected = !moved.same_object(&opened);
    println!("L5 fase 2 (troca após revalidação): movido ino {} conteúdo {:?}", moved.ino,
        String::from_utf8_lossy(&std::fs::read(b.join("y.txt")).unwrap()));
    println!("L5 fase 2: original preservado = {:?}", String::from_utf8_lossy(&std::fs::read(a.join("subtraido.txt")).unwrap()));
    println!("L5 fase 2: pós-checagem detectou = {detected}");
    println!("L5 VEREDITO: revalidação contém a troca anterior; a janela entre revalidação e rename permanece e é detectável só depois");
    assert!(detected);
}

/// L6: case_key uses to_lowercase, not full Unicode case folding.
fn l6_casefold_gap() {
    use fp_core::planner::{PathProbe, PlanRequest, ProbeResult, build_plan};
    use fp_domain::{RootId, ScopedPath};
    struct MapProbe(std::collections::BTreeMap<Vec<u8>, ProbeResult>);
    impl PathProbe for MapProbe {
        fn inspect(&self, path: &ScopedPath) -> ProbeResult {
            self.0.get(&path.rel.to_db_bytes()).cloned().unwrap_or(ProbeResult::Missing)
        }
    }
    let probe = MapProbe(std::collections::BTreeMap::from([
        (b"a".to_vec(), ProbeResult::Regular { fingerprint: FileFingerprint { identity: ident(1, 1), content: Some(ContentHash::blake3("1", 1)) } }),
        (b"b".to_vec(), ProbeResult::Regular { fingerprint: FileFingerprint { identity: ident(2, 1), content: Some(ContentHash::blake3("2", 1)) } }),
    ]));
    let sc = |p: &str| ScopedPath { root: RootId(1), rel: RelPath::new(p).unwrap() };
    let plan = build_plan(&[
        PlanRequest { kind: OperationKind::Move, src: sc("a"), dst: sc("straße.txt") },
        PlanRequest { kind: OperationKind::Move, src: sc("b"), dst: sc("strasse.txt") },
    ], &probe);
    println!("L6 'ß'.to_lowercase() = {:?}", "ß".to_lowercase());
    println!("L6 'SS'.to_lowercase()= {:?}", "SS".to_lowercase());
    println!("L6 status dos itens  = {:?} / {:?}", plan[0].status, plan[1].status);
    println!("L6 VEREDITO: heurística de dobra detecta ß×SS; não é CaseFolding.txt completo");
    assert!(plan.iter().all(|i| i.status == fp_domain::PlanStatus::CollisionCase));
}

/// L7: journal at 100k operations with full durability; WAL growth, storage,
/// checkpoint, repeated recovery. This covers the "journal em 100k não medido" gap.
fn l7_journal_scale() {
    let dir = scratch("l7");
    let db = dir.join("journal-100k.db");
    let mut j = Journal::open(&db).unwrap();
    let wal_path = PathBuf::from(format!("{}-wal", db.display()));
    let db_size = || std::fs::metadata(&db).map(|m| m.len()).unwrap_or(0);
    let wal_size = || std::fs::metadata(&wal_path).map(|m| m.len()).unwrap_or(0);

    const SESSIONS: usize = 20;
    const PER_SESSION: usize = 5000;
    let mut max_wal = 0u64;
    let t = Instant::now();
    let mut created = 0usize;
    for s in 0..SESSIONS {
        let ops: Vec<NewOperation> = (0..PER_SESSION).map(|i| new_op((s * PER_SESSION + i) as u32)).collect();
        let sid = j.create_session("move", "escala", &ops).unwrap();
        while let Some(op) = j.claim_next(&sid, "w").unwrap() {
            for state in [
                OperationState::Validated,
                OperationState::Prepared,
                OperationState::Executing,
                OperationState::Applied,
                OperationState::Verified,
                OperationState::Committed,
            ] {
                j.transition(op.id, state).unwrap();
            }
            created += 1;
            if created % 5000 == 0 {
                max_wal = max_wal.max(wal_size());
            }
        }
    }
    let elapsed = t.elapsed().as_secs_f64();
    let wal_before_ckpt = wal_size();
    let db_before_ckpt = db_size();
    let ckpt = j.checkpoint_truncate().unwrap();
    assert!(!ckpt.busy);
    let (db_after, wal_after) = (db_size(), wal_size());
    println!("L7 operações             = {created}");
    println!("L7 tempo total           = {elapsed:.3} s  ({:.0} ops/s)", created as f64 / elapsed);
    println!("L7 db antes do checkpoint= {:.1} MiB, WAL {:.1} MiB (pico amostrado {:.1} MiB)",
        db_before_ckpt as f64 / 1048576.0, wal_before_ckpt as f64 / 1048576.0, max_wal as f64 / 1048576.0);
    println!("L7 db após checkpoint    = {:.1} MiB, WAL {:.1} MiB",
        db_after as f64 / 1048576.0, wal_after as f64 / 1048576.0);
    println!("L7 custo por operação    = {:.0} B (db) + eventos", db_after as f64 / created as f64);
    println!("L7 integrity_check       = {}", j.integrity_check().unwrap());
    let t = Instant::now();
    let actions = recover(&mut j, &AbsentDst).unwrap();
    println!("L7 recovery (nada pendente) = {actions:?} em {:?}", t.elapsed());
    assert_eq!(created, SESSIONS * PER_SESSION);
    assert!(wal_after < 1024 * 1024, "WAL deveria estar truncado");
}

/// L8: descriptor limit; run inside a child with a low RLIMIT_NOFILE.
fn l8_rlimit() {
    let limit = std::env::var("FP_LAB_NOFILE").ok();
    let dir = scratch("l8");
    let a = dir.join("a");
    std::fs::create_dir_all(&a).unwrap();
    let deep: PathBuf = (0..40).map(|i| format!("d{i:02}")).collect();
    std::fs::create_dir_all(a.join(&deep)).unwrap();
    for i in 0..200 {
        std::fs::write(a.join(&deep).join(format!("f{i}.txt")), b"x").unwrap();
    }
    let limit_now = std::fs::read_to_string("/proc/self/limits")
        .unwrap()
        .lines()
        .find(|l| l.starts_with("Max open files"))
        .unwrap_or("?")
        .to_string();
    let root = RootHandle::open(&a).unwrap();
    let report = fp_core::scanner::scan_root(&root, &fp_core::scanner::ScanOptions::default());
    println!("L8 RLIMIT_NOFILE env   = {limit:?}");
    println!("L8 limite efetivo     = {limit_now}");
    match report {
        Ok(r) => println!("L8 scan OK: {} entradas, {} erros, truncado={}", r.entries.len(), r.errors.len(), r.truncated),
        Err(e) => println!("L8 scan ERRO LIMPO (sem panic): {e}"),
    }
    println!("L8 VEREDITO: concluído sem panic sob o limite corrente");
}

/// L9: destination created while the executor is hashing the source.
/// The pre-check passed, renameat2 fails with EEXIST, and the journal is left
/// in EXECUTING with no error recorded (recovery is required).
fn l9_dst_race_state() {
    let fixture = fp_poc_rs::Fixture::new("l9-dst-race");
    let src = fixture.a().join("grande.bin");
    let data = vec![0xAB_u8; 256 * 1024 * 1024];
    std::fs::write(&src, &data).unwrap();
    let mut j = Journal::open(&fixture.journal_path()).unwrap();
    let sid = fp_poc_rs::plan_move(
        &mut j,
        &fixture.a(),
        &fixture.b(),
        &[(RelPath::new("grande.bin").unwrap(), RelPath::new("saida.bin").unwrap())],
    )
    .unwrap();
    let dst = fixture.b().join("saida.bin");
    let racer = std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_millis(40));
        std::fs::write(dst, b"CRIADO DURANTE O HASH").unwrap();
    });
    let report = fp_poc_rs::execute_session(&mut j, &sid, "test");
    racer.join().unwrap();
    let op = &j.operations(Some(&sid)).unwrap()[0];
    println!("L9 execute_session   = {:?}", report.as_ref().map(|r| (r.committed, r.failed)).map_err(|e| e.to_string()));
    println!("L9 estado final      = {:?}", op.state);
    println!("L9 error registrado  = {:?}", op.error);
    println!("L9 origem existe     = {}, destino existe = {}", fixture.a().join("grande.bin").exists(), fixture.b().join("saida.bin").exists());
    let actions = recover(&mut j, &fp_poc_rs::RealProbe).unwrap();
    let op = &j.operations(Some(&sid)).unwrap()[0];
    println!("L9 recovery decisões = {:?}", actions.iter().map(|a| format!("{:?}->{:?}", a.from, a.to)).collect::<Vec<_>>());
    println!("L9 estado pós-recovery = {:?}", op.state);
    println!("L9 VEREDITO: falha de rename deixa EXECUTING sem erro; recovery classifica");
    assert_eq!(op.state, OperationState::RecoveryRequired);
}

/// L10: a long-lived reader snapshot prevents WAL checkpoint progress while
/// the writer keeps committing. Measures WAL growth and writer blocking.
fn l10_reader_blocked_checkpoint() {
    let dir = scratch("l10");
    let db = dir.join("journal.db");
    let mut writer = Journal::open(&db).unwrap();
    let wal_path = PathBuf::from(format!("{}-wal", db.display()));
    let wal = || std::fs::metadata(&wal_path).map(|m| m.len()).unwrap_or(0);

    let ops: Vec<NewOperation> = (0..2000).map(new_op).collect();
    let sid = writer.create_session("move", "", &ops).unwrap();

    // Reader holds a snapshot open (as a UI listing would).
    let reader = rusqlite::Connection::open(&db).unwrap();
    reader.execute_batch("BEGIN; SELECT COUNT(*) FROM operations;").unwrap();

    let t = Instant::now();
    let mut n = 0;
    while let Some(op) = writer.claim_next(&sid, "w").unwrap() {
        for state in [
            OperationState::Validated,
            OperationState::Prepared,
            OperationState::Executing,
            OperationState::Applied,
            OperationState::Verified,
            OperationState::Committed,
        ] {
            writer.transition(op.id, state).unwrap();
        }
        n += 1;
    }
    let elapsed = t.elapsed().as_secs_f64();
    let held = wal();
    println!("L10 operações escritas com leitor aberto = {n} em {elapsed:.2} s ({:.0} ops/s)", n as f64 / elapsed);
    println!("L10 WAL com leitor segurando snapshot   = {:.1} MiB", held as f64 / 1048576.0);
    let blocked = writer.checkpoint_truncate().unwrap();
    println!("L10 checkpoint com leitor: busy={} log={} checkpointed={}", blocked.busy, blocked.log, blocked.checkpointed);
    println!("L10 WAL após checkpoint (leitor aberto) = {:.1} MiB", wal() as f64 / 1048576.0);
    assert!(blocked.busy);
    assert!(wal() > 0, "checkpoint busy não pode liberar o WAL");
    reader.execute_batch("COMMIT;").unwrap();
    drop(reader);
    let after = writer.checkpoint_truncate().unwrap();
    println!("L10 checkpoint após liberar leitor: busy={}", after.busy);
    println!("L10 WAL após liberar leitor + checkpoint = {:.1} MiB", wal() as f64 / 1048576.0);
    assert!(!after.busy);
    assert_eq!(wal(), 0);

    // Controle: a mesma carga sem leitor concorrente.
    let ops2: Vec<NewOperation> = (0..2000).map(new_op).collect();
    let sid2 = writer.create_session("move", "controle", &ops2).unwrap();
    let t = Instant::now();
    let mut n2 = 0;
    let mut peak = 0u64;
    while let Some(op) = writer.claim_next(&sid2, "w").unwrap() {
        for state in [
            OperationState::Validated,
            OperationState::Prepared,
            OperationState::Executing,
            OperationState::Applied,
            OperationState::Verified,
            OperationState::Committed,
        ] {
            writer.transition(op.id, state).unwrap();
        }
        n2 += 1;
        if n2 % 200 == 0 {
            peak = peak.max(wal());
        }
    }
    let elapsed2 = t.elapsed().as_secs_f64();
    println!("L10 CONTROLE sem leitor: {n2} ops em {elapsed2:.2} s ({:.0} ops/s), pico de WAL {:.1} MiB",
        n2 as f64 / elapsed2, peak as f64 / 1048576.0);
    let control = writer.checkpoint_truncate().unwrap();
    assert!(!control.busy);
    println!("L10 WAL do controle após checkpoint = {:.1} MiB", wal() as f64 / 1048576.0);
    println!("L10 VEREDITO: leitor longo retém o WAL; checkpoint só trunca depois que ele sai");
}
