# 00 — Baseline da FP-GOV-003A

- **Data:** 2026-12-23
- **Raiz:** `~/Documentos/Github/filepilot` (confirmada por `pwd`; nenhum repositório pai)
- **Remoto candidato:** `mrjgodzilladev/filepilot` — **inexistente** hoje (`gh repo view` falhou com “not found”); conta GitHub autenticada: `mrjgodzilladev`.

## 1. Conferência dos dados relatados

| Dado relatado | Confirmado? | Medição desta operação |
|---|---|---|
| 172 testes Rust | **Sim** | Reproduzido no início; 176 ao final (4 novos: Unicode + 3 async) |
| 35 cenários Python | **Sim** | `RESUMO: 35 PASS, 0 FAIL` (reexecutado) |
| 10 testes Playwright | **Sim** | 10 no início; 13 ao final (3 de IPC mockado) |
| Clippy sem warnings | **Sim** | `-D warnings` limpo |
| Rustfmt aprovado | **Sim** | `--check` limpo |
| Cargo audit / npm audit sem vulnerabilidades | **Sim** | RustSec 0 (401 crates); npm 0 |
| 422 arquivos no manifesto final | **Sim** | `project-manifest-end.sha256`: 422/422 OK |
| 29/29 evidências verificadas | **Sim** | `manifest-fp-gov-003.sha256`: 29/29 OK |
| 29 requisitos integralmente atendidos | **Sim** | Matriz 003: A=29 |
| 8 requisitos parcialmente atendidos | **Sim** | A/P=5 + P=3 |
| 2 demais requisitos | **Sim** | B=1 + N/B=1 |
| Pontuação ponderada 84,6% | **Sim** | Fórmula conservadora da 003 §13 |
| Executor de produção bloqueado | **Sim** | Nenhum código/UI de escrita no produto |
| M1 bloqueado por C1–C6 | **Sim** | Nenhuma condição foi resolvida nesta operação |
| Nenhum repositório Git local | **Sim** | `git rev-parse` falhou; inicializado nesta operação (§12) |
| Nenhuma publicação executada | **Sim** | Remoto inexistente; nada enviado |
| 23 arquivos de evidência com caminhos pessoais | **Atualizado** | Reauditoria: ver §3 |

## 2. Estado do workspace

Stack real confirmada: Rust 1.100.1 (edition 2024), Tauri 2.13.1, Svelte 5.63.0,
TypeScript 7.1.2, Node 26.13.1. Sete pacotes Cargo no workspace:
`fp-domain`, `fp-sys`, `fp-fs`, `fp-journal`, `fp-core`, `fp-poc-rs`,
`fp-desktop`.

Manifestos herdados: FP-GOV-002A 29/29 OK. FP-GOV-002 histórico com divergências
intencionais (12 da 002B + 6 da 003), explicadas em `fp-gov-003/00-BASELINE`.

## 3. Caminhos pessoais: por que o número mudou

A reauditoria encontrou **22 arquivos de texto** com o caminho absoluto do
projeto (eram 23 na contagem antiga, feita antes do selo final), **6 artefatos de
bytecode** `__pycache__` (criados ao rodar o PoC Python e incluídos no manifesto
de projeto da 003) e **102 binários** que exigem revisão visual (100 PNG +
2 ZIP). A diferença é explicada pela regeneração de logs e pela cobertura LCOV
gerada nesta operação; a classificação completa e por arquivo está em
`evidence/exposure-classification.json` e em `02-EXPOSURE-AUDIT`.

Nenhum e-mail do proprietário foi encontrado em arquivos. O handle público
aparece em documentos de autoria e no identificador Tauri
`dev.mrjgodzilla.filepilot.spike`.

## 4. Ferramentas disponíveis

| Ferramenta | Estado | Uso |
|---|---|---|
| cargo-audit 0.23.0 | presente | auditoria RustSec |
| npm audit | presente | auditoria npm |
| llvm-cov / llvm-profdata 23.1.5 | presente | cobertura (mesma LLVM do rustc) |
| cargo-llvm-cov | ausente | não instalado; cobertura feita manualmente |
| tauri-driver + WebKitWebDriver | presentes | execução real do app via WebDriver |
| cargo-deny / cargo-license | ausentes | inventário de licenças próprio |
| gh CLI autenticado | presente | somente consultas; nenhuma criação de remoto |

## 5. Regras preservadas

Nenhum dado pessoal foi usado como dataset; nenhuma operação destrutiva fora de
fixtures; nenhum `sudo`; nenhuma alteração de evidência selada; nenhuma
capacidade de escrita adicionada ao IPC.
