# 04 — Journal, recovery e desempenho

- **Data:** 2026-12-22
- **Base:** `09-JOURNAL-INVESTIGATION`, `10-RECOVERY-VALIDATION`, `11-PERFORMANCE-BENCHMARKS`, `12-MEMORY-AND-STREAMING` + medições próprias desta rodada.

## 1. Conclusões recuperadas (e o que foi feito com elas)

| Conclusão anterior | Estado nesta reauditoria |
|---|---|
| WAL + `synchronous=FULL` | **Reproduzido** (teste `configura_wal_full_e_schema`; PRAGMA = wal, 2). |
| CAS de estados | **Reproduzido** (código + testes; `UPDATE … WHERE state=?` com checagem de rowcount). |
| Claim concorrente | **Reproduzido** (teste de 2 workers; 40 itens, claim único). |
| Recovery idempotente | **Reproduzido** (teste de crash durante recovery; L7 recovery vazio). |
| Batching J2 ≈13% | **Reproduzido** dentro do ruído (ver §4). |
| Streaming J3 proposto | **Continua não implementado/medido**; nenhuma evidência nova muda a conclusão. |
| Retenção J4 proposta | **Reforçada** pela amplificação de WAL (§3); archive/prune continua ausente. |
| Crescimento ~1 KB/op | **Medido em 100k:** 848 B/op de DB (§2). |

## 2. Journal em 100 mil operações (lacuna preenchida)

Experimento L7: 20 sessões × 5.000 operações, transições completas (`VALIDATED→PREPARED→EXECUTING→APPLIED→VERIFIED→COMMITTED`), WAL/FULL, tmpfs.

| Métrica | Valor |
|---|---|
| Operações | 100.000 |
| Tempo | **20,829 s** |
| Throughput | **4.801 ops/s** |
| DB antes do checkpoint | 80,9 MiB |
| WAL antes do checkpoint | 6,3 MiB (pico amostrado) |
| DB após checkpoint | 80,9 MiB |
| WAL após checkpoint | 0,0 MiB |
| Custo por operação | **848 B** |
| `PRAGMA integrity_check` | `ok` |
| Recovery sem pendências | 18,1 ms |

**Leitura:** a projeção anterior (~100 MB para 100k) era conservadora mas da ordem certa (84,8 MB medidos). O custo por operação é estável na faixa.

## 3. Amplificação de WAL com leitor concorrente (achado novo)

Experimento L10:

| Condição | Operações | WAL de pico | Throughput |
|---|---:|---:|---:|
| Leitor com snapshot aberto | 2.000 | **256,6 MiB** | 3.871 ops/s |
| Controle sem leitor | 2.000 | **3,9 MiB** | 4.925 ops/s |

- Amplificação ≈ **66×**.
- `checkpoint_truncate()` **retornou sucesso** com o leitor aberto, mas o WAL permaneceu em 256,6 MiB; só truncou após o leitor sair.
- O escritor **não foi bloqueado** de forma material (WAL permite um escritor + leitores).

**Implicações:** uma UI que mantenha uma transação de leitura aberta, ou um processo de relatório, pode inflar o WAL em centenas de MB (GBs em cargas maiores). Não é perda de durabilidade; é risco de disco e de previsibilidade (R-35 reforçado). Mitigação: snapshots curtos, paginação keyset, checkpoint com informação de `busy`, métricas de WAL.

## 4. Comparação normalizada dos benchmarks

Condições: mesma máquina, mesmo perfil release, mesmo tmpfs, cache quente, arquivos ~64 B. **Durante a medição, outro projeto executava uma suíte Playwright** (§2 de `01-BASELINE-AND-METHOD`), portanto diferenças de até ~6% não devem ser lidas como regressão.

| Estágio | FP-GOV-001 | FP-GOV-002 | Reauditoria 002A | Δ vs 002 |
|---|---:|---:|---:|---:|
| 10k scan | 15,0 ms | 14,2 ms | 15,7 ms | +10,6% |
| 10k hash | 99,8 ms | 100,5 ms | 102,2 ms | +1,7% |
| 10k plano | 27,3 ms | 25,6 ms | 27,3 ms | +6,6% |
| 10k journal J1 | 2,02 s | 2.061,5 ms | 2.135,7 ms | +3,6% |
| 10k journal J2 | — | 1.694,0 ms | 1.720,7 ms | +1,6% |
| 10k ops FS | 2,65 s | 2.733,2 ms | 2.825,0 ms | +3,4% |
| 10k recovery | 43 ms | 44,4 ms | 44,6 ms | +0,5% |
| 10k RSS | 29,3 MB | 29,3 MB | 29,0 MB | −1,0% |
| 100k scan | 141,5 ms | 143,3 ms | 151,0 ms | +5,4% |
| 100k hash | 977,1 ms | 975,9 ms | 972,2 ms | −0,4% |
| 100k plano | 275,9 ms | 285,6 ms | 285,7 ms | +0,0% |
| 100k RSS | 184,7 MB | 184,0 MB | 185,2 MB | +0,7% |

**Conclusão:** nenhuma regressão material. O scan de 100k (+5,4%) é o maior desvio e é compatível com carga concorrente; não há evidência suficiente para afirmar regressão. Não foi executado 250k nesta rodada (carga extensa com outro projeto ativo); o valor anterior (365 ms scan, 451 MB RSS) permanece como referência não reproduzida agora.

**O gargalo continua sendo o journal:** em 10k, J1 ≈ 2,14 s contra 2,83 s de ops FS totais (incluindo o próprio journal). O número "journal domina ~75%" depende de como se contabiliza o journal dentro de ops FS; a leitura correta é: **o custo de durabilidade é a maior parcela isolada**, e o filesystem agregado (scan+hash+rename) é menor que ele em arquivos pequenos.

## 5. Alternativas de journal

| Alternativa | Durabilidade | Latência/Throughput | Memória | I/O | Recuperabilidade | Complexidade | Risco de regressão |
|---|---|---|---|---|---|---|---|
| **A. Baseline J1** | Alta (FULL) | Base | O(N) no plano | Commits por op | Alta | Base | Base |
| **B. Batching J2** | Alta para intenção; granularidade pós-efeito menor | +13–20% no journal | Igual | Menos commits | Alta (PREPARED permanece) | Baixa | Médio (eventos agregados) |
| **C. Streaming J3** | Alta | Não medido | **O(janela)** | Mais escrita durante planejamento | Alta | Alta | Alto |
| **D. B + J4 (checkpoint/archive)** | Alta | Ganho de B + contenção de WAL | Igual | Checkpoint controlado | Alta | Média | Baixo/Médio |
| **E. Preservar tudo** | Alta | Base | O(N) | Base | Alta | Base | Base |

**Recomendação:** **A/E para M1** (manter a arquitetura atual). **C antes de mirar 1M** (maior benefício de memória). **B somente após teste de crash dedicado e aprovação do proprietário**. **J4 (archive + checkpoint com retorno de busy) como requisito de manutenção**, agora reforçado por F-02/F-04.

Não foi testada nenhuma configuração `synchronous=NORMAL/OFF`: nenhuma pergunta material da baseline depende disso, e a conclusão (não adotar) não mudaria. Qualquer teste futuro dessas configurações deve ser descartável, rotulado como perda de durabilidade e nunca promovido ao produto.

## 6. Recovery: simulações e repetição

- Crash de processo em `PREPARED`, `EXECUTING` e `AFTER_RENAME` via `FP_CRASH_AT` (processo sai com 42) e recovery subsequente: cobertos pelos testes; após `AFTER_RENAME` o recovery decidiu `COMMITTED` corretamente.
- Crash **durante** o recovery (limite de decisões + saída): nova passada completa; terceira passada vazia.
- L9: falha de rename → recovery `EXECUTING → RECOVERY_REQUIRED`.
- L7: recovery sobre 100k sem pendências = 18 ms.
- Repetição sobre a mesma operação: idempotente nos cenários cobertos.

**Distinção obrigatória:** `FP_CRASH_AT` é encerramento de processo, **não** queda de energia. `Journal::open_with_fault` é falha injetada, **não** falha física. Nenhum teste desta operação cobre perda de energia, corrupção sutil do WAL ou falha de hardware.

## 7. Limitações

- tmpfs, uma máquina, arquivos pequenos.
- I/O de bloco não medido (`/proc/self/io` = 0 em tmpfs).
- WAL amostrado a cada 5.000 operações em L7; L10 mede o total, não a curva.
- 100k do journal não inclui operações de FS reais na mesma sessão.
- Uma única versão de SQLite (3.55.0 embarcado).
