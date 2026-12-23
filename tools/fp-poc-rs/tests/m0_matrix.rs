//! Matriz de integração M0: segurança de operações, journal, recuperação e
//! casos extremos. Tudo em fixtures temporárias isoladas.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use fp_core::planner::{PathProbe, PlanRequest, ProbeResult, build_plan};
use fp_domain::{OperationKind, OperationState, RelPath, RootId, ScopedPath};
use fp_journal::{ExpectedEffect, Journal, NewOperation, recover};
use fp_poc_rs::{Fixture, RealProbe, execute_session, plan_move, plan_undo};

fn rel(value: &str) -> RelPath {
    RelPath::new(value).unwrap()
}

fn open(fixture: &Fixture) -> Journal {
    Journal::open(&fixture.journal_path()).unwrap()
}

fn worker_command(fixture: &Fixture, session: &str, crash: Option<&str>) -> Command {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_fp-poc-rs"));
    cmd.args([
        "worker",
        "--db",
        fixture.journal_path().to_str().unwrap(),
        "--session",
        session,
        "--worker",
        "child",
    ]);
    if let Some(point) = crash {
        cmd.env("FP_CRASH_AT", point);
    }
    cmd
}

fn run_worker(fixture: &Fixture, session: &str, crash: Option<&str>) -> Output {
    worker_command(fixture, session, crash)
        .output()
        .expect("executar worker")
}

fn assert_preserved(fixture: &Fixture, root: &Path, path: &str, expected: &[u8]) {
    assert_eq!(
        fixture.read(root, path),
        expected,
        "conteúdo de {path} mudou"
    );
}

#[test]
fn destino_existente_e_recusado() {
    let f = Fixture::new("destino-existente");
    f.write(&f.a(), "x.txt", b"ORIGEM");
    f.write(&f.b(), "y.txt", b"DESTINO");
    let mut j = open(&f);
    let sid = plan_move(&mut j, &f.a(), &f.b(), &[(rel("x.txt"), rel("y.txt"))]).unwrap();
    let report = execute_session(&mut j, &sid, "test").unwrap();
    assert_eq!(report.failed, 1);
    assert_eq!(report.committed, 0);
    assert_preserved(&f, &f.a(), "x.txt", b"ORIGEM");
    assert_preserved(&f, &f.b(), "y.txt", b"DESTINO");
}

#[test]
fn origem_ausente_falha_sem_criar_destino() {
    let f = Fixture::new("origem-ausente");
    f.write(&f.a(), "x.txt", b"X");
    let mut j = open(&f);
    let sid = plan_move(&mut j, &f.a(), &f.b(), &[(rel("x.txt"), rel("y.txt"))]).unwrap();
    std::fs::remove_file(f.a().join("x.txt")).unwrap();
    let report = execute_session(&mut j, &sid, "test").unwrap();
    assert_eq!(report.failed, 1);
    assert!(!f.b().join("y.txt").exists());
}

#[test]
fn origem_substituida_apos_planejamento_e_invalidada() {
    let f = Fixture::new("origem-substituida");
    f.write(&f.a(), "x.txt", b"ORIGINAL");
    let mut j = open(&f);
    let sid = plan_move(&mut j, &f.a(), &f.b(), &[(rel("x.txt"), rel("y.txt"))]).unwrap();
    std::fs::remove_file(f.a().join("x.txt")).unwrap();
    std::fs::write(f.a().join("x.txt"), b"OUTRO CONTEUDO").unwrap();
    let report = execute_session(&mut j, &sid, "test").unwrap();
    assert_eq!(report.failed, 1);
    assert!(!f.b().join("y.txt").exists());
    assert_preserved(&f, &f.a(), "x.txt", b"OUTRO CONTEUDO");
}

#[test]
fn conteudo_alterado_no_mesmo_objeto_e_invalidado() {
    let f = Fixture::new("conteudo-alterado");
    f.write(&f.a(), "x.txt", b"AAAA");
    let mut j = open(&f);
    let sid = plan_move(&mut j, &f.a(), &f.b(), &[(rel("x.txt"), rel("y.txt"))]).unwrap();
    std::fs::write(f.a().join("x.txt"), b"BBBB").unwrap();
    let report = execute_session(&mut j, &sid, "test").unwrap();
    assert_eq!(report.failed, 1);
    assert!(!f.b().join("y.txt").exists());
}

#[test]
fn permissao_negada_no_destino_falha_limpo() {
    use std::os::unix::fs::PermissionsExt;

    let f = Fixture::new("permissao");
    f.write(&f.a(), "x.txt", b"DADOS");
    let locked = f.b().join("locked");
    std::fs::create_dir(&locked).unwrap();
    let mut j = open(&f);
    let sid = plan_move(
        &mut j,
        &f.a(),
        &f.b(),
        &[(rel("x.txt"), rel("locked/x.txt"))],
    )
    .unwrap();
    std::fs::set_permissions(&locked, std::fs::Permissions::from_mode(0o500)).unwrap();
    let report = execute_session(&mut j, &sid, "test").unwrap();
    std::fs::set_permissions(&locked, std::fs::Permissions::from_mode(0o700)).unwrap();
    assert_eq!(report.failed, 1);
    assert_preserved(&f, &f.a(), "x.txt", b"DADOS");
    assert!(!locked.join("x.txt").exists());
}

#[test]
fn dois_executores_concorrentes_nao_duplicam_itens() {
    let f = Fixture::new("concorrentes");
    let pairs: Vec<(RelPath, RelPath)> = (0..40)
        .map(|i| {
            f.write(
                &f.a(),
                &format!("m/{i}.txt"),
                format!("conteudo-{i}").as_bytes(),
            );
            (rel(&format!("m/{i}.txt")), rel(&format!("out/{i}.txt")))
        })
        .collect();
    std::fs::create_dir_all(f.b().join("out")).unwrap();
    let mut j = open(&f);
    let sid = plan_move(&mut j, &f.a(), &f.b(), &pairs).unwrap();
    let committed = std::thread::scope(|scope| {
        let handles: Vec<_> = (0..2)
            .map(|w| {
                let db = f.journal_path();
                let sid = sid.clone();
                scope.spawn(move || {
                    let mut journal = Journal::open(&db).unwrap();
                    execute_session(&mut journal, &sid, &format!("w{w}"))
                        .unwrap()
                        .committed
                })
            })
            .collect();
        handles
            .into_iter()
            .map(|h| h.join().unwrap())
            .sum::<usize>()
    });
    assert_eq!(committed, 40);
    let ops = j.operations(Some(&sid)).unwrap();
    assert_eq!(ops.len(), 40);
    assert!(ops.iter().all(|op| op.state == OperationState::Committed));
    for op in &ops {
        let claims = j
            .events(op.id)
            .unwrap()
            .into_iter()
            .filter(|event| event.state == "CLAIMED")
            .count();
        assert_eq!(claims, 1, "op {} reivindicada {claims} vezes", op.id);
    }
}

#[test]
fn diretorio_pai_substituido_falha_sem_tocar_origem() {
    let f = Fixture::new("pai-substituido");
    f.write(&f.a(), "x.txt", b"X");
    std::fs::create_dir_all(f.b().join("sub")).unwrap();
    let mut j = open(&f);
    let sid = plan_move(&mut j, &f.a(), &f.b(), &[(rel("x.txt"), rel("sub/y.txt"))]).unwrap();
    std::fs::rename(f.b().join("sub"), f.b().join("sub-movido")).unwrap();
    let report = execute_session(&mut j, &sid, "test").unwrap();
    assert_eq!(report.failed, 1);
    assert_preserved(&f, &f.a(), "x.txt", b"X");
    assert!(!f.b().join("sub-movido/y.txt").exists());
}

#[test]
fn symlink_introduzido_apos_planejamento_nao_e_seguido() {
    let f = Fixture::new("symlink-tardio");
    f.write(&f.a(), "x.txt", b"X");
    f.write(&f.outside(), "alvo.txt", b"SEGREDO");
    let mut j = open(&f);
    let sid = plan_move(&mut j, &f.a(), &f.b(), &[(rel("x.txt"), rel("y.txt"))]).unwrap();
    std::os::unix::fs::symlink(f.outside().join("alvo.txt"), f.b().join("y.txt")).unwrap();
    let report = execute_session(&mut j, &sid, "test").unwrap();
    assert_eq!(report.failed, 1);
    assert!(f.b().join("y.txt").is_symlink());
    assert_preserved(&f, &f.outside(), "alvo.txt", b"SEGREDO");
    assert_preserved(&f, &f.a(), "x.txt", b"X");
}

#[test]
fn hardlink_permanece_uma_unica_replica() {
    let f = Fixture::new("hardlink");
    f.write(&f.a(), "f.txt", b"COMPARTILHADO");
    std::fs::hard_link(f.a().join("f.txt"), f.a().join("g.txt")).unwrap();
    let mut j = open(&f);
    let sid = plan_move(&mut j, &f.a(), &f.b(), &[(rel("f.txt"), rel("h.txt"))]).unwrap();
    execute_session(&mut j, &sid, "test").unwrap();
    use std::os::unix::fs::MetadataExt;
    let h = std::fs::metadata(f.b().join("h.txt")).unwrap();
    let g = std::fs::metadata(f.a().join("g.txt")).unwrap();
    assert_eq!((h.dev(), h.ino()), (g.dev(), g.ino()));
    assert_eq!(h.nlink(), 2);
}

#[test]
fn caminho_longo_funciona_ate_path_max() {
    let f = Fixture::new("caminho-longo");
    let deep: PathBuf = (0..80)
        .map(|i| format!("{}{i:02}", "d".repeat(40)))
        .collect();
    let rel_src = deep.join("arquivo.txt");
    f.write(&f.a(), rel_src.to_str().unwrap(), b"PROFUNDO");
    std::fs::create_dir_all(f.b().join("destino")).unwrap();
    let mut j = open(&f);
    let sid = plan_move(
        &mut j,
        &f.a(),
        &f.b(),
        &[(RelPath::new(&rel_src).unwrap(), rel("destino/final.txt"))],
    )
    .unwrap();
    execute_session(&mut j, &sid, "test").unwrap();
    assert_eq!(f.read(&f.b(), "destino/final.txt"), b"PROFUNDO");
}

#[test]
fn nomes_unicode_preservam_bytes() {
    let f = Fixture::new("unicode");
    let names = [
        "café-NFC.txt",
        "cafe\u{301}-NFD.txt",
        "📄-orçamento.pdf",
        "مرحبا.txt",
        "zero\u{200b}width.txt",
    ];
    let pairs: Vec<(RelPath, RelPath)> = names
        .iter()
        .map(|name| {
            f.write(&f.a(), name, name.as_bytes());
            (RelPath::new(name).unwrap(), RelPath::new(name).unwrap())
        })
        .collect();
    let mut j = open(&f);
    let sid = plan_move(&mut j, &f.a(), &f.b(), &pairs).unwrap();
    execute_session(&mut j, &sid, "test").unwrap();
    let mut found: Vec<Vec<u8>> = std::fs::read_dir(f.b())
        .unwrap()
        .map(|e| {
            use std::os::unix::ffi::OsStrExt;
            e.unwrap().file_name().as_bytes().to_vec()
        })
        .collect();
    found.sort();
    let mut expected: Vec<Vec<u8>> = names.iter().map(|n| n.as_bytes().to_vec()).collect();
    expected.sort();
    assert_eq!(found, expected);
}

#[test]
fn nome_nao_utf8_preservado() {
    use std::ffi::OsString;
    use std::os::unix::ffi::OsStringExt;

    let f = Fixture::new("nao-utf8");
    let name = OsString::from_vec(b"arquivo-\xff-\xfe.txt".to_vec());
    std::fs::write(f.a().join(&name), b"BYTES").unwrap();
    let rel_path = RelPath::new(Path::new(&name)).unwrap();
    let mut j = open(&f);
    let sid = plan_move(&mut j, &f.a(), &f.b(), &[(rel_path.clone(), rel_path)]).unwrap();
    execute_session(&mut j, &sid, "test").unwrap();
    assert_eq!(std::fs::read(f.b().join(&name)).unwrap(), b"BYTES");
}

#[test]
fn mudanca_de_caixa_preserva_nome_exato() {
    let f = Fixture::new("caixa");
    f.write(&f.a(), "Report.TXT", b"CONTEUDO");
    let mut j = open(&f);
    let sid = plan_move(
        &mut j,
        &f.a(),
        &f.b(),
        &[(rel("Report.TXT"), rel("report.txt"))],
    )
    .unwrap();
    execute_session(&mut j, &sid, "test").unwrap();
    assert!(f.b().join("report.txt").exists());
    assert!(!f.b().join("Report.TXT").exists());
    assert_eq!(f.read(&f.b(), "report.txt"), b"CONTEUDO");
}

#[test]
fn ciclo_de_movimentacao_e_recusado_pelo_planner() {
    let f = Fixture::new("ciclo");
    f.write(&f.a(), "x.txt", b"1");
    f.write(&f.a(), "y.txt", b"2");
    let probe = RealPlanProbe::new(&f);
    let plan = build_plan(
        &[
            PlanRequest {
                kind: OperationKind::Move,
                src: scoped(&f, "x.txt"),
                dst: scoped(&f, "y.txt"),
            },
            PlanRequest {
                kind: OperationKind::Move,
                src: scoped(&f, "y.txt"),
                dst: scoped(&f, "x.txt"),
            },
        ],
        &probe,
    );
    assert!(
        plan.iter()
            .all(|item| item.status == fp_domain::PlanStatus::Cycle)
    );
    assert_preserved(&f, &f.a(), "x.txt", b"1");
    assert_preserved(&f, &f.a(), "y.txt", b"2");
}

fn scoped(f: &Fixture, rel_path: &str) -> ScopedPath {
    let _ = f;
    ScopedPath {
        root: RootId(1),
        rel: rel(rel_path),
    }
}

struct RealPlanProbe {
    a: PathBuf,
}

impl RealPlanProbe {
    fn new(f: &Fixture) -> Self {
        Self { a: f.a() }
    }
}

impl PathProbe for RealPlanProbe {
    fn inspect(&self, path: &ScopedPath) -> ProbeResult {
        use fp_fs::{FsError, RootHandle, identity::identify_at, resolve::resolve_parent};
        if path.root.0 != 1 {
            return ProbeResult::RootInvalid;
        }
        let root = match RootHandle::open(&self.a) {
            Ok(root) => root,
            Err(_err) => return ProbeResult::RootInvalid,
        };
        let resolved = match resolve_parent(&root, &path.rel) {
            Ok(resolved) => resolved,
            Err(err) => {
                return ProbeResult::InvalidPath {
                    detail: err.to_string(),
                };
            }
        };
        match identify_at(&resolved.parent, &resolved.name, true) {
            Ok(fingerprint) => ProbeResult::Regular { fingerprint },
            Err(FsError::Io(err)) if err.kind() == std::io::ErrorKind::NotFound => {
                ProbeResult::Missing
            }
            Err(err) => ProbeResult::Unreadable {
                detail: err.to_string(),
            },
        }
    }
}

#[test]
fn lote_parcialmente_executado_e_honesto() {
    let f = Fixture::new("lote-parcial");
    let mut pairs = Vec::new();
    for i in 0..5 {
        f.write(
            &f.a(),
            &format!("f{i}.txt"),
            format!("conteudo-{i}").as_bytes(),
        );
        pairs.push((rel(&format!("f{i}.txt")), rel(&format!("d{i}.txt"))));
    }
    let mut j = open(&f);
    let sid = plan_move(&mut j, &f.a(), &f.b(), &pairs).unwrap();
    f.write(&f.b(), "d2.txt", b"CRIADO DEPOIS");
    let report = execute_session(&mut j, &sid, "test").unwrap();
    assert_eq!(report.committed, 4);
    assert_eq!(report.failed, 1);
    let counts = j.counts().unwrap();
    assert_eq!(counts.get("COMMITTED").copied(), Some(4));
    assert_eq!(counts.get("FAILED").copied(), Some(1));
    for i in [0, 1, 3, 4] {
        assert_eq!(
            f.read(&f.b(), &format!("d{i}.txt")),
            format!("conteudo-{i}").as_bytes()
        );
    }
    assert_eq!(f.read(&f.b(), "d2.txt"), b"CRIADO DEPOIS");
}

#[test]
fn falha_de_journal_antes_do_efeito_nao_move() {
    let f = Fixture::new("falha-journal");
    f.write(&f.a(), "x.txt", b"X");
    let mut j =
        Journal::open_with_fault(&f.journal_path(), Some(OperationState::Prepared)).unwrap();
    let sid = plan_move(&mut j, &f.a(), &f.b(), &[(rel("x.txt"), rel("y.txt"))]).unwrap();
    assert!(execute_session(&mut j, &sid, "test").is_err());
    assert!(f.a().join("x.txt").exists());
    assert!(!f.b().join("y.txt").exists());
    let actions = recover(&mut j, &RealProbe).unwrap();
    assert_eq!(actions.len(), 1);
    let op = &j.operations(Some(&sid)).unwrap()[0];
    assert_eq!(op.state, OperationState::Failed);
}

#[test]
fn crash_apos_mover_antes_de_confirmar_e_reconciliado() {
    let f = Fixture::new("crash-apos-mover");
    f.write(&f.a(), "x.txt", b"CONTEUDO");
    let mut j = open(&f);
    let sid = plan_move(&mut j, &f.a(), &f.b(), &[(rel("x.txt"), rel("y.txt"))]).unwrap();
    let out = run_worker(&f, &sid, Some("AFTER_RENAME"));
    assert_eq!(
        out.status.code(),
        Some(42),
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(!f.a().join("x.txt").exists());
    assert_eq!(f.read(&f.b(), "y.txt"), b"CONTEUDO");
    let op = &j.operations(Some(&sid)).unwrap()[0];
    assert!(
        !op.state.is_terminal(),
        "estado deveria exigir reconciliação: {:?}",
        op.state
    );
    let actions = recover(&mut j, &RealProbe).unwrap();
    assert_eq!(actions.len(), 1);
    assert_eq!(actions[0].to, OperationState::Committed);
    assert_eq!(
        j.operations(Some(&sid)).unwrap()[0].state,
        OperationState::Committed
    );
}

#[test]
fn crash_durante_recovery_e_idempotente() {
    let f = Fixture::new("crash-recovery");
    let mut pairs = Vec::new();
    for i in 0..3 {
        f.write(
            &f.a(),
            &format!("f{i}.txt"),
            format!("dados-{i}").as_bytes(),
        );
        pairs.push((rel(&format!("f{i}.txt")), rel(&format!("g{i}.txt"))));
    }
    let mut j = open(&f);
    let sid = plan_move(&mut j, &f.a(), &f.b(), &pairs).unwrap();
    assert_eq!(
        run_worker(&f, &sid, Some("AFTER_RENAME")).status.code(),
        Some(42)
    );

    // Recupera somente uma decisão e "cai".
    let out = Command::new(env!("CARGO_BIN_EXE_fp-poc-rs"))
        .args([
            "recover",
            "--db",
            f.journal_path().to_str().unwrap(),
            "--max-decisions",
            "1",
            "--exit-after",
        ])
        .output()
        .unwrap();
    assert_eq!(
        out.status.code(),
        Some(42),
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );

    // Segunda passada termina o que faltou; a terceira não tem nada a fazer.
    let actions = recover(&mut j, &RealProbe).unwrap();
    assert!(actions.len() <= 1, "ações restantes: {actions:?}");
    let again = recover(&mut j, &RealProbe).unwrap();
    assert!(again.is_empty());
    for i in 0..3 {
        let g = f.b().join(format!("g{i}.txt"));
        let left = f.a().join(format!("f{i}.txt"));
        assert!(
            g.exists() ^ left.exists(),
            "conteúdo deve estar em exatamente um lugar"
        );
        let bytes = if g.exists() {
            std::fs::read(g).unwrap()
        } else {
            std::fs::read(left).unwrap()
        };
        assert_eq!(bytes, format!("dados-{i}").as_bytes());
    }
}

#[test]
fn journal_corrompido_falha_e_backup_restaura() {
    let f = Fixture::new("journal-corrompido");
    let mut j = open(&f);
    let sid = plan_move(&mut j, &f.a(), &f.b(), &[]).unwrap();
    let _ = sid;
    let backup = f.root().join("backup.db");
    j.backup_to(&backup).unwrap();
    let before = j.counts().unwrap();
    drop(j);
    let mut bytes = std::fs::read(f.journal_path()).unwrap();
    for b in &mut bytes[..64] {
        *b = 0xAA;
    }
    std::fs::write(f.journal_path(), bytes).unwrap();
    assert!(Journal::open(&f.journal_path()).is_err());
    std::fs::copy(&backup, f.journal_path()).unwrap();
    let restored = Journal::open(&f.journal_path()).unwrap();
    assert_eq!(restored.counts().unwrap(), before);
}

#[test]
fn duplo_undo_e_recusado() {
    let f = Fixture::new("duplo-undo");
    f.write(&f.a(), "x.txt", b"VOLTA");
    let mut j = open(&f);
    let sid = plan_move(&mut j, &f.a(), &f.b(), &[(rel("x.txt"), rel("y.txt"))]).unwrap();
    execute_session(&mut j, &sid, "test").unwrap();
    let op_id = j.operations(Some(&sid)).unwrap()[0].id;
    let undo = plan_undo(&mut j, op_id).unwrap();
    execute_session(&mut j, &undo, "undo").unwrap();
    assert_eq!(f.read(&f.a(), "x.txt"), b"VOLTA");
    assert!(plan_undo(&mut j, op_id).is_err());
    let refused = j
        .events(op_id)
        .unwrap()
        .into_iter()
        .filter(|event| event.state == "UNDO_REFUSED")
        .count();
    assert!(refused >= 1);
}

#[test]
fn rollback_recusado_se_destino_mudou_ou_origem_foi_recriada() {
    let f = Fixture::new("rollback-ocupado");
    f.write(&f.a(), "x.txt", b"ORIGINAL");
    let mut j = open(&f);
    let sid = plan_move(&mut j, &f.a(), &f.b(), &[(rel("x.txt"), rel("y.txt"))]).unwrap();
    execute_session(&mut j, &sid, "test").unwrap();
    let op_id = j.operations(Some(&sid)).unwrap()[0].id;

    std::fs::write(f.b().join("y.txt"), b"MODIFICADO").unwrap();
    assert!(plan_undo(&mut j, op_id).is_err());

    std::fs::write(f.a().join("x.txt"), b"RECRIADO").unwrap();
    std::fs::write(f.b().join("y.txt"), b"ORIGINAL").unwrap();
    assert!(plan_undo(&mut j, op_id).is_err());

    assert_eq!(f.read(&f.a(), "x.txt"), b"RECRIADO");
    assert_eq!(f.read(&f.b(), "y.txt"), b"ORIGINAL");
}

#[test]
fn arquivo_esparso_maior_que_4gb_e_movido_sem_inchar_o_disco() {
    use std::os::unix::fs::MetadataExt;

    let f = Fixture::new("grande-esparso");
    // Verificação prévia de capacidade: o arquivo é esparso, mas exige metadados.
    let free = free_bytes(Path::new("/tmp"));
    assert!(
        free > 64 * 1024 * 1024,
        "pouco espaço em /tmp: {free} bytes"
    );
    let path = f.a().join("grande.bin");
    let file = std::fs::File::create(&path).unwrap();
    let size = 4_u64 * 1024 * 1024 * 1024 + 123;
    file.set_len(size).unwrap();
    drop(file);
    let meta = std::fs::metadata(&path).unwrap();
    assert_eq!(meta.len(), size);
    assert!(
        meta.blocks() * 512 < 1024 * 1024,
        "arquivo não é esparso o bastante"
    );

    let mut j = open(&f);
    let identity = fp_fs::identity::lstat_at(
        &fp_fs::RootHandle::open(&f.a())
            .unwrap()
            .fd()
            .try_clone()
            .unwrap(),
        std::ffi::OsStr::new("grande.bin"),
    )
    .unwrap();
    let op = NewOperation {
        kind: OperationKind::Move,
        src_root: f.a(),
        src_rel: rel("grande.bin"),
        dst_root: f.b(),
        dst_rel: rel("grande.bin"),
        expected: ExpectedEffect {
            src: fp_domain::FileFingerprint {
                identity,
                content: None,
            },
            dst_absent: true,
        },
    };
    let sid = j.create_session("move", "esparso >4GB", &[op]).unwrap();
    execute_session(&mut j, &sid, "test").unwrap();
    assert_eq!(
        std::fs::metadata(f.b().join("grande.bin")).unwrap().len(),
        size
    );
    assert!(!path.exists());
}

fn free_bytes(path: &Path) -> u64 {
    let out = Command::new("df")
        .args(["-B1", "--output=avail", path.to_str().unwrap()])
        .output()
        .unwrap();
    String::from_utf8_lossy(&out.stdout)
        .lines()
        .nth(1)
        .and_then(|line| line.trim().parse().ok())
        .unwrap_or(0)
}

#[test]
fn movimento_entre_fs_e_bloqueado_no_mvp() {
    let mut f = Fixture::new("entre-fs-bloqueado");
    let cross = f.cross_root("destino");
    f.write(&f.a(), "x.txt", b"X");
    let mut j = open(&f);
    let sid = plan_move(&mut j, &f.a(), &cross, &[(rel("x.txt"), rel("x.txt"))]).unwrap();
    let report = execute_session(&mut j, &sid, "test").unwrap();
    assert_eq!(report.committed, 0);
    assert_eq!(report.failed, 1);
    assert!(
        report.errors[0].contains("bloqueado"),
        "erros: {:?}",
        report.errors
    );
    assert_preserved(&f, &f.a(), "x.txt", b"X");
    assert!(!cross.join("x.txt").exists());
    let op = &j.operations(Some(&sid)).unwrap()[0];
    assert_eq!(op.state, OperationState::Failed);
    assert_eq!(op.error.as_deref(), Some("CROSS_FILESYSTEM_BLOCKED"));
}

#[test]
fn traversal_pelo_payload_nao_chega_ao_executor() {
    use fp_core::validation::validate_preview_request;

    for bad in ["../fora.txt", "/etc/passwd", "a/../../b", "a\0b"] {
        let json = serde_json::json!({
            "items": [{"src_root": 1, "src_rel": bad, "dst_root": 2, "dst_rel": "ok.txt"}]
        })
        .to_string();
        assert!(
            validate_preview_request(&json).is_err(),
            "payload aceito: {bad}"
        );
    }
}

#[test]
fn profundidade_maxima_sinaliza_truncamento() {
    let f = Fixture::new("profundidade");
    f.write(&f.a(), "n1/n2/n3/n4/arquivo.txt", b"FUNDO");
    let root = fp_fs::RootHandle::open(&f.a()).unwrap();
    let report = fp_core::scanner::scan_root(
        &root,
        &fp_core::scanner::ScanOptions {
            max_depth: 2,
            ..Default::default()
        },
    )
    .unwrap();
    assert!(
        report.truncated,
        "truncamento por profundidade deve ser sinalizado"
    );
    assert!(
        !report
            .entries
            .iter()
            .any(|e| e.rel.display_lossy().starts_with("n1/n2/n3/")),
        "não deveria descer além da profundidade máxima"
    );
}

#[test]
fn pai_do_destino_trocado_por_symlink_falha() {
    let f = Fixture::new("pai-symlink");
    f.write(&f.a(), "x.txt", b"X");
    let real = f.b().join("real");
    std::fs::create_dir(&real).unwrap();
    let mut j = open(&f);
    let sid = plan_move(&mut j, &f.a(), &f.b(), &[(rel("x.txt"), rel("real/y.txt"))]).unwrap();
    std::fs::rename(&real, f.b().join("real-movido")).unwrap();
    std::os::unix::fs::symlink(f.outside(), &real).unwrap();
    let report = execute_session(&mut j, &sid, "test").unwrap();
    assert_eq!(report.failed, 1);
    assert_preserved(&f, &f.a(), "x.txt", b"X");
    assert!(!f.outside().join("y.txt").exists());
}

#[test]
fn destino_vira_hardlink_da_origem_apos_plano_e_recusado() {
    let f = Fixture::new("hardlink-tardio");
    f.write(&f.a(), "x.txt", b"X");
    let mut j = open(&f);
    let sid = plan_move(&mut j, &f.a(), &f.b(), &[(rel("x.txt"), rel("y.txt"))]).unwrap();
    std::fs::hard_link(f.a().join("x.txt"), f.b().join("y.txt")).unwrap();
    let report = execute_session(&mut j, &sid, "test").unwrap();
    assert_eq!(report.failed, 1);
    assert_preserved(&f, &f.a(), "x.txt", b"X");
    assert_preserved(&f, &f.b(), "y.txt", b"X");
    use std::os::unix::fs::MetadataExt;
    assert_eq!(
        std::fs::metadata(f.a().join("x.txt")).unwrap().ino(),
        std::fs::metadata(f.b().join("y.txt")).unwrap().ino()
    );
}

#[test]
fn caracteres_de_controle_sao_preservados() {
    let f = Fixture::new("controle");
    let name = "linha\nquebrada\u{1}\t.txt";
    f.write(&f.a(), name, b"CTRL");
    let mut j = open(&f);
    let sid = plan_move(
        &mut j,
        &f.a(),
        &f.b(),
        &[(RelPath::new(name).unwrap(), RelPath::new(name).unwrap())],
    )
    .unwrap();
    execute_session(&mut j, &sid, "test").unwrap();
    assert_eq!(f.read(&f.b(), name), b"CTRL");
}

/// Interação entre as correções da FP-GOV-002B: nome não-UTF8 executado,
/// storage_bytes, checkpoint, backup não-UTF8 e claim órfão explícito.
#[test]
fn correcoes_002b_interagem_em_uma_sessao() {
    use std::ffi::OsString;
    use std::os::unix::ffi::OsStringExt;

    let f = Fixture::new("interacao-002b");
    let name = OsString::from_vec(b"nota-\xff.pdf".to_vec());
    std::fs::write(f.a().join(&name), b"PDF").unwrap();
    let rel_path = RelPath::new(Path::new(&name)).unwrap();

    let mut j = open(&f);
    let sid = plan_move(
        &mut j,
        &f.a(),
        &f.b(),
        &[(rel_path.clone(), rel_path.clone())],
    )
    .unwrap();
    let report = execute_session(&mut j, &sid, "test").unwrap();
    assert_eq!(report.committed, 1);
    assert_eq!(std::fs::read(f.b().join(&name)).unwrap(), b"PDF");

    let (_db, wal) = j.storage_bytes().unwrap();
    assert!(wal > 0, "WAL deve ser contabilizado com o journal aberto");
    let ckpt = j.checkpoint_truncate().unwrap();
    assert!(!ckpt.busy);

    let backup = f
        .root()
        .join(OsString::from_vec(b"backup-\xff.db".to_vec()));
    j.backup_to(&backup).unwrap();
    assert!(backup.exists(), "backup deve estar no caminho exato");
    let restored = Journal::open(&backup).unwrap();
    assert_eq!(
        restored.counts().unwrap().get("COMMITTED").copied(),
        Some(1)
    );

    f.write(&f.a(), "x.txt", b"X");
    let sid2 = plan_move(&mut j, &f.a(), &f.b(), &[(rel("x.txt"), rel("y.txt"))]).unwrap();
    let op = j.claim_next(&sid2, "worker-teste").unwrap().unwrap();
    assert_eq!(j.orphan_claims().unwrap().len(), 1);
    assert!(!j.release_claim(op.id, "outro-worker").unwrap());
    assert!(j.release_claim(op.id, "worker-teste").unwrap());
    assert!(j.orphan_claims().unwrap().is_empty());
}
