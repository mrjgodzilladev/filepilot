//! Serviço de workspace **somente leitura** para o IPC do desktop.
//!
//! Contrato de segurança:
//! - o frontend nunca envia nem recebe caminho absoluto: raízes são abertas no
//!   backend (argumentos de inicialização do operador) e identificadas por IDs
//!   opacos; todo caminho no IPC é um [`RelPath`] relativo à raiz;
//! - nenhum comando escreve, move, renomeia ou apaga;
//! - toda resposta é limitada em entradas, resultados, arquivos hasheados e
//!   bytes lidos; limites atingidos são reportados, nunca escondidos;
//! - a varredura não segue symlinks e erros por entrada não interrompem o resto.
//!
//! O executor de produção continua fora deste serviço e bloqueado.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{SystemTime, UNIX_EPOCH};

use fp_core::duplicates::{
    ContentHasher, DuplicateOptions, DuplicateReport, confirm_duplicates, size_candidates,
};
use fp_core::planner::{PathProbe, PlanRequest, ProbeResult, build_plan};
use fp_core::query::{self, Inventory, SearchFilters};
use fp_core::report::{PlanSummary, render_preview, summarize};
use fp_core::scanner::{
    ScanOptions, ScanReport, ScanSignal, ScannedEntry, scan_root, scan_root_controlled,
};
use fp_domain::{
    ContentHash, EntryKind, FileFingerprint, OperationKind, PlanItem, PlanStatus, RelPath,
    RiskLevel, RootId, ScopedPath,
};
use fp_fs::identity::{identify_at, lstat_at};
use fp_fs::resolve::resolve_parent;
use fp_fs::{FsError, RootHandle};

use crate::ipc::{IpcError, IpcErrorCode};
use serde::{Deserialize, Serialize};

/// Teto de entradas por varredura vinda do IPC.
pub const IPC_MAX_ENTRIES: usize = 200_000;
/// Teto de linhas devolvidas por pesquisa.
pub const IPC_MAX_RESULTS: usize = 500;
/// Teto de nomes em uma prévia de plano.
pub const IPC_MAX_PLAN_ITEMS: usize = 500;
/// Teto de arquivos hasheados por detecção de duplicatas.
pub const IPC_MAX_HASHED_FILES: usize = 2_000;
/// Teto de bytes por arquivo hasheado.
pub const IPC_MAX_FILE_BYTES: u64 = 64 * 1024 * 1024;
/// Orçamento total de leitura por chamada de duplicatas.
pub const IPC_HASH_BUDGET_BYTES: u64 = 256 * 1024 * 1024;
/// Varreduras assíncronas simultâneas permitidas.
pub const IPC_MAX_CONCURRENT_SCANS: usize = 2;
/// Operações finalizadas mantidas antes da poda (as mais antigas saem).
const MAX_FINISHED_OPERATIONS: usize = 32;

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_millis() as u64)
}

/// Identificação pública de uma raiz autorizada. `label` é apenas o nome do
/// diretório, nunca o caminho completo.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct RootInfo {
    pub id: u64,
    pub label: String,
}

#[derive(Debug)]
struct RootEntry {
    handle: RootHandle,
    label: String,
}

#[derive(Debug, Clone)]
struct CachedScan {
    entries: Vec<ScannedEntry>,
    regular_files: usize,
    directories: usize,
    symlinks: usize,
    other: usize,
    errors: Vec<String>,
    truncated: bool,
    cancelled: bool,
    scanned_at_unix_ms: u64,
}

impl CachedScan {
    fn from_report(report: ScanReport) -> Self {
        let mut regular_files = 0;
        let mut directories = 0;
        let mut symlinks = 0;
        let mut other = 0;
        for entry in &report.entries {
            match entry.kind {
                EntryKind::Regular => regular_files += 1,
                EntryKind::Directory => directories += 1,
                EntryKind::Symlink => symlinks += 1,
                _ => other += 1,
            }
        }
        Self {
            entries: report.entries,
            regular_files,
            directories,
            symlinks,
            other,
            errors: report.errors.iter().map(|e| e.detail.clone()).collect(),
            truncated: report.truncated,
            cancelled: report.cancelled,
            scanned_at_unix_ms: now_ms(),
        }
    }

    fn view(&self, root_id: u64) -> SnapshotView {
        SnapshotView {
            root_id,
            scanned_at_unix_ms: self.scanned_at_unix_ms,
            entries: self.entries.len(),
            regular_files: self.regular_files,
            directories: self.directories,
            symlinks: self.symlinks,
            other: self.other,
            errors: self.errors.len(),
            error_samples: self.errors.iter().take(5).cloned().collect(),
            truncated: self.truncated,
            cancelled: self.cancelled,
        }
    }
}

/// Resumo de um snapshot de varredura em cache.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SnapshotView {
    pub root_id: u64,
    pub scanned_at_unix_ms: u64,
    pub entries: usize,
    pub regular_files: usize,
    pub directories: usize,
    pub symlinks: usize,
    pub other: usize,
    pub errors: usize,
    pub error_samples: Vec<String>,
    pub truncated: bool,
    pub cancelled: bool,
}

/// Linha de arquivo exposta ao IPC: somente caminho relativo e metadados.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct EntryView {
    pub path: RelPath,
    pub kind: EntryKind,
    pub size: u64,
    pub modified_ns: i64,
    pub nlink: u64,
}

impl EntryView {
    fn from_entry(entry: &ScannedEntry) -> Self {
        Self {
            path: entry.rel.clone(),
            kind: entry.kind,
            size: entry.identity.size,
            modified_ns: entry.identity.mtime_ns,
            nlink: entry.identity.nlink,
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct SearchView {
    pub snapshot: SnapshotView,
    pub matched: usize,
    pub returned: usize,
    pub limited: bool,
    pub entries: Vec<EntryView>,
}

#[derive(Debug, Clone, Serialize)]
pub struct InventoryView {
    pub snapshot: SnapshotView,
    pub inventory: Inventory,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct DuplicateRequest {
    pub max_files: usize,
    pub max_file_bytes: u64,
}

#[derive(Debug, Clone, Serialize)]
pub struct DuplicatesView {
    pub snapshot: SnapshotView,
    pub report: DuplicateReport,
    /// Lembrete explícito para a UI: nada foi apagado.
    pub destructive_action_taken: bool,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PlanPreviewRequest {
    pub dest_dir: RelPath,
    pub names: Vec<RelPath>,
}

#[derive(Debug, Clone, Serialize)]
pub struct PlanItemView {
    pub status: PlanStatus,
    pub kind: OperationKind,
    pub src: RelPath,
    pub dst: RelPath,
    pub reasons: Vec<String>,
    pub risk: RiskLevel,
    pub exec_order: Option<u32>,
}

#[derive(Debug, Clone, Serialize)]
pub struct PlanPreviewView {
    pub snapshot: SnapshotView,
    pub summary: PlanSummary,
    pub markdown: String,
    pub items: Vec<PlanItemView>,
    /// Nomes pedidos que não pertencem ao snapshot (nunca viram item).
    pub rejected: Vec<String>,
}

/// Estado observável de uma varredura assíncrona.
#[derive(Debug, Clone)]
enum ScanOutcome {
    Running,
    Done(SnapshotView),
    Cancelled(SnapshotView),
    Failed(String),
}

/// Varredura em background. Progresso usa atômicos (sem fila de eventos, logo
/// sem crescimento ilimitado); o resultado final fica sob um mutex curto.
#[derive(Debug)]
struct ScanOperation {
    id: u64,
    root_id: u64,
    cancel: AtomicBool,
    entries: AtomicUsize,
    errors: AtomicUsize,
    visited: AtomicUsize,
    outcome: Mutex<ScanOutcome>,
}

impl ScanOperation {
    fn view(&self) -> OperationView {
        let outcome = self.outcome.lock().expect("mutex da operação");
        let (state, snapshot, detail) = match &*outcome {
            ScanOutcome::Running => ("running", None, None),
            ScanOutcome::Done(view) => ("done", Some(view.clone()), None),
            ScanOutcome::Cancelled(view) => ("cancelled", Some(view.clone()), None),
            ScanOutcome::Failed(detail) => ("failed", None, Some(detail.clone())),
        };
        OperationView {
            operation_id: self.id,
            root_id: self.root_id,
            state,
            entries: self.entries.load(Ordering::Relaxed),
            errors: self.errors.load(Ordering::Relaxed),
            visited: self.visited.load(Ordering::Relaxed),
            snapshot,
            detail,
        }
    }

    fn is_finished(&self) -> bool {
        !matches!(
            *self.outcome.lock().expect("mutex da operação"),
            ScanOutcome::Running
        )
    }
}

/// Visão pública de uma operação assíncrona. Não contém caminho de raiz.
#[derive(Debug, Clone, Serialize)]
pub struct OperationView {
    pub operation_id: u64,
    pub root_id: u64,
    /// `running` | `done` | `cancelled` | `failed`.
    pub state: &'static str,
    pub entries: usize,
    pub errors: usize,
    pub visited: usize,
    pub snapshot: Option<SnapshotView>,
    pub detail: Option<String>,
}

/// Raízes autorizadas + cache de varredura + operações assíncronas.
///
/// As raízes são imutáveis depois da inicialização. O cache e o registro de
/// operações são protegidos por mutexes distintos e de vida curta; o trabalho
/// pesado roda fora deles, em threads próprias.
#[derive(Debug)]
pub struct Workspace {
    roots: Vec<RootEntry>,
    scans: Arc<Mutex<BTreeMap<u64, CachedScan>>>,
    operations: Mutex<BTreeMap<u64, Arc<ScanOperation>>>,
    next_operation: AtomicU64,
}

impl Default for Workspace {
    fn default() -> Self {
        Self {
            roots: Vec::new(),
            scans: Arc::new(Mutex::new(BTreeMap::new())),
            operations: Mutex::new(BTreeMap::new()),
            next_operation: AtomicU64::new(1),
        }
    }
}

impl Workspace {
    /// Abre raízes a partir de caminhos do operador. Rejeições são devolvidas
    /// para log local; nunca são expostas pelo IPC.
    #[must_use]
    pub fn from_paths(paths: &[PathBuf]) -> (Self, Vec<String>) {
        let mut workspace = Self::default();
        let mut rejections = Vec::new();
        for path in paths {
            if let Err(err) = workspace.add_root(path) {
                rejections.push(err);
            }
        }
        (workspace, rejections)
    }

    /// `FP_WORKSPACE_ROOTS` (separado por `:` no Unix) e `--root <dir>` repetível.
    /// Caminhos são do operador que iniciou o processo, não do frontend.
    #[must_use]
    pub fn from_env() -> Self {
        let mut paths = Vec::new();
        if let Ok(value) = std::env::var("FP_WORKSPACE_ROOTS") {
            paths.extend(std::env::split_paths(std::ffi::OsStr::new(&value)));
        }
        let args: Vec<String> = std::env::args().collect();
        for pair in args.windows(2) {
            if pair[0] == "--root" {
                paths.push(PathBuf::from(&pair[1]));
            }
        }
        let (workspace, rejections) = Self::from_paths(&paths);
        for rejection in rejections {
            eprintln!("workspace: raiz ignorada: {rejection}");
        }
        workspace
    }

    /// Autoriza uma raiz. Recusa `/` (autorizaria o sistema inteiro), caminhos
    /// inexistentes ou que não sejam diretório. O caminho é canonicalizado uma
    /// vez; a partir daí as operações são ancoradas no descritor.
    pub fn add_root(&mut self, path: &Path) -> Result<RootInfo, String> {
        let canonical = path
            .canonicalize()
            .map_err(|err| format!("{}: {err}", path.display()))?;
        if canonical == Path::new("/") {
            return Err("recusado: autorizar '/' equivale ao sistema inteiro".into());
        }
        if !canonical.is_dir() {
            return Err(format!("{} não é diretório", canonical.display()));
        }
        if let Some(index) = self
            .roots
            .iter()
            .position(|root| root.handle.path() == canonical)
        {
            // Já autorizada: devolve o mesmo ID, sem duplicar descritor.
            return Ok(RootInfo {
                id: index as u64 + 1,
                label: self.roots[index].label.clone(),
            });
        }
        let handle = RootHandle::open(&canonical).map_err(|err| format!("abrir raiz: {err}"))?;
        let label = canonical.file_name().map_or_else(
            || "raiz".to_string(),
            |name| name.to_string_lossy().into_owned(),
        );
        self.roots.push(RootEntry {
            handle,
            label: label.clone(),
        });
        let id = self.roots.len() as u64;
        Ok(RootInfo { id, label })
    }

    #[must_use]
    pub fn list_roots(&self) -> Vec<RootInfo> {
        self.roots
            .iter()
            .enumerate()
            .map(|(index, root)| RootInfo {
                id: index as u64 + 1,
                label: root.label.clone(),
            })
            .collect()
    }

    fn handle(&self, root_id: u64) -> Result<&RootHandle, IpcError> {
        self.roots
            .get(root_id.saturating_sub(1) as usize)
            .filter(|_| root_id >= 1)
            .map(|root| &root.handle)
            .ok_or_else(|| IpcError::root_not_authorized(root_id))
    }

    fn scan_locked(
        &self,
        scans: &mut BTreeMap<u64, CachedScan>,
        root_id: u64,
        rescan: bool,
    ) -> Result<SnapshotView, IpcError> {
        if !rescan && let Some(cached) = scans.get(&root_id) {
            return Ok(cached.view(root_id));
        }
        let handle = self.handle(root_id)?;
        let report = scan_root(
            handle,
            &ScanOptions {
                max_entries: IPC_MAX_ENTRIES,
                exclude_names: Vec::new(),
                ..Default::default()
            },
        )
        .map_err(|err| {
            IpcError::new(IpcErrorCode::ReadFailed, format!("varredura falhou: {err}"))
        })?;
        let cached = CachedScan::from_report(report);
        let view = cached.view(root_id);
        scans.insert(root_id, cached);
        Ok(view)
    }

    /// Varre (ou reaproveita o snapshot) de uma raiz autorizada.
    pub fn scan(&self, root_id: u64, rescan: bool) -> Result<SnapshotView, IpcError> {
        let mut scans = self
            .scans
            .lock()
            .map_err(|_| IpcError::internal("estado do workspace envenenado"))?;
        self.scan_locked(&mut scans, root_id, rescan)
    }

    /// Inicia uma varredura em background. Devolve imediatamente o ID da
    /// operação; progresso e resultado são consultados por `scan_status`.
    pub fn start_scan(&self, root_id: u64) -> Result<OperationView, IpcError> {
        let handle = self
            .handle(root_id)?
            .try_clone()
            .map_err(|err| IpcError::internal(format!("clonar raiz: {err}")))?;
        let mut operations = self
            .operations
            .lock()
            .map_err(|_| IpcError::internal("registro de operações envenenado"))?;
        prune_operations(&mut operations);
        if operations
            .values()
            .filter(|operation| !operation.is_finished())
            .count()
            >= IPC_MAX_CONCURRENT_SCANS
        {
            return Err(IpcError::new(
                IpcErrorCode::ConcurrencyLimit,
                format!("limite de {IPC_MAX_CONCURRENT_SCANS} varreduras simultâneas atingido"),
            ));
        }
        let id = self.next_operation.fetch_add(1, Ordering::Relaxed);
        let operation = Arc::new(ScanOperation {
            id,
            root_id,
            cancel: AtomicBool::new(false),
            entries: AtomicUsize::new(0),
            errors: AtomicUsize::new(0),
            visited: AtomicUsize::new(0),
            outcome: Mutex::new(ScanOutcome::Running),
        });
        let worker = Arc::clone(&operation);
        let scans = Arc::clone(&self.scans);
        let options = ScanOptions {
            max_entries: IPC_MAX_ENTRIES,
            exclude_names: Vec::new(),
            ..Default::default()
        };
        let spawned = std::thread::Builder::new()
            .name(format!("fp-scan-{id}"))
            .spawn(move || {
                let result = scan_root_controlled(&handle, &options, &mut |progress| {
                    worker.entries.store(progress.entries, Ordering::Relaxed);
                    worker.errors.store(progress.errors, Ordering::Relaxed);
                    worker.visited.store(progress.visited, Ordering::Relaxed);
                    if worker.cancel.load(Ordering::Relaxed) {
                        ScanSignal::Cancel
                    } else {
                        ScanSignal::Continue
                    }
                });
                let outcome = match result {
                    Ok(report) => {
                        let cancelled = report.cancelled;
                        let cached = CachedScan::from_report(report);
                        let snapshot = cached.view(root_id);
                        if let Ok(mut scans) = scans.lock() {
                            scans.insert(root_id, cached);
                        }
                        if cancelled {
                            ScanOutcome::Cancelled(snapshot)
                        } else {
                            ScanOutcome::Done(snapshot)
                        }
                    }
                    Err(err) => ScanOutcome::Failed(format!("varredura falhou: {err}")),
                };
                *worker.outcome.lock().expect("mutex da operação") = outcome;
            });
        if let Err(err) = spawned {
            *operation.outcome.lock().expect("mutex da operação") =
                ScanOutcome::Failed(format!("thread não iniciada: {err}"));
            return Err(IpcError::internal(format!(
                "não foi possível iniciar a varredura: {err}"
            )));
        }
        let view = operation.view();
        operations.insert(id, operation);
        Ok(view)
    }

    /// Consulta uma operação. Operações finalizadas podem ser podadas depois de
    /// várias outras; o erro diz isso explicitamente.
    pub fn scan_status(&self, operation_id: u64) -> Result<OperationView, IpcError> {
        let mut operations = self
            .operations
            .lock()
            .map_err(|_| IpcError::internal("registro de operações envenenado"))?;
        prune_operations(&mut operations);
        operations
            .get(&operation_id)
            .map(|operation| operation.view())
            .ok_or_else(|| IpcError::operation_not_found(operation_id))
    }

    /// Sinaliza cancelamento cooperativo. `true` se a operação ainda estava
    /// rodando no momento do pedido; `false` se já terminou.
    pub fn cancel_scan(&self, operation_id: u64) -> Result<bool, IpcError> {
        let operations = self
            .operations
            .lock()
            .map_err(|_| IpcError::internal("registro de operações envenenado"))?;
        let operation = operations
            .get(&operation_id)
            .ok_or_else(|| IpcError::operation_not_found(operation_id))?;
        let was_running = !operation.is_finished();
        operation.cancel.store(true, Ordering::Relaxed);
        Ok(was_running)
    }

    fn with_scan<T>(&self, root_id: u64, f: impl FnOnce(&CachedScan) -> T) -> Result<T, IpcError> {
        let mut scans = self
            .scans
            .lock()
            .map_err(|_| IpcError::internal("estado do workspace envenenado"))?;
        let view = self.scan_locked(&mut scans, root_id, false)?;
        let _ = view;
        let cached = scans
            .get(&root_id)
            .ok_or_else(|| IpcError::internal("snapshot ausente após varredura"))?;
        Ok(f(cached))
    }

    pub fn search(&self, root_id: u64, filters: &SearchFilters) -> Result<SearchView, IpcError> {
        validate_filters(filters)?;
        self.with_scan(root_id, |cached| {
            let matched = query::filter(&cached.entries, filters);
            let limited = matched.len() > IPC_MAX_RESULTS;
            let entries: Vec<EntryView> = matched
                .iter()
                .take(IPC_MAX_RESULTS)
                .map(|entry| EntryView::from_entry(entry))
                .collect();
            SearchView {
                snapshot: cached.view(root_id),
                matched: matched.len(),
                returned: entries.len(),
                limited,
                entries,
            }
        })
    }

    pub fn inventory(&self, root_id: u64) -> Result<InventoryView, IpcError> {
        self.with_scan(root_id, |cached| InventoryView {
            snapshot: cached.view(root_id),
            inventory: query::inventory(&cached.entries),
        })
    }

    /// Detecta possíveis duplicatas. Lê conteúdo no máximo até os limites
    /// públicos; nunca apaga nada.
    pub fn duplicates(
        &self,
        root_id: u64,
        request: &DuplicateRequest,
    ) -> Result<DuplicatesView, IpcError> {
        let options = DuplicateOptions {
            max_groups: 5_000,
            max_files_hashed: request.max_files.clamp(1, IPC_MAX_HASHED_FILES),
            max_file_bytes: request.max_file_bytes.clamp(1, IPC_MAX_FILE_BYTES),
        };
        let handle = self.handle(root_id)?;
        self.with_scan(root_id, |cached| {
            let candidates = size_candidates(&cached.entries);
            let hasher = RootHasher {
                root: handle,
                remaining: std::cell::Cell::new(IPC_HASH_BUDGET_BYTES),
            };
            let report = confirm_duplicates(&candidates, &hasher, options);
            DuplicatesView {
                snapshot: cached.view(root_id),
                report,
                destructive_action_taken: false,
            }
        })
    }

    /// Prévia de movimentação de nomes já vistos no snapshot para `dest_dir`.
    /// O plano é construído por sonda real (lstat) e **nunca executado**.
    pub fn plan_preview(
        &self,
        root_id: u64,
        request: &PlanPreviewRequest,
    ) -> Result<PlanPreviewView, IpcError> {
        if request.names.len() > IPC_MAX_PLAN_ITEMS {
            return Err(IpcError::new(
                IpcErrorCode::ResourceLimit,
                format!("prévia limitada a {IPC_MAX_PLAN_ITEMS} itens por chamada"),
            ));
        }
        // Destino é calculado antes da varredura: um pedido inválido não chega
        // a tocar no filesystem.
        let mut planned: Vec<(RelPath, RelPath)> = Vec::new();
        for name in &request.names {
            let file_name = name.as_path().file_name().unwrap_or_default();
            let dst = RelPath::new(request.dest_dir.as_path().join(file_name)).map_err(|err| {
                IpcError::invalid_argument(format!(
                    "destino inválido para {}: {err}",
                    name.display_lossy()
                ))
            })?;
            planned.push((name.clone(), dst));
        }
        self.with_scan(root_id, |cached| {
            let known: BTreeSet<Vec<u8>> = cached
                .entries
                .iter()
                .map(|entry| entry.rel.to_db_bytes())
                .collect();
            let mut requests = Vec::new();
            let mut rejected = Vec::new();
            for (name, dst_rel) in &planned {
                if !known.contains(&name.to_db_bytes()) {
                    rejected.push(format!(
                        "{}: não pertence ao snapshot atual",
                        name.display_lossy()
                    ));
                    continue;
                }
                requests.push(PlanRequest {
                    kind: OperationKind::Move,
                    src: ScopedPath {
                        root: RootId(root_id),
                        rel: name.clone(),
                    },
                    dst: ScopedPath {
                        root: RootId(root_id),
                        rel: dst_rel.clone(),
                    },
                });
            }
            let probe = WorkspaceProbe { workspace: self };
            let items = build_plan(&requests, &probe);
            let summary = summarize(&items);
            let markdown = render_preview(&items, "raiz autorizada", "mesma raiz");
            PlanPreviewView {
                snapshot: cached.view(root_id),
                summary,
                markdown,
                items: items.iter().map(PlanItemView::from).collect(),
                rejected,
            }
        })
    }
}

/// Mantém no máximo `MAX_FINISHED_OPERATIONS` operações finalizadas.
fn prune_operations(operations: &mut BTreeMap<u64, Arc<ScanOperation>>) {
    let finished: Vec<u64> = operations
        .iter()
        .filter(|(_, operation)| operation.is_finished())
        .map(|(id, _)| *id)
        .collect();
    if finished.len() > MAX_FINISHED_OPERATIONS {
        for id in &finished[..finished.len() - MAX_FINISHED_OPERATIONS] {
            operations.remove(id);
        }
    }
}

fn validate_filters(filters: &SearchFilters) -> Result<(), IpcError> {
    if let Some(name) = &filters.name_contains
        && name.len() > 1024
    {
        return Err(IpcError::invalid_argument(
            "name_contains excede 1024 bytes",
        ));
    }
    if filters.extensions.len() > 64 {
        return Err(IpcError::invalid_argument(
            "máximo de 64 extensões por pesquisa",
        ));
    }
    if filters.extensions.iter().any(|ext| ext.len() > 64) {
        return Err(IpcError::invalid_argument("extensão excede 64 bytes"));
    }
    if filters.kinds.len() > 8 {
        return Err(IpcError::invalid_argument("máximo de 8 tipos por pesquisa"));
    }
    if let (Some(min), Some(max)) = (filters.min_size, filters.max_size)
        && min > max
    {
        return Err(IpcError::invalid_argument("min_size maior que max_size"));
    }
    if let (Some(after), Some(before)) = (filters.modified_after_ns, filters.modified_before_ns)
        && after > before
    {
        return Err(IpcError::invalid_argument("data inicial posterior à final"));
    }
    Ok(())
}

impl From<&PlanItem> for PlanItemView {
    fn from(item: &PlanItem) -> Self {
        Self {
            status: item.status,
            kind: item.kind,
            src: item.src.rel.clone(),
            dst: item.dst.rel.clone(),
            reasons: item.reasons.clone(),
            risk: item.risk,
            exec_order: item.exec_order,
        }
    }
}

/// Hash de conteúdo ancorado na raiz, com orçamento de leitura por chamada.
struct RootHasher<'a> {
    root: &'a RootHandle,
    remaining: std::cell::Cell<u64>,
}

impl ContentHasher for RootHasher<'_> {
    fn hash(&self, rel: &RelPath) -> Result<ContentHash, String> {
        let resolved = resolve_parent(self.root, rel).map_err(|err| err.to_string())?;
        let identity = lstat_at(&resolved.parent, &resolved.name).map_err(|err| err.to_string())?;
        if !identity.is_regular() {
            return Err("não é arquivo regular".into());
        }
        if identity.size > self.remaining.get() {
            return Err(format!(
                "orçamento de leitura esgotado ({} bytes restantes, arquivo de {})",
                self.remaining.get(),
                identity.size
            ));
        }
        let fingerprint =
            identify_at(&resolved.parent, &resolved.name, true).map_err(|err| err.to_string())?;
        // O conteúdo foi lido do fd; se o nome mudou para outro objeto ou o
        // arquivo foi alterado durante a leitura, o hash não é confiável como
        // prova de duplicata.
        let after = lstat_at(&resolved.parent, &resolved.name).map_err(|err| err.to_string())?;
        if !after.same_object(&fingerprint.identity) {
            return Err("arquivo mudou durante o cálculo do hash".into());
        }
        self.remaining
            .set(self.remaining.get().saturating_sub(identity.size));
        fingerprint
            .content
            .ok_or_else(|| "hash de conteúdo ausente".to_string())
    }
}

/// Sonda real de caminhos relativos às raízes autorizadas. Somente leitura.
struct WorkspaceProbe<'a> {
    workspace: &'a Workspace,
}

impl PathProbe for WorkspaceProbe<'_> {
    fn inspect(&self, path: &ScopedPath) -> ProbeResult {
        let Ok(root) = self.workspace.handle(path.root.0) else {
            return ProbeResult::RootInvalid;
        };
        let resolved = match resolve_parent(root, &path.rel) {
            Ok(resolved) => resolved,
            Err(FsError::Io(err)) if err.kind() == std::io::ErrorKind::NotFound => {
                return ProbeResult::ParentMissing;
            }
            Err(FsError::PathPolicy(detail)) => return ProbeResult::InvalidPath { detail },
            Err(err) => {
                return ProbeResult::Unreadable {
                    detail: err.to_string(),
                };
            }
        };
        match lstat_at(&resolved.parent, &resolved.name) {
            Ok(identity) if identity.is_regular() => ProbeResult::Regular {
                fingerprint: FileFingerprint {
                    identity,
                    content: None,
                },
            },
            Ok(identity) if identity.is_symlink() => ProbeResult::Symlink,
            Ok(identity) if identity.is_dir() => ProbeResult::NotRegular {
                kind: "diretório".into(),
            },
            Ok(_) => ProbeResult::NotRegular {
                kind: "especial".into(),
            },
            Err(FsError::Io(err)) if err.kind() == std::io::ErrorKind::NotFound => {
                ProbeResult::Missing
            }
            Err(err) => ProbeResult::Unreadable {
                detail: err.to_string(),
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::ffi::OsStrExt;
    use std::time::{SystemTime, UNIX_EPOCH};

    struct TempTree(PathBuf);

    impl TempTree {
        fn new(name: &str) -> Self {
            let nanos = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map_or(0, |d| d.as_nanos());
            let base = PathBuf::from("/tmp/opencode");
            std::fs::create_dir_all(&base).unwrap();
            let dir = base.join(format!("fp-ws-{name}-{}-{nanos}", std::process::id()));
            std::fs::create_dir_all(&dir).unwrap();
            Self(dir)
        }

        fn path(&self) -> &Path {
            &self.0
        }

        fn write(&self, rel: &str, data: &[u8]) -> PathBuf {
            let path = self.0.join(rel);
            if let Some(parent) = path.parent() {
                std::fs::create_dir_all(parent).unwrap();
            }
            std::fs::write(&path, data).unwrap();
            path
        }
    }

    impl Drop for TempTree {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    fn workspace(tree: &TempTree) -> Workspace {
        let (ws, rejections) = Workspace::from_paths(&[tree.path().to_path_buf()]);
        assert!(rejections.is_empty(), "{rejections:?}");
        ws
    }

    fn files(tree: &TempTree) {
        tree.write("src/a.txt", b"AAA");
        tree.write("src/b.txt", b"BBB");
        tree.write("docs/relatorio.pdf", b"PDF");
        tree.write("docs/nota.txt", b"nota");
    }

    #[test]
    fn recusa_raiz_slash_e_arquivo_comum() {
        let mut ws = Workspace::default();
        assert!(ws.add_root(Path::new("/")).is_err());
        let tree = TempTree::new("file-root");
        let file = tree.write("arquivo.txt", b"x");
        assert!(ws.add_root(&file).is_err());
        assert!(ws.add_root(&tree.path().join("nao-existe")).is_err());
    }

    #[test]
    fn id_de_raiz_e_estavel_e_sem_caminho_absoluto() {
        let tree = TempTree::new("roots");
        let mut ws = Workspace::default();
        let first = ws.add_root(tree.path()).unwrap();
        let again = ws.add_root(tree.path()).unwrap();
        assert_eq!(first, again);
        assert_eq!(ws.list_roots().len(), 1);
        let json = serde_json::to_string(&ws.list_roots()).unwrap();
        assert!(!json.contains(tree.path().to_str().unwrap()), "{json}");
        assert!(!json.contains('/'));
    }

    #[test]
    fn scan_conta_tipos_e_nao_segue_symlink() {
        let tree = TempTree::new("scan");
        files(&tree);
        let outside = TempTree::new("scan-outside");
        std::fs::write(outside.path().join("segredo.txt"), b"x").unwrap();
        std::os::unix::fs::symlink(outside.path(), tree.path().join("link")).unwrap();
        let ws = workspace(&tree);
        let snapshot = ws.scan(1, false).unwrap();
        assert_eq!(snapshot.regular_files, 4);
        assert_eq!(snapshot.symlinks, 1);
        assert!(!snapshot.truncated);
        // o snapshot é reaproveitado
        assert_eq!(ws.scan(1, false).unwrap(), snapshot);
        assert!(ws.scan(1, true).unwrap().scanned_at_unix_ms >= snapshot.scanned_at_unix_ms);
    }

    #[test]
    fn search_filtra_e_limita() {
        let tree = TempTree::new("search");
        files(&tree);
        let ws = workspace(&tree);
        let filters = SearchFilters {
            extensions: vec!["txt".into()],
            ..Default::default()
        };
        let view = ws.search(1, &filters).unwrap();
        assert_eq!(view.matched, 3);
        assert_eq!(view.returned, 3);
        assert!(!view.limited);
        assert!(
            view.entries
                .iter()
                .all(|entry| entry.path.display_lossy().ends_with(".txt"))
        );
        assert!(ws.search(99, &filters).is_err());
    }

    #[test]
    fn filtros_invalidos_sao_rejeitados_antes_de_varrer() {
        let tree = TempTree::new("invalid");
        files(&tree);
        let ws = workspace(&tree);
        let filters = SearchFilters {
            min_size: Some(10),
            max_size: Some(1),
            ..Default::default()
        };
        assert!(ws.search(1, &filters).is_err());
        let filters = SearchFilters {
            name_contains: Some("x".repeat(2000)),
            ..Default::default()
        };
        assert!(ws.search(1, &filters).is_err());
    }

    #[test]
    fn inventario_do_snapshot() {
        let tree = TempTree::new("inventory");
        files(&tree);
        let ws = workspace(&tree);
        let view = ws.inventory(1).unwrap();
        assert_eq!(view.inventory.regular_files, 4);
        assert_eq!(view.inventory.unique_bytes, 3 + 3 + 3 + 4);
        assert!(view.inventory.by_extension.contains_key("txt"));
        assert!(view.inventory.by_extension.contains_key("pdf"));
    }

    #[test]
    fn duplicatas_confirma_conteudo_e_nunca_apaga() {
        let tree = TempTree::new("dups");
        tree.write("a.bin", b"0123456789");
        tree.write("b.bin", b"0123456789");
        tree.write("c.bin", b"9876543210");
        let ws = workspace(&tree);
        let view = ws
            .duplicates(
                1,
                &DuplicateRequest {
                    max_files: 10,
                    max_file_bytes: 1024,
                },
            )
            .unwrap();
        assert!(!view.destructive_action_taken);
        assert_eq!(view.report.groups.len(), 1);
        assert_eq!(view.report.groups[0].paths.len(), 2);
        assert_eq!(view.report.potential_reclaim_bytes, 10);
        assert_eq!(
            std::fs::read(tree.path().join("a.bin")).unwrap(),
            b"0123456789"
        );
        assert_eq!(
            std::fs::read(tree.path().join("b.bin")).unwrap(),
            b"0123456789"
        );
    }

    #[test]
    fn arquivo_removido_depois_do_snapshot_vira_erro_de_hash() {
        let tree = TempTree::new("removed");
        tree.write("a.bin", b"0123456789");
        tree.write("b.bin", b"0123456789");
        let ws = workspace(&tree);
        ws.scan(1, false).unwrap();
        std::fs::remove_file(tree.path().join("b.bin")).unwrap();
        let view = ws
            .duplicates(
                1,
                &DuplicateRequest {
                    max_files: 10,
                    max_file_bytes: 1024,
                },
            )
            .unwrap();
        assert_eq!(view.report.errors.len(), 1);
        assert!(
            view.report
                .groups
                .iter()
                .all(|g| g.confidence == fp_core::duplicates::DuplicateConfidence::SameSizeOnly)
        );
    }

    #[test]
    fn nao_utf8_preservado_no_dto() {
        let tree = TempTree::new("nonutf8");
        let name = std::ffi::OsStr::from_bytes(b"nao-utf8-\xff.txt");
        std::fs::write(tree.path().join(name), b"x").unwrap();
        let ws = workspace(&tree);
        let view = ws.search(1, &SearchFilters::default()).unwrap();
        let json = serde_json::to_string(&view).unwrap();
        assert!(json.contains("$fp-bytes-hex"), "{json}");
        assert!(!json.contains('\u{fffd}'), "{json}");
    }

    #[test]
    fn previa_do_plano_explica_conflito_e_nao_executa() {
        let tree = TempTree::new("plan");
        tree.write("src/a.txt", b"AAA");
        tree.write("src/b.txt", b"BBB");
        tree.write("dest/a.txt", b"existente");
        let ws = workspace(&tree);
        let view = ws
            .plan_preview(
                1,
                &PlanPreviewRequest {
                    dest_dir: RelPath::new("dest").unwrap(),
                    names: vec![
                        RelPath::new("src/a.txt").unwrap(),
                        RelPath::new("src/b.txt").unwrap(),
                    ],
                },
            )
            .unwrap();
        assert_eq!(view.summary.total, 2);
        assert_eq!(view.summary.ok, 1);
        assert_eq!(view.summary.blocked, 1);
        assert!(view.markdown.contains("NENHUMA ALTERAÇÃO"));
        // nenhum efeito: as origens continuam onde estavam
        assert!(tree.path().join("src/a.txt").exists());
        assert!(tree.path().join("src/b.txt").exists());
    }

    #[test]
    fn previa_no_proprio_diretorio_e_self_move_e_nome_desconhecido_e_rejeitado() {
        let tree = TempTree::new("cycle");
        tree.write("dir/a.txt", b"A");
        tree.write("dir/b.txt", b"B");
        let ws = workspace(&tree);
        let view = ws
            .plan_preview(
                1,
                &PlanPreviewRequest {
                    dest_dir: RelPath::new("dir").unwrap(),
                    names: vec![
                        RelPath::new("dir/a.txt").unwrap(),
                        RelPath::new("dir/b.txt").unwrap(),
                    ],
                },
            )
            .unwrap();
        // mover para o próprio diretório não é ciclo: é no-op explícito
        assert_eq!(view.summary.total, 2);
        assert_eq!(
            view.items
                .iter()
                .filter(|i| i.status == PlanStatus::SelfMove)
                .count(),
            2
        );

        let view = ws
            .plan_preview(
                1,
                &PlanPreviewRequest {
                    dest_dir: RelPath::new("dir").unwrap(),
                    names: vec![RelPath::new("nao-existe.txt").unwrap()],
                },
            )
            .unwrap();
        assert_eq!(view.summary.total, 0);
        assert_eq!(view.rejected.len(), 1);
        assert!(!view.markdown.is_empty());
    }

    #[test]
    fn payload_com_traversal_nao_desserializa() {
        let payload = r#"{"dest_dir":"../fora","names":["a.txt"]}"#;
        assert!(serde_json::from_str::<PlanPreviewRequest>(payload).is_err());
        let payload = r#"{"dest_dir":"/etc","names":["a.txt"]}"#;
        assert!(serde_json::from_str::<PlanPreviewRequest>(payload).is_err());
        let payload = r#"{"dest_dir":"dest","names":["a.txt"],"extra":1}"#;
        assert!(serde_json::from_str::<PlanPreviewRequest>(payload).is_err());
    }

    #[test]
    fn permissoes_negadas_aparecem_como_erro() {
        use std::os::unix::fs::PermissionsExt;
        let tree = TempTree::new("perm");
        tree.write("bloqueado/x.txt", b"x");
        let blocked = tree.path().join("bloqueado");
        std::fs::set_permissions(&blocked, std::fs::Permissions::from_mode(0o000)).unwrap();
        if std::fs::read_dir(&blocked).is_ok() {
            std::fs::set_permissions(&blocked, std::fs::Permissions::from_mode(0o755)).unwrap();
            return;
        }
        let ws = workspace(&tree);
        let snapshot = ws.scan(1, false).unwrap();
        assert!(snapshot.errors >= 1);
        std::fs::set_permissions(&blocked, std::fs::Permissions::from_mode(0o755)).unwrap();
    }

    fn wait_operation(ws: &Workspace, id: u64) -> OperationView {
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
        loop {
            let view = ws.scan_status(id).unwrap();
            if view.state != "running" {
                return view;
            }
            assert!(
                std::time::Instant::now() < deadline,
                "operação não terminou: {view:?}"
            );
            std::thread::sleep(std::time::Duration::from_millis(2));
        }
    }

    #[test]
    fn varredura_assincrona_conclui_e_alimenta_o_cache() {
        let tree = TempTree::new("async");
        files(&tree);
        let ws = workspace(&tree);
        let started = ws.start_scan(1).unwrap();
        assert_eq!(started.state, "running");
        assert_eq!(started.root_id, 1);
        let done = wait_operation(&ws, started.operation_id);
        assert_eq!(done.state, "done", "{done:?}");
        assert_eq!(done.snapshot.unwrap().regular_files, 4);
        assert!(done.visited >= done.entries);
        // o snapshot assíncrono é o mesmo cache usado pelas consultas
        assert_eq!(ws.inventory(1).unwrap().inventory.regular_files, 4);
        // operação finalizada não pode ser "cancelada"
        assert!(!ws.cancel_scan(started.operation_id).unwrap());
        assert!(ws.scan_status(9999).is_err());
    }

    #[test]
    fn cancelamento_e_isolado_por_operacao() {
        // Sem depender da corrida real: a operação é montada manualmente e o
        // efeito do sinal é observado no estado interno.
        let ws = Workspace::default();
        let operation = Arc::new(ScanOperation {
            id: 42,
            root_id: 1,
            cancel: AtomicBool::new(false),
            entries: AtomicUsize::new(3),
            errors: AtomicUsize::new(0),
            visited: AtomicUsize::new(5),
            outcome: Mutex::new(ScanOutcome::Running),
        });
        ws.operations
            .lock()
            .unwrap()
            .insert(42, Arc::clone(&operation));
        let other = Arc::new(ScanOperation {
            id: 43,
            root_id: 1,
            cancel: AtomicBool::new(false),
            entries: AtomicUsize::new(0),
            errors: AtomicUsize::new(0),
            visited: AtomicUsize::new(0),
            outcome: Mutex::new(ScanOutcome::Running),
        });
        ws.operations.lock().unwrap().insert(43, Arc::clone(&other));

        assert!(ws.cancel_scan(42).unwrap());
        assert!(operation.cancel.load(Ordering::Relaxed));
        assert!(
            !other.cancel.load(Ordering::Relaxed),
            "cancelamento vazou para outra operação"
        );

        // ao finalizar, o sinal deixa de ser reportado como ativo
        *operation.outcome.lock().unwrap() = ScanOutcome::Failed("parada".into());
        assert!(!ws.cancel_scan(42).unwrap());
        let view = ws.scan_status(42).unwrap();
        assert_eq!(view.state, "failed");
        assert_eq!(view.entries, 3);
        assert_eq!(view.visited, 5);
    }

    #[test]
    fn varredura_em_andamento_pode_ser_cancelada_ou_terminar() {
        // Aceita explicitamente a corrida de fronteira: se o cancelamento foi
        // aceito como "em andamento", o scanner deve observar a flag (ele a
        // checa a cada entrada); se já terminou, o resultado íntegro é válido.
        let tree = TempTree::new("cancel-async");
        for i in 0..2_000 {
            tree.write(&format!("f{i:04}.txt"), b"x");
        }
        let ws = workspace(&tree);
        let started = ws.start_scan(1).unwrap();
        let was_running = ws.cancel_scan(started.operation_id).unwrap();
        let final_view = wait_operation(&ws, started.operation_id);
        if was_running {
            assert_eq!(final_view.state, "cancelled", "{final_view:?}");
            assert!(final_view.snapshot.is_some());
        } else {
            assert_eq!(final_view.state, "done", "{final_view:?}");
        }
    }

    fn fake_operation(id: u64) -> Arc<ScanOperation> {
        Arc::new(ScanOperation {
            id,
            root_id: 1,
            cancel: AtomicBool::new(false),
            entries: AtomicUsize::new(0),
            errors: AtomicUsize::new(0),
            visited: AtomicUsize::new(0),
            outcome: Mutex::new(ScanOutcome::Running),
        })
    }

    #[test]
    fn erros_do_ipc_tem_codigos_estaveis() {
        let tree = TempTree::new("codes");
        files(&tree);
        let ws = workspace(&tree);
        assert_eq!(
            ws.search(99, &SearchFilters::default()).unwrap_err().code,
            IpcErrorCode::RootNotAuthorized
        );
        assert_eq!(
            ws.scan_status(9999).unwrap_err().code,
            IpcErrorCode::OperationNotFound
        );
        assert_eq!(
            ws.cancel_scan(9999).unwrap_err().code,
            IpcErrorCode::OperationNotFound
        );
        let invalid = SearchFilters {
            min_size: Some(10),
            max_size: Some(1),
            ..Default::default()
        };
        assert_eq!(
            ws.search(1, &invalid).unwrap_err().code,
            IpcErrorCode::InvalidArgument
        );
        let too_many = PlanPreviewRequest {
            dest_dir: RelPath::new("dest").unwrap(),
            names: (0..=IPC_MAX_PLAN_ITEMS)
                .map(|i| RelPath::new(format!("f{i}")).unwrap())
                .collect(),
        };
        let error = ws.plan_preview(1, &too_many).unwrap_err();
        assert_eq!(error.code, IpcErrorCode::ResourceLimit);
        let json = serde_json::to_string(&error).unwrap();
        assert!(json.contains("RESOURCE_LIMIT"), "{json}");
        assert!(!json.contains("/home"), "{json}");
    }

    #[test]
    fn terceira_varredura_acima_do_limite_e_recusada() {
        let tree = TempTree::new("limit-async");
        files(&tree);
        let ws = workspace(&tree);
        let operations: Vec<Arc<ScanOperation>> = (0..IPC_MAX_CONCURRENT_SCANS as u64)
            .map(|i| fake_operation(100 + i))
            .collect();
        {
            let mut map = ws.operations.lock().unwrap();
            for operation in &operations {
                map.insert(operation.id, Arc::clone(operation));
            }
        }
        assert_eq!(
            ws.start_scan(1).unwrap_err().code,
            IpcErrorCode::ConcurrencyLimit
        );
        *operations[0].outcome.lock().unwrap() = ScanOutcome::Failed("teste".into());
        let started = ws.start_scan(1).unwrap();
        assert_eq!(wait_operation(&ws, started.operation_id).state, "done");
    }

    #[test]
    fn cancelamento_repetido_e_apos_conclusao() {
        let ws = Workspace::default();
        let operation = fake_operation(50);
        ws.operations
            .lock()
            .unwrap()
            .insert(50, Arc::clone(&operation));
        assert!(ws.cancel_scan(50).unwrap());
        // repetido enquanto roda: idempotente, continua "em andamento"
        assert!(ws.cancel_scan(50).unwrap());
        assert!(operation.cancel.load(Ordering::Relaxed));
        *operation.outcome.lock().unwrap() = ScanOutcome::Failed("fim".into());
        assert!(!ws.cancel_scan(50).unwrap());
    }

    #[test]
    fn poda_mantem_as_operacoes_finalizadas_mais_recentes() {
        let ws = Workspace::default();
        let total = MAX_FINISHED_OPERATIONS as u64 + 5;
        {
            let mut map = ws.operations.lock().unwrap();
            for id in 1..=total {
                let operation = fake_operation(id);
                *operation.outcome.lock().unwrap() = ScanOutcome::Failed("fim".into());
                map.insert(id, operation);
            }
        }
        // consultar a mais recente dispara a poda
        assert!(ws.scan_status(total).is_ok());
        assert!(ws.scan_status(5).is_err(), "as 5 mais antigas devem sair");
        assert!(ws.scan_status(6).is_ok());
    }

    #[test]
    fn varredura_assincrona_com_erros_parciais_conclui() {
        use std::os::unix::fs::PermissionsExt;
        let tree = TempTree::new("async-errors");
        tree.write("ok.txt", b"x");
        tree.write("bloqueado/x.txt", b"x");
        let blocked = tree.path().join("bloqueado");
        std::fs::set_permissions(&blocked, std::fs::Permissions::from_mode(0o000)).unwrap();
        if std::fs::read_dir(&blocked).is_ok() {
            std::fs::set_permissions(&blocked, std::fs::Permissions::from_mode(0o755)).unwrap();
            return;
        }
        let ws = workspace(&tree);
        let started = ws.start_scan(1).unwrap();
        let done = wait_operation(&ws, started.operation_id);
        assert_eq!(done.state, "done", "{done:?}");
        assert!(done.snapshot.unwrap().errors >= 1);
        std::fs::set_permissions(&blocked, std::fs::Permissions::from_mode(0o755)).unwrap();
    }

    #[test]
    fn diretorio_removido_durante_varredura_nao_panica() {
        let tree = TempTree::new("async-mutate");
        for i in 0..2_000 {
            tree.write(&format!("d{}/f{i}.txt", i % 20), b"x");
        }
        let ws = workspace(&tree);
        let started = ws.start_scan(1).unwrap();
        let _ = std::fs::remove_dir_all(tree.path().join("d0"));
        let done = wait_operation(&ws, started.operation_id);
        assert!(matches!(done.state, "done" | "cancelled"), "{done:?}");
        // chegar aqui sem pânico é o resultado esperado
    }
}
