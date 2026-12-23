//! Planejador puro: recebe fatos sobre caminhos (via [`PathProbe`]) e produz
//! itens explicados. Não faz I/O por conta própria, o que permite testar todas
//! as combinações sem tocar no filesystem.

use std::collections::{BTreeMap, BTreeSet};
use std::ffi::OsStr;

use fp_domain::{
    FileFingerprint, OperationKind, PlanItem, PlanStatus, RelPath, RiskLevel, ScopedPath,
};
use unicode_normalization::UnicodeNormalization;

use crate::fold::fold_case;

/// Fatos observados para um caminho. Implementações de sonda decidem como obter.
#[derive(Debug, Clone)]
pub enum ProbeResult {
    Regular { fingerprint: FileFingerprint },
    Symlink,
    NotRegular { kind: String },
    Missing,
    Unreadable { detail: String },
    InvalidPath { detail: String },
    ParentMissing,
    RootInvalid,
}

/// Contrato de observação de caminhos. A implementação real fica fora do
/// planejador; testes usam um mapa em memória.
pub trait PathProbe {
    fn inspect(&self, path: &ScopedPath) -> ProbeResult;
}

#[derive(Debug, Clone)]
pub struct PlanRequest {
    pub kind: OperationKind,
    pub src: ScopedPath,
    pub dst: ScopedPath,
}

fn path_key(path: &ScopedPath) -> (u64, Vec<u8>) {
    (path.root.0, path.rel.to_db_bytes())
}

// Nomes não-UTF8 não podem ser normalizados: usamos os bytes originais como
// chave, em vez de uma representação lossy que criaria colisões falsas.
fn normalized_key(path: &ScopedPath) -> (u64, Vec<u8>) {
    let raw = path.rel.to_db_bytes();
    match std::str::from_utf8(&raw) {
        Ok(text) => (path.root.0, text.nfc().collect::<String>().into_bytes()),
        Err(_) => (path.root.0, raw),
    }
}

fn case_key(path: &ScopedPath) -> (u64, Vec<u8>) {
    let raw = path.rel.to_db_bytes();
    match std::str::from_utf8(&raw) {
        Ok(text) => (path.root.0, fold_case(text).into_bytes()),
        Err(_) => (path.root.0, raw),
    }
}

/// Codificação usada para medir o limite de nome do filesystem.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NameEncoding {
    /// Linux/POSIX: bytes do nome.
    UnixBytes,
    /// Windows: unidades UTF-16.
    WindowsUtf16,
}

/// Mede o nome na codificação real da plataforma, não na codificação persistida.
#[must_use]
pub fn name_len_units(name: &OsStr, encoding: NameEncoding) -> usize {
    match encoding {
        NameEncoding::UnixBytes => {
            #[cfg(unix)]
            {
                use std::os::unix::ffi::OsStrExt;
                name.as_bytes().len()
            }
            #[cfg(not(unix))]
            {
                name.to_string_lossy().len()
            }
        }
        NameEncoding::WindowsUtf16 => {
            #[cfg(windows)]
            {
                use std::os::windows::ffi::OsStrExt;
                name.encode_wide().count()
            }
            #[cfg(not(windows))]
            {
                // Teste em plataforma não-Windows: para nomes UTF-8 válidos a
                // contagem é a mesma que a codificação UTF-16 real.
                name.to_string_lossy().encode_utf16().count()
            }
        }
    }
}

fn name_too_long(rel: &RelPath) -> bool {
    rel.as_path().components().any(|component| {
        let name = component.as_os_str();
        #[cfg(unix)]
        {
            name_len_units(name, NameEncoding::UnixBytes) > 255
        }
        #[cfg(windows)]
        {
            name_len_units(name, NameEncoding::WindowsUtf16) > 255
        }
    })
}

fn risk_for(kind: OperationKind, src: &ScopedPath, dst: &ScopedPath) -> RiskLevel {
    match kind {
        OperationKind::Rename => RiskLevel::Low,
        OperationKind::Copy => RiskLevel::Low,
        OperationKind::Undo => RiskLevel::Medium,
        OperationKind::Move => {
            if src.root == dst.root {
                RiskLevel::Low
            } else {
                RiskLevel::Medium
            }
        }
    }
}

/// Constrói o plano com status por item, conflitos, ciclos e ordem topológica.
#[must_use]
pub fn build_plan(requests: &[PlanRequest], probe: &dyn PathProbe) -> Vec<PlanItem> {
    let mut items: Vec<PlanItem> = requests.iter().map(|req| inspect_one(req, probe)).collect();
    cross_item(&mut items);
    items
}

fn inspect_one(req: &PlanRequest, probe: &dyn PathProbe) -> PlanItem {
    let mut item = PlanItem {
        kind: req.kind,
        src: req.src.clone(),
        dst: req.dst.clone(),
        status: PlanStatus::Ok,
        reasons: Vec::new(),
        risk: risk_for(req.kind, &req.src, &req.dst),
        exec_order: None,
        expected_src: None,
    };
    if name_too_long(&req.dst.rel) {
        item.status = PlanStatus::NameTooLong;
        item.reasons.push("nome de destino excede 255 bytes".into());
        return item;
    }
    let src = probe.inspect(&req.src);
    let expected = match src {
        ProbeResult::Regular { fingerprint } => fingerprint,
        ProbeResult::Symlink => {
            item.status = PlanStatus::SourceSymlink;
            item.reasons
                .push("origem é symlink (rejeitada no MVP)".into());
            return item;
        }
        ProbeResult::NotRegular { kind } => {
            item.status = PlanStatus::SourceNotRegular;
            item.reasons
                .push(format!("origem não é arquivo regular: {kind}"));
            return item;
        }
        ProbeResult::Missing => {
            item.status = PlanStatus::SourceMissing;
            item.reasons.push("origem ausente".into());
            return item;
        }
        ProbeResult::Unreadable { detail } => {
            item.status = PlanStatus::SourceUnreadable;
            item.reasons.push(format!("origem ilegível: {detail}"));
            return item;
        }
        ProbeResult::InvalidPath { detail } => {
            item.status = PlanStatus::InvalidPath;
            item.reasons.push(detail);
            return item;
        }
        ProbeResult::ParentMissing | ProbeResult::RootInvalid => {
            item.status = PlanStatus::SourceMissing;
            item.reasons
                .push("raiz ou diretório-pai da origem inválido".into());
            return item;
        }
    };
    item.expected_src = Some(expected.clone());

    match probe.inspect(&req.dst) {
        ProbeResult::Missing => {}
        ProbeResult::Regular { fingerprint } => {
            if (fingerprint.identity.dev, fingerprint.identity.ino)
                == (expected.identity.dev, expected.identity.ino)
            {
                if path_key(&req.src) == path_key(&req.dst) {
                    item.status = PlanStatus::SelfMove;
                    item.reasons
                        .push("origem e destino são o mesmo caminho".into());
                } else {
                    item.status = PlanStatus::SelfNoop;
                    item.reasons
                        .push("destino é outro hardlink do mesmo objeto".into());
                }
            } else {
                item.status = PlanStatus::ConflictDestExists;
                item.reasons.push(format!(
                    "destino existe (dev={} ino={} size={})",
                    fingerprint.identity.dev, fingerprint.identity.ino, fingerprint.identity.size
                ));
            }
        }
        ProbeResult::Symlink | ProbeResult::NotRegular { .. } => {
            item.status = PlanStatus::ConflictDestExists;
            item.reasons
                .push("nome de destino já está ocupado por um objeto não regular".into());
        }
        ProbeResult::ParentMissing => {
            item.status = PlanStatus::DestinationParentMissing;
            item.reasons
                .push("diretório-pai do destino não existe".into());
        }
        ProbeResult::InvalidPath { detail } => {
            item.status = PlanStatus::InvalidPath;
            item.reasons.push(detail);
        }
        ProbeResult::Unreadable { detail } => {
            item.status = PlanStatus::SourceUnreadable;
            item.reasons.push(format!("destino inacessível: {detail}"));
        }
        ProbeResult::RootInvalid => {
            item.status = PlanStatus::InvalidPath;
            item.reasons.push("raiz de destino inválida".into());
        }
    }
    item
}

fn cross_item(items: &mut [PlanItem]) {
    // 1) Ciclos entre itens encadeados, mesmo que o destino exista por ser a
    //    origem de outra operação.
    let candidates: Vec<usize> = items
        .iter()
        .enumerate()
        .filter(|(_, it)| {
            matches!(it.status, PlanStatus::Ok | PlanStatus::ConflictDestExists)
                && it.expected_src.is_some()
        })
        .map(|(i, _)| i)
        .collect();
    let src_map: BTreeMap<(u64, Vec<u8>), usize> = candidates
        .iter()
        .map(|&i| (path_key(&items[i].src), i))
        .collect();
    let mut edges: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
    for &i in &candidates {
        if let Some(&dep) = src_map.get(&path_key(&items[i].dst))
            && dep != i
        {
            edges.entry(i).or_default().push(dep);
        }
    }
    let mut color: BTreeMap<usize, u8> = BTreeMap::new();
    let mut cycle_nodes = BTreeSet::new();
    fn visit(
        node: usize,
        edges: &BTreeMap<usize, Vec<usize>>,
        color: &mut BTreeMap<usize, u8>,
        stack: &mut Vec<usize>,
        cycle: &mut BTreeSet<usize>,
    ) {
        match color.get(&node) {
            Some(1) => {
                if let Some(pos) = stack.iter().position(|n| *n == node) {
                    cycle.extend(stack[pos..].iter().copied());
                }
                return;
            }
            Some(2) => return,
            _ => {}
        }
        color.insert(node, 1);
        stack.push(node);
        if let Some(deps) = edges.get(&node) {
            for &dep in deps {
                visit(dep, edges, color, stack, cycle);
            }
        }
        stack.pop();
        color.insert(node, 2);
    }
    for &i in &candidates {
        visit(i, &edges, &mut color, &mut Vec::new(), &mut cycle_nodes);
    }
    for &i in &cycle_nodes {
        items[i].status = PlanStatus::Cycle;
        items[i].reasons =
            vec!["ciclo de movimentação detectado; requer intervenção humana".into()];
    }

    // 2) Ponto fixo: conflito de destino é transitório se outra operação OK
    //    removerá aquele nome antes.
    let mut changed = true;
    while changed {
        changed = false;
        let ok_src: BTreeSet<(u64, Vec<u8>)> = items
            .iter()
            .filter(|it| it.status == PlanStatus::Ok)
            .map(|it| path_key(&it.src))
            .collect();
        for it in items.iter_mut() {
            if it.status == PlanStatus::ConflictDestExists && ok_src.contains(&path_key(&it.dst)) {
                it.status = PlanStatus::Ok;
                it.reasons
                    .push("destino será liberado por outra operação do plano".into());
                changed = true;
            }
        }
    }

    // 3) Duplicidades entre operações efetivas.
    let mut seen_src: BTreeMap<(u64, Vec<u8>), usize> = BTreeMap::new();
    let mut seen_dst: BTreeMap<(u64, Vec<u8>), usize> = BTreeMap::new();
    for i in 0..items.len() {
        if items[i].status != PlanStatus::Ok {
            continue;
        }
        if let Some(&other) = seen_src.get(&path_key(&items[i].src)) {
            mark_pair(
                items,
                i,
                other,
                PlanStatus::DuplicateSource,
                "origem repetida no plano",
            );
        } else {
            seen_src.insert(path_key(&items[i].src), i);
        }
        if let Some(&other) = seen_dst.get(&path_key(&items[i].dst)) {
            mark_pair(
                items,
                i,
                other,
                PlanStatus::DuplicateDest,
                "destino repetido no plano",
            );
        } else {
            seen_dst.insert(path_key(&items[i].dst), i);
        }
    }

    // 4) Colisões após normalização Unicode / em FS case-insensitive.
    let mut seen_norm: BTreeMap<(u64, Vec<u8>), usize> = BTreeMap::new();
    let mut seen_case: BTreeMap<(u64, Vec<u8>), usize> = BTreeMap::new();
    for i in 0..items.len() {
        if items[i].status != PlanStatus::Ok {
            continue;
        }
        let nk = normalized_key(&items[i].dst);
        if let Some(&other) = seen_norm.get(&nk) {
            if path_key(&items[other].dst) != path_key(&items[i].dst) {
                mark_pair(
                    items,
                    i,
                    other,
                    PlanStatus::CollisionNormalized,
                    "destinos colidem após normalização NFC",
                );
            }
        } else {
            seen_norm.insert(nk, i);
        }
        let ck = case_key(&items[i].dst);
        if let Some(&other) = seen_case.get(&ck) {
            if path_key(&items[other].dst) != path_key(&items[i].dst) {
                mark_pair(
                    items,
                    i,
                    other,
                    PlanStatus::CollisionCase,
                    "destinos colidem por caixa em FS case-insensitive",
                );
            }
        } else {
            seen_case.insert(ck, i);
        }
    }

    // 5) Ordem topológica.
    let ok: Vec<usize> = (0..items.len())
        .filter(|&i| items[i].status == PlanStatus::Ok)
        .collect();
    let src_map: BTreeMap<(u64, Vec<u8>), usize> =
        ok.iter().map(|&i| (path_key(&items[i].src), i)).collect();
    let deps: BTreeMap<usize, Vec<usize>> = ok
        .iter()
        .map(|&i| {
            let dep = src_map
                .get(&path_key(&items[i].dst))
                .copied()
                .filter(|d| *d != i);
            (i, dep.into_iter().collect())
        })
        .collect();
    let mut order = Vec::new();
    let mut seen = BTreeSet::new();
    fn emit(
        node: usize,
        deps: &BTreeMap<usize, Vec<usize>>,
        seen: &mut BTreeSet<usize>,
        order: &mut Vec<usize>,
    ) {
        if !seen.insert(node) {
            return;
        }
        if let Some(ds) = deps.get(&node) {
            for &d in ds {
                emit(d, deps, seen, order);
            }
        }
        order.push(node);
    }
    for &i in &ok {
        emit(i, &deps, &mut seen, &mut order);
    }
    for (pos, i) in order.into_iter().enumerate() {
        if items[i].status == PlanStatus::Ok {
            items[i].exec_order = Some(pos as u32);
        }
    }
}

fn mark_pair(items: &mut [PlanItem], a: usize, b: usize, status: PlanStatus, why: &str) {
    for idx in [a, b] {
        if items[idx].status == PlanStatus::Ok {
            items[idx].status = status;
            items[idx].reasons.push(why.to_string());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use fp_domain::{ContentHash, FileIdentity, RootId};
    use std::collections::BTreeMap;

    fn ident(ino: u64, size: u64) -> FileIdentity {
        FileIdentity {
            dev: 1,
            ino,
            size,
            mtime_ns: 10,
            ctime_ns: 10,
            mode: 0o100_644,
            nlink: 1,
        }
    }

    fn fp(ino: u64, size: u64, hash: &str) -> FileFingerprint {
        FileFingerprint {
            identity: ident(ino, size),
            content: Some(ContentHash::blake3(hash, size)),
        }
    }

    struct MapProbe(BTreeMap<Vec<u8>, ProbeResult>);

    impl PathProbe for MapProbe {
        fn inspect(&self, path: &ScopedPath) -> ProbeResult {
            self.0
                .get(&path.rel.to_db_bytes())
                .cloned()
                .unwrap_or(ProbeResult::Missing)
        }
    }

    fn scoped(rel: &str) -> ScopedPath {
        ScopedPath {
            root: RootId(1),
            rel: RelPath::new(rel).unwrap(),
        }
    }

    fn req(src: &str, dst: &str) -> PlanRequest {
        PlanRequest {
            kind: OperationKind::Move,
            src: scoped(src),
            dst: scoped(dst),
        }
    }

    fn probe(entries: &[(&str, ProbeResult)]) -> MapProbe {
        MapProbe(
            entries
                .iter()
                .map(|(k, v)| (k.as_bytes().to_vec(), v.clone()))
                .collect(),
        )
    }

    #[test]
    fn conflito_de_destino() {
        let p = probe(&[
            (
                "a.txt",
                ProbeResult::Regular {
                    fingerprint: fp(1, 3, "aaa"),
                },
            ),
            (
                "b.txt",
                ProbeResult::Regular {
                    fingerprint: fp(2, 3, "bbb"),
                },
            ),
        ]);
        let plan = build_plan(&[req("a.txt", "b.txt")], &p);
        assert_eq!(plan[0].status, PlanStatus::ConflictDestExists);
    }

    #[test]
    fn hardlink_e_noop() {
        let p = probe(&[
            (
                "a.txt",
                ProbeResult::Regular {
                    fingerprint: fp(1, 3, "aaa"),
                },
            ),
            (
                "g.txt",
                ProbeResult::Regular {
                    fingerprint: fp(1, 3, "aaa"),
                },
            ),
        ]);
        assert_eq!(
            build_plan(&[req("a.txt", "g.txt")], &p)[0].status,
            PlanStatus::SelfNoop
        );
    }

    #[test]
    fn mesmo_caminho_e_self_move() {
        let p = probe(&[(
            "a.txt",
            ProbeResult::Regular {
                fingerprint: fp(1, 3, "aaa"),
            },
        )]);
        assert_eq!(
            build_plan(&[req("a.txt", "a.txt")], &p)[0].status,
            PlanStatus::SelfMove
        );
    }

    #[test]
    fn symlink_rejeitado() {
        let p = probe(&[("link", ProbeResult::Symlink)]);
        assert_eq!(
            build_plan(&[req("link", "x")], &p)[0].status,
            PlanStatus::SourceSymlink
        );
    }

    #[test]
    fn cadeia_e_ordenada_e_destino_ocupado_e_transitorio() {
        let p = probe(&[
            (
                "c1",
                ProbeResult::Regular {
                    fingerprint: fp(1, 1, "1"),
                },
            ),
            (
                "c2",
                ProbeResult::Regular {
                    fingerprint: fp(2, 1, "2"),
                },
            ),
        ]);
        let plan = build_plan(&[req("c1", "c2"), req("c2", "c3")], &p);
        assert_eq!(plan[0].status, PlanStatus::Ok, "{:?}", plan[0].reasons);
        assert_eq!(plan[1].status, PlanStatus::Ok);
        assert_eq!(plan[1].exec_order, Some(0));
        assert_eq!(plan[0].exec_order, Some(1));
    }

    #[test]
    fn ciclo_detectado() {
        let p = probe(&[
            (
                "a",
                ProbeResult::Regular {
                    fingerprint: fp(1, 1, "1"),
                },
            ),
            (
                "b",
                ProbeResult::Regular {
                    fingerprint: fp(2, 1, "2"),
                },
            ),
        ]);
        let plan = build_plan(&[req("a", "b"), req("b", "a")], &p);
        assert!(plan.iter().all(|i| i.status == PlanStatus::Cycle));
    }

    #[test]
    fn duplicidade_de_destino() {
        let p = probe(&[
            (
                "a",
                ProbeResult::Regular {
                    fingerprint: fp(1, 1, "1"),
                },
            ),
            (
                "b",
                ProbeResult::Regular {
                    fingerprint: fp(2, 1, "2"),
                },
            ),
        ]);
        let plan = build_plan(&[req("a", "z"), req("b", "z")], &p);
        assert!(plan.iter().all(|i| i.status == PlanStatus::DuplicateDest));
    }

    #[test]
    fn colisao_nfc() {
        let p = probe(&[
            (
                "a",
                ProbeResult::Regular {
                    fingerprint: fp(1, 1, "1"),
                },
            ),
            (
                "b",
                ProbeResult::Regular {
                    fingerprint: fp(2, 1, "2"),
                },
            ),
        ]);
        let plan = build_plan(&[req("a", "café.txt"), req("b", "cafe\u{301}.txt")], &p);
        assert!(
            plan.iter()
                .all(|i| i.status == PlanStatus::CollisionNormalized)
        );
    }

    #[test]
    fn colisao_por_caixa() {
        let p = probe(&[
            (
                "a",
                ProbeResult::Regular {
                    fingerprint: fp(1, 1, "1"),
                },
            ),
            (
                "b",
                ProbeResult::Regular {
                    fingerprint: fp(2, 1, "2"),
                },
            ),
        ]);
        let plan = build_plan(&[req("a", "Doc.txt"), req("b", "doc.txt")], &p);
        assert!(plan.iter().all(|i| i.status == PlanStatus::CollisionCase));
    }

    #[test]
    fn destino_ocupado_por_symlink() {
        let p = probe(&[
            (
                "a",
                ProbeResult::Regular {
                    fingerprint: fp(1, 1, "1"),
                },
            ),
            ("x", ProbeResult::Symlink),
        ]);
        assert_eq!(
            build_plan(&[req("a", "x")], &p)[0].status,
            PlanStatus::ConflictDestExists
        );
    }

    #[test]
    fn origem_ilegivel_nao_planeja() {
        let p = probe(&[(
            "a",
            ProbeResult::Unreadable {
                detail: "EACCES".into(),
            },
        )]);
        assert_eq!(
            build_plan(&[req("a", "x")], &p)[0].status,
            PlanStatus::SourceUnreadable
        );
    }

    #[test]
    fn nomes_nao_utf8_distintos_nao_colidem_por_lossy() {
        // Os dois nomes viram "x\u{fffd}.txt" em display_lossy; não podem colidir.
        let p = MapProbe(BTreeMap::from([
            (
                b"a\xff.txt".to_vec(),
                ProbeResult::Regular {
                    fingerprint: fp(1, 1, "1"),
                },
            ),
            (
                b"b\xfe.txt".to_vec(),
                ProbeResult::Regular {
                    fingerprint: fp(2, 1, "2"),
                },
            ),
        ]));
        let req1 = PlanRequest {
            kind: OperationKind::Move,
            src: ScopedPath {
                root: RootId(1),
                rel: RelPath::from_db_bytes(b"a\xff.txt").unwrap(),
            },
            dst: ScopedPath {
                root: RootId(2),
                rel: RelPath::from_db_bytes(b"x\xff.txt").unwrap(),
            },
        };
        let req2 = PlanRequest {
            kind: OperationKind::Move,
            src: ScopedPath {
                root: RootId(1),
                rel: RelPath::from_db_bytes(b"b\xfe.txt").unwrap(),
            },
            dst: ScopedPath {
                root: RootId(2),
                rel: RelPath::from_db_bytes(b"x\xfe.txt").unwrap(),
            },
        };
        let plan = build_plan(&[req1, req2], &p);
        assert_eq!(plan[0].status, PlanStatus::Ok, "{:?}", plan[0].reasons);
        assert_eq!(plan[1].status, PlanStatus::Ok, "{:?}", plan[1].reasons);
    }

    #[test]
    fn nome_longo_sinalizado() {
        let p = probe(&[(
            "a",
            ProbeResult::Regular {
                fingerprint: fp(1, 1, "1"),
            },
        )]);
        let long = "x".repeat(300);
        assert_eq!(
            build_plan(&[req("a", &long)], &p)[0].status,
            PlanStatus::NameTooLong
        );
    }

    #[test]
    fn colisao_de_caixa_para_eszett() {
        let p = probe(&[
            (
                "a",
                ProbeResult::Regular {
                    fingerprint: fp(1, 1, "1"),
                },
            ),
            (
                "b",
                ProbeResult::Regular {
                    fingerprint: fp(2, 1, "2"),
                },
            ),
        ]);
        let plan = build_plan(&[req("a", "straße.txt"), req("b", "strasse.txt")], &p);
        assert!(
            plan.iter().all(|i| i.status == PlanStatus::CollisionCase),
            "{:?}",
            plan.iter().map(|i| i.status).collect::<Vec<_>>()
        );
    }

    #[test]
    fn colisao_de_caixa_para_sigma_final() {
        let p = probe(&[
            (
                "a",
                ProbeResult::Regular {
                    fingerprint: fp(1, 1, "1"),
                },
            ),
            (
                "b",
                ProbeResult::Regular {
                    fingerprint: fp(2, 1, "2"),
                },
            ),
        ]);
        // "οδος" com sigma final vs sigma normal
        let plan = build_plan(&[req("a", "οδος.txt"), req("b", "οδοσ.txt")], &p);
        assert!(plan.iter().all(|i| i.status == PlanStatus::CollisionCase));
    }

    #[test]
    fn limite_de_nome_mede_unidades_reais_por_plataforma() {
        use std::ffi::OsStr;
        let long = "x".repeat(130);
        let name = OsStr::new(&long);
        assert_eq!(name_len_units(name, NameEncoding::UnixBytes), 130);
        assert_eq!(name_len_units(name, NameEncoding::WindowsUtf16), 130);
        // A codificação persistida antiga no Windows (BOM + 2 B/unidade) daria
        // 262 > 255 e recusaria um nome válido de 130 caracteres.
        assert!(name_len_units(name, NameEncoding::WindowsUtf16) <= 255);
    }
}
