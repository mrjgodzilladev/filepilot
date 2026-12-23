use std::ffi::OsStr;
use std::path::{Component, Path, PathBuf};

use serde::de::Error as _;
use serde::{Deserialize, Deserializer, Serialize, Serializer};

use crate::error::DomainError;

/// Chave do objeto JSON usado quando um caminho não é UTF-8 válido.
///
/// Contrato: caminhos UTF-8 válidos continuam serializando como string simples;
/// caminhos com bytes inválidos serializam como `{"$fp-bytes-hex":"<hex>"}`.
/// Nenhum caminho é convertido silenciosamente para U+FFFD.
pub const NON_UTF8_JSON_KEY: &str = "$fp-bytes-hex";

fn hex_encode(bytes: &[u8]) -> String {
    use std::fmt::Write as _;
    let mut out = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        let _ = write!(out, "{byte:02x}");
    }
    out
}

fn hex_decode(text: &str) -> Result<Vec<u8>, DomainError> {
    if !text.len().is_multiple_of(2) {
        return Err(DomainError::InvalidPayload(
            "hex de caminho com comprimento ímpar".into(),
        ));
    }
    let mut out = Vec::with_capacity(text.len() / 2);
    for pair in text.as_bytes().as_chunks::<2>().0 {
        let digit = |b: u8| -> Result<u8, DomainError> {
            match b {
                b'0'..=b'9' => Ok(b - b'0'),
                b'a'..=b'f' => Ok(b - b'a' + 10),
                b'A'..=b'F' => Ok(b - b'A' + 10),
                _ => Err(DomainError::InvalidPayload(
                    "hex de caminho contém caractere inválido".into(),
                )),
            }
        };
        out.push(digit(pair[0])? << 4 | digit(pair[1])?);
    }
    Ok(out)
}

impl Serialize for RelPath {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        use serde::ser::SerializeMap;
        let bytes = self.to_db_bytes();
        match std::str::from_utf8(&bytes) {
            Ok(text) => serializer.serialize_str(text),
            Err(_) => {
                let mut map = serializer.serialize_map(Some(1))?;
                map.serialize_entry(NON_UTF8_JSON_KEY, &hex_encode(&bytes))?;
                map.end()
            }
        }
    }
}

impl<'de> Deserialize<'de> for RelPath {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        #[derive(Deserialize)]
        #[serde(untagged)]
        enum Repr {
            Text(String),
            Bytes(std::collections::BTreeMap<String, String>),
        }
        match Repr::deserialize(deserializer)? {
            Repr::Text(text) => Self::new(text).map_err(D::Error::custom),
            Repr::Bytes(map) => {
                if map.len() != 1 || !map.contains_key(NON_UTF8_JSON_KEY) {
                    return Err(D::Error::custom(
                        "objeto de caminho deve conter apenas a chave $fp-bytes-hex",
                    ));
                }
                let hex = &map[NON_UTF8_JSON_KEY];
                let bytes = hex_decode(hex).map_err(D::Error::custom)?;
                Self::from_db_bytes(&bytes).map_err(D::Error::custom)
            }
        }
    }
}

/// Identificador opaco de uma raiz autorizada (chave no banco de configuração).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct RootId(pub u64);

/// Caminho **relativo** a uma raiz autorizada.
///
/// Invariantes: não vazio, relativo, sem `..`, sem NUL. Preserva os bytes
/// originais (nomes não UTF-8 são válidos no Unix). Não é um caminho absoluto e
/// nunca deve ser concatenado com uma raiz sem passar por `ScopedPath`.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct RelPath(PathBuf);

impl RelPath {
    pub fn new(path: impl AsRef<Path>) -> Result<Self, DomainError> {
        let raw = path.as_ref();
        if raw.as_os_str().is_empty() {
            return Err(DomainError::EmptyPath);
        }
        if raw.as_os_str().as_encoded_bytes().contains(&0) {
            return Err(DomainError::NulByte);
        }
        let mut out = PathBuf::new();
        for comp in raw.components() {
            match comp {
                Component::Normal(part) => out.push(part),
                Component::CurDir => {}
                Component::ParentDir => {
                    return Err(DomainError::ParentTraversal(raw.display().to_string()));
                }
                Component::RootDir | Component::Prefix(_) => {
                    return Err(DomainError::AbsolutePath(raw.display().to_string()));
                }
            }
        }
        if out.as_os_str().is_empty() {
            return Err(DomainError::EmptyPath);
        }
        Ok(Self(out))
    }

    #[must_use]
    pub fn as_path(&self) -> &Path {
        &self.0
    }

    #[must_use]
    pub fn name(&self) -> &OsStr {
        self.0.file_name().unwrap_or_else(|| self.0.as_os_str())
    }

    #[must_use]
    pub fn display_lossy(&self) -> String {
        self.0.to_string_lossy().into_owned()
    }

    /// Bytes canônicos para persistência. No Unix, bytes do `OsStr`; no Windows,
    /// UTF-16LE precedido de BOM (a implementação do MVP é Linux-first).
    #[must_use]
    pub fn to_db_bytes(&self) -> Vec<u8> {
        os_str_to_db_bytes(self.0.as_os_str())
    }

    pub fn from_db_bytes(bytes: &[u8]) -> Result<Self, DomainError> {
        Self::new(Path::new(&os_str_from_db_bytes(bytes)?))
    }
}

/// Codifica um nome de caminho para o banco sem perder bytes no Unix.
#[must_use]
pub fn os_str_to_db_bytes(value: &OsStr) -> Vec<u8> {
    #[cfg(unix)]
    {
        use std::os::unix::ffi::OsStrExt;
        value.as_bytes().to_vec()
    }
    #[cfg(not(unix))]
    {
        use std::os::windows::ffi::OsStrExt;
        let mut out = vec![0xFF, 0xFE];
        for unit in value.encode_wide() {
            out.extend_from_slice(&unit.to_le_bytes());
        }
        out
    }
}

pub fn os_str_from_db_bytes(bytes: &[u8]) -> Result<std::ffi::OsString, DomainError> {
    #[cfg(unix)]
    {
        use std::os::unix::ffi::OsStrExt;
        Ok(OsStr::from_bytes(bytes).to_os_string())
    }
    #[cfg(not(unix))]
    {
        if bytes.len() < 2 || bytes[0] != 0xFF || bytes[1] != 0xFE {
            return Err(DomainError::InvalidPayload(
                "caminho persistido sem BOM UTF-16LE".into(),
            ));
        }
        let units: Vec<u16> = bytes[2..]
            .chunks_exact(2)
            .map(|c| u16::from_le_bytes([c[0], c[1]]))
            .collect();
        String::from_utf16(&units)
            .map(std::ffi::OsString::from)
            .map_err(|_| DomainError::InvalidPayload("caminho UTF-16 inválido".into()))
    }
}

impl std::fmt::Display for RelPath {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.display_lossy())
    }
}

/// Caminho qualificado por uma raiz autorizada. É a única forma de endereçar um
/// arquivo no domínio: não existe caminho absoluto arbitrário.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct ScopedPath {
    pub root: RootId,
    pub rel: RelPath,
}

impl ScopedPath {
    pub fn new(root: RootId, rel: impl AsRef<Path>) -> Result<Self, DomainError> {
        Ok(Self {
            root,
            rel: RelPath::new(rel)?,
        })
    }
}

/// Verificações de portabilidade que **não** alteram o nome, apenas o sinalizam.
#[must_use]
pub fn windows_portability_issues(path: &RelPath) -> Vec<String> {
    const RESERVED: &[&str] = &[
        "CON", "PRN", "AUX", "NUL", "COM1", "COM2", "COM3", "COM4", "COM5", "COM6", "COM7", "COM8",
        "COM9", "LPT1", "LPT2", "LPT3", "LPT4", "LPT5", "LPT6", "LPT7", "LPT8", "LPT9",
    ];
    let mut issues = Vec::new();
    for comp in path.as_path().components() {
        let Some(part) = comp.as_os_str().to_str() else {
            issues.push("componente não UTF-8 (Windows usa UTF-16)".to_string());
            continue;
        };
        let stem = part.split('.').next().unwrap_or(part).to_ascii_uppercase();
        if RESERVED.contains(&stem.as_str()) {
            issues.push(format!("nome reservado no Windows: {part}"));
        }
        if part.contains(':') {
            issues.push(format!(
                "':' pode indicar fluxo alternativo no Windows: {part}"
            ));
        }
        if part.ends_with(' ') || part.ends_with('.') {
            issues.push(format!(
                "nome terminado em espaço/ponto é problemático no Windows: {part}"
            ));
        }
    }
    issues
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejeita_absoluto() {
        assert!(matches!(
            RelPath::new("/etc/passwd"),
            Err(DomainError::AbsolutePath(_))
        ));
    }

    #[test]
    fn rejeita_traversal() {
        assert!(matches!(
            RelPath::new("a/../../b"),
            Err(DomainError::ParentTraversal(_))
        ));
    }

    #[test]
    fn aceita_normalizavel() {
        let p = RelPath::new("a/./b//c.txt").unwrap();
        assert_eq!(p.display_lossy(), "a/b/c.txt");
    }

    #[test]
    fn preserva_bytes_nao_utf8() {
        #[cfg(unix)]
        {
            use std::os::unix::ffi::OsStrExt;
            let raw = OsStr::from_bytes(b"caf\xe9-\xff.txt");
            let p = RelPath::new(Path::new(raw)).unwrap();
            assert_eq!(p.to_db_bytes(), b"caf\xe9-\xff.txt");
            let back = RelPath::from_db_bytes(&p.to_db_bytes()).unwrap();
            assert_eq!(back, p);
        }
    }

    #[test]
    fn sinaliza_reservados_windows() {
        let p = RelPath::new("CON.txt").unwrap();
        assert!(!windows_portability_issues(&p).is_empty());
    }

    #[test]
    fn json_utf8_permanece_string_simples() {
        let p = RelPath::new("a/b.txt").unwrap();
        let json = serde_json::to_string(&p).unwrap();
        assert_eq!(json, "\"a/b.txt\"");
        let back: RelPath = serde_json::from_str(&json).unwrap();
        assert_eq!(back, p);
    }

    #[test]
    fn json_nao_utf8_faz_roundtrip_exato() {
        let raw = b"caf\xe9-\xff.txt";
        let p = RelPath::from_db_bytes(raw).unwrap();
        let json = serde_json::to_string(&p).unwrap();
        assert!(
            json.contains(NON_UTF8_JSON_KEY),
            "não-UTF8 deve usar encoding explícito: {json}"
        );
        assert!(
            !json.contains('\u{fffd}'),
            "não pode haver substituto: {json}"
        );
        let back: RelPath = serde_json::from_str(&json).unwrap();
        assert_eq!(back.to_db_bytes(), raw);
    }

    #[test]
    fn json_nao_utf8_distintos_nao_colidem() {
        let a = RelPath::from_db_bytes(b"x\xff.txt").unwrap();
        let b = RelPath::from_db_bytes(b"x\xfe.txt").unwrap();
        assert_ne!(
            serde_json::to_string(&a).unwrap(),
            serde_json::to_string(&b).unwrap()
        );
    }

    #[test]
    fn json_hex_invalido_e_rejeitado() {
        let bad = format!(r#"{{"{NON_UTF8_JSON_KEY}":"zz"}}"#);
        assert!(serde_json::from_str::<RelPath>(&bad).is_err());
        let odd = format!(r#"{{"{NON_UTF8_JSON_KEY}":"abc"}}"#);
        assert!(serde_json::from_str::<RelPath>(&odd).is_err());
        let extra = format!(r#"{{"{NON_UTF8_JSON_KEY}":"00","x":"y"}}"#);
        assert!(serde_json::from_str::<RelPath>(&extra).is_err());
    }

    #[test]
    fn json_string_com_substituto_e_nome_valido_nao_corrupcao() {
        // Um U+FFFD literal é um nome UTF-8 legítimo. O contrato impede que o
        // produtor o gere por perda, mas não pode recusá-lo como nome.
        let p: RelPath = serde_json::from_str("\"caf\u{fffd}.txt\"").unwrap();
        assert_eq!(p.to_db_bytes(), "caf\u{fffd}.txt".as_bytes());
    }
}
