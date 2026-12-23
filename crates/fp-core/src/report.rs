//! Resumo e prévia textual de um plano. **Não executa nada**: transforma
//! `PlanItem`s já decididos pelo planejador em números e em um relatório para
//! leitura humana.

use std::collections::BTreeMap;
use std::fmt::Write as _;

use fp_domain::{OperationKind, PlanItem, PlanStatus, RiskLevel, ScopedPath};
use serde::{Deserialize, Serialize};

/// Números agregados de um plano. `blocked` inclui todo item não-`Ok`, mesmo os
/// que exigem apenas uma decisão humana.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlanSummary {
    pub total: usize,
    pub ok: usize,
    pub blocked: usize,
    pub requires_human: usize,
    pub by_status: BTreeMap<PlanStatus, usize>,
    pub by_risk: BTreeMap<RiskLevel, usize>,
    /// Soma dos tamanhos de origem dos itens aptos.
    pub source_bytes: u64,
    /// Espaço adicional estimado: cópias e movimentos entre raízes.
    pub required_space_bytes: u64,
    /// Itens aptos que receberam ordem de execução.
    pub executable_ordered: usize,
}

fn needs_new_space(kind: OperationKind, same_root: bool) -> bool {
    match kind {
        OperationKind::Copy => true,
        OperationKind::Move => !same_root,
        OperationKind::Rename | OperationKind::Undo => false,
    }
}

#[must_use]
pub fn summarize(items: &[PlanItem]) -> PlanSummary {
    let mut summary = PlanSummary {
        total: items.len(),
        ..PlanSummary::default()
    };
    for item in items {
        *summary.by_status.entry(item.status).or_insert(0) += 1;
        *summary.by_risk.entry(item.risk).or_insert(0) += 1;
        if item.status.is_ok() {
            summary.ok += 1;
            if item.exec_order.is_some() {
                summary.executable_ordered += 1;
            }
            if let Some(expected) = &item.expected_src {
                summary.source_bytes = summary.source_bytes.saturating_add(expected.identity.size);
                if needs_new_space(item.kind, item.src.root == item.dst.root) {
                    summary.required_space_bytes = summary
                        .required_space_bytes
                        .saturating_add(expected.identity.size);
                }
            }
        }
        if item.status.requires_human() {
            summary.requires_human += 1;
        }
    }
    summary.blocked = summary.total - summary.ok;
    summary
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct SpaceCheck {
    pub required_bytes: u64,
    pub free_bytes: u64,
    pub sufficient: bool,
    pub deficit_bytes: u64,
}

/// Compara o espaço estimado do plano com um valor de espaço livre **fornecido
/// pelo chamador**. Este crate não consulta o filesystem.
#[must_use]
pub fn check_space(items: &[PlanItem], free_bytes: u64) -> SpaceCheck {
    let required_bytes = summarize(items).required_space_bytes;
    SpaceCheck {
        required_bytes,
        free_bytes,
        sufficient: required_bytes <= free_bytes,
        deficit_bytes: required_bytes.saturating_sub(free_bytes),
    }
}

fn show_path(path: &ScopedPath) -> String {
    let text = path.rel.display_lossy();
    if std::str::from_utf8(&path.rel.to_db_bytes()).is_err() {
        format!("{text} (exibição lossy)")
    } else {
        text
    }
}

fn escape_cell(text: &str) -> String {
    text.replace('|', "\\|").replace(['\n', '\r'], " ")
}

fn human_bytes(bytes: u64) -> String {
    const KIB: u64 = 1024;
    const MIB: u64 = 1024 * KIB;
    const GIB: u64 = 1024 * MIB;
    if bytes >= GIB {
        format!("{:.2} GiB", bytes as f64 / GIB as f64)
    } else if bytes >= MIB {
        format!("{:.2} MiB", bytes as f64 / MIB as f64)
    } else if bytes >= KIB {
        format!("{:.2} KiB", bytes as f64 / KIB as f64)
    } else {
        format!("{bytes} B")
    }
}

/// Relatório Markdown de prévia. O cabeçalho afirma explicitamente que nada foi
/// alterado; cada linha explica o veredito do planejador.
#[must_use]
pub fn render_preview(items: &[PlanItem], src_label: &str, dst_label: &str) -> String {
    let summary = summarize(items);
    let mut out = String::new();
    let _ = writeln!(out, "### Prévia do plano");
    let _ = writeln!(out);
    let _ = writeln!(
        out,
        "**NENHUMA ALTERAÇÃO FOI FEITA.** Esta é uma simulação de leitura sobre `{src_label}` → `{dst_label}`."
    );
    let _ = writeln!(out);
    if items.is_empty() {
        let _ = writeln!(out, "_Plano vazio._");
        return out;
    }
    let _ = writeln!(
        out,
        "| # | Status | Operação | Origem | Destino | Risco | Explicação |"
    );
    let _ = writeln!(out, "|---|---|---|---|---|---|---|");
    for (index, item) in items.iter().enumerate() {
        let _ = writeln!(
            out,
            "| {} | `{:?}` | {:?} | {} | {} | {:?} | {} |",
            index + 1,
            item.status,
            item.kind,
            escape_cell(&show_path(&item.src)),
            escape_cell(&show_path(&item.dst)),
            item.risk,
            escape_cell(&item.explanation()),
        );
    }
    let _ = writeln!(out);
    let _ = writeln!(
        out,
        "**Resumo:** {} item(ns) · **{} apto(s)** · {} bloqueado(s) · {} exigem decisão humana.",
        summary.total, summary.ok, summary.blocked, summary.requires_human
    );
    let _ = writeln!(
        out,
        "Espaço adicional estimado: {} ({}). Itens de origem somam {}.",
        human_bytes(summary.required_space_bytes),
        summary.required_space_bytes,
        human_bytes(summary.source_bytes)
    );
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use fp_domain::{FileFingerprint, FileIdentity, RelPath, RootId};

    fn scoped(root: u64, rel: &str) -> ScopedPath {
        ScopedPath {
            root: RootId(root),
            rel: RelPath::new(rel).unwrap(),
        }
    }

    fn item(
        status: PlanStatus,
        kind: OperationKind,
        src_root: u64,
        dst_root: u64,
        size: u64,
        order: Option<u32>,
    ) -> PlanItem {
        PlanItem {
            kind,
            src: scoped(src_root, "origem.bin"),
            dst: scoped(dst_root, "destino.bin"),
            status,
            reasons: vec!["motivo".into()],
            risk: RiskLevel::Low,
            exec_order: order,
            expected_src: Some(FileFingerprint {
                identity: FileIdentity {
                    dev: 1,
                    ino: 1,
                    size,
                    mtime_ns: 0,
                    ctime_ns: 0,
                    mode: 0o100_644,
                    nlink: 1,
                },
                content: None,
            }),
        }
    }

    #[test]
    fn plano_vazio() {
        let summary = summarize(&[]);
        assert_eq!(summary, PlanSummary::default());
        let text = render_preview(&[], "A", "B");
        assert!(text.contains("NENHUMA ALTERAÇÃO"));
        assert!(text.contains("Plano vazio"));
    }

    #[test]
    fn contagem_por_status_e_risco() {
        let items = vec![
            item(PlanStatus::Ok, OperationKind::Move, 1, 1, 100, Some(0)),
            item(PlanStatus::Ok, OperationKind::Move, 1, 1, 200, Some(1)),
            item(
                PlanStatus::ConflictDestExists,
                OperationKind::Move,
                1,
                2,
                300,
                None,
            ),
            item(PlanStatus::Cycle, OperationKind::Move, 1, 2, 400, None),
        ];
        let summary = summarize(&items);
        assert_eq!(summary.total, 4);
        assert_eq!(summary.ok, 2);
        assert_eq!(summary.blocked, 2);
        assert_eq!(summary.requires_human, 2);
        assert_eq!(summary.source_bytes, 300);
        assert_eq!(summary.by_status[&PlanStatus::Ok], 2);
        assert_eq!(summary.executable_ordered, 2);
    }

    #[test]
    fn espaco_conta_copy_e_move_entre_raizes() {
        let items = vec![
            item(PlanStatus::Ok, OperationKind::Move, 1, 1, 100, Some(0)),
            item(PlanStatus::Ok, OperationKind::Move, 1, 2, 200, Some(1)),
            item(PlanStatus::Ok, OperationKind::Copy, 1, 1, 300, Some(2)),
            item(PlanStatus::Ok, OperationKind::Rename, 1, 1, 400, Some(3)),
            item(PlanStatus::Cycle, OperationKind::Move, 1, 2, 999, None),
        ];
        let summary = summarize(&items);
        assert_eq!(summary.required_space_bytes, 500);
        let check = check_space(&items, 500);
        assert!(check.sufficient);
        assert_eq!(check.deficit_bytes, 0);
        let check = check_space(&items, 499);
        assert!(!check.sufficient);
        assert_eq!(check.deficit_bytes, 1);
    }

    #[test]
    fn previa_marca_caminho_nao_utf8_sem_perder_linha() {
        let mut plan_item = item(PlanStatus::Ok, OperationKind::Move, 1, 1, 10, Some(0));
        plan_item.src.rel = RelPath::from_db_bytes(b"a\xff.txt").unwrap();
        let text = render_preview(&[plan_item], "A", "B");
        assert!(text.contains("exibição lossy"), "{text}");
        assert!(text.contains("1 apto"));
    }

    #[test]
    fn pipe_e_quebra_de_linha_nao_quebram_tabela() {
        let mut plan_item = item(PlanStatus::Ok, OperationKind::Move, 1, 1, 10, Some(0));
        plan_item.reasons = vec!["a | b\nc".into()];
        let text = render_preview(&[plan_item], "A", "B");
        let row = text
            .lines()
            .find(|line| line.starts_with("| 1 |"))
            .expect("linha");
        // 7 colunas ⇒ 6 separadores " | "; o pipe do conteúdo está escapado.
        assert_eq!(row.matches(" | ").count(), 6, "{row}");
        assert!(row.contains("a \\| b c"), "{row}");
        assert!(!row.contains('\n'));
    }

    #[test]
    fn previa_e_deterministica() {
        let items = vec![
            item(PlanStatus::Ok, OperationKind::Move, 1, 2, 10, Some(0)),
            item(PlanStatus::SelfMove, OperationKind::Move, 1, 1, 10, None),
        ];
        assert_eq!(
            render_preview(&items, "A", "B"),
            render_preview(&items, "A", "B")
        );
    }
}
