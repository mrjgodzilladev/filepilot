# 12 — Benchmarks

- **Data:** 2026-12-22
- **Binário:** `target/release/fp-bench` (`tools/fp-poc-rs/src/bin/fp-bench.rs`), Rust 1.100.1, perfil release.
- **Resultado bruto:** `evidence/bench-rust.json` e `evidence/bench-rust-100k.json`.
- **Natureza:** harness experimental, não benchmark de produto.

## 1. Metodologia

- Cada tamanho roda em **processo filho próprio** (RSS/CPU isolados).
- 3 repetições para 100/1.000/10.000; 1 repetição para 100.000 (custo).
- Mediana entre repetições.
- Fixtures: arquivos de ~64 bytes, nome único, em `/tmp` (tmpfs).
- Estágios medidos separadamente:
  1. **Inventário:** varredura de metadados ancorada.
  2. **Hash:** BLAKE3 lido pelo descritor, com latência por arquivo.
  3. **Plano:** planner puro com sonda em memória.
  4. **Journal:** criar sessão + `claim` + 6 transições por item (7 commits FULL por item), sem efeito no FS.
  5. **Ops FS:** `rename` real por item com o protocolo completo de journal (7 commits + 2 fsync de diretório).
  6. **Recovery:** 1.000 operações em `APPLIED` reconciliadas com sonda sintética.
- Sem `drop_caches` (exigiria root); tmpfs mantém tudo em page cache.
- Nenhuma meta artificial foi fixada antes das medições.

## 2. Resultados

| Arquivos | Inventário | Hash | Plano | Journal | Ops FS | Recovery | RSS | CPU |
|---|---|---|---|---|---|---|---|---|
| 100 | 0,2 ms | 1,0 ms | 0,2 ms | 20,6 ms | 26,4 ms | 3,8 ms | 6,4 MB | 60 ms |
| 1.000 | 1,4 ms | 10,0 ms | 2,3 ms | 201,4 ms | 271,1 ms | 38,5 ms | 10,3 MB | 700 ms |
| 10.000 | 15,0 ms | 99,8 ms | 27,3 ms | 2.024,7 ms | 2.651,9 ms | 42,7 ms | 29,3 MB | 5.250 ms |
| 100.000 | 141,5 ms | 977,1 ms | 275,9 ms | n/d | n/d | n/d | 184,7 MB | 2.410 ms |

Latência de hash por arquivo (p50 / p95 / p99, em ms):

| Arquivos | p50 | p95 | p99 |
|---|---|---|---|
| 100 | 0,0085 | 0,0107 | 0,0353 |
| 1.000 | 0,0084 | 0,0106 | 0,0146 |
| 10.000 | 0,0091 | 0,0116 | 0,0161 |
| 100.000 | 0,0088 | 0,0111 | 0,0195 |

Consumo de armazenamento das fixtures (blocos de 512 B, inclui journal nos tamanhos até 10k): 4,7 MB (100), 11,7 MB (1k), 70,7 MB (10k), 390,7 MB (100k, sem journal).

## 3. Interpretação

1. **Scan, hash e plano escalam linearmente e são baratos** neste dataset: 100k em ~1,4 s somados.
2. **O journal domina o custo de execução:** em 10k, 2,02 s dos 2,65 s de "ops FS" são transições duráveis; o rename + fsync de diretórios é ~0,63 s. Durabilidade, não movimentação, é o gargalo.
3. **Recovery tem custo baixo** por decisão (~43 ms para 1.000).
4. **RSS cresce ~1,8 kB/arquivo** (185 MB em 100k) porque o harness mantém entradas e plano em memória. Para 1M será necessário streaming e estruturas compactas.
5. **O journal ocupa espaço relevante** (eventos por transição). Retenção/checkpoint/compactação é requisito de produto.
6. `read_bytes`/`write_bytes` do `/proc/self/io` ficaram 0 porque tmpfs não gera I/O de bloco contabilizado. **I/O não foi medido de forma útil**; não citar como resultado.

## 4. Comparação com o PoC Python

Não comparar diretamente: o PoC Python media outros estágios, usava menos estados de journal e outro ambiente de execução. A conclusão qualitativa coincide (journal é o custo dominante), mas os números **não** são comparáveis. O relatório da fase zero registrou 4,45 s para 10k (plano 1,62 s + execução 2,35 s) em Python; o Rust M0 mede 27,3 ms de plano e 2,65 s de ops FS. A diferença de plano é grande, mas os protocolos não são idênticos.

## 5. Metas

Nenhuma meta de produto foi estabelecida além do alvo provisório do PRD (`10k < 10 s`, `RSS < 300 MB`), que foi atendido com folga neste dataset. Não transformar isso em promessa para arquivos grandes ou HDD.

## 6. Limitações

- tmpfs, arquivos minúsculos, page cache quente.
- 100k sem journal/execução/recovery.
- Uma única máquina, um único processo por medição.
- Sem I/O de bloco medido.
- Sem comparação com concorrentes (não foram executados).
- Benchmarks envelhecem: registrar versões e comando.

## 7. Reprodução

```bash
cargo build --release -p fp-poc-rs --bin fp-bench
target/release/fp-bench --sizes 100,1000,10000 --reps 3 --out /tmp/bench.json
target/release/fp-bench --sizes 100000 --reps 1 --out /tmp/bench-100k.json
```
