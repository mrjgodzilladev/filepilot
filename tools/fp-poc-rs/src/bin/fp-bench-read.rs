//! Mede estágios somente leitura em um diretório **já existente**, sem criar,
//! mover ou apagar nada. A criação das fixtures é responsabilidade do
//! orquestrador, que só pode usar diretórios descartáveis.
//!
//! Uso: fp-bench-read --dir <diretório> [--reps N] [--label nome] [--out f.json]

use std::path::{Path, PathBuf};
use std::time::Instant;

use fp_core::duplicates::size_candidates;
use fp_core::query::{self, SearchFilters, SortDirection, SortKey};
use fp_core::scanner::{ScanOptions, ScanSignal, scan_root, scan_root_controlled};
use fp_fs::RootHandle;
use fp_fs::identity::identify_at;
use fp_fs::resolve::resolve_parent;
use serde_json::json;

fn ms(start: Instant) -> f64 {
    start.elapsed().as_secs_f64() * 1000.0
}

fn flag(args: &[String], name: &str) -> Option<String> {
    args.windows(2)
        .find(|pair| pair[0] == name)
        .map(|pair| pair[1].clone())
}

fn percentile(mut values: Vec<f64>, p: f64) -> f64 {
    values.sort_by(|a, b| a.partial_cmp(b).unwrap());
    values[((values.len() as f64 - 1.0) * p).round() as usize]
}

fn median(mut values: Vec<f64>) -> f64 {
    values.sort_by(|a, b| a.partial_cmp(b).unwrap());
    values[values.len() / 2]
}

fn rss_mb() -> f64 {
    let status = std::fs::read_to_string("/proc/self/status").unwrap_or_default();
    status
        .lines()
        .find(|line| line.starts_with("VmRSS:"))
        .and_then(|line| line.split_whitespace().nth(1))
        .and_then(|value| value.parse::<f64>().ok())
        .map_or(0.0, |kb| kb / 1024.0)
}

/// Só diretórios descartáveis: temporários aprovados ou `target/` do projeto.
fn allowed(dir: &Path) -> bool {
    let canonical = dir.canonicalize().unwrap_or_else(|_| dir.to_path_buf());
    let cwd = std::env::current_dir().unwrap_or_default();
    canonical.starts_with("/tmp/opencode")
        || canonical.starts_with("/dev/shm")
        || canonical.starts_with(cwd.join("target"))
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let dir = PathBuf::from(flag(&args, "--dir").expect("--dir obrigatório"));
    let reps: usize = flag(&args, "--reps")
        .and_then(|value| value.parse().ok())
        .unwrap_or(3);
    let label = flag(&args, "--label").unwrap_or_else(|| "fixture".into());
    let out = flag(&args, "--out").map(PathBuf::from);

    assert!(
        allowed(&dir),
        "recusado: {} não é diretório descartável aprovado",
        dir.display()
    );
    let root = RootHandle::open(&dir).expect("abrir raiz");
    let options = ScanOptions {
        max_entries: 2_000_000,
        max_depth: 512,
        exclude_names: Vec::new(),
        ..Default::default()
    };

    let mut scans = Vec::new();
    let mut searches = Vec::new();
    let mut inventories = Vec::new();
    let mut candidates = Vec::new();
    let mut hash_runs = Vec::new();
    let mut latencies = Vec::new();
    let mut entries = 0;
    let mut errors = 0;
    let mut regular = 0;
    for _ in 0..reps {
        let t = Instant::now();
        let report = scan_root(&root, &options).expect("scan");
        scans.push(ms(t));
        entries = report.entries.len();
        errors = report.errors.len();
        regular = report
            .entries
            .iter()
            .filter(|entry| entry.identity.is_regular())
            .count();

        let filters = SearchFilters {
            name_contains: Some("0001".into()),
            ..Default::default()
        };
        let t = Instant::now();
        let found = query::filter(&report.entries, &filters);
        let _ = query::sorted(found, SortKey::Size, SortDirection::Descending);
        searches.push(ms(t));

        let t = Instant::now();
        let _ = query::inventory(&report.entries);
        inventories.push(ms(t));

        let t = Instant::now();
        let _ = size_candidates(&report.entries);
        candidates.push(ms(t));

        let t = Instant::now();
        for entry in report
            .entries
            .iter()
            .filter(|entry| entry.identity.is_regular())
        {
            let t1 = Instant::now();
            let resolved = resolve_parent(&root, &entry.rel).expect("resolver");
            let _ = identify_at(&resolved.parent, &resolved.name, true).expect("hash");
            latencies.push(t1.elapsed().as_secs_f64() * 1000.0);
        }
        hash_runs.push(ms(t));
    }

    let mut cancels = Vec::new();
    for _ in 0..5 {
        let t = Instant::now();
        let report = scan_root_controlled(&root, &options, &mut |progress| {
            if progress.visited >= 100 {
                ScanSignal::Cancel
            } else {
                ScanSignal::Continue
            }
        })
        .expect("scan cancelável");
        assert!(report.cancelled);
        cancels.push(ms(t));
    }

    let first = scans[0];
    let warm = if scans.len() > 1 {
        median(scans[1..].to_vec())
    } else {
        first
    };
    let payload = json!({
        "label": label,
        "reps": reps,
        "entries": entries,
        "regular_files": regular,
        "errors": errors,
        "scan_ms": {"first": first, "warm_median": warm, "min": scans.iter().cloned().fold(f64::MAX, f64::min), "max": scans.iter().cloned().fold(0.0, f64::max)},
        "search_ms": median(searches),
        "inventory_ms": median(inventories),
        "duplicate_candidates_ms": median(candidates),
        "hash_ms": median(hash_runs),
        "hash_latency_ms": {"p50": percentile(latencies.clone(), 0.50), "p95": percentile(latencies, 0.95)},
        "cancel_ms": {"median": median(cancels.clone()), "min": cancels.iter().cloned().fold(f64::MAX, f64::min), "max": cancels.iter().cloned().fold(0.0, f64::max)},
        "files_per_sec_warm": if warm > 0.0 { entries as f64 * 1000.0 / warm } else { 0.0 },
        "rss_mb": rss_mb(),
    });
    println!("FP_READ_JSON {}", serde_json::to_string(&payload).unwrap());
    if let Some(path) = out {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).ok();
        }
        std::fs::write(&path, serde_json::to_string_pretty(&payload).unwrap()).expect("escrever");
    }
}
