//! CLI do harness experimental M0.

use std::path::Path;

use fp_journal::{Journal, recover_with_limit};
use fp_poc_rs::{RealProbe, execute_session};

fn flag(args: &[String], name: &str) -> Option<String> {
    args.windows(2)
        .find(|pair| pair[0] == name)
        .map(|pair| pair[1].clone())
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let code = match args.first().map(String::as_str) {
        Some("worker") => worker(&args[1..]),
        Some("recover") => recover(&args[1..]),
        Some("release-claim") => release_claim(&args[1..]),
        _ => {
            eprintln!("uso: fp-poc-rs worker --db <journal.db> --session <id> [--worker <nome>]");
            eprintln!(
                "      fp-poc-rs recover --db <journal.db> [--max-decisions N] [--exit-after]"
            );
            eprintln!(
                "      fp-poc-rs release-claim --db <journal.db> --op <id> --worker <nome> --confirm"
            );
            2
        }
    };
    std::process::exit(code);
}

fn worker(args: &[String]) -> i32 {
    let db = flag(args, "--db").expect("--db obrigatório");
    let session = flag(args, "--session").expect("--session obrigatório");
    let worker_name = flag(args, "--worker").unwrap_or_else(|| "worker".into());
    let mut journal = Journal::open(Path::new(&db)).expect("abrir journal");
    match execute_session(&mut journal, &session, &worker_name) {
        Ok(report) => {
            println!(
                "{}",
                serde_json::json!({
                    "committed": report.committed,
                    "failed": report.failed,
                    "errors": report.errors,
                })
            );
            0
        }
        Err(err) => {
            eprintln!("worker falhou: {err}");
            1
        }
    }
}

fn recover(args: &[String]) -> i32 {
    let db = flag(args, "--db").expect("--db obrigatório");
    let max: usize = flag(args, "--max-decisions")
        .and_then(|value| value.parse().ok())
        .unwrap_or(usize::MAX);
    let exit_after = args.iter().any(|arg| arg == "--exit-after");
    let mut journal = Journal::open(Path::new(&db)).expect("abrir journal");
    match recover_with_limit(&mut journal, &RealProbe, max) {
        Ok(actions) => {
            for action in &actions {
                println!(
                    "op {}: {:?} -> {:?} ({})",
                    action.op_id, action.from, action.to, action.rationale
                );
            }
            let orphans = journal.orphan_claims().unwrap_or_default();
            if !orphans.is_empty() {
                println!(
                    "claims órfãos (PLANNED com worker, NÃO liberados automaticamente): {}",
                    orphans.len()
                );
                for op in &orphans {
                    println!("  op {} worker {:?}", op.id, op.worker);
                }
                println!(
                    "liberação explícita: fp-poc-rs release-claim --db <db> --op <id> --worker <nome> --confirm"
                );
            }
            if exit_after {
                eprintln!(
                    "saída simulada após {} decisão(ões) de recuperação",
                    actions.len()
                );
                return 42;
            }
            0
        }
        Err(err) => {
            eprintln!("recuperação falhou: {err}");
            1
        }
    }
}

fn release_claim(args: &[String]) -> i32 {
    let db = flag(args, "--db").expect("--db obrigatório");
    let op: i64 = flag(args, "--op")
        .and_then(|value| value.parse().ok())
        .expect("--op obrigatório");
    let worker = flag(args, "--worker").expect("--worker obrigatório");
    if !args.iter().any(|arg| arg == "--confirm") {
        eprintln!("recusado: liberar claim exige --confirm (nenhum timeout decide abandono)");
        return 2;
    }
    let mut journal = Journal::open(Path::new(&db)).expect("abrir journal");
    match journal.release_claim(op, &worker) {
        Ok(true) => {
            println!("claim da op {op} do worker {worker:?} liberado");
            0
        }
        Ok(false) => {
            eprintln!("nada alterado: op {op} não está PLANNED com worker {worker:?}");
            1
        }
        Err(err) => {
            eprintln!("falha ao liberar claim: {err}");
            1
        }
    }
}
