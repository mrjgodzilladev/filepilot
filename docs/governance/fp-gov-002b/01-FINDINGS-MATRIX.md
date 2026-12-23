# 01 — Matriz de achados F-01–F-11

- **Data:** 2026-12-22
- **Fonte das definições:** `docs/governance/fp-gov-002a/00-EXECUTIVE-SUMMARY.md` §2 (tabela de achados), conferida contra a evidência de cada experimento.
- **Observação de numeração:** o briefing da FP-GOV-002B usa “F-11” para rastreabilidade em uma passagem e para AUD-04 em outra. A numeração da FP-GOV-002A é a canônica aqui; o mapeamento é feito **por conteúdo**, não por número. A rastreabilidade é tratada como item próprio (T-01).

## 1. Classificação por grupo

| Grupo | Definição | Achados |
|---|---|---|
| **A — Bloqueios de integridade** | Podem causar efeito errado, perda ou corrupção | F-05 (TOCTOU), F-06 (DTO não-UTF8), F-07 (backup) |
| **B — Bloqueios de correção funcional** | O comportamento declarado não é o observado | F-01 (storage_bytes), F-03 (estado EXECUTING), F-04 (checkpoint), F-08 (claim órfão) |
| **C — Observabilidade, armazenamento e desempenho** | Medição, retenção, WAL, escala | F-02 (WAL retido), F-10 (journal 100k) |
| **D — Rastreabilidade e cobertura** | Evidência incompleta | F-11 (AUD-04 sem teste), T-01 (atribuição fp-sys/fp-bench) |
| **E — Riscos que dependem de arquitetura ou decisão humana** | Não se resolvem com patch local | TOCTOU residual pleno, lease de claim, archive/prune, a11y humana, produto, plataformas |

## 2. Superfície real de exposição

Nem todo achado tem a mesma exposição. O estado atual do produto é M0: **o IPC expõe apenas `app_info` e `validate_rule`** (`apps/desktop/src-tauri/src/lib.rs`), sem comando de filesystem. Portanto:

| Achado | Alcançável pela UI atual? | Alcançável pelo harness experimental? | Severidade prática hoje |
|---|---|---|---|
| F-01 | Não | Sim (medição) | Baixa no produto; média na evidência |
| F-02 | Não (UI não abre transação longa) | Sim | Média para retenção futura |
| F-03 | Não | Sim | Média no harness |
| F-04 | Não | Sim | Baixa |
| F-05 | Não | Sim | **Média (impede executor de produção)** |
| F-06 | Não (nenhum caminho atravessa o IPC) | Sim (DTO de plano futuro) | **Alta se M1 executar por caminho** |
| F-07 | Não | Sim (backup) | Baixa |
| F-08 | Não | Sim | Média |
| F-09 | Não | Sim (planner) | Baixa (portabilidade) |
| F-10 | N/A | Medido | Informativo |
| F-11 | N/A | N/A | Cobertura |

**Regra aplicada:** um defeito do motor experimental não recebe automaticamente a severidade de uma vulnerabilidade alcançável pela interface. Hoje nenhum dos achados é alcançável pela UI do produto.

## 3. Matriz antes/depois

| ID | Definição original | Antes (002A) | Depois (002B) | Status 002B | Evidência |
|---|---|---|---|---|---|
| **F-01** | `storage_bytes` calcula o caminho do WAL com `with_extension("db-wal")`; banco sem extensão reporta WAL = 0 (real 86.552 B). | Defeito confirmado (L1) | Caminho derivado de `<db>-wal`; L1 reporta 86.552 B = real. Teste `storage_bytes_encontra_wal_sem_extensao`. | **CORRIGIDO E VERIFICADO** | `evidence/logs/l1-storage-bytes-after.log` |
| **F-02** | Leitor longo retém o WAL: 256,6 MiB × 3,9 MiB de controle; checkpoint silenciosamente inefetivo. | Confirmado (L10) | Checkpoint retorna `busy=true`, `log=65313`, `checkpointed=267`; WAL permanece 256,6 MiB até o leitor sair; depois 0. Amplificação em si **não é eliminável** por patch (é retenção do SQLite). | **RISCO RESIDUAL DOCUMENTADO** | `04-JOURNAL-WAL-AND-BENCHMARKS.md`; `l10-…-after.log` |
| **F-03** | Falha de rename (destino criado durante o hash) deixa a operação em `EXECUTING` sem erro. | Confirmado (L9) | `mark_rename_failure` grava `RENAME_FAILED: …` e transita para `FAILED`; `lstat` pós-rename falho vai para `RECOVERY_REQUIRED`. Teste `falha_de_rename_registra_erro_e_estado_final`. | **CORRIGIDO E VERIFICADO** | `02-REMEDIATION.md` §F-03 |
| **F-04** | `checkpoint_truncate` ignora o retorno do PRAGMA: sucesso reportado sem truncamento. | Confirmado (L10) | `CheckpointResult { busy, log, checkpointed }`; `#[must_use]`; bench e testes verificam. Teste `checkpoint_reporta_busy_com_leitor_e_trunca_depois`. | **CORRIGIDO E VERIFICADO** | `02-REMEDIATION.md` §F-04 |
| **F-05** | Janela TOCTOU entre validação pelo descritor e `renameat2` por nome; pós-checagem detecta, não reverte. | Confirmado (L5) | Revalidação imediatamente antes do rename **contém** a troca anterior; a troca após a revalidação ainda move o impostor e é detectada depois. Não é eliminação. | **RISCO RESIDUAL DOCUMENTADO** | `03-TOCTOU.md` |
| **F-06** | `RelPath` em JSON DTO converte bytes não-UTF8 em U+FFFD silenciosamente. | Confirmado (L2) | Serializer emite string para UTF-8 e `{"$fp-bytes-hex":…}` para não-UTF8; round-trip exato. 5 testes novos. | **CORRIGIDO E VERIFICADO** | `02-REMEDIATION.md` §F-06 |
| **F-07** | `backup_to` grava em nome lossy quando o destino não é UTF-8. | Confirmado (L3) | API online do SQLite com `AsRef<Path>`; backup no caminho exato. Teste `backup_preserva_caminho_nao_utf8`. | **CORRIGIDO E VERIFICADO** | `02-REMEDIATION.md` §F-07 |
| **F-08** | Claim órfão de processo morto fica preso em `PLANNED`; recovery não libera. | Confirmado (L4) | `orphan_claims()` lista; `release_claim(op, worker)` libera só por identidade e só em `PLANNED`, com evento; CLI exige `--confirm`; recovery reporta e **não** declara abandono. Lease/heartbeat continua ausente. | **PARCIALMENTE CORRIGIDO** | `02-REMEDIATION.md` §F-08 |
| **F-09** | Casefold incompleto: `ß` × `SS` não detectado. | Confirmado (L6) | Heurística NFC→maiúsculas→minúsculas detecta `ß`/`SS` e `ς`/`σ`; **não** é case folding completo. Testes `colisao_de_caixa_para_eszett`, `…sigma_final`. | **PARCIALMENTE CORRIGIDO** | `02-REMEDIATION.md` §F-09 |
| **F-10** | Journal em 100k não medido. | Lacuna | **Medido:** 20,07 s, 4.983 ops/s, 80,9 MiB, 848 B/op, WAL 5,9 MiB, integrity ok, recovery vazio 17,8 ms. | **CORRIGIDO E VERIFICADO** (lacuna preenchida) | `04-JOURNAL-WAL-AND-BENCHMARKS.md` §2 |
| **F-11** | AUD-04 sem teste discriminante no Linux. | Parcial | Seam `name_len_units(name, NameEncoding)` com teste das duas codificações; a discriminação do comportamento antigo real continua impossível neste SO. | **PARCIALMENTE CORRIGIDO** | `02-REMEDIATION.md` §F-11 |
| **T-01** | Origem das alterações em `fp-sys/linux.rs` e `fp-bench.rs` não atribuída. | Lacuna | Nenhuma fonte histórica recuperável (sem Git, sem conteúdo antigo); validação técnica do estado atual feita. | **INCONCLUSIVO** | `02-REMEDIATION.md` §T-01 |

## 4. Achados visuais adicionais da 002A (F-12–F-15)

Não fazem parte de F-01–F-11, mas foram registrados para não se perderem:

| ID | Achado | Estado na 002B |
|---|---|---|
| F-12 | D2/D3 sem semântica tabular | **Parcial:** D4 tem tabela semântica; D1–D3 preservadas como evidência histórica, não alteradas |
| F-13 | "Manter ambos" sem nome resultante | **Parcial:** corrigido em D4; D1–D3 preservadas |
| F-14 | D1-13 rotula datas como "ESTADO" | **Parcial:** não repetido em D4; D1 preservada |
| F-15 | Ranking de naming | Registrado em `07-C1-C6-AND-HUMAN-PROCEDURES.md` |

## 5. Regra de leitura

Uma linha só é **CORRIGIDO E VERIFICADO** quando existe teste que falha no comportamento antigo (ou demonstração equivalente) e passa no novo. As demais mantêm o nome do estado real, sem otimismo.
