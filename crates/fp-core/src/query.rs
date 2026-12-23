//! Consultas somente leitura sobre entradas já varridas: filtros, ordenação,
//! agrupamento, inventário de armazenamento, arquivos grandes e hardlinks.
//!
//! Este módulo **não faz I/O**: recebe o resultado de [`crate::scanner`] e
//! devolve valores puros. Nenhuma função aqui apaga, move ou abre arquivos.

use std::collections::{BTreeMap, BTreeSet};

use fp_domain::{EntryKind, RelPath};
use serde::{Deserialize, Serialize};

use crate::scanner::ScannedEntry;

fn hex(bytes: &[u8]) -> String {
    use std::fmt::Write as _;
    let mut out = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        let _ = write!(out, "{byte:02x}");
    }
    out
}

/// Filtros combináveis (E lógico). Campos ausentes não restringem.
///
/// `include_hidden` é `true` por padrão: nada é omitido silenciosamente. A UI
/// pode oferecer o interruptor contrário explicitamente.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct SearchFilters {
    /// Substring do caminho relativo exibido, sem diferenciar maiúsculas.
    /// Para nomes não-UTF8 a comparação usa a exibição lossy documentada.
    pub name_contains: Option<String>,
    /// Extensões desejadas, com ou sem ponto, sem diferenciar maiúsculas.
    pub extensions: Vec<String>,
    /// Tamanho mínimo inclusivo. Filtros de tamanho só se aplicam a arquivos
    /// regulares; outros tipos não os satisfazem.
    pub min_size: Option<u64>,
    /// Tamanho máximo inclusivo.
    pub max_size: Option<u64>,
    /// mtime mínimo inclusivo em nanossegundos desde a época (pode ser negativo).
    pub modified_after_ns: Option<i64>,
    /// mtime máximo inclusivo.
    pub modified_before_ns: Option<i64>,
    /// Tipos desejados; vazio significa todos.
    pub kinds: Vec<EntryKind>,
    pub include_hidden: bool,
}

impl Default for SearchFilters {
    fn default() -> Self {
        Self {
            name_contains: None,
            extensions: Vec::new(),
            min_size: None,
            max_size: None,
            modified_after_ns: None,
            modified_before_ns: None,
            kinds: Vec::new(),
            include_hidden: true,
        }
    }
}

impl SearchFilters {
    /// Normaliza uma extensão para comparação: sem ponto inicial, minúsculas.
    #[must_use]
    pub fn normalize_extension(ext: &str) -> String {
        ext.trim().trim_start_matches('.').to_lowercase()
    }

    /// `true` se algum filtro de tamanho está ativo.
    #[must_use]
    pub fn has_size_filter(&self) -> bool {
        self.min_size.is_some() || self.max_size.is_some()
    }
}

/// Um componente iniciado por `.` torna a entrada oculta.
#[must_use]
pub fn is_hidden(rel: &RelPath) -> bool {
    rel.as_path()
        .components()
        .any(|component| component.as_os_str().as_encoded_bytes().first() == Some(&b'.'))
}

fn extension_lossy(rel: &RelPath) -> Option<String> {
    rel.as_path()
        .extension()
        .map(|ext| ext.to_string_lossy().to_lowercase())
}

/// Chave de agrupamento por extensão que não colide para extensões não-UTF8.
#[must_use]
pub fn extension_key(rel: &RelPath) -> String {
    match rel.as_path().extension() {
        None => "(sem extensão)".to_string(),
        Some(ext) => match ext.to_str() {
            Some(text) => text.to_lowercase(),
            None => {
                #[cfg(unix)]
                {
                    use std::os::unix::ffi::OsStrExt;
                    format!("$fp-bytes-hex:{}", hex(ext.as_bytes()))
                }
                #[cfg(not(unix))]
                {
                    format!("$fp-lossy:{}", ext.to_string_lossy())
                }
            }
        },
    }
}

/// Chave de pesquisa textual: NFC + case folding Unicode. É usada **apenas**
/// para comparar consulta e exibição; a identidade e o caminho efetivo
/// continuam sendo os bytes originais do filesystem.
fn search_key(text: &str) -> String {
    crate::fold::fold_case(text)
}

/// Testa uma entrada contra todos os filtros ativos.
#[must_use]
pub fn matches(entry: &ScannedEntry, filters: &SearchFilters) -> bool {
    if !filters.include_hidden && is_hidden(&entry.rel) {
        return false;
    }
    if let Some(needle) = &filters.name_contains {
        let needle = search_key(needle);
        if !search_key(&entry.rel.display_lossy()).contains(&needle) {
            return false;
        }
    }
    if !filters.extensions.is_empty() {
        let ext = extension_lossy(&entry.rel);
        let any = filters
            .extensions
            .iter()
            .map(|wanted| SearchFilters::normalize_extension(wanted))
            .any(|wanted| ext.as_deref() == Some(wanted.as_str()));
        if !any {
            return false;
        }
    }
    if filters.has_size_filter() {
        if entry.kind != EntryKind::Regular {
            return false;
        }
        let size = entry.identity.size;
        if filters.min_size.is_some_and(|min| size < min) {
            return false;
        }
        if filters.max_size.is_some_and(|max| size > max) {
            return false;
        }
    }
    let mtime = entry.identity.mtime_ns;
    if filters.modified_after_ns.is_some_and(|after| mtime < after) {
        return false;
    }
    if filters
        .modified_before_ns
        .is_some_and(|before| mtime > before)
    {
        return false;
    }
    if !filters.kinds.is_empty() && !filters.kinds.contains(&entry.kind) {
        return false;
    }
    true
}

/// Filtra preservando a ordem de entrada.
#[must_use]
pub fn filter<'a>(entries: &'a [ScannedEntry], filters: &SearchFilters) -> Vec<&'a ScannedEntry> {
    entries
        .iter()
        .filter(|entry| matches(entry, filters))
        .collect()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SortKey {
    Name,
    Size,
    Modified,
    Kind,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SortDirection {
    Ascending,
    Descending,
}

fn kind_rank(kind: EntryKind) -> u8 {
    match kind {
        EntryKind::Directory => 0,
        EntryKind::Regular => 1,
        EntryKind::Symlink => 2,
        EntryKind::Fifo => 3,
        EntryKind::Socket => 4,
        EntryKind::Device => 5,
        EntryKind::Other => 6,
    }
}

/// Ordena de forma determinística: a chave primária respeita a direção e o
/// desempate é sempre o caminho relativo em ordem crescente de bytes.
#[must_use]
pub fn sorted(
    entries: Vec<&ScannedEntry>,
    key: SortKey,
    direction: SortDirection,
) -> Vec<&ScannedEntry> {
    let mut out = entries;
    out.sort_by(|a, b| {
        let primary = match key {
            SortKey::Name => a.rel.to_db_bytes().cmp(&b.rel.to_db_bytes()),
            SortKey::Size => a.identity.size.cmp(&b.identity.size),
            SortKey::Modified => a.identity.mtime_ns.cmp(&b.identity.mtime_ns),
            SortKey::Kind => kind_rank(a.kind).cmp(&kind_rank(b.kind)),
        };
        let primary = if direction == SortDirection::Descending {
            primary.reverse()
        } else {
            primary
        };
        primary.then_with(|| a.rel.to_db_bytes().cmp(&b.rel.to_db_bytes()))
    });
    out
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GroupingMode {
    Extension,
    Kind,
    SizeBucket,
}

/// Faixa de tamanho legível e estável, usada para agrupamento e resumo.
#[must_use]
pub fn size_bucket(size: u64) -> &'static str {
    const KIB: u64 = 1024;
    const MIB: u64 = 1024 * KIB;
    const GIB: u64 = 1024 * MIB;
    const TIB: u64 = 1024 * GIB;
    match size {
        0 => "vazio",
        s if s < KIB => "< 1 KiB",
        s if s < MIB => "< 1 MiB",
        s if s < GIB => "< 1 GiB",
        s if s < TIB => "< 1 TiB",
        _ => ">= 1 TiB",
    }
}

#[must_use]
pub fn group_key(entry: &ScannedEntry, mode: GroupingMode) -> String {
    match mode {
        GroupingMode::Extension => extension_key(&entry.rel),
        GroupingMode::Kind => format!("{:?}", entry.kind).to_lowercase(),
        GroupingMode::SizeBucket => size_bucket(entry.identity.size).to_string(),
    }
}

/// Agrupa preservando a ordem de entrada dentro de cada grupo.
#[must_use]
pub fn group(entries: &[ScannedEntry], mode: GroupingMode) -> BTreeMap<String, Vec<&ScannedEntry>> {
    let mut out: BTreeMap<String, Vec<&ScannedEntry>> = BTreeMap::new();
    for entry in entries {
        out.entry(group_key(entry, mode)).or_default().push(entry);
    }
    out
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExtensionStat {
    pub files: u64,
    pub bytes: u64,
}

/// Resumo de armazenamento de uma varredura.
///
/// `apparent_bytes` soma o tamanho de cada nome; `unique_bytes` conta cada
/// inode regular uma única vez. A diferença é o que hardlinks "economizam".
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Inventory {
    pub total_entries: u64,
    pub regular_files: u64,
    pub directories: u64,
    pub symlinks: u64,
    pub other_entries: u64,
    pub apparent_bytes: u64,
    pub unique_bytes: u64,
    pub hardlink_savings: u64,
    pub by_extension: BTreeMap<String, ExtensionStat>,
}

/// Inventário de uma lista já varrida. Não segue symlinks nem lê conteúdo.
#[must_use]
pub fn inventory(entries: &[ScannedEntry]) -> Inventory {
    let mut out = Inventory::default();
    let mut seen_inodes: BTreeSet<(u64, u64)> = BTreeSet::new();
    for entry in entries {
        out.total_entries += 1;
        match entry.kind {
            EntryKind::Regular => {
                out.regular_files += 1;
                out.apparent_bytes = out.apparent_bytes.saturating_add(entry.identity.size);
                if seen_inodes.insert((entry.identity.dev, entry.identity.ino)) {
                    out.unique_bytes = out.unique_bytes.saturating_add(entry.identity.size);
                }
                let stat = out
                    .by_extension
                    .entry(extension_key(&entry.rel))
                    .or_default();
                stat.files += 1;
                stat.bytes = stat.bytes.saturating_add(entry.identity.size);
            }
            EntryKind::Directory => out.directories += 1,
            EntryKind::Symlink => out.symlinks += 1,
            _ => out.other_entries += 1,
        }
    }
    out.hardlink_savings = out.apparent_bytes.saturating_sub(out.unique_bytes);
    out
}

/// Grupo de nomes que apontam para o mesmo inode regular (hardlinks).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HardlinkGroup {
    pub dev: u64,
    pub ino: u64,
    pub size: u64,
    pub paths: Vec<RelPath>,
}

/// Hardlinks observados com mais de um nome na varredura.
#[must_use]
pub fn hardlink_groups(entries: &[ScannedEntry]) -> Vec<HardlinkGroup> {
    let mut by_inode: BTreeMap<(u64, u64), HardlinkGroup> = BTreeMap::new();
    for entry in entries {
        if entry.kind != EntryKind::Regular {
            continue;
        }
        let group = by_inode
            .entry((entry.identity.dev, entry.identity.ino))
            .or_insert_with(|| HardlinkGroup {
                dev: entry.identity.dev,
                ino: entry.identity.ino,
                size: entry.identity.size,
                paths: Vec::new(),
            });
        group.paths.push(entry.rel.clone());
    }
    by_inode
        .into_values()
        .filter(|group| group.paths.len() > 1)
        .collect()
}

/// Arquivos regulares com tamanho maior ou igual ao limite, do maior ao menor.
#[must_use]
pub fn large_files(entries: &[ScannedEntry], threshold: u64) -> Vec<&ScannedEntry> {
    let mut out: Vec<&ScannedEntry> = entries
        .iter()
        .filter(|entry| entry.kind == EntryKind::Regular && entry.identity.size >= threshold)
        .collect();
    out.sort_by(|a, b| {
        b.identity
            .size
            .cmp(&a.identity.size)
            .then_with(|| a.rel.to_db_bytes().cmp(&b.rel.to_db_bytes()))
    });
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use fp_domain::{FileIdentity, RootId};

    fn ident(ino: u64, size: u64, mtime: i64, mode: u32) -> FileIdentity {
        FileIdentity {
            dev: 7,
            ino,
            size,
            mtime_ns: mtime,
            ctime_ns: mtime,
            mode,
            nlink: 1,
        }
    }

    fn entry(rel: &str, kind: EntryKind, ino: u64, size: u64, mtime: i64) -> ScannedEntry {
        let mode = match kind {
            EntryKind::Regular => 0o100_644,
            EntryKind::Directory => 0o040_755,
            EntryKind::Symlink => 0o120_777,
            _ => 0o010_644,
        };
        ScannedEntry {
            rel: RelPath::new(rel).unwrap(),
            kind,
            identity: ident(ino, size, mtime, mode),
        }
    }

    fn sample() -> Vec<ScannedEntry> {
        vec![
            entry("a/relatorio.PDF", EntryKind::Regular, 1, 300, 100),
            entry("a/nota.txt", EntryKind::Regular, 2, 100, 200),
            entry("b/foto.JPG", EntryKind::Regular, 3, 5_000, 300),
            entry("b/.oculto", EntryKind::Regular, 4, 50, 400),
            entry("b/sub", EntryKind::Directory, 5, 4096, 500),
            entry("c/link", EntryKind::Symlink, 6, 10, 600),
        ]
    }

    #[test]
    fn lista_vazia_nao_quebra() {
        assert!(filter(&[], &SearchFilters::default()).is_empty());
        assert_eq!(inventory(&[]), Inventory::default());
        assert!(hardlink_groups(&[]).is_empty());
        assert!(large_files(&[], 0).is_empty());
    }

    #[test]
    fn nome_sem_diferenciar_caixa() {
        let filters = SearchFilters {
            name_contains: Some("RELATORIO".into()),
            ..Default::default()
        };
        let entries = sample();
        let found = filter(&entries, &filters);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].rel.display_lossy(), "a/relatorio.PDF");
    }

    #[test]
    fn pesquisa_normaliza_nfc_mas_nao_altera_o_caminho() {
        // Nome armazenado em NFD (bytes reais do FS); consulta em NFC.
        let entries = vec![ScannedEntry {
            rel: RelPath::new("cafe\u{301}.txt").unwrap(),
            kind: EntryKind::Regular,
            identity: ident(1, 1, 0, 0o100_644),
        }];
        let original = entries[0].rel.to_db_bytes();
        for query in ["CAFÉ", "café", "cafe\u{301}"] {
            let filters = SearchFilters {
                name_contains: Some(query.into()),
                ..Default::default()
            };
            assert_eq!(filter(&entries, &filters).len(), 1, "{query}");
        }
        // a chave de pesquisa não substitui a identidade do arquivo
        assert_eq!(entries[0].rel.to_db_bytes(), original);
        assert!(std::str::from_utf8(&original).unwrap().contains('\u{301}'));
    }

    #[test]
    fn extensao_aceita_ponto_e_caixa() {
        for wanted in ["pdf", ".PDF", "Pdf"] {
            let filters = SearchFilters {
                extensions: vec![wanted.into()],
                ..Default::default()
            };
            assert_eq!(filter(&sample(), &filters).len(), 1, "{wanted}");
        }
    }

    #[test]
    fn tamanho_inclusivo_e_so_regular() {
        let filters = SearchFilters {
            min_size: Some(100),
            max_size: Some(300),
            ..Default::default()
        };
        let entries = sample();
        let found = filter(&entries, &filters);
        assert_eq!(
            found
                .iter()
                .map(|e| e.rel.display_lossy())
                .collect::<Vec<_>>(),
            ["a/relatorio.PDF", "a/nota.txt"]
        );
    }

    #[test]
    fn data_inclusiva() {
        let filters = SearchFilters {
            modified_after_ns: Some(200),
            modified_before_ns: Some(300),
            ..Default::default()
        };
        let entries = sample();
        let found = filter(&entries, &filters);
        assert_eq!(found.len(), 2);
    }

    #[test]
    fn tipo_restrito() {
        let filters = SearchFilters {
            kinds: vec![EntryKind::Directory, EntryKind::Symlink],
            ..Default::default()
        };
        let entries = sample();
        let found = filter(&entries, &filters);
        assert_eq!(found.len(), 2);
    }

    #[test]
    fn ocultos_podem_ser_excluidos_explicitamente() {
        let filters = SearchFilters {
            include_hidden: false,
            ..Default::default()
        };
        let entries = sample();
        let found = filter(&entries, &filters);
        assert!(found.iter().all(|e| e.rel.display_lossy() != "b/.oculto"));
        // padrão NÃO esconde: nada é omitido silenciosamente
        assert_eq!(filter(&entries, &SearchFilters::default()).len(), 6);
    }

    #[test]
    fn pesquisa_usa_case_folding_para_eszett_e_sigma() {
        let entries = vec![
            entry("straße.txt", EntryKind::Regular, 1, 1, 0),
            entry("οδος.txt", EntryKind::Regular, 2, 1, 0),
        ];
        for query in ["STRASSE", "strasse"] {
            let filters = SearchFilters {
                name_contains: Some(query.into()),
                ..Default::default()
            };
            assert_eq!(filter(&entries, &filters).len(), 1, "{query}");
        }
        let filters = SearchFilters {
            name_contains: Some("ΟΔΟΣ".into()),
            ..Default::default()
        };
        assert_eq!(filter(&entries, &filters).len(), 1);
    }

    #[test]
    fn ordenacao_deterministica_com_desempate() {
        let entries = sample();
        let refs = entries.iter().collect::<Vec<_>>();
        let asc = sorted(refs.clone(), SortKey::Size, SortDirection::Ascending);
        let desc = sorted(refs, SortKey::Size, SortDirection::Descending);
        assert_eq!(asc.first().unwrap().identity.size, 10);
        assert_eq!(desc.first().unwrap().identity.size, 5000);
        // desempate por caminho em ordem crescente mesmo na direção descendente
        let tie = [
            entry("z", EntryKind::Regular, 10, 5, 0),
            entry("a", EntryKind::Regular, 11, 5, 0),
        ];
        let tie_refs = tie.iter().collect::<Vec<_>>();
        let ordered = sorted(tie_refs, SortKey::Size, SortDirection::Descending);
        assert_eq!(ordered[0].rel.display_lossy(), "a");
        assert_eq!(ordered[1].rel.display_lossy(), "z");
    }

    #[test]
    fn agrupamento_por_extensao_e_tipo() {
        let entries = sample();
        let by_ext = group(&entries, GroupingMode::Extension);
        assert_eq!(by_ext["pdf"].len(), 1);
        assert_eq!(by_ext["jpg"].len(), 1);
        assert_eq!(by_ext["(sem extensão)"].len(), 3);
        let by_kind = group(&entries, GroupingMode::Kind);
        assert_eq!(by_kind["regular"].len(), 4);
        assert_eq!(by_kind["directory"].len(), 1);
    }

    #[test]
    fn extensao_nao_utf8_nao_colide_com_ausente() {
        let non_utf8 = ScannedEntry {
            rel: RelPath::from_db_bytes(b"a.\xff").unwrap(),
            kind: EntryKind::Regular,
            identity: ident(1, 1, 0, 0o100_644),
        };
        let no_ext = entry("b", EntryKind::Regular, 2, 1, 0);
        let entries = vec![non_utf8, no_ext];
        let grouped = group(&entries, GroupingMode::Extension);
        assert!(grouped.contains_key("(sem extensão)"));
        assert!(grouped.keys().any(|key| key.starts_with("$fp-bytes-hex:")));
        assert_eq!(grouped.len(), 2);
    }

    #[test]
    fn inventario_conta_hardlink_uma_vez() {
        let mut a = entry("a/x", EntryKind::Regular, 42, 1000, 0);
        a.identity.nlink = 2;
        let mut b = entry("b/y", EntryKind::Regular, 42, 1000, 0);
        b.identity.nlink = 2;
        let entries = vec![a, b, entry("c/z", EntryKind::Regular, 43, 500, 0)];
        let inv = inventory(&entries);
        assert_eq!(inv.regular_files, 3);
        assert_eq!(inv.apparent_bytes, 2500);
        assert_eq!(inv.unique_bytes, 1500);
        assert_eq!(inv.hardlink_savings, 1000);
        let links = hardlink_groups(&entries);
        assert_eq!(links.len(), 1);
        assert_eq!(links[0].paths.len(), 2);
    }

    #[test]
    fn arquivos_grandes_ordenados() {
        let entries = sample();
        let big = large_files(&entries, 300);
        assert_eq!(big.len(), 2);
        assert_eq!(big[0].identity.size, 5000);
        assert_eq!(big[1].identity.size, 300);
    }

    #[test]
    fn path_escopado_nao_e_necessario_para_consultar() {
        // garante que a consulta não depende de raiz aberta nem de I/O
        let entries = sample();
        let filters = SearchFilters {
            kinds: vec![EntryKind::Regular],
            ..Default::default()
        };
        assert_eq!(filter(&entries, &filters).len(), 4);
        let _ = RootId(1);
    }
}
