use serde::{Deserialize, Serialize};

use crate::error::DomainError;
use crate::path::RelPath;

/// Tipo real do objeto no filesystem, nunca inferido apenas pela extensão.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EntryKind {
    Regular,
    Directory,
    Symlink,
    Fifo,
    Socket,
    Device,
    Other,
}

/// Condição declarativa. Regras são **dados**: nenhuma condição executa código.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Condition {
    NameGlob { pattern: String },
    Extension { ext: String },
    MinSize { bytes: u64 },
    MaxSize { bytes: u64 },
    OlderThanDays { days: u64 },
    Kind { kind: EntryKind },
    IncompleteDownload,
}

/// Ação declarativa. `dest_dir` é relativo à raiz autorizada do workspace.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Action {
    Move { dest_dir: RelPath },
    Copy { dest_dir: RelPath },
    Rename { prefix: String, suffix: String },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Rule {
    pub id: String,
    pub name: String,
    pub enabled: bool,
    /// Maior vence. Empate com ações diferentes é conflito, não desempate oculto.
    pub priority: i32,
    pub conditions: Vec<Condition>,
    pub action: Action,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RuleSet {
    pub version: u32,
    pub rules: Vec<Rule>,
}

/// Visão mínima de um arquivo para avaliação de regras, sem I/O.
#[derive(Debug, Clone)]
pub struct EntryView<'a> {
    pub name: &'a str,
    pub size: u64,
    pub age_days: u64,
    pub kind: EntryKind,
    pub incomplete_download: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DecisionStatus {
    Ok,
    NoMatch,
    Conflict,
}

#[derive(Debug, Clone)]
pub struct Decision {
    pub status: DecisionStatus,
    pub winner: Option<String>,
    pub matched: Vec<String>,
    pub action: Option<Action>,
    pub explanation: String,
}

impl Condition {
    #[must_use]
    pub fn matches(&self, entry: &EntryView<'_>) -> bool {
        match self {
            Self::NameGlob { pattern } => glob_matches(pattern, entry.name),
            Self::Extension { ext } => entry
                .name
                .rsplit_once('.')
                .is_some_and(|(_, e)| e.eq_ignore_ascii_case(ext.trim_start_matches('.'))),
            Self::MinSize { bytes } => entry.size >= *bytes,
            Self::MaxSize { bytes } => entry.size <= *bytes,
            Self::OlderThanDays { days } => entry.age_days >= *days,
            Self::Kind { kind } => entry.kind == *kind,
            Self::IncompleteDownload => entry.incomplete_download,
        }
    }
}

/// Glob mínimo e determinístico: `*` e `?`, sem classes nem recursão.
#[must_use]
pub fn glob_matches(pattern: &str, name: &str) -> bool {
    let p: Vec<char> = pattern.chars().collect();
    let n: Vec<char> = name.chars().collect();
    let (mut pi, mut ni) = (0usize, 0usize);
    let (mut star, mut mark) = (None::<usize>, 0usize);
    while ni < n.len() {
        if pi < p.len() && (p[pi] == '?' || p[pi] == n[ni]) {
            pi += 1;
            ni += 1;
        } else if pi < p.len() && p[pi] == '*' {
            star = Some(pi);
            mark = ni;
            pi += 1;
        } else if let Some(s) = star {
            pi = s + 1;
            mark += 1;
            ni = mark;
        } else {
            return false;
        }
    }
    while pi < p.len() && p[pi] == '*' {
        pi += 1;
    }
    pi == p.len()
}

impl RuleSet {
    pub fn validate(&self) -> Result<(), DomainError> {
        if self.rules.len() > 1000 {
            return Err(DomainError::InvalidRule("máximo de 1000 regras".into()));
        }
        let mut ids = std::collections::BTreeSet::new();
        for rule in &self.rules {
            if rule.id.trim().is_empty() || rule.name.trim().is_empty() {
                return Err(DomainError::InvalidRule(
                    "id e nome são obrigatórios".into(),
                ));
            }
            if !ids.insert(rule.id.clone()) {
                return Err(DomainError::InvalidRule(format!(
                    "id duplicado: {}",
                    rule.id
                )));
            }
            if rule.conditions.is_empty() {
                return Err(DomainError::InvalidRule(format!(
                    "regra sem condições: {}",
                    rule.id
                )));
            }
            if let Action::Rename { prefix, suffix } = &rule.action
                && prefix.is_empty()
                && suffix.is_empty()
            {
                return Err(DomainError::InvalidRule(format!(
                    "rename sem efeito: {}",
                    rule.id
                )));
            }
        }
        Ok(())
    }

    /// Avalia todas as regras habilitadas. Determinístico e sem I/O.
    #[must_use]
    pub fn evaluate(&self, entry: &EntryView<'_>) -> Decision {
        let mut matched: Vec<&Rule> = self
            .rules
            .iter()
            .filter(|r| r.enabled && r.conditions.iter().all(|c| c.matches(entry)))
            .collect();
        if matched.is_empty() {
            return Decision {
                status: DecisionStatus::NoMatch,
                winner: None,
                matched: vec![],
                action: None,
                explanation: "nenhuma regra casou".into(),
            };
        }
        matched.sort_by(|a, b| b.priority.cmp(&a.priority).then_with(|| a.id.cmp(&b.id)));
        let top = matched[0];
        let tied: Vec<&&Rule> = matched
            .iter()
            .filter(|r| r.priority == top.priority && r.action != top.action)
            .collect();
        if !tied.is_empty() {
            return Decision {
                status: DecisionStatus::Conflict,
                winner: None,
                matched: matched.iter().map(|r| r.id.clone()).collect(),
                action: None,
                explanation: format!(
                    "regras de mesma prioridade ({}) apontam para ações diferentes: {}",
                    top.priority,
                    matched
                        .iter()
                        .filter(|r| r.priority == top.priority)
                        .map(|r| r.id.as_str())
                        .collect::<Vec<_>>()
                        .join(", ")
                ),
            };
        }
        Decision {
            status: DecisionStatus::Ok,
            winner: Some(top.id.clone()),
            matched: matched.iter().map(|r| r.id.clone()).collect(),
            action: Some(top.action.clone()),
            explanation: format!(
                "regra '{}' (prioridade {}) venceu entre {} candidata(s)",
                top.name,
                top.priority,
                matched.len()
            ),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(name: &str) -> EntryView<'_> {
        EntryView {
            name,
            size: 100,
            age_days: 3,
            kind: EntryKind::Regular,
            incomplete_download: false,
        }
    }

    fn rule(id: &str, priority: i32, action: Action) -> Rule {
        Rule {
            id: id.into(),
            name: id.into(),
            enabled: true,
            priority,
            conditions: vec![Condition::Extension { ext: "pdf".into() }],
            action,
        }
    }

    #[test]
    fn prioridade_maior_vence() {
        let rs = RuleSet {
            version: 1,
            rules: vec![
                rule(
                    "docs",
                    10,
                    Action::Move {
                        dest_dir: RelPath::new("docs").unwrap(),
                    },
                ),
                rule(
                    "fin",
                    20,
                    Action::Move {
                        dest_dir: RelPath::new("fin").unwrap(),
                    },
                ),
            ],
        };
        let d = rs.evaluate(&entry("a.pdf"));
        assert_eq!(d.status, DecisionStatus::Ok);
        assert_eq!(d.winner.as_deref(), Some("fin"));
    }

    #[test]
    fn empate_com_acoes_diferentes_e_conflito() {
        let rs = RuleSet {
            version: 1,
            rules: vec![
                rule(
                    "a",
                    10,
                    Action::Move {
                        dest_dir: RelPath::new("x").unwrap(),
                    },
                ),
                rule(
                    "b",
                    10,
                    Action::Move {
                        dest_dir: RelPath::new("y").unwrap(),
                    },
                ),
            ],
        };
        assert_eq!(
            rs.evaluate(&entry("a.pdf")).status,
            DecisionStatus::Conflict
        );
    }

    #[test]
    fn regra_desabilitada_e_ignorada() {
        let mut r = rule(
            "a",
            10,
            Action::Move {
                dest_dir: RelPath::new("x").unwrap(),
            },
        );
        r.enabled = false;
        let rs = RuleSet {
            version: 1,
            rules: vec![r],
        };
        assert_eq!(rs.evaluate(&entry("a.pdf")).status, DecisionStatus::NoMatch);
    }

    #[test]
    fn glob_minimo() {
        assert!(glob_matches("*.pdf", "a.pdf"));
        assert!(glob_matches("invoice-??.pdf", "invoice-01.pdf"));
        assert!(!glob_matches("*.pdf", "a.txt"));
    }

    #[test]
    fn validacao_rejeita_id_duplicado() {
        let rs = RuleSet {
            version: 1,
            rules: vec![
                rule(
                    "a",
                    10,
                    Action::Move {
                        dest_dir: RelPath::new("x").unwrap(),
                    },
                ),
                rule(
                    "a",
                    20,
                    Action::Move {
                        dest_dir: RelPath::new("y").unwrap(),
                    },
                ),
            ],
        };
        assert!(rs.validate().is_err());
    }
}
