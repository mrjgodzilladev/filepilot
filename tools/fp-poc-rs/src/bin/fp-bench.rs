//! Benchmark do harness M0, separado por estágio.
//!
//! Uso:
//!   fp-bench [--sizes 100,1000,10000,100000] [--reps 3] [--out arquivo.json]
//!
//! Cada tamanho roda em um processo filho para que RSS e CPU não se acumulem.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::Instant;

use fp_core::duplicates::{ContentHasher, DuplicateOptions, confirm_duplicates, size_candidates};
use fp_core::planner::{PathProbe, PlanRequest, ProbeResult, build_plan};
use fp_core::query::{self, SearchFilters, SortDirection, SortKey};
use fp_core::scanner::{ScanOptions, scan_root};
use fp_domain::{
    ContentHash, EntryKind, FileFingerprint, OperationKind, OperationState, RelPath, RootId,
    ScopedPath,
};
use fp_fs::{RootHandle, identity::identify_at, resolve::resolve_parent};
use fp_journal::{ExpectedEffect, FsProbe, Journal, NewOperation, Observation, recover};
use fp_poc_rs::{Fixture, execute_session, plan_move};
use serde_json::json;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if let Some(pos) = args.iter().position(|a| a == "--child") {
        let size: usize = args[pos + 1].parse().expect("tamanho do filho");
        run_child(size);
        return;
    }
    let sizes: Vec<usize> = flag(&args, "--sizes")
        .unwrap_or_else(|| "100,1000,10000,100000".into())
        .split(',')
        .map(|s| s.trim().parse().expect("tamanho"))
        .collect();
    let reps: usize = flag(&args, "--reps")
        .and_then(|s| s.parse().ok())
        .unwrap_or(3);
    let out = flag(&args, "--out").map(PathBuf::from);
    let exe = std::env::current_exe().expect("current_exe");
    let mut aggregated = Vec::new();
    println!(
        "| arquivos | inventário | hash | pesquisa | inv. report | dup cand | dup conf | plano | journal J1 | journal J2 | ops FS | recovery | RSS | CPU |"
    );
    println!("|---|---|---|---|---|---|---|---|---|---|---|---|---|---|");
    for size in sizes {
        let mut runs = Vec::new();
        let effective_reps = if size >= 100_000 { 1 } else { reps };
        for _ in 0..effective_reps {
            let output = std::process::Command::new(&exe)
                .args(["--child", &size.to_string()])
                .output()
                .expect("executar filho");
            if !output.status.success() {
                eprintln!("filho falhou: {}", String::from_utf8_lossy(&output.stderr));
                std::process::exit(1);
            }
            let text = String::from_utf8_lossy(&output.stdout);
            let line = text
                .lines()
                .find(|l| l.starts_with("FP_BENCH_JSON "))
                .expect("JSON do filho");
            let value: serde_json::Value =
                serde_json::from_str(&line["FP_BENCH_JSON ".len()..]).unwrap();
            runs.push(value);
        }
        let row = aggregate(size, &runs);
        println!(
            "| {size} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} MB | {} ms |",
            fmt(row["stages"]["inventory_ms"].as_f64()),
            fmt(row["stages"]["hash_ms"].as_f64()),
            fmt(row["stages"]["search_ms"].as_f64()),
            fmt(row["stages"]["inventory_report_ms"].as_f64()),
            fmt(row["stages"]["dup_candidates_ms"].as_f64()),
            fmt(row["stages"]["dup_confirm_ms"].as_f64()),
            fmt(row["stages"]["plan_ms"].as_f64()),
            fmt(row["stages"]["journal_ms"].as_f64()),
            fmt(row["stages"]["journal_batched_ms"].as_f64()),
            fmt(row["stages"]["fs_ops_ms"].as_f64()),
            fmt(row["stages"]["recovery_ms"].as_f64()),
            row["rss_mb"].as_f64().unwrap_or(0.0),
            row["cpu_ms"].as_f64().unwrap_or(0.0),
        );
        aggregated.push(row);
    }
    if let Some(path) = out {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).ok();
        }
        std::fs::write(
            &path,
            serde_json::to_string_pretty(&json!({
                "environment": environment(),
                "runs": aggregated,
            }))
            .unwrap(),
        )
        .expect("escrever JSON");
        println!("\nJSON: {}", path.display());
    }
}

fn flag(args: &[String], name: &str) -> Option<String> {
    args.windows(2).find(|p| p[0] == name).map(|p| p[1].clone())
}

fn fmt(value: Option<f64>) -> String {
    value.map_or_else(|| "n/d".to_string(), |v| format!("{v:.1}"))
}

fn environment() -> serde_json::Value {
    json!({
        "date": chrono_like_now(),
        "kernel": std::fs::read_to_string("/proc/sys/kernel/osrelease").unwrap_or_default().trim(),
        "cpus": std::thread::available_parallelism().map(|n| n.get()).unwrap_or(0),
        "work_fs_dev": std::fs::metadata("/tmp").map(|m| {
            use std::os::unix::fs::MetadataExt; m.dev()
        }).unwrap_or(0),
        "shm_fs_dev": std::fs::metadata("/dev/shm").map(|m| {
            use std::os::unix::fs::MetadataExt; m.dev()
        }).unwrap_or(0),
    })
}

fn chrono_like_now() -> String {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| format!("unix:{}", d.as_secs()))
        .unwrap_or_default()
}

fn aggregate(size: usize, runs: &[serde_json::Value]) -> serde_json::Value {
    let median = |key: &str| -> Option<f64> {
        let mut values: Vec<f64> = runs
            .iter()
            .filter_map(|r| r["stages"][key].as_f64())
            .collect();
        if values.is_empty() {
            return None;
        }
        values.sort_by(|a, b| a.partial_cmp(b).unwrap());
        Some(values[values.len() / 2])
    };
    let stage = |key: &str| -> serde_json::Value {
        median(key).map_or(serde_json::Value::Null, |v| json!(v))
    };
    let top_median = |key: &str| -> Option<f64> {
        let mut values: Vec<f64> = runs.iter().filter_map(|r| r[key].as_f64()).collect();
        if values.is_empty() {
            return None;
        }
        values.sort_by(|a, b| a.partial_cmp(b).unwrap());
        Some(values[values.len() / 2])
    };
    let range = |key: &str| -> serde_json::Value {
        let mut values: Vec<f64> = runs
            .iter()
            .filter_map(|r| r["stages"][key].as_f64())
            .collect();
        if values.is_empty() {
            return serde_json::Value::Null;
        }
        values.sort_by(|a, b| a.partial_cmp(b).unwrap());
        json!([values[0], values[values.len() - 1]])
    };
    json!({
        "files": size,
        "reps": runs.len(),
        "stage_range": {
            "inventory_ms": range("inventory_ms"),
            "hash_ms": range("hash_ms"),
            "search_ms": range("search_ms"),
            "inventory_report_ms": range("inventory_report_ms"),
            "dup_candidates_ms": range("dup_candidates_ms"),
            "dup_confirm_ms": range("dup_confirm_ms"),
            "plan_ms": range("plan_ms"),
            "journal_ms": range("journal_ms"),
            "journal_batched_ms": range("journal_batched_ms"),
            "fs_ops_ms": range("fs_ops_ms"),
            "recovery_ms": range("recovery_ms"),
        },
        "stages": {
            "inventory_ms": stage("inventory_ms"),
            "hash_ms": stage("hash_ms"),
            "search_ms": stage("search_ms"),
            "inventory_report_ms": stage("inventory_report_ms"),
            "dup_candidates_ms": stage("dup_candidates_ms"),
            "dup_confirm_ms": stage("dup_confirm_ms"),
            "plan_ms": stage("plan_ms"),
            "journal_ms": stage("journal_ms"),
            "journal_batched_ms": stage("journal_batched_ms"),
            "fs_ops_ms": stage("fs_ops_ms"),
            "recovery_ms": stage("recovery_ms"),
        },
        "inventory_files_per_sec": top_median("inventory_files_per_sec"),
        "hash_latency_ms": runs[0]["hash_latency_ms"],
        "rss_mb": top_median("rss_mb"),
        "cpu_ms": top_median("cpu_ms"),
        "io_read_bytes": top_median("io_read_bytes"),
        "io_write_bytes": top_median("io_write_bytes"),
        "fixture_disk_mb": runs[0]["fixture_disk_mb"],
    })
}

fn run_child(size: usize) {
    let fixture = Fixture::new(&format!("bench-{size}"));
    let a = fixture.a();
    let b = fixture.b();
    std::fs::create_dir_all(b.join("out")).expect("destino do bench");

    let payload = |i: usize| -> Vec<u8> {
        let mut data = format!("bench-file-{i:08}-").into_bytes();
        data.extend(std::iter::repeat_n(b'x', 48));
        data
    };
    for i in 0..size {
        fixture.write(&a, &format!("src/{i:06}.bin"), &payload(i));
    }

    let mut stages = serde_json::Map::new();
    let root = RootHandle::open(&a).expect("raiz a");

    // 1) inventário de metadados
    let t = Instant::now();
    let report = scan_root(
        &root,
        &ScanOptions {
            max_entries: size + 100,
            ..Default::default()
        },
    )
    .expect("scan");
    stages.insert("inventory_ms".into(), json!(ms(t)));
    let files: Vec<_> = report
        .entries
        .iter()
        .filter(|e| e.kind == EntryKind::Regular)
        .collect();
    assert_eq!(files.len(), size);

    // 1b) pesquisa pura + ordenação sobre o inventário em memória
    let t = Instant::now();
    let filters = SearchFilters {
        name_contains: Some("0001".into()),
        extensions: vec!["bin".into()],
        ..Default::default()
    };
    let found = query::filter(&report.entries, &filters);
    let ordered = query::sorted(found, SortKey::Size, SortDirection::Descending);
    assert!(!ordered.is_empty());
    stages.insert("search_ms".into(), json!(ms(t)));

    // 1c) inventário de armazenamento (hardlinks contados uma vez)
    let t = Instant::now();
    let inv = query::inventory(&report.entries);
    assert_eq!(inv.regular_files, size as u64);
    stages.insert("inventory_report_ms".into(), json!(ms(t)));

    // 2) hash de conteúdo (por descritor) + latência por arquivo
    let t = Instant::now();
    let mut fingerprints: BTreeMap<Vec<u8>, FileFingerprint> = BTreeMap::new();
    let mut latencies = Vec::with_capacity(size);
    for entry in &files {
        let t1 = Instant::now();
        let resolved = resolve_parent(&root, &entry.rel).expect("resolver");
        let fp = identify_at(&resolved.parent, &resolved.name, true).expect("hash");
        fingerprints.insert(entry.rel.to_db_bytes(), fp);
        latencies.push(t1.elapsed().as_secs_f64() * 1000.0);
    }
    stages.insert("hash_ms".into(), json!(ms(t)));
    latencies.sort_by(|x, y| x.partial_cmp(y).unwrap());
    let pct = |p: f64| latencies[((latencies.len() as f64 - 1.0) * p).round() as usize];

    // 2b) candidatos por tamanho + confirmação usando os hashes já medidos
    let t = Instant::now();
    let candidates = size_candidates(&report.entries);
    stages.insert("dup_candidates_ms".into(), json!(ms(t)));
    let t = Instant::now();
    let dup = confirm_duplicates(
        &candidates,
        &MapHasher(&fingerprints),
        DuplicateOptions {
            max_files_hashed: size + 1,
            max_groups: candidates.len().max(1),
            ..Default::default()
        },
    );
    stages.insert("dup_confirm_ms".into(), json!(ms(t)));
    assert!(
        dup.groups.is_empty(),
        "o bench gera conteúdo único; nenhum grupo exato deveria existir"
    );

    // 3) planejamento puro (sonda em memória, sem I/O)
    let probe = MapProbe {
        entries: fingerprints
            .iter()
            .map(|(k, v)| {
                (
                    k.clone(),
                    ProbeResult::Regular {
                        fingerprint: v.clone(),
                    },
                )
            })
            .collect(),
    };
    let requests: Vec<PlanRequest> = (0..size)
        .map(|i| PlanRequest {
            kind: OperationKind::Move,
            src: ScopedPath {
                root: RootId(1),
                rel: RelPath::new(format!("src/{i:06}.bin")).unwrap(),
            },
            dst: ScopedPath {
                root: RootId(2),
                rel: RelPath::new(format!("out/{i:06}.bin")).unwrap(),
            },
        })
        .collect();
    let t = Instant::now();
    let plan = build_plan(&requests, &probe);
    stages.insert("plan_ms".into(), json!(ms(t)));
    assert!(
        plan.iter().all(|item| item.status.is_ok()),
        "plano com conflito inesperado"
    );

    // 4) journal puro (sem efeito no FS)
    let ops: Vec<NewOperation> = fingerprints
        .iter()
        .enumerate()
        .map(|(i, (key, fp))| NewOperation {
            kind: OperationKind::Move,
            src_root: a.clone(),
            src_rel: RelPath::from_db_bytes(key).unwrap(),
            dst_root: b.clone(),
            dst_rel: RelPath::new(format!("out/{i:06}.bin")).unwrap(),
            expected: ExpectedEffect {
                src: fp.clone(),
                dst_absent: true,
            },
        })
        .collect();
    let journal_path = fixture.root().join("bench-journal.db");
    let mut journal = Journal::open(&journal_path).expect("journal");
    if size <= 10_000 {
        let t = Instant::now();
        let sid = journal
            .create_session("move", "bench", &ops)
            .expect("sessão");
        while let Some(op) = journal.claim_next(&sid, "bench").expect("claim") {
            for state in [
                OperationState::Validated,
                OperationState::Prepared,
                OperationState::Executing,
                OperationState::Applied,
                OperationState::Verified,
                OperationState::Committed,
            ] {
                journal.transition(op.id, state).expect("transição");
            }
        }
        stages.insert("journal_ms".into(), json!(ms(t)));

        // J1: retenção/storage após checkpoint.
        let checkpoint = journal.checkpoint_truncate().expect("checkpoint");
        assert!(
            !checkpoint.busy,
            "bench não tem leitor concorrente; checkpoint não deveria estar bloqueado"
        );
        let (db_bytes, wal_bytes) = journal.storage_bytes().expect("storage");
        stages.insert("journal_db_mb".into(), json!(db_bytes as f64 / 1_048_576.0));
        stages.insert(
            "journal_wal_mb".into(),
            json!(wal_bytes as f64 / 1_048_576.0),
        );

        // J2: batching seguro dos estados pós-efeito (intenção continua durável
        // antes do efeito; APPLIED+VERIFIED+COMMITTED em uma transação).
        let t = Instant::now();
        let sid_batched = journal
            .create_session("move", "bench-batched", &ops)
            .expect("sessão J2");
        while let Some(op) = journal.claim_next(&sid_batched, "bench").expect("claim J2") {
            for state in [
                OperationState::Validated,
                OperationState::Prepared,
                OperationState::Executing,
            ] {
                journal.transition(op.id, state).expect("transição J2");
            }
            journal
                .transition_many(
                    op.id,
                    &[
                        OperationState::Applied,
                        OperationState::Verified,
                        OperationState::Committed,
                    ],
                )
                .expect("lote J2");
        }
        stages.insert("journal_batched_ms".into(), json!(ms(t)));

        // 5) operações de FS reais (rename + journal completo)
        let pairs: Vec<(RelPath, RelPath)> = files
            .iter()
            .enumerate()
            .map(|(i, e)| {
                (
                    e.rel.clone(),
                    RelPath::new(format!("out/{i:06}.bin")).unwrap(),
                )
            })
            .collect();
        let fs_session = plan_move(&mut journal, &a, &b, &pairs).expect("plano FS");
        let t = Instant::now();
        let exec = execute_session(&mut journal, &fs_session, "bench").expect("executar");
        stages.insert("fs_ops_ms".into(), json!(ms(t)));
        assert_eq!(exec.committed, size);

        // 6) recovery com sonda sintética (mede o caminho do journal)
        let recover_ops: Vec<NewOperation> = ops
            .iter()
            .take(1000.min(size))
            .enumerate()
            .map(|(i, op)| NewOperation {
                dst_rel: RelPath::new(format!("rec/{i:06}.bin")).unwrap(),
                ..op.clone()
            })
            .collect();
        let rid = journal
            .create_session("move", "recovery-bench", &recover_ops)
            .expect("sessão recovery");
        while let Some(op) = journal.claim_next(&rid, "bench").expect("claim") {
            for state in [
                OperationState::Validated,
                OperationState::Prepared,
                OperationState::Executing,
                OperationState::Applied,
            ] {
                journal.transition(op.id, state).expect("transição");
            }
        }
        let t = Instant::now();
        let actions = recover(&mut journal, &AbsentDstProbe).expect("recovery");
        stages.insert("recovery_ms".into(), json!(ms(t)));
        assert_eq!(actions.len(), recover_ops.len());
    } else {
        stages.insert("journal_ms".into(), serde_json::Value::Null);
        stages.insert("journal_batched_ms".into(), serde_json::Value::Null);
        stages.insert("fs_ops_ms".into(), serde_json::Value::Null);
        stages.insert("recovery_ms".into(), serde_json::Value::Null);
    }

    let disk = disk_usage(fixture.root());
    let stats = process_stats();
    let inventory_ms = stages
        .get("inventory_ms")
        .and_then(serde_json::Value::as_f64)
        .unwrap_or(0.0);
    let files_per_sec = if inventory_ms > 0.0 {
        size as f64 * 1000.0 / inventory_ms
    } else {
        0.0
    };
    let payload = json!({
        "files": size,
        "stages": stages,
        "inventory_files_per_sec": files_per_sec,
        "hash_latency_ms": {"p50": pct(0.50), "p95": pct(0.95), "p99": pct(0.99)},
        "rss_mb": stats.rss_mb,
        "cpu_ms": stats.cpu_ms,
        "io_read_bytes": stats.io_read,
        "io_write_bytes": stats.io_write,
        "fixture_disk_mb": (disk as f64) / (1024.0 * 1024.0),
    });
    println!("FP_BENCH_JSON {}", serde_json::to_string(&payload).unwrap());
}

fn ms(start: Instant) -> f64 {
    start.elapsed().as_secs_f64() * 1000.0
}

struct MapProbe {
    entries: BTreeMap<Vec<u8>, ProbeResult>,
}

struct MapHasher<'a>(&'a BTreeMap<Vec<u8>, FileFingerprint>);

impl ContentHasher for MapHasher<'_> {
    fn hash(&self, rel: &RelPath) -> Result<ContentHash, String> {
        self.0
            .get(&rel.to_db_bytes())
            .and_then(|fingerprint| fingerprint.content.clone())
            .ok_or_else(|| "hash ausente no mapa do bench".to_string())
    }
}

impl PathProbe for MapProbe {
    fn inspect(&self, path: &ScopedPath) -> ProbeResult {
        self.entries
            .get(&path.rel.to_db_bytes())
            .cloned()
            .unwrap_or(ProbeResult::Missing)
    }
}

struct AbsentDstProbe;

impl FsProbe for AbsentDstProbe {
    fn observe(&self, _root: &Path, _rel: &RelPath) -> Observation {
        // Sonda sintética: mede o custo do caminho de decisão do journal,
        // não o custo de I/O real (medido nos estágios de scan/hash).
        Observation::absent()
    }
}

struct ProcessStats {
    rss_mb: f64,
    cpu_ms: f64,
    io_read: u64,
    io_write: u64,
}

fn process_stats() -> ProcessStats {
    let status = std::fs::read_to_string("/proc/self/status").unwrap_or_default();
    let rss_kb = status
        .lines()
        .find(|l| l.starts_with("VmHWM:"))
        .and_then(|l| l.split_whitespace().nth(1))
        .and_then(|v| v.parse::<f64>().ok())
        .unwrap_or(0.0);
    let stat = std::fs::read_to_string("/proc/self/stat").unwrap_or_default();
    let fields: Vec<&str> = stat.split_whitespace().collect();
    let ticks = 100.0_f64; // USER_HZ padrão
    let cpu_ticks: f64 = fields.get(13).and_then(|v| v.parse().ok()).unwrap_or(0.0)
        + fields.get(14).and_then(|v| v.parse().ok()).unwrap_or(0.0);
    let io = std::fs::read_to_string("/proc/self/io").unwrap_or_default();
    let io_field = |name: &str| -> u64 {
        io.lines()
            .find(|l| l.starts_with(name))
            .and_then(|l| l.split_whitespace().nth(1))
            .and_then(|v| v.parse().ok())
            .unwrap_or(0)
    };
    ProcessStats {
        rss_mb: rss_kb / 1024.0,
        cpu_ms: cpu_ticks / ticks * 1000.0,
        io_read: io_field("read_bytes:"),
        io_write: io_field("write_bytes:"),
    }
}

fn disk_usage(path: &Path) -> u64 {
    let mut total = 0;
    let mut stack = vec![path.to_path_buf()];
    while let Some(dir) = stack.pop() {
        let Ok(entries) = std::fs::read_dir(&dir) else {
            continue;
        };
        for entry in entries.flatten() {
            let Ok(meta) = entry.metadata() else { continue };
            if meta.is_dir() {
                stack.push(entry.path());
            } else {
                use std::os::unix::fs::MetadataExt;
                total += meta.blocks() * 512;
            }
        }
    }
    total
}
