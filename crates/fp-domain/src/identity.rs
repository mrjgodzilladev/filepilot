use serde::{Deserialize, Serialize};

/// Algoritmo de hash de conteúdo. O MVP usa BLAKE3 por velocidade e qualidade.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HashAlgorithm {
    Blake3,
}

/// Hash criptográfico do conteúdo de um arquivo regular.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ContentHash {
    pub algorithm: HashAlgorithm,
    pub hex: String,
    pub size: u64,
}

impl ContentHash {
    #[must_use]
    pub fn blake3(hex: impl Into<String>, size: u64) -> Self {
        Self {
            algorithm: HashAlgorithm::Blake3,
            hex: hex.into(),
            size,
        }
    }
}

/// Identidade do **objeto** no filesystem, no instante da observação.
///
/// `ctime` é o change time do Unix (não é data de criação). `mtime`/`ctime` são
/// armazenados em nanossegundos para reduzir a janela de falsa equivalência.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct FileIdentity {
    pub dev: u64,
    pub ino: u64,
    pub size: u64,
    pub mtime_ns: i64,
    pub ctime_ns: i64,
    pub mode: u32,
    pub nlink: u64,
}

impl FileIdentity {
    /// Mesmo objeto nomeado: dispositivo, inode, tamanho e carimbos temporais.
    ///
    /// Inode pode ser reutilizado depois da remoção do arquivo; por isso o
    /// carimbo temporal também entra na comparação.
    #[must_use]
    pub fn same_object(&self, other: &Self) -> bool {
        self.dev == other.dev
            && self.ino == other.ino
            && self.size == other.size
            && self.mtime_ns == other.mtime_ns
            && self.ctime_ns == other.ctime_ns
    }

    #[must_use]
    pub fn is_regular(&self) -> bool {
        (self.mode & 0o170_000) == 0o100_000
    }

    #[must_use]
    pub fn is_symlink(&self) -> bool {
        (self.mode & 0o170_000) == 0o120_000
    }

    #[must_use]
    pub fn is_dir(&self) -> bool {
        (self.mode & 0o170_000) == 0o040_000
    }
}

/// Identidade completa: objeto + conteúdo opcional.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FileFingerprint {
    pub identity: FileIdentity,
    pub content: Option<ContentHash>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Drift {
    /// Nada mudou.
    None,
    /// O nome agora aponta para outro objeto.
    ObjectChanged,
    /// O objeto é o mesmo, mas o conteúdo mudou.
    ContentChanged,
}

impl FileFingerprint {
    #[must_use]
    pub fn drift_from(&self, planned: &Self) -> Drift {
        if !self.identity.same_object(&planned.identity) {
            return Drift::ObjectChanged;
        }
        match (&self.content, &planned.content) {
            (Some(now), Some(then)) if now.hex != then.hex || now.size != then.size => {
                Drift::ContentChanged
            }
            _ => Drift::None,
        }
    }

    #[must_use]
    pub fn same_content(&self, other: &Self) -> bool {
        match (&self.content, &other.content) {
            (Some(a), Some(b)) => a.hex == b.hex && a.size == b.size,
            _ => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ident(ino: u64, size: u64, mtime: i64) -> FileIdentity {
        FileIdentity {
            dev: 1,
            ino,
            size,
            mtime_ns: mtime,
            ctime_ns: mtime,
            mode: 0o100_644,
            nlink: 1,
        }
    }

    #[test]
    fn mesmo_objeto_exige_dev_ino_e_carimbos() {
        assert!(ident(7, 10, 100).same_object(&ident(7, 10, 100)));
        assert!(!ident(7, 10, 100).same_object(&ident(7, 10, 101)));
        assert!(!ident(7, 10, 100).same_object(&ident(7, 11, 100)));
        assert!(!ident(7, 10, 100).same_object(&ident(8, 10, 100)));
    }

    #[test]
    fn drift_distingue_objeto_de_conteudo() {
        let planned = FileFingerprint {
            identity: ident(7, 10, 100),
            content: Some(ContentHash::blake3("aa", 10)),
        };
        let same = planned.clone();
        assert_eq!(same.drift_from(&planned), Drift::None);
        let changed = FileFingerprint {
            identity: ident(7, 10, 100),
            content: Some(ContentHash::blake3("bb", 10)),
        };
        assert_eq!(changed.drift_from(&planned), Drift::ContentChanged);
        let replaced = FileFingerprint {
            identity: ident(9, 10, 100),
            content: Some(ContentHash::blake3("aa", 10)),
        };
        assert_eq!(replaced.drift_from(&planned), Drift::ObjectChanged);
    }
}
