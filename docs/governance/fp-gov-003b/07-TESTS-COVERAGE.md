# 07 — Testes e cobertura (FP-GOV-003B)

- **Data:** 2026-12-23
- **Logs:** `evidence/logs/`

## 1. Resultados finais

| Suíte | 003A | 003B | Executados nesta operação |
|---|---:|---:|---|
| Rust | 176 | **192** | Todos |
| Python PoC | 35 | **35** | Sim |
| Playwright | 13 | **14** | Todos |
| E2E Tauri/WebKitGTK real | 1 fluxo | **1 fluxo de 10 passos** | Sim |
| Clippy `-D warnings` | limpo | **limpo** | Sim |
| Rustfmt | limpo | **limpo** | Sim |
| Cargo audit / npm audit | 0 | **0** | Sim |
| TypeScript (`tsc --noEmit`) | limpo | **limpo** | Sim |
| Varredura de segredos | pontual | **`tools/check-secrets.sh` limpo** | Sim |

Os testes herdados foram **reexecutados**, mas não são contados como novos.

## 2. Distribuição dos 192 testes Rust

| Pacote | Testes | Novos na 003B |
|---|---:|---:|
| fp-domain | 21 | 0 |
| fp-fs | 4 | 0 |
| fp-journal | 28 | 0 |
| fp-core | 71 | **8** (7 de case folding, 1 de pesquisa ß/σ) |
| fp-poc-rs | 38 | 0 |
| fp-desktop | 30 | **8** (2 de `ipc.rs`, 6 de workspace assíncrono/erros) |
| fp-sys | 0 | 0 |
| **Total** | **192** | **16** |

## 3. Playwright: 14

As 13 anteriores + **erro tipado do backend exibido com código** no alerta
acessível. As 4 de IPC mockado continuam rotuladas como mock, não runtime.

## 4. Cobertura Rust (medida)

`llvm-cov` 23.1.5, 12 binários de teste, instrumentação completa:

| Métrica | Coberto | Total | % |
|---|---:|---:|---:|
| Linhas | 4.984 | 6.367 | **78,28%** |
| Funções | 537 | 703 | **76,39%** |
| Regiões | 5.804 | 7.652 | **75,85%** |

| Módulo | Linhas cobertas / total | % |
|---|---:|---:|
| `fp-core/duplicates.rs` | 258 / 258 | 100,00% |
| `fp-core/fold.rs` | 42 / 42 | 100,00% |
| `fp-core/report.rs` | 202 / 207 | 97,58% |
| `fp-core/planner.rs` | 553 / 592 | 93,41% |
| `fp-core/query.rs` | 380 / 408 | 93,14% |
| `fp-desktop/ipc.rs` | 36 / 39 | 92,31% |
| `fp-fs/identity.rs` | 92 / 99 | 92,93% |
| `fp-journal/journal.rs` | 804 / 866 | 92,84% |
| `fp-poc-rs/executor.rs` | 203 / 220 | 92,27% |
| `fp-desktop/workspace.rs` | 870 / 956 | 91,00% |
| `fp-core/scanner.rs` | 295 / 328 | 89,94% |

**Não comparar com os 82,12% da 003A:** o denominador cresceu (novos módulos,
binários de benchmark e a tabela gerada de case folding). O número é uma medida
diferente sobre uma árvore diferente.

Limitações: código `#[cfg(test)]` nos fontes conta como coberto; frontend não
entra; branch coverage não existe para Rust nesta ferramenta.

## 5. Cobertura do frontend (bytes JS executados)

| Item | Valor |
|---|---|
| Ferramenta | CDP/V8 via Playwright Chromium |
| Método | Union das faixas executadas menos os buracos não executados |
| Estado | IPC **mockado** (não Tauri) |
| Total | 176.556 / 188.006 bytes = **93,91%** |
| Módulos | App 96,9%; WorkspacePanel 94,7%; FileTable 87,4%; FolderTree 86,9%; VirtualList 90,2%; ConflictDialog 92,5% |

**Limitações:** não é cobertura de linhas Svelte/TypeScript; sem source maps;
inclui CSS servido como módulo; não cobre o runtime Tauri. `evidence/frontend-coverage.json`.

## 6. O que não foi testado

- Teste humano com Orca/AT-SPI (protocolo em `14-A11Y-PROTOCOL`).
- Windows, macOS, X11 real, NFS/SMB/USB.
- Falha de energia ou disco físico com defeito.
- 200k em disco físico (só tmpfs).
- Timeout de IPC e `join` de threads no encerramento.
