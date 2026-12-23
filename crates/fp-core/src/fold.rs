//! Chave de comparação textual com case folding Unicode.
//!
//! Isto **não** é identidade de arquivo, autorização nem resolução de caminho:
//! serve para pesquisa e para detectar colisões de destino. O caminho efetivo
//! continua sendo os bytes originais do filesystem.
//!
//! A tabela especial vem de [`crate::casefold`] (Unicode 16 via Python 3.14);
//! o restante é coberto por `str::to_lowercase()` do Rust.

use unicode_normalization::UnicodeNormalization;

use crate::casefold::SPECIAL_FOLDS;

/// NFC + minúsculas + tabela de dobras especiais.
///
/// É uma aproximação documentada de `CaseFolding.txt`: cobre as dobras que
/// `to_lowercase` não faz (por exemplo `ß`→`ss`, `ς`→`σ`, ligaduras). Não
/// promete equivalência do filesystem.
#[must_use]
pub fn fold_case(text: &str) -> String {
    let normalized: String = text.nfc().collect();
    let lowered = normalized.to_lowercase();
    let mut out = String::with_capacity(lowered.len());
    for ch in lowered.chars() {
        match SPECIAL_FOLDS.binary_search_by_key(&(ch as u32), |(cp, _)| *cp) {
            Ok(index) => out.push_str(SPECIAL_FOLDS[index].1),
            Err(_) => out.push(ch),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dobras_multi_caractere() {
        assert_eq!(fold_case("ß"), "ss");
        assert_eq!(fold_case("ẞ"), "ss");
        assert_eq!(fold_case("Straße"), "strasse");
        assert_eq!(fold_case("ﬁ"), "fi");
        assert_eq!(fold_case("ﬀ"), "ff");
    }

    #[test]
    fn sigma_final_e_normal() {
        assert_eq!(fold_case("Σ"), "σ");
        assert_eq!(fold_case("ς"), "σ");
        assert_eq!(fold_case("ΟΣ"), "οσ");
        assert_eq!(fold_case("οδος"), "οδοσ");
    }

    #[test]
    fn turco_i_com_ponto() {
        assert_eq!(fold_case("İ"), "i\u{307}");
    }

    #[test]
    fn nfc_e_nfd_equivalem_na_chave() {
        assert_eq!(fold_case("café"), fold_case("cafe\u{301}"));
        assert_eq!(fold_case("CAFÉ"), "café");
    }

    #[test]
    fn idempotente_em_amostra() {
        for sample in ["ß", "ΟΣ", "ﬁ", "İ", "café", "A-B_c", "ẞΣ"] {
            let once = fold_case(sample);
            assert_eq!(fold_case(&once), once, "{sample}");
        }
    }

    #[test]
    fn ascii_puro_permanece() {
        assert_eq!(fold_case("relatorio_2026-12.txt"), "relatorio_2026-12.txt");
    }

    #[test]
    fn tabela_nao_foi_truncada() {
        // Unicode 16.0.0: 297 caracteres com dobra especial.
        assert_eq!(crate::casefold::special_fold_count(), 297);
    }
}
