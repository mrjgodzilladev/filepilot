#!/usr/bin/env python3
"""Gera crates/fp-core/src/casefold.rs a partir da base Unicode do Python.

Proveniência: Python 3.14 / unicodedata (versão impressa na saída). Só entram
caracteres cujo `casefold()` difere de `lower()`; o restante é coberto por
`str::to_lowercase()` do Rust na função `fold_case`.
"""
import unicodedata
from pathlib import Path

rows = []
for cp in range(0x110000):
    if 0xD800 <= cp <= 0xDFFF:
        continue
    ch = chr(cp)
    folded = ch.casefold()
    if folded != ch.lower():
        rows.append((cp, folded))

def lit(text: str) -> str:
    return '"' + "".join(f"\\u{{{ord(c):x}}}" for c in text) + '"'

out = [
    "//! Tabela de case folding Unicode gerada automaticamente.",
    "//!",
    f"//! Fonte: base Unicode do Python 3.14 (`unicodedata` {unicodedata.unidata_version}).",
    "//! Gerador: `docs/governance/fp-gov-003b/evidence/scripts/generate_casefold.py`.",
    "//! Cada entrada mapeia um caractere para seu `casefold()` quando difere de",
    "//! `lower()`. O restante é coberto por `str::to_lowercase()`.",
    "//!",
    "//! Dados derivados da base Unicode (Unicode License, ver THIRD_PARTY_NOTICES).",
    "",
    "/// Pares (codepoint, dobra) ordenados por codepoint.",
    f"pub const SPECIAL_FOLDS: &[(u32, &str)] = &[",
]
for cp, folded in rows:
    out.append(f"    (0x{cp:04X}, {lit(folded)}),")
out += [
    "];",
    "",
    "/// Mede o tamanho da tabela (usado em teste de sanidade).",
    "#[must_use]",
    "pub fn special_fold_count() -> usize {",
    "    SPECIAL_FOLDS.len()",
    "}",
    "",
]
Path("crates/fp-core/src/casefold.rs").write_text("\n".join(out), encoding="utf-8")
print(f"{len(rows)} entradas; Unicode {unicodedata.unidata_version}")
