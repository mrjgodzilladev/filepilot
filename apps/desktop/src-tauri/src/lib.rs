#![deny(unsafe_code)]
//! Camada IPC do spike: comandos puros de validação e um serviço de workspace
//! **somente leitura**.
//!
//! O frontend é tratado como não confiável. Nenhum comando recebe caminho
//! absoluto, abre arquivo por caminho arbitrário, executa processo, cria
//! diretório, move, renomeia ou apaga. Raízes são abertas pelo operador no
//! backend e expostas apenas como IDs opacos.

pub mod ipc;
pub mod workspace;

use serde::Serialize;
use tauri::State;

use ipc::IpcError;

use workspace::{
    DuplicateRequest, DuplicatesView, InventoryView, OperationView, PlanPreviewRequest,
    PlanPreviewView, RootInfo, SearchView, SnapshotView, Workspace,
};

#[derive(Debug, Clone, Serialize)]
pub struct AppInfo {
    pub name: &'static str,
    pub version: &'static str,
    pub phase: &'static str,
    pub m0: bool,
}

#[tauri::command]
fn app_info() -> AppInfo {
    AppInfo {
        name: "FilePilot (codinome interno)",
        version: env!("CARGO_PKG_VERSION"),
        phase: "M0 / spike — leitura somente",
        m0: true,
    }
}

/// Valida um conjunto de regras vindo da WebView. Não toca em arquivos.
#[tauri::command]
fn validate_rule(payload: String) -> Result<serde_json::Value, IpcError> {
    if payload.len() > 1_048_576 {
        return Err(IpcError::invalid_argument("payload excede 1 MiB"));
    }
    let ruleset: fp_domain::RuleSet = serde_json::from_str(&payload)
        .map_err(|err| IpcError::invalid_argument(format!("payload inválido: {err}")))?;
    ruleset
        .validate()
        .map_err(|err| IpcError::invalid_argument(err.to_string()))?;
    Ok(serde_json::json!({ "ok": true, "rules": ruleset.rules.len() }))
}

// --- Workspace somente leitura ------------------------------------------------
// Os wrappers são finos: a lógica e os testes vivem em `workspace`.

#[tauri::command]
fn list_roots(workspace: State<'_, Workspace>) -> Vec<RootInfo> {
    workspace.list_roots()
}

#[tauri::command]
fn scan_root(
    workspace: State<'_, Workspace>,
    root_id: u64,
    rescan: bool,
) -> Result<SnapshotView, IpcError> {
    workspace.scan(root_id, rescan)
}

#[tauri::command]
fn start_scan(workspace: State<'_, Workspace>, root_id: u64) -> Result<OperationView, IpcError> {
    workspace.start_scan(root_id)
}

#[tauri::command]
fn scan_status(
    workspace: State<'_, Workspace>,
    operation_id: u64,
) -> Result<OperationView, IpcError> {
    workspace.scan_status(operation_id)
}

#[tauri::command]
fn cancel_scan(workspace: State<'_, Workspace>, operation_id: u64) -> Result<bool, IpcError> {
    workspace.cancel_scan(operation_id)
}

#[tauri::command]
fn search_entries(
    workspace: State<'_, Workspace>,
    root_id: u64,
    filters: fp_core::query::SearchFilters,
) -> Result<SearchView, IpcError> {
    workspace.search(root_id, &filters)
}

#[tauri::command]
fn storage_inventory(
    workspace: State<'_, Workspace>,
    root_id: u64,
) -> Result<InventoryView, IpcError> {
    workspace.inventory(root_id)
}

#[tauri::command]
fn find_duplicates(
    workspace: State<'_, Workspace>,
    root_id: u64,
    request: DuplicateRequest,
) -> Result<DuplicatesView, IpcError> {
    workspace.duplicates(root_id, &request)
}

#[tauri::command]
fn preview_plan(
    workspace: State<'_, Workspace>,
    root_id: u64,
    request: PlanPreviewRequest,
) -> Result<PlanPreviewView, IpcError> {
    workspace.plan_preview(root_id, &request)
}

pub fn run() {
    tauri::Builder::default()
        .manage(Workspace::from_env())
        .invoke_handler(tauri::generate_handler![
            app_info,
            validate_rule,
            list_roots,
            scan_root,
            start_scan,
            scan_status,
            cancel_scan,
            search_entries,
            storage_inventory,
            find_duplicates,
            preview_plan
        ])
        .run(tauri::generate_context!())
        .expect("falha ao iniciar o spike Tauri");
}

#[cfg(test)]
mod tests {
    fn valid_rule_payload() -> String {
        serde_json::json!({
            "version": 1,
            "rules": [{
                "id": "r1",
                "name": "PDFs",
                "enabled": true,
                "priority": 10,
                "conditions": [{"type": "extension", "ext": "pdf"}],
                "action": {"type": "move", "dest_dir": "Documentos"}
            }]
        })
        .to_string()
    }

    #[test]
    fn regra_valida_aceita() {
        let out = super::validate_rule(valid_rule_payload()).unwrap();
        assert_eq!(out["rules"], 1);
    }

    #[test]
    fn json_malformado_rejeitado() {
        assert!(super::validate_rule("{nao e json".into()).is_err());
    }

    #[test]
    fn destino_absoluto_rejeitado() {
        let payload = valid_rule_payload().replace("\"Documentos\"", "\"/etc\"");
        assert!(super::validate_rule(payload).is_err());
    }

    #[test]
    fn traversal_no_destino_rejeitado() {
        let payload = valid_rule_payload().replace("\"Documentos\"", "\"../../fora\"");
        assert!(super::validate_rule(payload).is_err());
    }

    #[test]
    fn id_duplicado_rejeitado() {
        let payload = serde_json::json!({
            "version": 1,
            "rules": [
                {"id":"r1","name":"a","enabled":true,"priority":1,"conditions":[{"type":"extension","ext":"pdf"}],"action":{"type":"move","dest_dir":"x"}},
                {"id":"r1","name":"b","enabled":true,"priority":2,"conditions":[{"type":"extension","ext":"txt"}],"action":{"type":"move","dest_dir":"y"}}
            ]
        })
        .to_string();
        assert!(super::validate_rule(payload).is_err());
    }

    #[test]
    fn payload_gigante_rejeitado() {
        let payload = "x".repeat(1_048_577);
        assert!(super::validate_rule(payload).is_err());
    }
}
