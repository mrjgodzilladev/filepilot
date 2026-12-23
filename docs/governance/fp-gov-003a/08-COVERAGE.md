# 08 — Cobertura de testes medida

- **Data:** 2026-12-23
- **Ferramenta:** `llvm-cov`/`llvm-profdata` 23.1.5 do sistema (mesma LLVM do
  rustc 1.100.1). `cargo-llvm-cov` não está instalado.
- **Método:** `RUSTFLAGS="-C instrument-coverage"`, `LLVM_PROFILE_FILE`,
  `cargo test --workspace`, merge de **498** arquivos `.profraw`, 12 binários de
  teste, relatório com `--ignore-filename-regex` para registry, rustup, target,
  `tests/` de integração e schemas gerados.
- **Artefatos:** `evidence/coverage-report.txt`, `evidence/coverage.lcov`.

## 1. Totais

| Métrica | Coberto | Total | Percentual |
|---|---:|---:|---:|
| Linhas | 4.762 | 5.799 | **82,12%** |
| Funções | 509 | 633 | **80,41%** |
| Regiões | 5.506 | 6.856 | **80,31%** |

Branch coverage não é oferecida pelo `llvm-cov` para Rust (coluna vazia): não se
declare cobertura de branches.

## 2. Por módulo (linhas)

| Módulo | Cobertas / total | % |
|---|---:|---:|
| `fp-core/src/duplicates.rs` | 258 / 258 | **100,00%** |
| `fp-core/src/report.rs` | 202 / 207 | **97,58%** |
| `fp-core/src/planner.rs` | 556 / 595 | **93,45%** |
| `fp-core/src/query.rs` | 364 / 392 | **92,86%** |
| `fp-fs/src/identity.rs` | 92 / 99 | **92,93%** |
| `fp-journal/src/journal.rs` | 804 / 866 | **92,84%** |
| `fp-poc-rs/src/executor.rs` | 203 / 220 | **92,27%** |
| `fp-core/src/scanner.rs` | 295 / 328 | **89,94%** |
| `fp-desktop/src-tauri/src/workspace.rs` | 744 / 834 | **89,21%** |
| `fp-domain/src/identity.rs` | 68 / 72 | **94,44%** |

O relatório completo (33 linhas, só fontes do projeto) está em
`evidence/coverage-report.txt`.

## 3. O que isso significa

- Mede **linhas executadas pelos testes**, não correção nem segurança.
- Código de `#[cfg(test)]` dentro dos arquivos-fonte **conta como coberto**,
  inflando o número; testes de integração em `tests/` foram excluídos do
  denominador, mas executados.
- O frontend JavaScript/Svelte **não** está nessa medição.
- Cobertura alta em `duplicates` e `workspace` reduz risco de caminho não exercitado, mas
  não prova comportamento sob falha concorrente real.

## 4. Lacunas priorizadas

1. Linhas não cobertas do `workspace` (90) e do `scanner` (33): caminhos de erro
   e limites.
2. Cobertura de branches não disponível para Rust com esta ferramenta.
3. Frontend sem medição.
4. Meta de cobertura mínima ainda não foi definida pelo proprietário.

## 5. Reprodução

```bash
rm -rf target/cov && mkdir -p target/cov
RUSTFLAGS="-C instrument-coverage" \
LLVM_PROFILE_FILE="$PWD/target/cov/%p-%m.profraw" cargo test --workspace
# binaries de teste: cargo test --workspace --no-run --message-format=json
llvm-profdata merge -sparse target/cov/*.profraw -o target/cov/merged.profdata
llvm-cov report --instr-profile=target/cov/merged.profdata \
  $(sed 's/^/--object /' /tmp/opencode/cov-bins.txt) \
  --ignore-filename-regex='(\.cargo/registry|\.rustup|/target/|/tests/|(^|/)rustc/)'
```
