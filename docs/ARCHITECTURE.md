# Arquitetura

Documento de visão geral para quem chega agora. O detalhe histórico e as
deliberações estão em `docs/governance/`; as ADRs em
`docs/governance/phase-zero/09-adrs/`.

## Princípios

1. **Segurança de dados primeiro.** Nenhuma otimização, recurso ou estética
   justifica uma operação ambígua sobre arquivos do usuário.
2. **Autoridade explícita.** Raízes são abertas pelo operador e viram
   descritores; caminhos relativos são resolvidos a partir delas, nunca de
   strings absolutas vindas da UI.
3. **Núcleo puro, bordas finas.** Planejamento, consultas e agregações são
   funções puras testáveis sem filesystem. I/O fica em `fp-fs`/`fp-sys` e no
   harness.
4. **Evidência antes de alegação.** Cada garantia tem teste ou documento que a
   sustenta; o resto é declarado como não demonstrado.
5. **Nada destrutivo sem invariantes.** O domínio não tem `Delete`; o executor
   de produção não existe.

## Mapa de crates

```
fp-domain      tipos e invariantes de domínio (sem I/O, sem UI)
fp-sys         syscalls Linux (único lugar com unsafe)
fp-fs          operações de FS ancoradas em descritores
fp-journal     journal SQLite, WAL, claims, recuperação
fp-core        scanner, planejador puro, consultas, duplicatas, prévia
fp-poc-rs      harness experimental de execução + benchmark
fp-desktop     Tauri v2 + IPC somente leitura (consome fp-core/fp-fs)
```

Direção de dependência: `fp-desktop`/`fp-poc-rs` → `fp-core` → `fp-fs` →
`fp-sys`; `fp-domain` na base; `fp-journal` é usado pelo harness. Nenhum crate
de núcleo depende de Tauri ou Svelte.

## Fluxo somente leitura (o que o produto faz hoje)

```
operador ── --root/FP_WORKSPACE_ROOTS ──► Workspace (backend)
                                           │ abre RootHandle (fd)
WebView (não confiável)                    │
  │ invoke(list_roots)  ◄── IDs opacos + nome curto
  │ invoke(scan_root)   ──► scan_root(dirfd, sem seguir symlink)
  │ invoke(search_entries) ─► query::filter/sorted
  │ invoke(storage_inventory) ─► query::inventory
  │ invoke(find_duplicates) ──► size_candidates → hash por fd (limites)
  │ invoke(preview_plan)    ──► PathProbe real → build_plan → resumo Markdown
  ◄── caminhos RELATIVOS (RelPath) e metadados
```

Não há comando de escrita nesse diagrama. O executor experimental vive em
`tools/fp-poc-rs`, fora do IPC do produto.

## Tipos centrais

| Tipo | Onde | Papel |
|---|---|---|
| `RootHandle` | `fp-fs` | Raiz autorizada como descritor; operações são relativas a ele |
| `RelPath` / `ScopedPath` | `fp-domain` | Caminho relativo validado (sem `..`, absoluto ou NUL), preservando bytes não-UTF8 |
| `FileIdentity` / `FileFingerprint` | `fp-domain` | Identidade do objeto (dev, ino, tamanho, mtime, ctime, modo, nlink) e conteúdo opcional |
| `ScanReport` | `fp-core` | Entradas, erros, truncamento, cancelamento |
| `SearchFilters` | `fp-core` | Filtros combináveis e explícitos |
| `DuplicateReport` | `fp-core` | Grupos com confiança, erros de hash, limites, estimativa de recuperação |
| `PlanItem` / `PlanStatus` | `fp-domain` | Decisão por item, razões, risco, ordem |
| `PlanSummary` | `fp-core` | Contagens, bytes, espaço adicional estimado |
| `Workspace` | `fp-desktop` | Raízes imutáveis + cache de snapshot com limites de IPC |

## Invariantes arquiteturais

- O componente final é resolvido por `openat2` com `RESOLVE_BENEATH`,
  `RESOLVE_NO_SYMLINKS` e `RESOLVE_NO_MAGICLINKS`; fallback componente a
  componente com `O_NOFOLLOW`.
- Hash e identidade são lidos do **descritor aberto**, com conferência contra o
  `lstat` do nome.
- A varredura **não segue symlinks** e nunca sai da raiz por `..`.
- Um snapshot é uma observação datada, não uma garantia: todo consumidor
  revalida antes de efeito.
- O plano é puro e não executa nada; a prévia mostra o que mudaria e o que está
  bloqueado.
- Duplicatas são um **relatório**: nenhuma função apaga, move ou marca para
  exclusão.
- Limites de recurso (entradas, resultados, arquivos hasheados, bytes lidos)
  são constantes do backend e aparecem na resposta quando atingidos.

## Concorrência

- A varredura é sequencial por diretório, com pilha de descritores (sem recursão
  ilimitada) e cancelamento cooperativo.
- O cache de snapshots do workspace é protegido por um mutex único: chamadas de
  IPC são serializadas de propósito para limitar consumo. Não há paralelismo de
  hash no produto ainda.
- Journal e executor experimental têm transações SQLite e testes de dois
  workers concorrentes.

## Desempenho medido

Tabela completa em
[`fp-gov-003/09-BENCHMARKS.md`](governance/fp-gov-003/09-BENCHMARKS.md). Em
fixtures tmpfs: 10k arquivos → scan 15,1 ms, pesquisa 0,8 ms, inventário 0,7 ms,
confirmação de duplicatas 6,9 ms, plano 26,5 ms, RSS 30 MB. 100k → scan
150,7 ms, RSS 190 MB. Números de tmpfs não representam disco real.

## Estratégia de testes

- Unidade: domínio, planner, journal, consultas, duplicatas, relatório, IPC.
- Integração: matriz M0 (executor experimental), `fp_gov_003` (scan/FS
  adversarial), workspace desktop.
- UI: Playwright + axe em Chromium (proxy do WebKitGTK, não equivalente).
- Benchmarks sintéticos com limites de disco/memória.
- O que não é testável neste ambiente está declarado como pendente, não
  simulado como aprovado.

## Estado e lacunas

Funcional: leitura, consultas, inventário, duplicatas, prévia. Ausente:
executor de produção, escrita via IPC, undo na UI, i18n, instalador,
empacotamento, suporte a outras plataformas. Bloqueado: M1 formal (C1–C6) e
executor (invariantes de TOCTOU/claims/WAL).
