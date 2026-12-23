//! Detecção **conservadora** de possíveis duplicatas: primeiro por tamanho,
//! depois por hash de conteúdo quando o chamador fornece um hasher.
//!
//! Invariantes:
//! - nenhuma função aqui apaga, move ou escreve arquivos;
//! - dois nomes do mesmo inode são hardlinks do mesmo objeto, não cópias;
//! - um grupo só é `ExactContent` com hashes iguais calculados para todos os
//!   membros; qualquer erro ou limite rebaixa o grupo para `SameSizeOnly`;
//! - `potential_reclaim_bytes` só conta grupos exatos e é uma estimativa
//!   ("se todas as cópias menos uma fossem removidas"), nunca uma ordem.

use std::collections::BTreeMap;

use fp_domain::{ContentHash, RelPath};
use serde::{Deserialize, Serialize};

use crate::scanner::ScannedEntry;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DuplicateConfidence {
    /// Conteúdo idêntico confirmado por hash para todos os membros.
    ExactContent,
    /// Apenas o tamanho coincide; não houve confirmação completa.
    SameSizeOnly,
}

/// Fornece o hash de conteúdo de um caminho relativo. A implementação real
/// fica fora deste crate (por exemplo, ancorada em um descritor de raiz).
pub trait ContentHasher {
    fn hash(&self, rel: &RelPath) -> Result<ContentHash, String>;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DuplicateOptions {
    /// Máximo de grupos de mesmo tamanho processados.
    pub max_groups: usize,
    /// Máximo de arquivos efetivamente hasheados por chamada.
    pub max_files_hashed: usize,
    /// Arquivos maiores que isto não são hasheados (apenas tamanho é reportado).
    pub max_file_bytes: u64,
}

impl Default for DuplicateOptions {
    fn default() -> Self {
        Self {
            max_groups: 10_000,
            max_files_hashed: 10_000,
            max_file_bytes: 2 * 1024 * 1024 * 1024,
        }
    }
}

/// Nomes de mesmo tamanho, já colapsados por inode.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DuplicateCandidateGroup {
    pub size: u64,
    pub paths: Vec<RelPath>,
    /// Nomes do mesmo objeto que foram colapsados em um representante.
    pub same_object_collapsed: usize,
}

/// Chave de objeto no índice: (dispositivo, inode).
type ObjectKey = (u64, u64);
/// tamanho → objeto → (nome representante, nomes extras do mesmo objeto)
type SizeIndex = BTreeMap<u64, BTreeMap<ObjectKey, (RelPath, usize)>>;

/// Candidatos por tamanho entre arquivos regulares.
///
/// Hardlinks do mesmo inode aparecem uma única vez por grupo: são o mesmo
/// conteúdo por definição, mas não são cópias independentes.
#[must_use]
pub fn size_candidates(entries: &[ScannedEntry]) -> Vec<DuplicateCandidateGroup> {
    let mut by_size: SizeIndex = BTreeMap::new();
    for entry in entries {
        if !entry.identity.is_regular() {
            continue;
        }
        let slot = by_size
            .entry(entry.identity.size)
            .or_default()
            .entry((entry.identity.dev, entry.identity.ino))
            .or_insert_with(|| (entry.rel.clone(), 0));
        // O primeiro nome é o representante; os demais são colapsados.
        if slot.0 != entry.rel {
            slot.1 += 1;
        }
    }
    by_size
        .into_iter()
        .filter_map(|(size, objects)| {
            if objects.len() < 2 {
                return None;
            }
            let collapsed = objects.values().map(|(_, extra)| extra).sum();
            Some(DuplicateCandidateGroup {
                size,
                paths: objects.into_values().map(|(path, _)| path).collect(),
                same_object_collapsed: collapsed,
            })
        })
        .collect()
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DuplicateGroup {
    pub size: u64,
    pub confidence: DuplicateConfidence,
    pub content: Option<ContentHash>,
    pub paths: Vec<RelPath>,
    pub reasons: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HashError {
    pub path: RelPath,
    pub detail: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct DuplicateReport {
    pub candidate_groups: usize,
    pub groups: Vec<DuplicateGroup>,
    pub hashed_files: usize,
    pub errors: Vec<HashError>,
    pub potential_reclaim_bytes: u64,
    pub truncated: bool,
    pub skipped_hardlinks: usize,
    pub skipped_over_limit: usize,
}

/// Confirma (ou não) os candidatos com hashes de conteúdo.
///
/// O hasher é chamado no máximo `max_files_hashed` vezes e nunca para arquivos
/// acima de `max_file_bytes`. Grupos não confirmados permanecem explícitos como
/// `SameSizeOnly`; nada é descartado em silêncio.
#[must_use]
pub fn confirm_duplicates(
    candidates: &[DuplicateCandidateGroup],
    hasher: &dyn ContentHasher,
    options: DuplicateOptions,
) -> DuplicateReport {
    let mut report = DuplicateReport {
        candidate_groups: candidates.len().min(options.max_groups),
        skipped_hardlinks: candidates.iter().map(|c| c.same_object_collapsed).sum(),
        ..DuplicateReport::default()
    };
    if candidates.len() > options.max_groups {
        report.truncated = true;
    }

    for candidate in candidates.iter().take(options.max_groups) {
        if candidate.size > options.max_file_bytes {
            report.skipped_over_limit += candidate.paths.len();
            report.groups.push(DuplicateGroup {
                size: candidate.size,
                confidence: DuplicateConfidence::SameSizeOnly,
                content: None,
                paths: candidate.paths.clone(),
                reasons: vec![format!(
                    "tamanho {} excede o limite de hash de {} bytes",
                    candidate.size, options.max_file_bytes
                )],
            });
            continue;
        }
        if report.hashed_files + candidate.paths.len() > options.max_files_hashed {
            report.truncated = true;
            report.skipped_over_limit += candidate.paths.len();
            report.groups.push(DuplicateGroup {
                size: candidate.size,
                confidence: DuplicateConfidence::SameSizeOnly,
                content: None,
                paths: candidate.paths.clone(),
                reasons: vec!["limite de arquivos hasheados atingido".into()],
            });
            continue;
        }

        let mut by_hash: BTreeMap<String, (ContentHash, Vec<RelPath>)> = BTreeMap::new();
        let mut unhashed: Vec<RelPath> = Vec::new();
        for path in &candidate.paths {
            match hasher.hash(path) {
                Ok(hash) => {
                    report.hashed_files += 1;
                    by_hash
                        .entry(hash.hex.clone())
                        .or_insert_with(|| (hash, Vec::new()))
                        .1
                        .push(path.clone());
                }
                Err(detail) => {
                    report.errors.push(HashError {
                        path: path.clone(),
                        detail,
                    });
                    unhashed.push(path.clone());
                }
            }
        }

        for (_, (hash, paths)) in by_hash {
            if paths.len() >= 2 {
                report.potential_reclaim_bytes = report
                    .potential_reclaim_bytes
                    .saturating_add(candidate.size.saturating_mul(paths.len() as u64 - 1));
                report.groups.push(DuplicateGroup {
                    size: candidate.size,
                    confidence: DuplicateConfidence::ExactContent,
                    content: Some(hash),
                    paths,
                    reasons: vec!["hash de conteúdo idêntico".into()],
                });
            }
        }
        if !unhashed.is_empty() {
            report.groups.push(DuplicateGroup {
                size: candidate.size,
                confidence: DuplicateConfidence::SameSizeOnly,
                content: None,
                paths: unhashed,
                reasons: vec!["hash indisponível para parte do grupo".into()],
            });
        }
    }
    report
}

#[cfg(test)]
mod tests {
    use super::*;
    use fp_domain::{EntryKind, FileIdentity};
    use std::cell::RefCell;

    fn entry(rel: &str, ino: u64, size: u64) -> ScannedEntry {
        ScannedEntry {
            rel: RelPath::new(rel).unwrap(),
            kind: EntryKind::Regular,
            identity: FileIdentity {
                dev: 1,
                ino,
                size,
                mtime_ns: 0,
                ctime_ns: 0,
                mode: 0o100_644,
                nlink: 1,
            },
        }
    }

    struct FakeHasher {
        map: BTreeMap<Vec<u8>, Result<String, String>>,
        calls: RefCell<usize>,
    }

    impl FakeHasher {
        fn new(entries: &[(&str, Result<&str, &str>)]) -> Self {
            Self {
                map: entries
                    .iter()
                    .map(|(path, result)| {
                        (
                            path.as_bytes().to_vec(),
                            result
                                .as_ref()
                                .map(|h| (*h).to_string())
                                .map_err(|e| (*e).to_string()),
                        )
                    })
                    .collect(),
                calls: RefCell::new(0),
            }
        }
    }

    impl ContentHasher for FakeHasher {
        fn hash(&self, rel: &RelPath) -> Result<ContentHash, String> {
            *self.calls.borrow_mut() += 1;
            match self.map.get(&rel.to_db_bytes()) {
                Some(Ok(hex)) => Ok(ContentHash::blake3(hex.clone(), 10)),
                Some(Err(detail)) => Err(detail.clone()),
                None => Err("sem hash no fake".into()),
            }
        }
    }

    #[test]
    fn grupos_por_tamanho_e_hardlink_colapsado() {
        let mut b = entry("b", 2, 100);
        b.identity.dev = 1;
        let entries = vec![entry("a", 1, 100), entry("a2", 1, 100), b, entry("c", 3, 7)];
        let groups = size_candidates(&entries);
        assert_eq!(groups.len(), 1);
        assert_eq!(groups[0].paths.len(), 2);
        assert_eq!(groups[0].same_object_collapsed, 1);
    }

    #[test]
    fn confirma_conteudo_identico() {
        let entries = vec![entry("a", 1, 10), entry("b", 2, 10), entry("c", 3, 10)];
        let candidates = size_candidates(&entries);
        let hasher = FakeHasher::new(&[("a", Ok("h1")), ("b", Ok("h1")), ("c", Ok("h2"))]);
        let report = confirm_duplicates(&candidates, &hasher, DuplicateOptions::default());
        assert_eq!(report.groups.len(), 1);
        assert_eq!(
            report.groups[0].confidence,
            DuplicateConfidence::ExactContent
        );
        assert_eq!(report.groups[0].paths.len(), 2);
        assert_eq!(report.potential_reclaim_bytes, 10);
    }

    #[test]
    fn erro_de_hash_rebaixa_para_tamanho_apenas() {
        let entries = vec![entry("a", 1, 10), entry("b", 2, 10)];
        let candidates = size_candidates(&entries);
        let hasher = FakeHasher::new(&[("a", Ok("h1")), ("b", Err("EACCES"))]);
        let report = confirm_duplicates(&candidates, &hasher, DuplicateOptions::default());
        assert_eq!(report.errors.len(), 1);
        assert!(
            report
                .groups
                .iter()
                .all(|g| g.confidence == DuplicateConfidence::SameSizeOnly)
        );
        assert_eq!(report.potential_reclaim_bytes, 0);
    }

    #[test]
    fn limite_de_hashing_nao_confirma() {
        let entries = vec![entry("a", 1, 10), entry("b", 2, 10)];
        let candidates = size_candidates(&entries);
        let hasher = FakeHasher::new(&[("a", Ok("h1")), ("b", Ok("h1"))]);
        let report = confirm_duplicates(
            &candidates,
            &hasher,
            DuplicateOptions {
                max_files_hashed: 1,
                ..Default::default()
            },
        );
        assert!(report.truncated);
        assert_eq!(*hasher.calls.borrow(), 0);
        assert_eq!(
            report.groups[0].confidence,
            DuplicateConfidence::SameSizeOnly
        );
    }

    #[test]
    fn limite_de_tamanho_de_arquivo_nao_le() {
        let entries = vec![entry("a", 1, 10), entry("b", 2, 10)];
        let candidates = size_candidates(&entries);
        let hasher = FakeHasher::new(&[("a", Ok("h1")), ("b", Ok("h1"))]);
        let report = confirm_duplicates(
            &candidates,
            &hasher,
            DuplicateOptions {
                max_file_bytes: 5,
                ..Default::default()
            },
        );
        assert_eq!(*hasher.calls.borrow(), 0);
        assert_eq!(report.skipped_over_limit, 2);
    }

    #[test]
    fn limite_de_grupos_trunca_explicitamente() {
        let entries = vec![
            entry("a", 1, 10),
            entry("b", 2, 10),
            entry("c", 3, 20),
            entry("d", 4, 20),
        ];
        let candidates = size_candidates(&entries);
        assert_eq!(candidates.len(), 2);
        let hasher = FakeHasher::new(&[]);
        let report = confirm_duplicates(
            &candidates,
            &hasher,
            DuplicateOptions {
                max_groups: 1,
                ..Default::default()
            },
        );
        assert!(report.truncated);
        assert_eq!(report.candidate_groups, 1);
    }

    #[test]
    fn arquivos_vazios_sao_candidatos_reais() {
        let entries = vec![entry("a", 1, 0), entry("b", 2, 0)];
        let candidates = size_candidates(&entries);
        assert_eq!(candidates.len(), 1);
        let hasher = FakeHasher::new(&[("a", Ok("empty")), ("b", Ok("empty"))]);
        let report = confirm_duplicates(&candidates, &hasher, DuplicateOptions::default());
        assert_eq!(
            report.groups[0].confidence,
            DuplicateConfidence::ExactContent
        );
        assert_eq!(report.potential_reclaim_bytes, 0);
    }

    #[test]
    fn hashes_distintos_nao_viram_grupo() {
        let entries = vec![entry("a", 1, 10), entry("b", 2, 10)];
        let candidates = size_candidates(&entries);
        let hasher = FakeHasher::new(&[("a", Ok("h1")), ("b", Ok("h2"))]);
        let report = confirm_duplicates(&candidates, &hasher, DuplicateOptions::default());
        assert!(report.groups.is_empty());
    }

    #[test]
    fn nao_considera_diretorios_nem_symlinks() {
        let mut dir = entry("d", 1, 100);
        dir.identity.mode = 0o040_755;
        dir.kind = EntryKind::Directory;
        let mut link = entry("l", 2, 100);
        link.identity.mode = 0o120_777;
        link.kind = EntryKind::Symlink;
        assert!(size_candidates(&[dir, link]).is_empty());
    }
}
