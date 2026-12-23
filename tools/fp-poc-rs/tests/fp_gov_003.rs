//! Cenários adversariais da FP-GOV-003 que não existiam na matriz M0.
//!
//! Todas as raízes vêm de [`Fixture`], que recusa qualquer caminho fora de
//! `/tmp/opencode` ou `/dev/shm/fp-m0-rs-*`. Nenhum teste toca dados reais.

use std::collections::BTreeMap;
use std::os::unix::ffi::OsStrExt;
use std::path::PathBuf;

use fp_core::planner::{PathProbe, PlanRequest, ProbeResult, build_plan};
use fp_core::query::inventory;
use fp_core::scanner::{ScanOptions, ScanSignal, scan_root, scan_root_controlled};
use fp_domain::identity::Drift;
use fp_domain::{
    EntryKind, FileFingerprint, OperationKind, PlanStatus, RelPath, RootId, ScopedPath,
};
use fp_fs::RootHandle;
use fp_fs::identity::{identify_at, lstat_at};
use fp_fs::resolve::resolve_parent;
use fp_poc_rs::Fixture;

fn rel(value: &str) -> RelPath {
    RelPath::new(value).unwrap()
}

#[test]
fn diretorio_e_arquivo_vazios_sao_inventariados() {
    let fixture = Fixture::new("gov003-empty");
    fixture.write(&fixture.a(), "vazio.txt", b"");
    std::fs::create_dir_all(fixture.a().join("dir-vazio")).unwrap();
    let root = RootHandle::open(&fixture.a()).unwrap();
    let report = scan_root(&root, &ScanOptions::default()).unwrap();
    assert_eq!(report.entries.len(), 2);
    assert!(report.errors.is_empty());
    let inv = inventory(&report.entries);
    assert_eq!(inv.regular_files, 1);
    assert_eq!(inv.directories, 1);
    assert_eq!(inv.apparent_bytes, 0);

    let resolved = resolve_parent(&root, &rel("vazio.txt")).unwrap();
    let fingerprint = identify_at(&resolved.parent, &resolved.name, true).unwrap();
    assert_eq!(fingerprint.content.unwrap().size, 0);
}

#[test]
fn arquivo_grande_esparso_e_hasheado_por_descritor() {
    let fixture = Fixture::new("gov003-large");
    let path = fixture.a().join("grande.bin");
    let file = std::fs::File::create(&path).unwrap();
    file.set_len(16 * 1024 * 1024).unwrap();
    drop(file);

    let root = RootHandle::open(&fixture.a()).unwrap();
    let resolved = resolve_parent(&root, &rel("grande.bin")).unwrap();
    let fingerprint = identify_at(&resolved.parent, &resolved.name, true).unwrap();
    let content = fingerprint.content.expect("hash do arquivo esparso");
    assert_eq!(content.size, 16 * 1024 * 1024);
    assert_eq!(fingerprint.identity.size, 16 * 1024 * 1024);
}

#[test]
fn mutacao_e_remocao_durante_scan_nao_panicam_e_snapshot_obsoleto_e_detectado() {
    let fixture = Fixture::new("gov003-mutate");
    for i in 0..5 {
        fixture.write(&fixture.a(), &format!("f{i}.txt"), b"original");
    }
    let root = RootHandle::open(&fixture.a()).unwrap();
    let mutate = fixture.a().join("f2.txt");
    let remove = fixture.a().join("f3.txt");
    let mut fired = false;
    let report = scan_root_controlled(&root, &ScanOptions::default(), &mut |progress| {
        if !fired && progress.visited >= 1 {
            fired = true;
            std::fs::write(&mutate, b"conteudo-novo-bem-maior-que-o-anterior").unwrap();
            std::fs::remove_file(&remove).unwrap();
        }
        ScanSignal::Continue
    })
    .unwrap();
    assert!(fired);
    assert!(report.entries.len() <= 5);
    assert!(!report.cancelled);

    // Depois do scan, o snapshot é apenas uma observação: revalidar é
    // obrigatório antes de qualquer efeito. Alterar de novo após o scan torna
    // a obsolescência determinística, independente da ordem de readdir.
    std::fs::write(&mutate, b"depois-do-scan-conteudo-diferente").unwrap();
    let rel_mutate = rel("f2.txt");
    let resolved = resolve_parent(&root, &rel_mutate).unwrap();
    let now = identify_at(&resolved.parent, &resolved.name, true).unwrap();
    let observed = report
        .entries
        .iter()
        .find(|entry| entry.rel == rel_mutate)
        .map(|entry| entry.identity)
        .expect("f2 observado no scan");
    let planned = FileFingerprint {
        identity: observed,
        content: None,
    };
    assert_eq!(now.drift_from(&planned), Drift::ObjectChanged);

    let rel_remove = rel("f3.txt");
    let resolved = resolve_parent(&root, &rel_remove).unwrap();
    assert!(lstat_at(&resolved.parent, &resolved.name).is_err());
}

#[test]
fn symlink_para_fora_e_circular_nao_sao_seguidos() {
    let fixture = Fixture::new("gov003-symlink");
    let outside = fixture.outside();
    std::fs::write(outside.join("segredo.txt"), b"nao deve aparecer").unwrap();
    std::os::unix::fs::symlink(&outside, fixture.a().join("link-fora")).unwrap();
    std::os::unix::fs::symlink("loop", fixture.a().join("loop")).unwrap();
    let root = RootHandle::open(&fixture.a()).unwrap();
    let report = scan_root(&root, &ScanOptions::default()).unwrap();
    let names: Vec<String> = report
        .entries
        .iter()
        .map(|entry| entry.rel.display_lossy())
        .collect();
    assert!(names.contains(&"link-fora".to_string()));
    assert!(names.contains(&"loop".to_string()));
    assert!(!names.iter().any(|name| name.starts_with("link-fora/")));
    assert!(!names.iter().any(|name| name.starts_with("loop/")));
    assert!(!names.iter().any(|name| name.contains("segredo")));
    assert_eq!(
        report
            .entries
            .iter()
            .filter(|entry| entry.kind == EntryKind::Symlink)
            .count(),
        2
    );
}

#[test]
fn nomes_nao_utf8_distintos_permanecem_distintos() {
    let fixture = Fixture::new("gov003-nonutf8");
    let a = std::ffi::OsStr::from_bytes(b"nome-\xff.txt");
    let b = std::ffi::OsStr::from_bytes(b"nome-\xfe.txt");
    std::fs::write(fixture.a().join(a), b"a").unwrap();
    std::fs::write(fixture.a().join(b), b"b").unwrap();
    let root = RootHandle::open(&fixture.a()).unwrap();
    let report = scan_root(&root, &ScanOptions::default()).unwrap();
    let raw: Vec<Vec<u8>> = report
        .entries
        .iter()
        .map(|entry| entry.rel.to_db_bytes())
        .collect();
    assert_eq!(raw.len(), 2);
    assert_ne!(raw[0], raw[1]);
    // a exibição lossy pode coincidir, mas os bytes persistidos não
    assert_eq!(
        report.entries[0].rel.display_lossy(),
        report.entries[1].rel.display_lossy()
    );
}

struct MapProbe(BTreeMap<Vec<u8>, ProbeResult>);

impl PathProbe for MapProbe {
    fn inspect(&self, path: &ScopedPath) -> ProbeResult {
        self.0
            .get(&path.rel.to_db_bytes())
            .cloned()
            .unwrap_or(ProbeResult::Missing)
    }
}

fn probe_from(report: &fp_core::scanner::ScanReport) -> MapProbe {
    MapProbe(
        report
            .entries
            .iter()
            .map(|entry| {
                (
                    entry.rel.to_db_bytes(),
                    ProbeResult::Regular {
                        fingerprint: FileFingerprint {
                            identity: entry.identity,
                            content: None,
                        },
                    },
                )
            })
            .collect(),
    )
}

fn scoped(rel_path: &RelPath) -> ScopedPath {
    ScopedPath {
        root: RootId(1),
        rel: rel_path.clone(),
    }
}

#[test]
fn nfc_e_nfd_coexistem_no_disco_e_colidem_no_destino() {
    let fixture = Fixture::new("gov003-unicode");
    fixture.write(&fixture.a(), "café.txt", b"nfc");
    fixture.write(&fixture.a(), "cafe\u{301}.txt", b"nfd");
    std::fs::create_dir_all(fixture.a().join("dest")).unwrap();
    let root = RootHandle::open(&fixture.a()).unwrap();
    let report = scan_root(&root, &ScanOptions::default()).unwrap();
    let files: Vec<&RelPath> = report
        .entries
        .iter()
        .filter(|entry| entry.kind == EntryKind::Regular)
        .map(|entry| &entry.rel)
        .collect();
    assert_eq!(files.len(), 2, "ext4 preserva os dois nomes");

    let requests: Vec<PlanRequest> = files
        .iter()
        .map(|path| PlanRequest {
            kind: OperationKind::Move,
            src: scoped(path),
            dst: scoped(&RelPath::new(PathBuf::from("dest").join(path.name())).unwrap()),
        })
        .collect();
    let plan = build_plan(&requests, &probe_from(&report));
    assert!(
        plan.iter()
            .all(|item| item.status == PlanStatus::CollisionNormalized),
        "{:?}",
        plan.iter().map(|item| item.status).collect::<Vec<_>>()
    );
}

#[test]
fn caixa_distinta_no_disco_colide_em_destino_case_insensitive() {
    let fixture = Fixture::new("gov003-case");
    fixture.write(&fixture.a(), "Relatorio.txt", b"a");
    fixture.write(&fixture.a(), "relatorio.txt", b"b");
    std::fs::create_dir_all(fixture.a().join("dest")).unwrap();
    let root = RootHandle::open(&fixture.a()).unwrap();
    let report = scan_root(&root, &ScanOptions::default()).unwrap();
    let files: Vec<&RelPath> = report
        .entries
        .iter()
        .filter(|entry| entry.kind == EntryKind::Regular)
        .map(|entry| &entry.rel)
        .collect();
    assert_eq!(files.len(), 2);
    let requests: Vec<PlanRequest> = files
        .iter()
        .map(|path| PlanRequest {
            kind: OperationKind::Move,
            src: scoped(path),
            dst: scoped(&RelPath::new(PathBuf::from("dest").join(path.name())).unwrap()),
        })
        .collect();
    let plan = build_plan(&requests, &probe_from(&report));
    assert!(
        plan.iter()
            .all(|item| item.status == PlanStatus::CollisionCase),
        "{:?}",
        plan.iter().map(|item| item.status).collect::<Vec<_>>()
    );
}

#[test]
fn hardlink_nao_e_duplicata_e_inventario_conta_uma_vez() {
    let fixture = Fixture::new("gov003-hardlink");
    fixture.write(&fixture.a(), "a.bin", b"0123456789");
    std::fs::hard_link(fixture.a().join("a.bin"), fixture.a().join("b.bin")).unwrap();
    let root = RootHandle::open(&fixture.a()).unwrap();
    let report = scan_root(&root, &ScanOptions::default()).unwrap();
    let inv = inventory(&report.entries);
    assert_eq!(inv.regular_files, 2);
    assert_eq!(inv.apparent_bytes, 20);
    assert_eq!(inv.unique_bytes, 10);
    let candidates = fp_core::duplicates::size_candidates(&report.entries);
    assert!(
        candidates.is_empty(),
        "hardlinks do mesmo inode não são cópias"
    );
    let links = fp_core::query::hardlink_groups(&report.entries);
    assert_eq!(links.len(), 1);
}
