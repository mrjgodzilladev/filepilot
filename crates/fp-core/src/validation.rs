//! Validação de payloads IPC. O frontend é tratado como não confiável: nada aqui
//! aceita caminho absoluto, `..`, NUL, payload gigante ou id de raiz inválido.

use fp_domain::{DomainError, RelPath};
use serde::Deserialize;

pub const MAX_PLAN_ITEMS: usize = 10_000;
pub const MAX_STRING_BYTES: usize = 4096;
pub const MAX_PAYLOAD_BYTES: usize = 4 * 1024 * 1024;

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, serde::Serialize)]
pub struct PreviewItem {
    pub src_root: u64,
    pub src_rel: String,
    pub dst_root: u64,
    pub dst_rel: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct PreviewRequest {
    pub items: Vec<PreviewItem>,
}

/// Valida o JSON recebido do frontend antes de qualquer uso.
pub fn validate_preview_request(json: &str) -> Result<PreviewRequest, DomainError> {
    if json.len() > MAX_PAYLOAD_BYTES {
        return Err(DomainError::InvalidPayload(format!(
            "payload excede {} bytes",
            MAX_PAYLOAD_BYTES
        )));
    }
    let request: PreviewRequest = serde_json::from_str(json)
        .map_err(|err| DomainError::InvalidPayload(format!("JSON inválido: {err}")))?;
    if request.items.is_empty() {
        return Err(DomainError::InvalidPayload("lista de itens vazia".into()));
    }
    if request.items.len() > MAX_PLAN_ITEMS {
        return Err(DomainError::InvalidPayload(format!(
            "mais de {} itens",
            MAX_PLAN_ITEMS
        )));
    }
    for (index, item) in request.items.iter().enumerate() {
        if item.src_root == 0 || item.dst_root == 0 {
            return Err(DomainError::InvalidPayload(format!(
                "item {index}: id de raiz 0 é reservado"
            )));
        }
        for (label, value) in [("origem", &item.src_rel), ("destino", &item.dst_rel)] {
            if value.len() > MAX_STRING_BYTES {
                return Err(DomainError::InvalidPayload(format!(
                    "item {index}: {label} excede {MAX_STRING_BYTES} bytes"
                )));
            }
            RelPath::new(value).map_err(|err| {
                DomainError::InvalidPayload(format!("item {index}: {label} inválido: {err}"))
            })?;
        }
    }
    Ok(request)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn one(src: &str, dst: &str) -> String {
        format!(
            r#"{{"items":[{{"src_root":1,"src_rel":{},"dst_root":2,"dst_rel":{}}}]}}"#,
            serde_json::to_string(src).unwrap(),
            serde_json::to_string(dst).unwrap()
        )
    }

    #[test]
    fn payload_valido_aceito() {
        let req = validate_preview_request(&one("Downloads/a.pdf", "Documentos/a.pdf")).unwrap();
        assert_eq!(req.items.len(), 1);
    }

    #[test]
    fn caminho_absoluto_rejeitado() {
        assert!(validate_preview_request(&one("/etc/passwd", "x")).is_err());
    }

    #[test]
    fn traversal_rejeitado() {
        assert!(validate_preview_request(&one("a/../../b", "x")).is_err());
    }

    #[test]
    fn nul_rejeitado() {
        assert!(validate_preview_request(&one("a\u{0000}b", "x")).is_err());
    }

    #[test]
    fn raiz_zero_rejeitada() {
        let json = r#"{"items":[{"src_root":0,"src_rel":"a","dst_root":2,"dst_rel":"b"}]}"#;
        assert!(validate_preview_request(json).is_err());
    }

    #[test]
    fn payload_grande_rejeitado() {
        let big = "x".repeat(MAX_PAYLOAD_BYTES + 1);
        assert!(validate_preview_request(&big).is_err());
    }

    #[test]
    fn lista_vazia_rejeitada() {
        assert!(validate_preview_request(r#"{"items":[]}"#).is_err());
    }

    #[test]
    fn itens_demais_rejeitados() {
        let item = PreviewItem {
            src_root: 1,
            src_rel: "a".into(),
            dst_root: 2,
            dst_rel: "b".into(),
        };
        let req = PreviewRequest {
            items: vec![item; MAX_PLAN_ITEMS + 1],
        };
        let json = serde_json::json!({"items": req.items}).to_string();
        assert!(validate_preview_request(&json).is_err());
    }

    #[test]
    fn json_malformado_rejeitado() {
        assert!(validate_preview_request("{nao e json").is_err());
    }
}
