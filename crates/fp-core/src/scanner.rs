//! Varredura somente leitura, ancorada em descritores e sem seguir symlinks.

use std::ffi::OsStr;
use std::fs;
use std::os::fd::AsRawFd;
use std::path::PathBuf;

use fp_domain::{EntryKind, FileIdentity, RelPath};
use fp_fs::{RootHandle, identity::lstat_at, root::open_dir_child};

use crate::error::CoreError;

#[derive(Debug, Clone)]
pub struct ScanOptions {
    pub max_entries: usize,
    pub max_depth: usize,
    /// Limite de erros registrados; acima disso a varredura para de acumular
    /// detalhes e marca `truncated` (nunca esconde o primeiro erro).
    pub max_errors: usize,
    pub exclude_names: Vec<String>,
}

impl Default for ScanOptions {
    fn default() -> Self {
        Self {
            max_entries: 1_000_000,
            max_depth: 64,
            max_errors: 1_000,
            exclude_names: [
                ".git",
                "node_modules",
                "target",
                "dist",
                "__pycache__",
                ".venv",
                "venv",
            ]
            .into_iter()
            .map(str::to_string)
            .collect(),
        }
    }
}

#[derive(Debug, Clone)]
pub struct ScannedEntry {
    pub rel: RelPath,
    pub kind: EntryKind,
    pub identity: FileIdentity,
}

#[derive(Debug, Clone)]
pub struct ScanError {
    pub rel: Option<RelPath>,
    pub detail: String,
}

#[derive(Debug, Default)]
pub struct ScanReport {
    pub entries: Vec<ScannedEntry>,
    pub errors: Vec<ScanError>,
    pub truncated: bool,
    /// O observador pediu cancelamento; o relatório contém o que foi concluído.
    pub cancelled: bool,
}

/// Sinal devolvido pelo observador a cada entrada visitada.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScanSignal {
    Continue,
    Cancel,
}

/// Progresso monotônico, entregue ao observador durante a varredura.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ScanProgress {
    /// Entradas registradas até agora.
    pub entries: usize,
    /// Erros registrados até agora.
    pub errors: usize,
    /// Entradas de diretório visitadas (inclui excluídas e ilegíveis).
    pub visited: usize,
}

fn push_error(report: &mut ScanReport, opts: &ScanOptions, rel: Option<RelPath>, detail: String) {
    if report.errors.len() >= opts.max_errors {
        report.truncated = true;
        return;
    }
    report.errors.push(ScanError { rel, detail });
}

fn kind_of(ident: &FileIdentity) -> EntryKind {
    match ident.mode & 0o170_000 {
        0o100_000 => EntryKind::Regular,
        0o040_000 => EntryKind::Directory,
        0o120_000 => EntryKind::Symlink,
        0o010_000 => EntryKind::Fifo,
        0o140_000 => EntryKind::Socket,
        0o020_000 | 0o060_000 => EntryKind::Device,
        _ => EntryKind::Other,
    }
}

/// Varre `root` recursivamente sem seguir symlinks e sem escrever nada.
pub fn scan_root(root: &RootHandle, opts: &ScanOptions) -> Result<ScanReport, CoreError> {
    scan_root_controlled(root, opts, &mut |_| ScanSignal::Continue)
}

/// Como [`scan_root`], mas o observador recebe progresso e pode cancelar.
///
/// O cancelamento é cooperativo e verificado antes de processar cada entrada de
/// diretório; entradas já registradas permanecem no relatório. Nenhum descritor
/// é vazado: diretórios abertos vivem na pilha e são fechados ao sair.
pub fn scan_root_controlled(
    root: &RootHandle,
    opts: &ScanOptions,
    control: &mut dyn FnMut(&ScanProgress) -> ScanSignal,
) -> Result<ScanReport, CoreError> {
    let root_dir = root.open_self_dir()?;
    let mut report = ScanReport::default();
    let mut visited = 0_usize;
    let mut stack = vec![(PathBuf::new(), root_dir, 0_usize)];

    'walk: while let Some((prefix, dir_fd, depth)) = stack.pop() {
        // /proc/self/fd/N resolve para o próprio descritor aberto: listar por ali
        // evita re-resolver o caminho original.
        let dir_path = PathBuf::from(format!("/proc/self/fd/{}", dir_fd.as_raw_fd()));
        let entries = match fs::read_dir(&dir_path) {
            Ok(entries) => entries,
            Err(err) => {
                push_error(
                    &mut report,
                    opts,
                    RelPath::new(&prefix).ok(),
                    format!("read_dir: {err}"),
                );
                continue;
            }
        };
        for entry in entries {
            if report.entries.len() >= opts.max_entries {
                report.truncated = true;
                break 'walk;
            }
            visited += 1;
            if control(&ScanProgress {
                entries: report.entries.len(),
                errors: report.errors.len(),
                visited,
            }) == ScanSignal::Cancel
            {
                report.cancelled = true;
                break 'walk;
            }
            let entry = match entry {
                Ok(entry) => entry,
                Err(err) => {
                    push_error(
                        &mut report,
                        opts,
                        RelPath::new(&prefix).ok(),
                        format!("entrada ilegível: {err}"),
                    );
                    continue;
                }
            };
            let name = entry.file_name();
            if opts
                .exclude_names
                .iter()
                .any(|excluded| name == OsStr::new(excluded))
            {
                continue;
            }
            let child_path = prefix.join(&name);
            let rel = match RelPath::new(&child_path) {
                Ok(rel) => rel,
                Err(err) => {
                    push_error(&mut report, opts, None, format!("caminho inválido: {err}"));
                    continue;
                }
            };
            let identity = match lstat_at(&dir_fd, &name) {
                Ok(identity) => identity,
                Err(err) => {
                    push_error(&mut report, opts, Some(rel), format!("lstat: {err}"));
                    continue;
                }
            };
            let kind = kind_of(&identity);
            report.entries.push(ScannedEntry {
                rel: rel.clone(),
                kind,
                identity,
            });
            if kind == EntryKind::Directory && depth >= opts.max_depth {
                report.truncated = true;
            }
            if kind == EntryKind::Directory && depth < opts.max_depth {
                match open_dir_child(&dir_fd, &name) {
                    Ok(child) => stack.push((child_path, child, depth + 1)),
                    Err(err) => push_error(
                        &mut report,
                        opts,
                        Some(rel),
                        format!("abrir diretório: {err}"),
                    ),
                }
            }
        }
    }
    Ok(report)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::fs::PermissionsExt;
    use std::path::{Path, PathBuf};
    use std::time::{SystemTime, UNIX_EPOCH};

    struct TempTree(PathBuf);

    impl TempTree {
        fn new(name: &str) -> Self {
            let nanos = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map_or(0, |d| d.as_nanos());
            let base = PathBuf::from("/tmp/opencode");
            std::fs::create_dir_all(&base).expect("base de fixtures");
            let dir = base.join(format!(
                "fp-core-scan-{name}-{}-{nanos}",
                std::process::id()
            ));
            std::fs::create_dir_all(&dir).expect("fixture");
            Self(dir)
        }

        fn path(&self) -> &Path {
            &self.0
        }

        fn write(&self, rel: &str, data: &[u8]) {
            let path = self.0.join(rel);
            if let Some(parent) = path.parent() {
                std::fs::create_dir_all(parent).unwrap();
            }
            std::fs::write(path, data).unwrap();
        }
    }

    impl Drop for TempTree {
        fn drop(&mut self) {
            // Restaura permissões para não deixar fixtures inapagáveis.
            fn restore(dir: &Path) {
                if let Ok(entries) = std::fs::read_dir(dir) {
                    for entry in entries.flatten() {
                        let path = entry.path();
                        if path.is_dir() && !path.is_symlink() {
                            let _ = std::fs::set_permissions(
                                &path,
                                std::fs::Permissions::from_mode(0o755),
                            );
                            restore(&path);
                        }
                    }
                }
            }
            restore(&self.0);
            let _ = std::fs::set_permissions(&self.0, std::fs::Permissions::from_mode(0o755));
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    fn names(report: &ScanReport) -> Vec<String> {
        let mut names: Vec<String> = report
            .entries
            .iter()
            .map(|e| e.rel.display_lossy())
            .collect();
        names.sort();
        names
    }

    #[test]
    fn diretorio_vazio() {
        let tree = TempTree::new("empty");
        let root = RootHandle::open(tree.path()).unwrap();
        let report = scan_root(&root, &ScanOptions::default()).unwrap();
        assert!(report.entries.is_empty());
        assert!(report.errors.is_empty());
        assert!(!report.truncated);
        assert!(!report.cancelled);
    }

    #[test]
    fn arvore_simples_e_exclusoes() {
        let tree = TempTree::new("tree");
        tree.write("a.txt", b"a");
        tree.write("sub/b.txt", b"b");
        tree.write(".git/config", b"x");
        let root = RootHandle::open(tree.path()).unwrap();
        let report = scan_root(&root, &ScanOptions::default()).unwrap();
        let found = names(&report);
        assert!(found.contains(&"a.txt".to_string()));
        assert!(found.contains(&"sub".to_string()));
        assert!(found.contains(&"sub/b.txt".to_string()));
        assert!(!found.iter().any(|n| n.starts_with(".git")));
    }

    #[test]
    fn symlink_nao_e_seguido_nem_para_fora_nem_circular() {
        let tree = TempTree::new("symlink");
        let outside = tree.path().join("fora");
        std::fs::create_dir_all(&outside).unwrap();
        std::fs::write(outside.join("segredo.txt"), b"x").unwrap();
        std::os::unix::fs::symlink(&outside, tree.path().join("link-fora")).unwrap();
        std::os::unix::fs::symlink("loop", tree.path().join("loop")).unwrap();
        let root = RootHandle::open(tree.path()).unwrap();
        let report = scan_root(&root, &ScanOptions::default()).unwrap();
        let found = names(&report);
        assert!(found.contains(&"link-fora".to_string()));
        assert!(found.contains(&"loop".to_string()));
        // o diretório alvo existe dentro da raiz pelo nome real, mas o segredo
        // só aparece via "fora/segredo.txt", nunca via "link-fora/segredo.txt"
        assert!(found.contains(&"fora/segredo.txt".to_string()));
        assert!(!found.iter().any(|n| n.starts_with("link-fora/")));
        assert!(!found.iter().any(|n| n.starts_with("loop/")));
    }

    #[test]
    fn hardlinks_sao_entradas_distintas_com_mesmo_inode() {
        let tree = TempTree::new("hardlink");
        tree.write("a.txt", b"conteudo");
        std::fs::hard_link(tree.path().join("a.txt"), tree.path().join("b.txt")).unwrap();
        let root = RootHandle::open(tree.path()).unwrap();
        let report = scan_root(&root, &ScanOptions::default()).unwrap();
        let files: Vec<_> = report
            .entries
            .iter()
            .filter(|e| e.kind == EntryKind::Regular)
            .collect();
        assert_eq!(files.len(), 2);
        assert_eq!(files[0].identity.ino, files[1].identity.ino);
        assert_eq!(files[0].identity.nlink, 2);
    }

    #[test]
    fn cancelamento_para_cedo_e_explicito() {
        let tree = TempTree::new("cancel");
        for i in 0..10 {
            tree.write(&format!("f{i}.txt"), b"x");
        }
        let root = RootHandle::open(tree.path()).unwrap();
        let mut seen = Vec::new();
        let report = scan_root_controlled(&root, &ScanOptions::default(), &mut |progress| {
            seen.push(progress.visited);
            if progress.visited >= 3 {
                ScanSignal::Cancel
            } else {
                ScanSignal::Continue
            }
        })
        .unwrap();
        assert!(report.cancelled);
        assert_eq!(seen, vec![1, 2, 3]);
        assert!(report.entries.len() < 10);
    }

    #[test]
    fn limite_de_entradas_trunca() {
        let tree = TempTree::new("limit");
        for i in 0..10 {
            tree.write(&format!("f{i}.txt"), b"x");
        }
        let root = RootHandle::open(tree.path()).unwrap();
        let report = scan_root(
            &root,
            &ScanOptions {
                max_entries: 4,
                ..Default::default()
            },
        )
        .unwrap();
        assert!(report.truncated);
        assert_eq!(report.entries.len(), 4);
    }

    #[test]
    fn profundidade_maxima_trunca_sem_entrar() {
        let tree = TempTree::new("depth");
        tree.write("d1/d2/d3/f.txt", b"x");
        let root = RootHandle::open(tree.path()).unwrap();
        let report = scan_root(
            &root,
            &ScanOptions {
                max_depth: 1,
                ..Default::default()
            },
        )
        .unwrap();
        assert!(report.truncated);
        assert!(!names(&report).iter().any(|n| n.contains("d3")));
    }

    #[test]
    fn permissao_negada_vira_erro_e_nao_panico() {
        let tree = TempTree::new("perm");
        tree.write("bloqueado/x.txt", b"x");
        let blocked = tree.path().join("bloqueado");
        std::fs::set_permissions(&blocked, std::fs::Permissions::from_mode(0o000)).unwrap();
        // Como root a permissão não bloqueia; nesse caso o teste não tem o que
        // provar e não inventa uma falha.
        if std::fs::read_dir(&blocked).is_ok() {
            std::fs::set_permissions(&blocked, std::fs::Permissions::from_mode(0o755)).unwrap();
            return;
        }
        let root = RootHandle::open(tree.path()).unwrap();
        let report = scan_root(&root, &ScanOptions::default()).unwrap();
        assert!(
            report
                .errors
                .iter()
                .any(|e| e.detail.contains("abrir diretório") || e.detail.contains("read_dir")),
            "{:?}",
            report.errors
        );
        std::fs::set_permissions(&blocked, std::fs::Permissions::from_mode(0o755)).unwrap();
    }

    #[test]
    fn limite_de_erros_e_explicito() {
        let tree = TempTree::new("errors");
        for i in 0..3 {
            tree.write(&format!("bloq{i}/x"), b"x");
        }
        for i in 0..3 {
            std::fs::set_permissions(
                tree.path().join(format!("bloq{i}")),
                std::fs::Permissions::from_mode(0o000),
            )
            .unwrap();
        }
        if std::fs::read_dir(tree.path().join("bloq0")).is_ok() {
            for i in 0..3 {
                std::fs::set_permissions(
                    tree.path().join(format!("bloq{i}")),
                    std::fs::Permissions::from_mode(0o755),
                )
                .unwrap();
            }
            return;
        }
        let root = RootHandle::open(tree.path()).unwrap();
        let report = scan_root(
            &root,
            &ScanOptions {
                max_errors: 1,
                ..Default::default()
            },
        )
        .unwrap();
        assert_eq!(report.errors.len(), 1);
        assert!(report.truncated);
        for i in 0..3 {
            std::fs::set_permissions(
                tree.path().join(format!("bloq{i}")),
                std::fs::Permissions::from_mode(0o755),
            )
            .unwrap();
        }
    }
}
