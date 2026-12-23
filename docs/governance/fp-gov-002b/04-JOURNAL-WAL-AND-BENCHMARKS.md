# 04 — Journal, WAL e benchmarks

- **Data:** 2026-12-22
- **Base:** F-01, F-02, F-04, F-10 + correções da 002B.
- **Logs:** `evidence/logs/` e `docs/governance/fp-gov-002a/evidence/logs/` (antes).

## 1. O que foi feito

| Item | Antes | Depois |
|---|---|---|
| Caminho do WAL | `with_extension("db-wal")` (errado sem extensão) | `<db>-wal` exato |
| Retorno do checkpoint | `()` | `CheckpointResult { busy, log, checkpointed }`, `#[must_use]` |
| WAL com leitor | cresce e o “checkpoint” mente | cresce igual, mas `busy=true` é reportado; nenhuma promessa de liberação |
| Journal 100k | não medido | medido |

## 2. Journal em 100 mil operações (lacuna F-10 preenchida)

20 sessões × 5.000 operações, WAL/FULL, tmpfs, transições completas:

| Métrica | Valor |
|---|---|
| Tempo | **20,070 s** |
| Throughput | **4.983 ops/s** |
| DB após checkpoint | **80,9 MiB** |
| Custo | **848 B/op** |
| WAL de pico amostrado | 5,9 MiB |
| WAL após checkpoint | 0,0 MiB |
| `integrity_check` | `ok` |
| Recovery sem pendências | **17,8 ms** |

A projeção anterior de ~100 MB foi levemente conservadora; a ordem de grandeza se confirmou.

## 3. WAL retido por leitor (F-02)

| Condição | WAL | Checkpoint reportado |
|---|---:|---|
| 2.000 ops com leitor segurando snapshot | **256,6 MiB** | `busy=true`, `log=65313`, `checkpointed=267` |
| Mesmo WAL, após `checkpoint_truncate()` | 256,6 MiB | sucesso, sem truncar |
| Após liberar o leitor | **0,0 MiB** | `busy=false` |
| Controle: 2.000 ops sem leitor | **3,9 MiB** | — |

Amplificação ≈ **66×**. Não houve bloqueio material do escritor (4.088 vs 5.273 ops/s; a diferença é compatível com variância).

**Observação de contenção:** com o `busy_timeout` padrão de 15 s, o checkpoint esperou o leitor por 15 s antes de retornar `busy`. Em uma UI, o checkpoint deve rodar fora da thread principal e com timeout curto.

**O que isso não é:** não é perda de durabilidade. O WAL é a garantia de atomicidade do SQLite; retê-lo é o preço de um leitor longo. A mitigação é arquitetural: snapshots curtos, paginação keyset, checkpoint com resultado verificado, archive/prune.

## 4. Alternativas de journal (reavaliação)

| Alternativa | Veredito 002B |
|---|---|
| **A. Baseline J1** | **Manter em M1.** Durabilidade máxima, sem regressão. |
| B. Batching J2 | Ganho medido de 3–14% (mediana 1663,5 vs 2051,0 = **18,9%** nesta rodada), mas reduz granularidade de eventos. Não adotado. Exige teste de crash dedicado e aprovação. |
| C. Streaming J3 | Maior impacto em memória; não implementado. Prototipar antes de 1M. |
| D. B + archive/checkpoint | Recomendado para manutenção futura, não para M1. |
| E. Preservar tudo | **Sim para M1**, com `CheckpointResult` e retenção documentada. |

Nenhuma configuração `synchronous=NORMAL/OFF` foi testada: não mudaria a conclusão (manter FULL) e a perda de garantia é conhecida.

## 5. Benchmarks comparados

**Critério definido antes da interpretação:** uma regressão material exigiria (a) desvio > 10% na mediana de 3 repetições, (b) mesma direção em 10k e 100k quando ambos existirem e (c) explicação mecânica plausível. Nenhum critério isolado conclui.

Ambiente 002B: sem Playwright concorrente; tmpfs; cache quente; uma máquina; release. 10k com 3 repetições (mediana), 100k com 1.

| Estágio | 002 | 002A (com carga) | 002B (sem carga) | Δ 002B vs 002 |
|---|---:|---:|---:|---:|
| 10k scan | 14,2 ms | 15,7 ms | **14,9 ms** | +4,9% |
| 10k hash | 100,5 ms | 102,2 ms | **97,1 ms** | −3,4% |
| 10k plano | 25,6 ms | 27,3 ms | **27,3 ms** | +6,6% |
| 10k journal J1 | 2.061,5 ms | 2.135,7 ms | **2.051,0 ms** | −0,5% |
| 10k journal J2 | 1.694,0 ms | 1.720,7 ms | **1.663,5 ms** | −1,8% |
| 10k ops FS | 2.733,2 ms | 2.825,0 ms | **2.703,0 ms** | −1,1% |
| 10k recovery | 44,4 ms | 44,6 ms | **43,9 ms** | −1,1% |
| 10k RSS | 29,3 MB | 29,0 MB | **29,4 MB** | +0,3% |
| 100k scan | 143,3 ms | 151,0 ms | **147,2 ms** | +2,7% |
| 100k hash | 975,9 ms | 972,2 ms | **957,4 ms** | −1,9% |
| 100k plano | 285,6 ms | 285,7 ms | **279,1 ms** | −2,3% |
| 100k RSS | 184,0 MB | 185,2 MB | **184,7 MB** | +0,4% |

**Dispersão 10k (002B):** J1 1.940,7–2.140,8 ms; J2 1.633,1–1.875,1 ms; ops FS 2.670,5–2.851,7 ms; scan 14,6–15,1 ms; hash 96,2–97,3 ms; plano 26,8–27,5 ms. Latência de hash por arquivo p50/p95/p99 = 0,0089/0,0107/0,0140 ms.

**Interpretações corrigidas:**

1. O scan de 10k variou **10,6%** na 002A (15,7 vs 14,2), mas apenas **4,9%** na 002B sem carga. A variação de 10,6% era inflada pelo Playwright concorrente; não era regressão.
2. O **tempo agregado de ops FS** (2.703 ms) é maior que o journal J1 (2.051 ms) porque inclui o próprio journal + rename + fsync. “O journal domina todo o tempo de execução” é falso; “o journal é a maior parcela isolada” é o que os dados sustentam (~76% das ops FS, ~29% do CPU total de 6.950 ms).
3. O plano de 10k subiu 6,6%, mas o de 100k caiu 2,3% com o mesmo código: ruído, não regressão. O custo do folding extra é pequeno demais para ser isolado aqui.

**Conclusão:** nenhuma regressão material pelos critérios definidos. Não é uma prova de ausência de regressão; é ausência de evidência acima do ruído.

## 6. Limitações

tmpfs (I/O de bloco não medido), arquivos minúsculos, cache quente, uma máquina, 100k com uma repetição, sem 250k nesta rodada, sem comparação com concorrentes, sem queda de energia.
