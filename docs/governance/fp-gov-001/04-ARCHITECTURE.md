# 04 — Architecture

- **Data:** 2026-12-22
- **Status:** fundação M0 proposta e compilada; não homologada.
- **Princípio central:** a lógica de segurança não depende da interface gráfica.

## 1. Mapa de crates

```
apps/desktop/src-tauri   fp-desktop      (Tauri + comandos IPC puros)
        │
        ▼
tools/fp-poc-rs         fp-poc-rs       (harness experimental: executor guardado, testes, bench)
        │
        ▼
crates/fp-core          fp-core         (scanner, planner puro, validação de payload)
        │
        ▼
crates/fp-journal       fp-journal      (SQLite: máquina de estados, recovery)
        │
        ▼
crates/fp-fs            fp-fs           (resolução ancorada, identidade, rename sem overwrite, volumes)
        │
        ▼
crates/fp-sys           fp-sys          (única camada com `unsafe`: syscalls Linux)
        │
        ▼
crates/fp-domain        fp-domain       (tipos puros: caminhos, identidade, estados, plano, regras)
```

`fp-domain` não depende de nada além de `serde`, `thiserror` e `unicode-normalization`. `fp-sys` depende de `libc`. Nenhum crate de produto depende de Tauri; só `fp-desktop` e o harness experimental dependem do app/harness.

## 2. Responsabilidades

| Módulo | Crate | Responsabilidade | Não faz |
|---|---|---|---|
| Domain | `fp-domain` | `RelPath`/`ScopedPath`, identidade em camadas, estados e transições, modelo de plano, regras declarativas. | I/O, SQL, UI. |
| Platform syscalls | `fp-sys` | `openat2`, `openat`, `fstatat`, `renameat2`, `unlinkat`, `fsync`, major/minor. | Política de produto. |
| Filesystem | `fp-fs` | Raiz autorizada, resolução `RESOLVE_BENEATH|NO_SYMLINKS`, identidade por fd, hash, rename NOREPLACE, classificação de volume, fsync de diretório. | Decidir o que mover. |
| Journal | `fp-journal` | Persistência durável, CAS de estados, claim, eventos append-only, recovery, backup, integridade. | Tocar arquivos. |
| Core | `fp-core` | Scanner ancorado, planner puro, detecção de conflito/ciclo/colisão, validação de payload IPC. | Executar movimentos. |
| Harness | `fp-poc-rs` | Executor **experimental** restrito a fixtures, testes de integração, benchmarks. | Ser distribuído como produto. |
| Desktop | `fp-desktop` | Janela Tauri, comandos `app_info`/`validate_rule`, capabilities mínimas, UI Svelte. | Acessar filesystem, shell, rede. |

## 3. Modelo de ameaça da arquitetura

```
[ UI WebView (não confiável) ]
        │  IPC tipado, capabilities mínimas
        ▼
[ fp-desktop: comandos puros ]
        │
[ fp-core / fp-journal / fp-fs ]  ← confiável, sem UI
        │
[ Filesystem ]  ← hostil, mutável
```

- O frontend **nunca** recebe acesso direto ao filesystem.
- O executor não é exposto por IPC em M0.
- Regras são dados validados, não código.

## 4. Fluxos

### Prévia (M1, ainda não ligada à UI)
`RootHandle` → `scan_root` → `FileEntry[]` → regras → `PlanItem[]` com explicação → UI somente leitura.

### Execução (M2+)
`PlanItem` revisado → fingerprint do plano → reivindicação no journal → revalidação por fd → estados `VALIDATED → PREPARED → EXECUTING → APPLIED → VERIFIED → COMMITTED` → reconciliação em caso de falha.

### Recuperação
Startup → operações não terminais → sonda real (origem/destino) → decisão registrada com evidência → `COMMITTED`/`FAILED`/`RECOVERY_REQUIRED` → revisão humana se ambíguo.

## 5. Concorrência e threading

- UI no thread principal do Tauri.
- Comandos IPC puros e rápidos; trabalho longo (scan/execução) deve migrar para thread/processo próprio após M1, nunca bloqueando a UI.
- Cada worker abre sua própria conexão SQLite; o claim é transacional (`BEGIN IMMEDIATE`).
- Um item é executado no máximo uma vez (CAS + claim).
- Cancelamento é cooperativo entre itens; nunca no meio de uma operação irreversível.

## 6. Erros e observabilidade

- Erros tipados por crate (`DomainError`, `FsError`, `JournalError`, `CoreError`, `HarnessError`); sem panics atravessando IPC.
- Journal de eventos é a fonte de auditoria.
- Logs locais estruturados; sem telemetria.
- Caminhos podem ser sensíveis: exportação de diagnóstico deve redigir por padrão.

## 7. Configuração

- `config.db` separado do `journal.db` (configuração e histórico não compartilham corrupção).
- Raízes autorizadas vivem no backend; a UI só recebe IDs opacos.
- Migrações versionadas; backup antes de migrar.
- Nenhum segredo em M0.

## 8. Adaptadores por plataforma

| Plataforma | Estado |
|---|---|
| Linux (MVP) | Implementado: openat2/renameat2 via fp-sys. |
| Windows | Não implementado. Requer identidade por volume serial + file ID, `NtSetInformationFile`/`ReplaceIfExists=false`, tratamento de ADS, nomes reservados e case-insensitive. |
| macOS | Não implementado. Requer `renamex_np(RENAME_EXCL)`, `openat` com `O_NOFOLLOW`, normalização Unicode do APFS, case-insensitive. |

Nenhuma promessa de paridade entre plataformas.

## 9. Interface desktop (M0)

- Svelte 5 + Vite 8, TypeScript.
- Spike acessível com tabela, árvore, lista virtualizada, diálogo modal, temas, zoom e movimento reduzido.
- Nenhum comando de FS na UI; dados fictícios.
- Resultado de acessibilidade em `03-ACCESSIBILITY-REPORT.md`.

## 10. Separação código experimental × definitivo

| Local | Natureza |
|---|---|
| `crates/*` | Fundação de produto (sem executor utilizável). |
| `tools/fp-poc-rs` | Experimental: executor só em fixtures, benchmarks, testes de falha. |
| `apps/desktop` | Spike de UI/IPC; comandos puros. |
| `docs/governance/.../evidence` | Evidência arquivada, não produto. |

## 11. O que M0 deliberadamente não tem

- Executor de produção, agendador, watcher, parsers de conteúdo, delete, shell, movimento entre FS, IPC de FS.
- UI de produção, onboarding, i18n completa.
- Windows/macOS.
- M1.

## 12. ADRs relacionadas

`ADR-0001` (stack), `ADR-0002` (operações FS), `ADR-0003` (SQLite), `ADR-0004` (identidade), `ADR-0005` (entre FS), `ADR-0006` (licença), `ADR-0007` (nome).
