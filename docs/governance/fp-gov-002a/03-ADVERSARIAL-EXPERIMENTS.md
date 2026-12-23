# 03 — Experimentos adversariais complementares

- **Data:** 2026-12-22
- **Laboratório:** `evidence/lab/` (crate isolada, dependências por caminho, target próprio)
- **Logs:** `evidence/logs/l1..l10`
- **Escopo:** somente fixtures descartáveis em `/tmp/opencode`. Nenhum arquivo pessoal, nenhum mount real, nenhum sudo.

## 1. Revisão independente de `unsafe`

`fp-sys/linux.rs` é a única camada `unsafe`. Inspeção própria:

| Propriedade | Avaliação |
|---|---|
| FFI | `open`, `openat`, `openat2`, `fstat`, `fstatat`, `renameat2`, `unlinkat`, `fsync`, `mkdirat`; todos com retorno -1 → `last_os_error`. |
| Lifetime de descritores | `OwnedFd` desde o retorno; `BorrowedFd` só durante a chamada. Sem `from_raw_fd` duplicado. |
| Ownership | Cada função cria um fd novo e transfere para `OwnedFd`; RAII fecha. |
| Erros do kernel | Propagados como `io::Error`; `ENOSYS`/`EINVAL`/`ELOOP`/`EXDEV` tratados na resolução. |
| Validação de parâmetros | `CString::new` rejeita NUL; `OpenHow` é `#[repr(C)]` e totalmente inicializado. |
| Invariantes Linux | `major/minor` seguem o encoding glibc; `openat2` usa `SYS_openat2`; constantes conferidas com `openat2(2)`/`rename(2)`. |
| Cancelamento | Não há cancelamento cooperativo no harness Rust (AUD-14, confirmado no código). |

Nenhum vazamento de fd foi observado nos experimentos. O limite de descritores foi exercitado (L8) sem panic.

## 2. Experimentos

### L1 — storage_bytes com banco sem extensão

- **Hipótese:** `storage_bytes` reporta WAL = 0 quando o caminho do banco não tem extensão.
- **Fixture:** journal em `/tmp/…/l1/journal` (sem extensão).
- **Procedimento:** abrir, criar sessão, claim, transição; comparar `storage_bytes()` com os arquivos reais.
- **Esperado:** reportar o WAL real.
- **Observado:** reportou `db 4096 B, wal 0 B`; o WAL real é `journal-wal` com **86.552 B**.
- **Causa:** `self.path.with_extension("db-wal")` gera `journal.db-wal`, não `journal-wal`.
- **Evidência:** `evidence/logs/l1-storage-bytes.log`.
- **Limitação:** afeta medição/retenção, não durabilidade. Benchmarks usam `journal.db` e não foram afetados.
- **Classificação:** **novo defeito (F-01)**, média.

### L2 — Perda de bytes não-UTF8 no DTO JSON

- **Hipótese:** serializar `RelPath` não-UTF8 em JSON corrompe os bytes.
- **Fixture:** `RelPath::from_db_bytes(b"caf\xe9-\xff.txt")`.
- **Procedimento:** `to_string` + `from_str`, comparar bytes.
- **Esperado:** round-trip íntegro ou recusa explícita.
- **Observado:**
  - original: `[99,97,102,233,45,255,46,116,120,116]`
  - JSON: `"caf�-�.txt"`
  - round-trip: `[99,97,102,239,191,189,45,239,191,189,46,116,120,116]`
  - **perda silenciosa = true** (U+FFFD substitui `0xE9` e `0xFF`).
- **Evidência:** `l2-nonutf8-json.log`.
- **Limitação:** hoje o IPC não executa arquivos; o risco se materializa se o DTO for usado para executar.
- **Classificação:** **confirmado (F-06 / SEC-06 / I-05 no limite do IPC)**; alto se usado para execução. Reforça a exigência de IDs opacos.

### L3 — Backup com destino não-UTF8

- **Hipótese:** `backup_to` grava em nome lossy.
- **Fixture:** destino `backup-\xff.db`.
- **Procedimento:** `VACUUM INTO` via `backup_to`, verificar existência.
- **Esperado:** arquivo no caminho pedido.
- **Observado:** `backup-\xff.db` **não existe**; foi criado `backup-\u{fffd}.db`.
- **Evidência:** `l3-backup-nonutf8.log`.
- **Limitação:** só em caminho de backup não-UTF8.
- **Classificação:** **confirmado (F-07 / AUD-08 / SEC-07)**; baixa.

### L4 — Claim órfão

- **Hipótese:** um claim de processo morto fica preso.
- **Fixture:** journal com 1 operação.
- **Procedimento:** claim por "morto", drop da conexão (sem transição), reabrir, tentar claim, rodar `recover`.
- **Esperado:** item liberado ou recuperado.
- **Observado:** novo claim = `None`; recovery = 0 ações; estado final `Planned`, `worker=Some("morto")`.
- **Evidência:** `l4-orphan-claim.log`.
- **Limitação:** a liberação automática poderia roubar item de worker vivo sem lease (por isso foi conscientemente não feita).
- **Classificação:** **confirmado (F-08 / AUD-06 / SEC-02)**; média. Requer lease/heartbeat ou instância única.

### L5 — TOCTOU determinístico

- **Hipótese:** a troca do nome entre a validação pelo descritor e o `renameat2` move o objeto errado, detectável só depois.
- **Fixture:** `a/x.txt = ORIGINAL-A`, `b/` vazio.
- **Procedimento:** `identify_at` → `open_verified_source` → renomear `x.txt` para `subtraido.txt` e criar novo `x.txt = IMPOSTOR-B` → `rename_noreplace` → comparar destino com o fd aberto.
- **Esperado:** nenhuma sobrescrita; detectar a divergência.
- **Observado:** destino recebeu inode do impostor (conteúdo `IMPOSTOR-B`); original preservado em `subtraido.txt`; pós-checagem **detectou = true**.
- **Evidência:** `l5-toctou-swap.log`.
- **Limitação:** `renameat2` por nome não pode ser amarrado ao descritor; mesmo usuário com acesso de escrita ao diretório é o modelo de ameaça.
- **Classificação:** **risco detectável, não eliminado (F-05 / SEC-01 / AUD-07)**. `RENAME_NOREPLACE` eliminou a sobrescrita; a escolha do objeto é mitigada por revalidação + pós-checagem + recovery. Não há eliminação por construção.

### L6 — Casefold Unicode incompleto

- **Hipótese:** `ß` × `SS` não é detectado como colisão case-insensitive.
- **Fixture:** duas origens ok; destinos `straße.txt` e `strasse.txt`.
- **Procedimento:** `build_plan` com sonda em memória.
- **Esperado:** colisão por caixa sinalizada em FS case-insensitive.
- **Observado:** ambos `Ok`; `to_lowercase("ß")="ß"` e `to_lowercase("SS")="ss"`.
- **Evidência:** `l6-casefold-gap.log`.
- **Limitação:** só relevante em FS case-insensitive ou portagem Windows/macOS.
- **Classificação:** **confirmado (F-09 / AUD-09 / SEC-12)**; baixa.

### L7 — Journal em 100 mil operações

- **Hipótese:** o custo por operação se mantém linear e o armazenamento é da ordem de ~1 KB/op.
- **Fixture:** 20 sessões × 5.000 operações, transições completas, WAL/FULL, tmpfs.
- **Procedimento:** medir tempo total, tamanho do DB e do WAL antes/depois de checkpoint, integridade e recovery.
- **Esperado:** ~20 s; DB da ordem de dezenas de MiB; WAL truncável.
- **Observado:** **20,829 s** (4.801 ops/s); DB **80,9 MiB**; **848 B/op**; WAL 6,3 MiB (pico amostrado) → 0 após checkpoint; `integrity_check = ok`; recovery sem pendências em 18,1 ms.
- **Evidência:** `l7-journal-scale.log`.
- **Limitação:** tmpfs, uma máquina, arquivos pequenos; não mede queda de energia; a amostragem do WAL é a cada 5.000 operações.
- **Classificação:** lacuna preenchida (F-10). A projeção anterior de ~100 MB para 100k foi levemente conservadora (real 80,9 MiB), mas da mesma ordem.

### L8 — Limite de descritores

- **Hipótese:** o scanner degrada com erro limpo, sem panic, sob `RLIMIT_NOFILE` baixo.
- **Fixture:** árvore de profundidade 40 com 200 arquivos.
- **Procedimento:** executar com limite 64, 128 e 256.
- **Esperado:** scan completa ou erro explícito.
- **Observado:** 240 entradas, 0 erros, sem truncamento, sem panic em 64/128/256.
- **Evidência:** `l8-rlimit-{64,128,256}.log`.
- **Limitação:** o scanner mantém um fd por nível da pilha; profundidade 40 cabe em 64. Limites ainda menores ou árvores mais profundas não foram testados. `EMFILE` no executor não foi forçado.
- **Classificação:** **parcialmente verificado**; I-30 continua não verificada por completo.

### L9 — Destino criado durante o hash da origem

- **Hipótese:** uma falha de `renameat2(EEXIST)` deixa o item em `EXECUTING` sem erro registrado.
- **Fixture:** origem de 256 MiB; thread cria o destino após 40 ms.
- **Procedimento:** `plan_move` → `execute_session` com concorrente → inspecionar o journal → `recover`.
- **Esperado:** falha limpa ou estado recuperável.
- **Observado:** `execute_session = Ok((committed=0, failed=1))`; estado `Executing`; `error = None`; origem e destino ambos presentes; recovery → `Executing → RECOVERY_REQUIRED`.
- **Evidência:** `l9-dst-race-state.log`.
- **Limitação:** depende de timing (reproduzido com folga de ~100 ms de hash). Não houve perda de dados.
- **Classificação:** **novo achado (F-03)**; média (higiene de estado, não integridade). Recovery resolve.

### L10 — WAL retido por leitor concorrente

- **Hipótese:** um snapshot de leitura longo impede o checkpoint e o WAL cresce muito.
- **Fixture:** journal novo; leitor segura `BEGIN; SELECT ...`.
- **Procedimento:** 2.000 operações completas com o leitor aberto; medir WAL; checkpoint; fechar leitor; checkpoint; repetir a carga sem leitor (controle).
- **Esperado:** crescimento limitado e truncamento após o leitor sair.
- **Observado:**
  - com leitor: **256,6 MiB** de WAL para 2.000 ops (3.871 ops/s);
  - `checkpoint_truncate()` com leitor aberto retornou sucesso e o WAL permaneceu **256,6 MiB**;
  - após liberar o leitor: **0,0 MiB**;
  - controle sem leitor: **3,9 MiB** de pico, 4.925 ops/s; após checkpoint 0,0 MiB.
  - Amplificação ≈ **66×**.
- **Evidência:** `l10-reader-blocked-checkpoint.log`.
- **Limitação:** um único cenário; o leitor ficou aberto durante toda a carga; não se mediu tempo de bloqueio do escritor (não houve bloqueio material: throughput próximo do controle).
- **Classificação:** **novo achado (F-02/F-04)**; média. Afeta retenção, espaço em disco e previsibilidade; **não** enfraquece durabilidade. Reforça R-35.

## 3. Classificação dos riscos

| Classe | Riscos |
|---|---|
| **Eliminado por construção** | Sobrescrita de destino no caminho coberto: `RENAME_NOREPLACE` + `EEXIST` fail-closed (S03/S04, L5). Escape de raiz: `openat2(BENEATH|NO_SYMLINKS)` + `O_NOFOLLOW` (S06/S08, m0_matrix). |
| **Mitigado** | Objeto errado movido por corrida: revalidação por descritor + pós-checagem + `RECOVERY_REQUIRED` (L5). FD leaks: RAII (L8). Unicode: NFC + bytes originais (L6). |
| **Detectável** | Mudança de conteúdo/objeto antes do efeito (`IdentityChanged`/`ContentChanged`); conflito de destino (`EEXIST`); divergência pós-rename (L5). |
| **Recuperável** | Estado indeterminado após crash/erro → `RECOVERY_REQUIRED` com evidência; idempotência comprovada (m0_matrix, L9). |
| **Residual não resolvido** | Janela TOCTOU entre validação e `renameat2`; claim órfão sem lease; WAL retido por leitor; backup não-UTF8; casefold exótico; sem teste de energia/USB/rede. |

## 4. Conclusão

Nenhum experimento produziu perda de dados ou sobrescrita não autorizada. Os quatro achados novos (F-01–F-04) são de operação/medição/estado, não de durabilidade. Os riscos residuais são os já conhecidos, agora com reprodução mais forte do que no relatório anterior.
