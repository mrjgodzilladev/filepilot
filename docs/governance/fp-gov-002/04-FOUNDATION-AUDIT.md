# 04 — Foundation audit

- **Data:** 2026-12-22
- **Método:** revisão do código real (não do relatório anterior), reprodução dos testes e questionamento das conclusões herdadas.
- **Baseline reproduzida:** 89 testes Rust (agora 97 após correções), 35 cenários Python, 10 Playwright, 13 estados axe.

## Resumo

| Dimensão | Avaliação |
|---|---|
| Separação de crates | Boa: dependências em uma só direção, sem ciclos. |
| `unsafe` | Excelente: isolado em `fp-sys`, com contratos de segurança comentados. |
| Tratamento de erros | Bom: enums tipados por crate; sem `unwrap` em caminhos de biblioteca (verificado por revisão). |
| Invariantes de domínio | Boas, mas normalização Unicode e formatos persistidos tinham defeitos reais (corrigidos). |
| Testabilidade | Boa no núcleo; UI E2E limitada; cobertura percentual **não medida**. |
| Concorrência | Claim transacional correto; falta cancelamento no harness Rust. |
| Observabilidade | Journal de eventos; sem logs estruturados unificados. |
| Manutenibilidade | Boa estrutura; dívida em documentação de APIs públicas. |

## Achados

| ID | Severidade | Achado | Evidência | Status |
|---|---|---|---|---|
| AUD-01 | **Alta** | Chaves de normalização do planner usavam `display_lossy`, fazendo nomes não-UTF8 distintos colidirem (falso conflito) | código anterior de `normalized_key`/`case_key`; teste novo `nomes_nao_utf8_distintos_nao_colidem_por_lossy` | **Corrigido** |
| AUD-02 | Média | `Journal::open` ativava WAL antes de checar `user_version`, podendo modificar um banco de schema futuro | ordem das PRAGMAs; teste novo `abrir_schema_futuro_nao_altera_o_arquivo` | **Corrigido** |
| AUD-03 | Média | Truncamento por profundidade máxima da varredura não era sinalizado | `scanner.rs`; teste `profundidade_maxima_sinaliza_truncamento` | **Corrigido** |
| AUD-04 | Média | Limite de nome usava a codificação persistida (BOM/UTF-16 no Windows) | `name_too_long`; agora mede componentes conforme a plataforma | **Corrigido** |
| AUD-05 | Média | Não havia API para agrupar transições pós-efeito sem enfraquecer a intenção durável | ausência em `fp-journal`; `transition_many` + 2 testes | **Adicionado** (experimental) |
| AUD-06 | Média | `release_stale_claims` existe, mas recovery não o chama; sem lease/heartbeat, liberar claim automaticamente poderia roubar item de worker vivo | revisão de `recovery::recover` | **Aberto** (decisão documentada) |
| AUD-07 | Média | TOCTOU residual: validação pelo descritor e `renameat2` pelo nome; pós-checagem detecta mas não reverte | `executor.rs` + `05-FILESYSTEM-SAFETY.md` | **Aberto** (limite do kernel) |
| AUD-08 | Média | `backup_to` usa `VACUUM INTO` com caminho lossy: nomes não UTF-8 não são suportados no backup | `journal.rs::backup_to` | **Aberto** (limitação) |
| AUD-09 | Baixa | Casefold usa `to_lowercase`, não o case folding Unicode completo (ex.: `ß`/`SS`) | `case_key` | **Aberto** |
| AUD-10 | Baixa | `create_session` aceita 0 operações | usado no teste de corrupção de journal | **Aberto** |
| AUD-11 | Baixa | Comandos Tauri customizados não são capability-gated por padrão; hoje são puros, mas o padrão precisa de verificação em CI | `capabilities/default.json` | **Aberto** |
| AUD-12 | Baixa | CSP permite `style-src 'unsafe-inline'`; pode ser endurecida após inspeção do bundle | `tauri.conf.json` | **Aberto** |
| AUD-13 | Baixa | Sem `PRAGMA integrity_check` automático na abertura/recovery | `Journal::open` | **Aberto** (M2) |
| AUD-14 | Baixa | Harness Rust não tem cancelamento cooperativo (o PoC Python tem) | `execute_session` | **Aberto** (M2) |
| AUD-15 | Baixa | Cobertura percentual não medida (nenhum cargo-llvm-cov instalado) | `cargo test` | **NÃO MEDIDO** |

## Por crate

### `fp-domain`

- **Responsabilidade:** tipos puros (caminho escopado, identidade, estados, plano, regras).
- **Contratos públicos:** `RelPath`, `ScopedPath`, `RootId`, `FileIdentity`, `ContentHash`, `FileFingerprint`, `OperationState`, `PlanItem`, `RuleSet`, `DomainError`.
- **Dependências:** `serde`, `thiserror`, `unicode-normalization`.
- **Invariantes:** caminho relativo sem `..`/NUL; transições de estado válidas; identidade em camadas; regras serializáveis.
- **Superfície de risco:** normalização Unicode, codec de persistência, transições.
- **Pontos fortes:** núcleo sem I/O, determinístico, testável; 22 testes.
- **Pontos fracos:** casefold incompleto; sem validação de limites por FS no domínio.
- **Cobertura:** 22 testes; não medida por percentual.
- **Melhoria justificada:** teste de propriedades para `RelPath` (bytes aleatórios) em M2.

### `fp-sys`

- **Responsabilidade:** único crate com `unsafe`; wrappers finos das syscalls Linux.
- **Contratos:** `open_root`, `openat`, `openat2`, `fstat`, `lstatat`, `renameat2_noreplace`, `unlinkat`, `fsync`, `mkdirat`, `RawStat`, `major`/`minor` e constantes.
- **Dependências:** `libc`.
- **Invariantes:** todo `unsafe` tem comentário `SAFETY`; devolve `OwnedFd` (sem vazamento) ou erro.
- **Risco:** ABI, errno, flags.
- **Fortes:** isolamento exemplar; sem lógica de negócio.
- **Fracos:** sem testes unitários próprios (testado indiretamente); Windows/macOS não existem.
- **Melhoria:** testes diretos com `tempfile` para `renameat2`, `openat2` e `fstat`.

### `fp-fs`

- **Responsabilidade:** resolução ancorada, identidade por fd, hash, rename sem sobrescrita, classificação de volume, fsync.
- **Dependências:** `fp-domain`, `fp-sys`, `blake3`, `thiserror`.
- **Invariantes:** só caminhos relativos; sem seguir symlink; sem fallback que sobrescreva.
- **Risco:** TOCTOU, semântica de montagem, FS sem `RENAME_NOREPLACE`.
- **Fortes:** política conservadora de volume; erros explícitos.
- **Fracos:** `volume` sem teste de USB/rede real; 3 testes.
- **Cobertura:** 3 testes.
- **Melhoria:** testes de montagem com `tmpfs`/`bind` (exigiria root; documentar) e testes diretos de rename.

### `fp-journal`

- **Responsabilidade:** persistência durável, CAS, claim, eventos, recovery, backup.
- **Dependências:** `fp-domain`, `rusqlite` (bundled), `serde`, `serde_json`, `thiserror`.
- **Invariantes:** transições validadas; eventos append-only; recovery só decide estados permitidos e grava evidência; schema versionado.
- **Risco:** corrupção, adulteração pelo mesmo UID, crescimento, locking.
- **Fortes:** 22 testes, incluindo concorrência real, falha injetada, corrupção, backup e schema futuro.
- **Fracos:** sem lease de claim; sem integridade automática; backup não-UTF8.
- **Melhoria:** heartbeat/lease em M2; archive/retention.

### `fp-core`

- **Responsabilidade:** scanner ancorado, planner puro, validação de IPC.
- **Dependências:** `fp-domain`, `fp-fs`, `serde`, `serde_json`, `thiserror`, `unicode-normalization`.
- **Invariantes:** planner sem I/O; validação rejeita caminho arbitrário; scanner não segue symlink.
- **Fortes:** 22 testes puros; separação limpa.
- **Fracos:** sem teste de scanner com volume real; sem streaming de resultados.
- **Melhoria:** iterador de scan em vez de `Vec` (M1/streaming).

### `fp-poc-rs`

- **Responsabilidade:** harness experimental, guard de fixtures, executor, testes de integração, benchmark.
- **Dependências:** todos os crates + `serde_json`, `tempfile`, `thiserror`.
- **Invariantes:** nunca opera fora de `/tmp/opencode` ou `/dev/shm/fp-m0-rs-*`.
- **Fortes:** 28 testes de integração; mede estágios.
- **Fracos:** executor single-thread; sem cancelamento; é código experimental (não deve ser promovido sem revisão).
- **Melhoria:** mover para um crate `xtask`/harness claramente não publicado.

### `apps/desktop`

- **Responsabilidade:** IPC mínimo e spike de UI.
- **Dependências:** Tauri 2.13.1, Svelte 5, Vite 8.
- **Invariantes:** nenhum comando de filesystem; capabilities mínimas.
- **Fortes:** 6 testes de IPC; frontend com 10 testes de a11y em Chromium.
- **Fracos:** a11y real no webview não homologada; sem rate limit.

## Contagem de testes (verificada)

| Suíte | Baseline | Após correções |
|---|---|---|
| Rust workspace | 89 | **97** |
| Python PoC | 35 cenários / 224 checks | 35 / 224 |
| Playwright | 10 | 10 |
| axe protótipos FP-GOV-001 | 13 estados | 13 estados |
| axe previews FP-GOV-002 | — | 54 estados |

A contagem **não** é usada como medida de qualidade: os testes foram avaliados pelo que cobrem (falha, concorrência, corrupção), não pelo número.
