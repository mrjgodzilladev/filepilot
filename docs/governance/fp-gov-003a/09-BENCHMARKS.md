# 09 — Benchmarks da FP-GOV-003A

- **Data:** 2026-12-23
- **Dados:**
  - `evidence/bench-50k-200k.json` (fp-bench principal)
  - `evidence/bench-shapes.json` (formas de árvore + cancelamento)
  - `evidence/bench-readonly*.json` da FP-GOV-003 (histórico preservado)
- **Ambiente:** AMD Ryzen 7 5700G (16 threads), 30 GiB, CachyOS kernel
  7.3.7-2-cachyos, Rust 1.100.1 release, fixtures em **tmpfs**
  (`/tmp/opencode`).

## 1. Orçamento definido antes das fixtures

| Recurso | Orçamento |
|---|---|
| Disco por fixture | ≤ 1 GiB |
| Pico de tmpfs | ≤ 4 GiB (uma forma por vez, descartada ao final) |
| RAM do processo | ≤ 2 GiB |
| Duração por cenário | ≤ 10 min |
| Dados reais | nenhum |
| Dados por arquivo | 0–64 KiB sintéticos |

## 2. Escala principal (fp-bench, mediana)

| Arquivos | Scan | Hash | Pesquisa | Inventário | Dup. cand. | Dup. conf. | Plano | RSS |
|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 50.000 | 76,0 ms | 486,9 ms | 16,4 ms | 3,9 ms | 6,2 ms | 55,0 ms | 140,6 ms | 97,5 MB |
| 200.000 | 294,2 ms | 1.946,9 ms | 65,2 ms | 15,8 ms | 27,3 ms | 303,2 ms | 608,1 ms | **374,8 MB** |

50k: 3 repetições. 200k: 1 repetição (regra do harness para ≥100k). Extrapolação
além de 200k **não** é feita.

Throughput de scan: 50k ≈ 658k entradas/s; 200k ≈ 680k entradas/s.

## 3. Formas de árvore (10.000 arquivos pedidos, 3 repetições)

| Forma | Entradas | Erros | Scan med/min/max (ms) | Pesquisa | Inventário | Dup. cand. | Cancelamento (ms) | RSS |
|---|---:|---:|---|---:|---:|---:|---:|---:|
| flat (100 dirs × 100) | 10.100 | 0 | 15,7 / 15,4 / 16,1 | 3,6 | 0,8 | 1,2 | 0,3 | 5,5 MB |
| wide (1 dir × 10k) | 10.000 | 0 | 14,1 / 13,9 / 14,1 | 2,9 | 0,6 | 0,7 | 0,2 | 5,6 MB |
| deep (200 níveis) | 10.200 | 0 | 30,0 / 29,1 / 32,1 | 65,8 | 1,5 | 1,9 | 0,1 | 15,4 MB |
| dups (2.500 grupos × 4) | 11.000 | 0 | 33,9 / 33,9 / 35,9 | 3,4 | 0,7 | 0,9 | 0,3 | 15,4 MB |
| hardlinks (5k × 2 nomes) | 10.002 | 0 | 15,1 / 15,1 / 16,6 | 3,9 | 0,6 | 0,7 | 0,2 | 15,4 MB |
| mixed (0 B–64 KiB) | 10.100 | 0 | 15,3 / 15,3 / 15,4 | 3,7 | 1,0 | 1,1 | 0,3 | 15,4 MB |
| restricted (100 dirs 000) | 100 | **100** | 0,3 / 0,3 / 0,3 | 0,0 | 0,0 | 0,0 | 0,3 | 15,4 MB |

Observações:
- `restricted` prova que permissão negada vira erro por entrada e o scan continua
  (100 diretórios ilegíveis, 100 erros, sem pânico).
- `deep` custa ~2× o scan raso e a pesquisa é 20× mais lenta (65,8 ms) porque o
  comparador de ordenação aloca `to_db_bytes()` a cada comparação. **Achado de
  desempenho** registrado no backlog (pré-computar chaves).
- Cancelamento mediano: **0,1–0,4 ms** após 100 entradas visitadas.
- RSS é o valor corrente do processo (não o pico por forma); formas posteriores herdam a
  memória não devolvida.

## 4. Comparação com a FP-GOV-003 (tmpfs, mesma máquina)

| Arquivos | Scan 003 | Scan 003A | RSS 003 | RSS 003A |
|---:|---:|---:|---:|---:|
| 100.000 | 150,7 ms | (não repetido em 003A) | 190 MB | (não repetido) |
| 200.000 | não medido | **294,2 ms** | projetado ~380 MB | **374,8 MB medido** |

A projeção de memória da 003 para 200k foi **confirmada** (374,8 MB), resolvendo
essa lacuna como medição.

## 5. Limitações

- tmpfs: tempos de I/O otimistas; não representam SSD/HDD. `io_read_bytes` é 0
  porque tmpfs não passa pelo contador de bloco.
- 200k com 1 repetição; sem intervalo de confiança.
- Arquivos pequenos no bench principal; `mixed` cobre tamanhos variados só nas formas.
- Disco físico local e cache frio/quente não foram testados nesta rodada.
- Não mede responsividade da WebView nem latência de cancelamento pela UI.
- Anomalia registrada: a pesquisa em 50k (16,4 ms, 3 reps) ficou acima da de 100k
  (7,5 ms, 1 rep) em execuções distintas. Não inferir linearidade entre execuções.
