//! Fixtures sintéticas e isoladas. Nenhuma função deste crate pode operar fora
//! de `/tmp/opencode` ou `/dev/shm/fp-m0-rs-*`.

use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

pub const DEFAULT_BASE: &str = "/tmp/opencode";

fn unique() -> String {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos());
    format!("{}-{nanos}", std::process::id())
}

fn allowed(path: &Path) -> bool {
    let text = path.to_string_lossy();
    text.starts_with("/tmp/opencode/") || text.starts_with("/dev/shm/fp-m0-rs-")
}

/// Verifica que um caminho já existente pertence a uma fixture permitida.
pub fn assert_fixture_path(path: &Path) -> Result<(), String> {
    let canonical = path
        .canonicalize()
        .map_err(|err| format!("caminho de fixture inacessível {}: {err}", path.display()))?;
    if !allowed(&canonical) {
        return Err(format!(
            "recusado: {} não está sob /tmp/opencode nem /dev/shm/fp-m0-rs-*",
            canonical.display()
        ));
    }
    Ok(())
}

/// Workspace temporário com raízes `a`, `b` e `outside`.
#[derive(Debug)]
pub struct Fixture {
    root: PathBuf,
    extra: Vec<PathBuf>,
}

impl Fixture {
    pub fn new(name: &str) -> Self {
        let base = std::env::var("FP_FIXTURE_BASE").unwrap_or_else(|_| DEFAULT_BASE.to_string());
        let base = PathBuf::from(base);
        std::fs::create_dir_all(&base).expect("criar base de fixtures");
        let base = base.canonicalize().expect("canonicalizar base de fixtures");
        assert!(
            base.starts_with("/tmp") || base.starts_with("/dev/shm"),
            "base de fixture precisa ser temporária: {}",
            base.display()
        );
        let root = base.join(format!("fp-m0-rs-{name}-{}", unique()));
        if root.exists() {
            let _ = std::fs::remove_dir_all(&root);
        }
        std::fs::create_dir_all(&root).expect("criar fixture");
        for dir in ["a", "b", "outside"] {
            std::fs::create_dir_all(root.join(dir)).expect("criar raiz da fixture");
        }
        Self {
            root,
            extra: Vec::new(),
        }
    }

    #[must_use]
    pub fn root(&self) -> &Path {
        &self.root
    }

    #[must_use]
    pub fn a(&self) -> PathBuf {
        self.root.join("a")
    }

    #[must_use]
    pub fn b(&self) -> PathBuf {
        self.root.join("b")
    }

    #[must_use]
    pub fn outside(&self) -> PathBuf {
        self.root.join("outside")
    }

    #[must_use]
    pub fn journal_path(&self) -> PathBuf {
        self.root.join("journal.db")
    }

    /// Cria uma segunda raiz de fixture em outro sistema de arquivos (tmpfs
    /// distinto) e a agenda para limpeza.
    pub fn cross_root(&mut self, name: &str) -> PathBuf {
        let dir = PathBuf::from("/dev/shm").join(format!("fp-m0-rs-{name}-{}", unique()));
        if dir.exists() {
            let _ = std::fs::remove_dir_all(&dir);
        }
        std::fs::create_dir_all(&dir).expect("criar raiz cruzada");
        self.extra.push(dir.clone());
        dir
    }

    pub fn write(&self, root: &Path, rel: &str, data: &[u8]) -> PathBuf {
        let path = root.join(rel);
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).expect("criar diretório da fixture");
        }
        std::fs::write(&path, data).expect("escrever fixture");
        path
    }

    pub fn read(&self, root: &Path, rel: &str) -> Vec<u8> {
        std::fs::read(root.join(rel)).expect("ler fixture")
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.root);
        for extra in &self.extra {
            let _ = std::fs::remove_dir_all(extra);
        }
    }
}
