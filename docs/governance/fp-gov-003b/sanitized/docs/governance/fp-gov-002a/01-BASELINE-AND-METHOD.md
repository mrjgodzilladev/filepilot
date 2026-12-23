# 01 — Baseline and method

- **Data:** 2026-12-22
- **Raiz autorizada:** `<REPO>`
- **Regra:** nenhum resultado histórico foi tratado como reproduzido sem verificação própria. O que não foi reexecutado está marcado como tal.

## 1. Estado real da baseline nesta reauditoria

| Verificação | Comando | Resultado |
|---|---|---|
| Manifesto FP-GOV-002 | `sha256sum -c docs/governance/fp-gov-002/evidence/manifests/fp-gov-002-manifest.sha256` | **297/297 OK** |
| Manifesto herdado FP-GOV-001 | `sha256sum -c docs/governance/fp-gov-001/evidence/manifest-final.sha256` | **152/158 OK**, 6 divergências |
| Phase Zero | `sha256sum -c docs/governance/fp-gov-001/evidence/baseline.sha256` | **37/37 OK** |
| Pacotes de evidência | `sha256sum` + `python3 -m zipfile -t` | hashes idênticos a `PACKAGE-HASHES.md`; zips íntegros; 140 e 62 arquivos |
| Git | `find -name .git` | **nenhum repositório**; sem commits, tags ou remotos |

### 1.1 As seis divergências herdadas

São exatamente os arquivos alterados pela FP-GOV-002:

```
crates/fp-core/src/planner.rs
crates/fp-core/src/scanner.rs
crates/fp-journal/src/journal.rs
crates/fp-sys/src/linux.rs
tools/fp-poc-rs/src/bin/fp-bench.rs
tools/fp-poc-rs/tests/m0_matrix.rs
```

Quatro delas são atribuíveis a achados documentados (AUD-01/02/03/04/05 e `transition_many`, `checkpoint_truncate`, `storage_bytes`). **Duas não têm atribuição individual no relatório anterior**: `fp-sys/linux.rs` e `fp-bench.rs`. O manifesto prova *que* mudaram; a documentação não registra *o que* mudou. É uma lacuna de rastreabilidade (ver `02-AUD-REASSESSMENT.md` §5).

O hash informado `9991af85…` é o SHA-256 **do arquivo de manifesto** FP-GOV-001, não um agregado dos artefatos. Confirmado por `sha256sum`.

## 2. Ambiente de execução

| Item | Valor |
|---|---|
| Sistema | CachyOS Linux, kernel 7.3.7-2-cachyos, x86_64 |
| CPU/RAM | 16 vCPUs, 30 GiB |
| Rust / Cargo | 1.100.1 |
| Python | 3.14.10 |
| Node | 26.13.1 |
| SQLite CLI / embarcado | 3.54.1 / 3.55.0 (rusqlite bundled) |
| FS de trabalho | `/tmp` tmpfs; `/home` btrfs (não usado para fixtures) |
| Sessão | Wayland/KDE (DISPLAY e WAYLAND_DISPLAY presentes) |

**Carga concorrente observada:** durante esta reauditoria, outro projeto (`commission-desk/.genesis/labs/...`) executava uma suíte Playwright, detectada pela porta 4173 ocupada e pelo processo `playwright test --config playwright.cd-gov-005.config.ts`. Isso é registrado como condição ambiental dos benchmarks (§4) e não foi interrompido.

## 3. Reproduzido nesta rodada

| Suíte | Comando | Resultado |
|---|---|---|
| Rust | `cargo test --workspace` | **97 passed / 0 failed** |
| Clippy | `cargo clippy --workspace --all-targets -- -D warnings` | limpo |
| fmt | `cargo fmt --check` | limpo |
| PoC Python | `python3 fp_run.py run` em `/tmp/opencode/repro` | **35 PASS / 0 FAIL** |
| Playwright | `npm run test:a11y` em `apps/desktop` | **10 passed** |
| Benchmarks | `target/release/fp-bench --sizes 10000,100000 --reps 3` | ver `04-JOURNAL-AND-PERFORMANCE.md` |
| Journal 100k | laboratório L7 | ver `03-ADVERSARIAL-EXPERIMENTS.md` |

Os logs do histórico batem com a reprodução (97 testes, 35 PASS, 10 passed).

## 4. Não reexecutado nesta rodada (e por quê)

| Item | Motivo |
|---|---|
| Teste humano com Orca | Exige pessoa; não pode ser feito por agente. Protocolo em `05-STACK-AND-ACCESSIBILITY.md` §7. |
| Captura AT-SPI do app Tauri | Exigiria abrir janela na sessão do proprietário; a evidência existente foi lida e conferida, não regenerada. |
| Spike Qt nativo | Exigiria recriar venv e abrir app; o log AT-SPI existente foi conferido (texto e células nomeados). |
| Benchmarks 250k/500k | Carga extensa enquanto outro projeto rodava testes; a memória linear já foi medida em 250k pela operação anterior. |
| Queda de energia, USB, NFS/SMB, Windows/macOS | Fora do ambiente autorizado. |
| Pesquisa com usuários | Proibido contatar pessoas sem autorização específica. |

## 5. Método experimental

1. Experimentos em fixtures descartáveis sob `/tmp/opencode`, nunca sobre arquivos pessoais.
2. Laboratório próprio (`evidence/lab/`) com dependências por caminho para o workspace, **sem alterar a baseline**. Cargo offline, target separado.
3. Para AUD-01/02/03: cópia isolada do workspace em `/tmp/opencode/fp-gov-002a-repro`, reversão controlada da correção, execução do teste de regressão e restauração. A baseline nunca foi editada.
4. Cada experimento adversarial registra hipótese, fixture, procedimento, esperado, observado, evidência e limitação.
5. Nenhuma conclusão foi aceita por autoridade do relatório anterior; cada uma foi confrontada com código, teste ou fonte primária.

## 6. Reprodutibilidade do laboratório

```bash
cd /tmp/opencode/fp-gov-002a-lab
CARGO_NET_OFFLINE=true CARGO_TARGET_DIR=/tmp/opencode/fp-gov-002a-lab/target \
  cargo build --release
./target/release/fpgov2a-lab l5-toctou-swap
```

Código-fonte em `evidence/lab/`; logs em `evidence/logs/`. Os caminhos absolutos do `Cargo.toml` apontam para a raiz do workspace desta máquina.

## 7. Limitações da baseline

- As fixtures rodam em tmpfs: não representam I/O de disco real.
- A comparação entre manifestos prova integridade do estado atual e divergência dos seis arquivos, mas não reconstrói o conteúdo antigo (não preservado).
- O manifesto FP-GOV-002 foi gerado no fechamento da operação anterior; os documentos desta FP-GOV-002A são posteriores e ficam fora dele por desenho (não se regenera um manifesto de evidência fechada).
