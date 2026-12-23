# 00 — Baseline recuperada (FP-GOV-003)

- **Data:** 2026-12-23
- **Projeto:** FilePilot (codinome interno), proprietário MRJGodzilla
- **Raiz:** `<REPO>`
- **Repositório remoto candidato:** `mrjgodzilladev/filepilot` (não confirmado)

## 1. Missão desta operação

FP-GOV-003: engenharia segura de filesystem, desenvolvimento funcional e
fundação de repositório público, com segurança de dados acima de velocidade,
quantidade e aparência.

## 2. Ambiente e stack confirmados

| Item | Observado |
|---|---|
| Sistema | CachyOS Linux, kernel 7.3.7-2-cachyos |
| Sessão | Wayland/KDE (documentada nas operações anteriores) |
| WebView | WebKitGTK |
| CPU / RAM | AMD Ryzen 7 5700G, 16 threads / 30 GiB |
| Rust / Cargo | 1.100.1 (edition 2024) |
| Node / npm | 26.13.1 / 12.2.3 |
| Tauri (Rust/JS/CLI) | 2.13.1 / `@tauri-apps/api` 2.13.0 / CLI 2.13.1 |
| Svelte / Vite / TS | 5.63.0 / 8.4.5 / 7.1.2 |
| Fixtures | `/tmp/opencode` e `/dev/shm` (tmpfs) |

A stack declarada (Rust, Tauri v2, Svelte, TypeScript) corresponde ao código real:
workspace Cargo com 7 pacotes, app Tauri com frontend Svelte 5.

## 3. Operações anteriores recuperadas

| Operação | Classificação registrada | Artefatos |
|---|---|---|
| FP-GOV-001 | Fundação M0 concluída com ressalvas | `docs/governance/fp-gov-001/` (21 docs + evidências) |
| FP-GOV-002 | Consolidação de fundação com ressalvas; G9 pendente | `docs/governance/fp-gov-002/` (37 docs + evidências) |
| FP-GOV-002A | Reavaliação aprofundada; M1 bloqueado | `docs/governance/fp-gov-002a/` (12 docs + 11 logs) |
| FP-GOV-002B | Remediação direcionada concluída com ressalvas | `docs/governance/fp-gov-002b/` (9 docs + evidências) |
| Phase zero | PRD, ADRs, threat model, roadmap | `docs/governance/phase-zero/` |

Nenhuma operação posterior à 002B foi encontrada.

## 4. Verificação dos manifestos herdados (não presumida)

| Manifesto | Resultado hoje | Interpretação |
|---|---|---|
| FP-GOV-002A (`evidence/manifest-fp-gov-002a.sha256`) | **29/29 OK** | Evidência intacta |
| FP-GOV-002 (`evidence/manifests/fp-gov-002-manifest.sha256`) | **279 OK, 18 divergências** de 297 | Herdadas: 12 documentadas pela 002B; 6 novas desta operação |

Divergências herdadas da 002B (12): `fp-domain/src/path.rs`, `fp-domain/Cargo.toml`,
`fp-core/src/planner.rs`, `fp-fs/src/identity.rs`, `fp-journal/src/journal.rs`,
`fp-journal/src/lib.rs`, `fp-journal/Cargo.toml`, `fp-poc-rs/src/executor.rs`,
`fp-poc-rs/src/main.rs`, `fp-poc-rs/src/bin/fp-bench.rs`,
`fp-poc-rs/tests/m0_matrix.rs`, `Cargo.lock`.

Divergências novas da 003 (6): `apps/desktop/src/App.svelte`,
`apps/desktop/src-tauri/Cargo.toml`, `apps/desktop/src-tauri/src/lib.rs`,
`crates/fp-core/src/lib.rs`, `crates/fp-core/src/scanner.rs`,
`crates/fp-domain/src/plan.rs` (`Cargo.lock` segue divergente e foi contado acima).
Todas são mudanças intencionais desta operação, registradas em `14-MASTER-REPORT`.

O manifesto de 002 é evidência histórica e **não foi regenerado**.

## 5. Baseline de testes reproduzida no início da 003

| Suíte | No início | Observação |
|---|---:|---|
| `cargo test --workspace` | **114 passed / 0 failed** | fp-domain 21, fp-fs 4, fp-journal 28, fp-core 25, fp-poc-rs 30, fp-desktop 6 |
| PoC Python | **35 PASS / 0 FAIL** | Reexecutado nesta operação; log em `evidence/logs/python-poc.log` |
| Playwright | 10 (herdado) | Reexecutado após as mudanças: 10 passed |
| D4 axe (18 estados) | 0 violações (herdado) | Não reexecutado; evidência preservada |

## 6. Estado herdado de gates e riscos

- M1 **bloqueado** por C1–C6 (teste humano Orca, nome, licença, P0, pesquisa,
  G9) segundo `fp-gov-002a/09`.
- Executor de produção **bloqueado**.
- Publicação **bloqueada** até aprovação final de exposição.
- Riscos residuais herdados: TOCTOU (R-13), claim sem lease (R-23/R-39), WAL
  retido (R-35/R-40), a11y humana (R-10/R-33), produto não validado (R-34),
  plataformas reais (R-26), cobertura não medida (R-31), nome/licença
  (R-06/R-07/R-08).
- Git: **inexistente** na raiz.

## 7. Naming

Propostas registradas: Sortanchor, Quaystone, Folderledger (nenhuma
homologada). Restrição de publicação: manter o codinome até decisão C2.

## 8. Preservação

Nenhum arquivo pessoal do proprietário foi lido ou alterado. Nenhum comando
destrutivo amplo foi executado. Nenhum `sudo`. Todas as fixtures desta operação
foram criadas sob `/tmp/opencode` ou `/dev/shm` e removidas pelos `Drop` dos
testes.

## 9. O que mudou nesta operação

Consolidado em `14-MASTER-REPORT.md` §10. Em resumo: novos módulos de consulta,
duplicatas, relatório e varredura controlada em `fp-core`; serviço de workspace
somente leitura no IPC; painel Svelte; 58 testes Rust novos; benchmarks; fundação
pública documental. Nenhuma capacidade destrutiva nova.
