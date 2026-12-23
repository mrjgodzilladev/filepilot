//! Benchmark somente leitura de formas de árvore e cancelamento.
//!
//! Uso: fp-bench-shapes [--files 10000] [--reps 3] [--out arquivo.json]
//!
//! Todas as fixtures são descartáveis sob `/tmp/opencode` (tmpfs). Orçamento:
//! no máximo ~400 MiB por forma, uma forma por vez, sem tocar em dados reais.
//! Os números de tmpfs não representam SSD/HDD.

use std::path::PathBuf;
use std::time::Instant;

use fp_core::duplicates::size_candidates;
use fp_core::query::{self, SearchFilters, SortDirection, SortKey};
use fp_core::scanner::{ScanOptions, ScanSignal, scan_root, scan_root_controlled};
use fp_fs::RootHandle;
use fp_poc_rs::Fixture;
use serde_json::json;

fn ms(start: Instant) -> f64 {
    start.elapsed().as_secs_f64() * 1000.0
}

fn median(mut values: Vec<f64>) -> f64 {
    values.sort_by(|a, b| a.partial_cmp(b).unwrap());
    values[values.len() / 2]
}

fn min(mut values: Vec<f64>) -> f64 {
    values.sort_by(|a, b| a.partial_cmp(b).unwrap());
    values[0]
}

fn max(mut values: Vec<f64>) -> f64 {
    values.sort_by(|a, b| a.partial_cmp(b).unwrap());
    values[values.len() - 1]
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

fn payload(seed: usize, size: usize) -> Vec<u8> {
    let mut data = format!("fp-shape-{seed:06}-").into_bytes();
    while data.len() < size {
        data.extend_from_slice(b"0123456789abcdef");
    }
    data.truncate(size);
    data
}

/// Cria a forma pedida. Devolve diretórios que precisam de permissão restaurada.
fn build(shape: &str, fixture: &Fixture, files: usize) -> Vec<PathBuf> {
    let a = fixture.a();
    let mut restore = Vec::new();
    match shape {
        "flat" => {
            let per_dir = 100;
            for dir in 0..files.div_ceil(per_dir) {
                for i in 0..per_dir {
                    fixture.write(
                        &a,
                        &format!("d{dir:04}/f{i:04}.bin"),
                        &payload(dir * per_dir + i, 64),
                    );
                }
            }
        }
        "wide" => {
            for i in 0..files {
                fixture.write(&a, &format!("f{i:06}.bin"), &payload(i, 64));
            }
        }
        "deep" => {
            let levels = 200;
            let per_level = files.div_ceil(levels);
            let mut rel = PathBuf::new();
            for level in 0..levels {
                rel.push(format!("n{level:03}"));
                for i in 0..per_level {
                    fixture.write(
                        &a,
                        &rel.join(format!("f{i:03}.bin")).to_string_lossy(),
                        &payload(level * per_level + i, 64),
                    );
                }
            }
        }
        "dups" => {
            let group = 4;
            for g in 0..files / group {
                let data = payload(g, 1024);
                for member in 0..group {
                    fixture.write(&a, &format!("g{g:05}/c{member}.bin"), &data);
                }
            }
        }
        "hardlinks" => {
            std::fs::create_dir_all(a.join("link")).expect("dir link");
            for i in 0..files / 2 {
                let original = fixture.write(&a, &format!("origem/o{i:05}.bin"), &payload(i, 256));
                std::fs::hard_link(&original, a.join(format!("link/l{i:05}.bin")))
                    .expect("hardlink");
            }
        }
        "mixed" => {
            let sizes = [0_usize, 10, 1024, 10 * 1024, 64 * 1024];
            for i in 0..files {
                fixture.write(
                    &a,
                    &format!("m{:03}/f{i:06}.bin", i % 100),
                    &payload(i, sizes[i % sizes.len()]),
                );
            }
        }
        "restricted" => {
            for dir in 0..100 {
                for i in 0..10 {
                    fixture.write(
                        &a,
                        &format!("bloq{dir:03}/f{i}.bin"),
                        &payload(dir * 10 + i, 64),
                    );
                }
                let path = a.join(format!("bloq{dir:03}"));
                use std::os::unix::fs::PermissionsExt;
                std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o000))
                    .expect("chmod");
                restore.push(path);
            }
        }
        other => panic!("forma desconhecida: {other}"),
    }
    restore
}

fn flag(args: &[String], name: &str) -> Option<String> {
    args.windows(2)
        .find(|pair| pair[0] == name)
        .map(|pair| pair[1].clone())
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let files: usize = flag(&args, "--files")
        .and_then(|v| v.parse().ok())
        .unwrap_or(10_000);
    let reps: usize = flag(&args, "--reps")
        .and_then(|v| v.parse().ok())
        .unwrap_or(3);
    let out = flag(&args, "--out").map(PathBuf::from);
    let shapes = [
        "flat",
        "wide",
        "deep",
        "dups",
        "hardlinks",
        "mixed",
        "restricted",
    ];

    println!(
        "| forma | entradas | erros | scan ms (med/min/max) | pesquisa ms | inventário ms | dup cand ms | cancel ms | RSS MB |"
    );
    println!("|---|---:|---:|---|---:|---:|---:|---:|---:|");
    let mut runs = Vec::new();
    for shape in shapes {
        let fixture = Fixture::new(&format!("shapes-{shape}"));
        let restore = build(shape, &fixture, files);
        let root = RootHandle::open(&fixture.a()).expect("raiz");
        let options = ScanOptions {
            max_entries: files + 1_000,
            max_depth: 300,
            ..Default::default()
        };
        let mut scans = Vec::new();
        let mut searches = Vec::new();
        let mut inventories = Vec::new();
        let mut candidates = Vec::new();
        let mut entries = 0;
        let mut errors = 0;
        let mut truncated = false;
        for _ in 0..reps {
            let t = Instant::now();
            let report = scan_root(&root, &options).expect("scan");
            scans.push(ms(t));
            entries = report.entries.len();
            errors = report.errors.len();
            truncated = report.truncated;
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
            assert!(report.cancelled, "cancelamento não observado");
            cancels.push(ms(t));
        }
        let row = json!({
            "shape": shape,
            "entries": entries,
            "errors": errors,
            "truncated": truncated,
            "scan_ms": {"median": median(scans.clone()), "min": min(scans.clone()), "max": max(scans)},
            "search_ms": median(searches),
            "inventory_ms": median(inventories),
            "duplicate_candidates_ms": median(candidates),
            "cancel_ms": {"median": median(cancels.clone()), "min": min(cancels.clone()), "max": max(cancels)},
            "rss_mb": rss_mb(),
        });
        println!(
            "| {shape} | {entries} | {errors} | {:.1} / {:.1} / {:.1} | {:.1} | {:.1} | {:.1} | {:.1} | {:.1} |",
            row["scan_ms"]["median"].as_f64().unwrap(),
            row["scan_ms"]["min"].as_f64().unwrap(),
            row["scan_ms"]["max"].as_f64().unwrap(),
            row["search_ms"].as_f64().unwrap(),
            row["inventory_ms"].as_f64().unwrap(),
            row["duplicate_candidates_ms"].as_f64().unwrap(),
            row["cancel_ms"]["median"].as_f64().unwrap(),
            row["rss_mb"].as_f64().unwrap(),
        );
        runs.push(row);
        for path in restore {
            use std::os::unix::fs::PermissionsExt;
            let _ = std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755));
        }
        drop(fixture);
    }
    if let Some(path) = out {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).ok();
        }
        std::fs::write(
            &path,
            serde_json::to_string_pretty(&json!({
                "environment": {
                    "kernel": std::fs::read_to_string("/proc/sys/kernel/osrelease").unwrap_or_default().trim(),
                    "cpus": std::thread::available_parallelism().map(|n| n.get()).unwrap_or(0),
                    "fixture_fs": "tmpfs (/tmp/opencode)",
                    "files_requested": files,
                    "reps": reps,
                },
                "runs": runs,
            }))
            .unwrap(),
        )
        .expect("escrever JSON");
        println!("\nJSON: {}", path.display());
    }
}
