# 14 — Relatório mestre (FP-GOV-003)

- **Operação:** FP-GOV-003 — Safe Filesystem Engineering, Functional
  Development & Public Repository Foundation
- **Projeto:** FilePilot (codinome interno) · **Proprietário:** MRJGodzilla
- **Data:** 2026-12-23
- **Raiz:** `<REPO>`
- **Remoto candidato:** `mrjgodzilladev/filepilot` (**não confirmado**)

## 1. Classificação final

> **ENGENHARIA SOMENTE LEITURA CONCLUÍDA COM RESSALVAS · PUBLICAÇÃO PREPARADA,
> NÃO EXECUTADA · EXECUTOR DE PRODUÇÃO BLOQUEADO.**

Nenhuma capacidade destrutiva foi habilitada. Nenhum dado real foi usado.
Nada foi publicado.

## 2. Estado inicial

Herdado da FP-GOV-002B e confirmado nesta operação:

- Workspace Rust com 7 pacotes (domínio, sys, fs, journal, core, harness, desktop
  Tauri) + frontend Svelte 5.
- **114 testes Rust** passando; 35 cenários Python; 10 testes Playwright.
- M1 **bloqueado** por C1–C6; executor de produção **bloqueado**.
- IPC expunha apenas `app_info` e `validate_rule` (sem filesystem).
- Manifestos: 002A 29/29 OK; 002 com 12 divergências documentadas pela 002B.
- Git inexistente; publicação bloqueada.
- Riscos residuais: TOCTOU, claim sem lease, WAL retido, casefold, a11y
  humana, plataformas reais, cobertura.

## 3. Funcionalidades fabricadas nesta operação

| Módulo | Entrega |
|---|---|
| `fp-core::query` | Filtros combináveis, ordenação determinística, agrupamento (extensão/tipo/faixa), inventário com hardlinks, arquivos grandes |
| `fp-core::duplicates` | Candidatos por tamanho, confirmação por hash com trait, confiança explícita, limites, estimativa de recuperação, nunca apaga |
| `fp-core::report` | Resumo por status/risco, bytes de origem, espaço adicional, verificação de espaço simulada, prévia Markdown |
| `fp-core::scanner` | `scan_root_controlled` com progresso e cancelamento, `max_errors`, `cancelled` |
| `fp-desktop::workspace` | Registro de raízes opaco e imutável, cache de snapshot, 6 comandos IPC somente leitura, limites do backend, DTOs validados |
| UI `WorkspacePanel` | Raiz, scan, pesquisa, inventário, duplicatas, prévia; modo navegador declarado |
| Benchmarks | Estágios de pesquisa, inventário, candidatos e confirmação de duplicatas |
| Fundação pública | README, LICENSE, NOTICE, CONTRIBUTING, SECURITY, CHANGELOG, ROADMAP, BUILDING, .gitignore, docs/ARCHITECTURE, docs/SECURITY, CI, templates |
| Governança | Este diretório (00–15) e evidências |

## 4. Funcionalidades verificadas (com evidência)

- **Sim:** scanner somente leitura (sem seguir symlink, limites, cancelamento,
  erros por entrada), consultas, inventário, duplicatas, prévia de plano,
  isolamento de raiz no IPC, DTOs que rejeitam traversal/absoluto/campo extra,
  não-UTF8 preservado, hardlinks não são duplicatas, NFC/NFD e caixa colidem
  quando vão para o mesmo destino.
- **Verificação indireta:** a UI real chama IPC tipado, mas os testes de
  Playwright rodam no modo navegador (sem Tauri). Os comandos Rust são testados
  diretamente; a renderização dos dados reais não é.
- **Não verificado:** comportamento em WebKitGTK real, leitor de tela humano,
  Windows/macOS, disco/rede reais, energia.

## 5. Testes executados

| Suíte | Resultado |
|---|---|
| `cargo test --workspace` | **172 passed / 0 failed** (eram 114) |
| PoC Python | **35 PASS / 0 FAIL** |
| Playwright + axe | **10 passed** |
| `cargo clippy --workspace --all-targets -D warnings` | limpo |
| `cargo fmt --check` | limpo |
| `cargo audit` | 0 vulnerabilidades conhecidas (401 crates) |
| `npm audit` | 0 vulnerabilidades |
| `npm run build` | sucesso |

Logs: `evidence/logs/`. Detalhes: `07-TEST-RESULTS`.

## 6. Benchmarks reais

Fixtures sintéticas em tmpfs, Ryzen 7 5700G/16 threads, 30 GiB:

| Arquivos | Scan | Pesquisa | Inventário | Dup. candidatos | Dup. confirmação | Plano | RSS |
|---:|---:|---:|---:|---:|---:|---:|---:|
| 100 | 0,19 ms | 0,01 ms | 0,01 ms | 0,01 ms | 0,03 ms | 0,17 ms | 6,6 MB |
| 1.000 | 1,70 ms | 0,09 ms | 0,07 ms | 0,07 ms | 0,50 ms | 2,30 ms | 10,6 MB |
| 10.000 | 15,14 ms | 0,76 ms | 0,72 ms | 1,09 ms | 6,94 ms | 26,51 ms | 30,1 MB |
| 100.000 | 150,74 ms | 7,46 ms | 7,64 ms | 12,62 ms | 118,87 ms | 298,14 ms | 189,9 MB |

Throughput de scan ≈ 663 mil entradas/s em 100k. tmpfs **não** representa disco
real. Dados: `evidence/bench-readonly*.json`; análise: `09-BENCHMARKS`.

## 7. Garantias demonstradas

1. Nenhum comando de escrita na superfície IPC.
2. `Delete` não existe no domínio.
3. Caminhos no IPC são relativos e validados; raiz é ID opaco.
4. Varredura não segue symlink e não sai da raiz.
5. Hash/identidade por descritor com conferência de identidade.
6. Sem sobrescrita de destino no harness (`RENAME_NOREPLACE`).
7. Duplicatas são relatório; nenhuma exclusão automática.
8. Hardlinks não são contados como cópias independentes.
9. Nomes não-UTF8 preservados sem U+FFFD na persistência.
10. Limites e truncamentos são reportados.
11. Testes de escrita restritos a fixtures descartáveis.
12. Executor de produção ausente.

## 8. Garantias NÃO demonstradas

- Eliminação de TOCTOU (a janela residual permanece).
- Lease/fencing de claims; archive/prune de WAL.
- Case folding Unicode completo.
- Acessibilidade validada por humano/leitor de tela; WebKitGTK real.
- Windows/macOS, NFS/SMB/USB, falha de energia ou de disco.
- Cobertura de código medida.
- Teto de 200k entradas medido (projeção ~380 MB).
- Paridade entre UI testada e UI real.

## 9. Estado do executor

**BLOQUEADO.** O harness experimental (`tools/fp-poc-rs`) executa movimentos apenas
em fixtures e tem recovery/journal testados. Não existe executor de produção,
nem comando de escrita no produto. Critérios para reabrir: P0-1 (TOCTOU), P0-2
(lease), P0-3 (WAL), teste de energia controlado, aprovação de governança.

## 10. Arquivos modificados e criados

**Modificados:** `crates/fp-core/src/{lib,scanner}.rs`,
`crates/fp-domain/src/plan.rs`, `apps/desktop/src-tauri/Cargo.toml`,
`apps/desktop/src-tauri/src/lib.rs`, `apps/desktop/src/App.svelte`,
`apps/desktop/playwright.config.ts`, `tools/fp-poc-rs/src/bin/fp-bench.rs`,
`Cargo.lock`, `apps/desktop/dist/*` (build).

**Criados (principais):** `crates/fp-core/src/{query,duplicates,report}.rs`;
`apps/desktop/src-tauri/src/workspace.rs`;
`apps/desktop/src/lib/WorkspacePanel.svelte`;
`tools/fp-poc-rs/tests/fp_gov_003.rs`; `README.md`, `LICENSE`, `NOTICE`,
`BUILDING.md`, `CONTRIBUTING.md`, `SECURITY.md`, `CHANGELOG.md`, `ROADMAP.md`,
`.gitignore`, `docs/ARCHITECTURE.md`, `docs/SECURITY.md`, `.github/*`,
`docs/governance/fp-gov-003/*`.

**Não modificados:** evidências históricas de 001/002/002A/002B (manifestos
preservados; 002 é histórico com suas 18 divergências explicadas).

## 11. Commits

**Nenhum.** O diretório não é um repositório Git. Inicializar e commitar exige
aprovação de exposição (§12). Sugestão de commits incrementais está em
`12-PUBLICATION-AUDIT` §4.

## 12. Estado remoto

- Remoto `mrjgodzilladev/filepilot`: **não confirmado, não criado**.
- Visibilidade: inalterada.
- Push/publicação: **nenhum**.
- Pendências antes de publicar: aprovação do proprietário, decisão sobre
  caminhos pessoais nas evidências, nome/licença (C2/C3), quais documentos de
  governança são públicos, CI remota e inventário de licenças.

## 13. Percentual verificado

**Escopo:** 39 linhas de requisito da matriz `04-REQUIREMENTS-MATRIX`.

**Fórmula conservadora:** `A = 1`, `A/P = 0,5`, `P = 0,5`, `B = 0`, `N/B = 0`.

```
A = 29 · (A/P = 5 + P = 3) · B = 1 · N/B = 1
(29 + 8 × 0,5) / 39 = 33 / 39 = 84,6%
```

- **Percentual verificado do escopo FP-GOV-003: 84,6%.**
- Com crédito de 0,75 para A/P: 34,25/39 = **87,8%** (limite superior, menos
  conservador).
- **Executor de produção: 0% habilitado** (bloqueado).
- **M1 formal: bloqueado** por C1–C6, independentemente deste percentual.

O percentual mede requisitos da operação ponderados, **não** maturidade do
produto nem proximidade de um release.

## 14. Próxima operação recomendada

**FP-GOV-004 — Read-Only Product Hardening & Publication Readiness** (proposta,
não iniciada):

1. P0-4 (casefold), P0-7 (cobertura), P0-8 (licenças/SBOM), P0-10 (200k);
2. teste de UI com IPC mockado + estados de erro/cancelamento;
3. IPC assíncrono com progresso e cancelamento;
4. teste manual WebKitGTK e protocolo Orca (humano);
5. decisão de exposição + sanitização de caminhos;
6. só então: Git init, commits incrementais e remoto privado.

O executor continua bloqueado até P0-1..P0-3.

## 15. Evidências desta operação

`00-BASELINE` · `01-RESEARCH` · `02-ARCHITECTURE` · `03-THREAT-MODEL` ·
`04-REQUIREMENTS-MATRIX` · `05-OPERATIONS-MATRIX` · `06-INVARIANTS` ·
`07-TEST-RESULTS` · `08-SIMULATIONS` · `09-BENCHMARKS` · `10-IPC-AUDIT` ·
`11-RESIDUAL-RISKS` · `12-PUBLICATION-AUDIT` · `13-BACKLOG` · `15-COUNCILS-V1-V4`
· `evidence/` (benchmarks, logs, manifestos).
