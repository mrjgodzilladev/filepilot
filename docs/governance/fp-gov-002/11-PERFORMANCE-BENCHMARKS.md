# 11 — Performance benchmarks

- **Data:** 2026-12-22
- **Binário:** `target/release/fp-bench` (Rust 1.100.1, perfil release)
- **Resultados brutos:** `evidence/benchmarks/bench-rust-gov002.json` e `bench-rust-gov002-large.json`
- **Natureza:** harness experimental; não é benchmark do produto final nem promessa de desempenho.

## 1. Ambiente

| Item | Valor |
|---|---|
| CPU | 16 vCPUs |
| RAM | 30 GiB |
| Kernel | 7.3.7-2-cachyos, x86_64 |
| FS | `/tmp` tmpfs (13 GB livres), `/dev/shm` tmpfs |
| Armazenamento | memória (tmpfs), sem HDD/SSD real |
| Rust | 1.100.1, release |
| SQLite embarcado | 3.55.0 |
| Cache | page cache quente; sem `drop_caches` (exigiria root) |
| Fixtures | arquivos de ~64 bytes |

## 2. Metodologia

- Cada tamanho roda em processo filho próprio (RSS/CPU isolados).
- 3 repetições e mediana para 100/1.000/10.000; 1 repetição para 50k/100k/250k.
- Mínimo/máximo registrados no JSON (`stage_range`) para os tamanhos com 3 repetições.
- Estágios separados: inventário, hash, plano, journal (J1 e J2), operações FS, recovery.
- Percentis de hash por arquivo.
- Nenhuma meta artificial foi fixada antes das medições.

## 3. Resultados (mediana)

| Arquivos | Inventário | Hash | Plano | Journal J1 | Journal J2 | Ops FS | Recovery | RSS | CPU |
|---|---|---|---|---|---|---|---|---|---|
| 100 | 0,2 ms | 1,1 ms | 0,2 ms | 20,8 ms | 17,0 ms | 26,9 ms | 3,8 ms | 6,5 MB | 80 ms |
| 1.000 | 1,3 ms | 9,9 ms | 2,5 ms | 198,7 ms | 164,8 ms | 260,6 ms | 38,8 ms | 10,4 MB | 840 ms |
| 10.000 | 14,2 ms | 100,5 ms | 25,6 ms | 2.061,5 ms | 1.694,0 ms | 2.733,2 ms | 44,4 ms | 29,3 MB | 7.080 ms |
| 50.000 | 72,0 ms | 502,4 ms | 155,5 ms | n/d | n/d | n/d | n/d | 94,6 MB | 1.250 ms |
| 100.000 | 143,3 ms | 975,9 ms | 285,6 ms | n/d | n/d | n/d | n/d | 184,0 MB | 2.430 ms |
| 250.000 | 364,7 ms | 2.455,8 ms | 782,4 ms | n/d | n/d | n/d | n/d | 450,5 MB | 6.170 ms |

Intervalos (min–max) em 10k: journal J1 2.054,7–2.118,5 ms; ops FS 2.721,7–2.752,2 ms.

Throughput derivado (10k): scan ≈ 704k arquivos/s; hash ≈ 100k/s; plano ≈ 390k/s; journal J1 ≈ 4,9k ops/s; ops FS ≈ 3,7k ops/s.

Latência de hash por arquivo (p50/p95/p99): 100k → 0,0088 / 0,0111 / 0,0195 ms.

## 4. Cargas progressivas

| Cenário | Quantidade | Status |
|---|---:|---|
| S1 | 100 | Executado |
| S2 | 1.000 | Executado |
| S3 | 10.000 | Executado |
| S4 | 50.000 | Executado (scan/hash/plano) |
| S5 | 100.000 | Executado (scan/hash/plano) |
| S6 | 250.000 | Executado (scan/hash/plano) |
| S7 | 500.000 | **Não executado** |
| S8 | 1.000.000 | **Não executado** |

**Justificativa para S7/S8:** a memória já se mostrou linear em 3 pontos (50k/100k/250k) e o disco/memória seriam suficientes (estimativa ~900 MB/1,8 GB de RSS e ~2/4 GB em tmpfs), mas o ganho de informação é marginal e o custo de tempo é alto. Não é uma alegação de que o sistema não aguentaria: é uma decisão declarada de não medir.

## 5. Comparação com FP-GOV-001

| Estágio | FP-GOV-001 | FP-GOV-002 | Leitura |
|---|---|---|---|
| 10k scan | 15,0 ms | 14,2 ms | Mesma ordem; ruído. |
| 10k hash | 99,8 ms | 100,5 ms | Reproduzido. |
| 10k plano | 27,3 ms | 25,6 ms | Reproduzido. |
| 10k RSS | 29,3 MB | 29,3 MB | Reproduzido. |
| 100k scan | 141,5 ms | 143,3 ms | Reproduzido. |
| 100k hash | 977,1 ms | 975,9 ms | Reproduzido. |
| 100k plano | 275,9 ms | 285,6 ms | +3,5%: ruído/validação extra; sem sinal de regressão. |
| 100k RSS | 184,7 MB | 184,0 MB | Reproduzido. |

Conclusão: os números herdados se reproduzem dentro do ruído. Nenhuma regressão de desempenho foi introduzida pelas correções de auditoria.

## 6. Gargalos

1. **Journal**: 2,06 s de 2,73 s das ops FS em 10k (~75%). É o custo de durabilidade por transição.
2. **Hash**: linear, ~100k arquivos/s para arquivos pequenos; para arquivos grandes será I/O-bound.
3. **Memória**: linear com o número de arquivos (ver `12-MEMORY-AND-STREAMING.md`).
4. **Plano**: barato; não é gargalo.

## 7. I/O

`/proc/self/io` reportou `read_bytes=0` e `write_bytes=0` porque tmpfs não contabiliza I/O de bloco. **I/O não foi medido**; nenhuma conclusão sobre armazenamento real pode ser tirada.

## 8. Limitações

- tmpfs, arquivos minúsculos, cache quente, uma máquina.
- 100k/250k sem journal/execução/recovery.
- Sem comparação com concorrentes.
- Sem queda de energia, sem HDD.
- Benchmarks envelhecem: versões e comandos registrados em `17-REPRODUCIBILITY` (da FP-GOV-001) e no README desta operação.
