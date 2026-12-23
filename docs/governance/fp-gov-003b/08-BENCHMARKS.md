# 08 — Benchmarks (FP-GOV-003B)

- **Data:** 2026-12-23
- **Dados:** `evidence/bench-physical.json`; históricos de tmpfs preservados em
  `fp-gov-003` e `fp-gov-003a`.
- **Ambiente:** Ryzen 7 5700G (16 threads), 30 GiB, CachyOS kernel 7.3.7.

## 1. Orçamento (fixado antes das fixtures)

| Recurso | Limite |
|---|---|
| Disco | ≤ 1 GiB (fixtures apagadas a cada tamanho) |
| Duração | ≤ 15 min |
| RAM | ≤ 2 GiB |
| Dados | apenas sintéticos, sob `target/` do próprio projeto |
| Cache do sistema | **não limpo** (proibido) |
| `sudo` / dispositivo de bloco | nunca |

## 2. Armazenamento físico local (btrfs em disco, 1ª execução × quente)

Repetições: 5 (1k/10k), 3 (50k), 1 (100k).

| Arquivos | Scan 1ª (ms) | Scan quente mediana (ms) | Pesquisa (ms) | Inventário (ms) | Hash (ms) | Cancelamento (ms) | RSS (MB) |
|---:|---:|---:|---:|---:|---:|---:|---:|
| 1.000 | 3,6 | 3,5 | 0,7 | 0,1 | 11,2 | 0,44 | 3,3 |
| 10.000 | 17,7 | 16,7 | 4,9 | 0,9 | 103,0 | 0,35 | 6,3 |
| 50.000 | 86,5 | 84,1 | 24,3 | 5,0 | 538,6 | 0,39 | 18,3 |
| 100.000 | 167,1 | 167,1 | 49,4 | 14,4 | 1.065,9 | 0,37 | 17,4 |

- “1ª execução” é a primeira repetição do processo, **não** cache frio: o cache
  do sistema não foi limpo.
- Tamanhos de arquivo variados (0 a 8 KiB), ~1,9 KiB em média.
- Nenhuma extrapolação para SSD/HDD além do que foi medido.

## 3. Comparação com tmpfs (100k, mesma máquina)

| Estágio | tmpfs (003A) | btrfs físico (003B) |
|---|---:|---:|
| Scan | 150,7 ms | 167,1 ms |
| Pesquisa | 7,5 ms | 49,4 ms |
| Inventário | 7,6 ms | 14,4 ms |
| Hash | 999,7 ms | 1.065,9 ms |

O scan e o hash ficam próximos porque os metadados/páginas estavam em cache; a pesquisa difere também por variação entre execuções (registrada como limitação na 003A). tmpfs **não** é apresentado como desempenho de disco.

## 4. Formas de árvore (tmpfs, 10k, 3 repetições) — recorde

| Forma | Scan (ms) | Pesquisa (ms) | Cancelamento (ms) | Observação |
|---|---:|---:|---:|---|
| flat | 15,7 | 3,6 | 0,3 | 100 dirs × 100 |
| wide | 14,1 | 2,9 | 0,2 | 1 dir × 10k |
| deep | 30,0 | 65,8 | 0,1 | 200 níveis |
| dups | 33,9 | 3,4 | 0,3 | 2.500 grupos × 4 |
| hardlinks | 15,1 | 3,9 | 0,2 | 5k objetos × 2 nomes |
| mixed | 15,3 | 3,7 | 0,3 | 0 B–64 KiB |
| restricted | 0,3 (100 erros) | — | 0,3 | permissões 000 |

A pesquisa profunda é lenta porque o comparador de ordenação aloca
`to_db_bytes()` a cada comparação (achado P1-10 do backlog).

## 5. Limitações

- Sem cache frio controlado (proibido limpar cache); sem cold start real.
- 100k físico com 1 repetição.
- `RSS` é corrente por processo, não pico por cenário.
- tmpfs e btrfs não representam SSD/HDD/NFS/USB não testados.
- 200k foi medido apenas em tmpfs (003A: 374,8 MB RSS, 294,2 ms scan).
