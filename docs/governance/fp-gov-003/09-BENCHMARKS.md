# 09 — Benchmarks

- **Data:** 2026-12-23
- **Dados brutos:** `evidence/bench-readonly.json` (100/1.000/10.000) e
  `evidence/bench-readonly-100k.json` (100.000).
- **Comando:** `cargo run --release --bin fp-bench -- --sizes 100,1000,10000 --reps 3 --out …`
  e o mesmo com `--sizes 100000 --reps 1`.

## 1. Ambiente

| Item | Valor |
|---|---|
| CPU | AMD Ryzen 7 5700G with Radeon Graphics, 16 threads |
| RAM | 30 GiB |
| Sistema | CachyOS, kernel 7.3.7-2-cachyos (x86_64) |
| Rust | 1.100.1, perfil `release` |
| Fixtures | `/tmp/opencode` em **tmpfs** (sem I/O de bloco real) |
| Dataset | arquivos regulares de ~60 bytes, conteúdo único, em `a/src/NNNNNN.bin` |

Cada tamanho roda em **processo filho** próprio; RSS/CPU não se acumulam entre
escalas. Medianas de 3 repetições até 10k; **1 repetição em 100k**.

## 2. Resultados (ms, mediana)

| Arquivos | Scan | Hash | Pesquisa | Inv. report | Dup. candidatos | Dup. confirmação | Plano | Journal J1 | Journal J2 | Ops FS | Recovery | RSS | CPU |
|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 100 | 0,19 | 1,11 | 0,01 | 0,01 | 0,01 | 0,03 | 0,17 | 21,16 | 17,35 | 32,84 | 3,76 | 6,6 MB | 90 ms |
| 1.000 | 1,70 | 10,45 | 0,09 | 0,07 | 0,07 | 0,50 | 2,30 | 195,07 | 160,29 | 284,08 | 38,34 | 10,6 MB | 860 ms |
| 10.000 | 15,14 | 99,30 | 0,76 | 0,72 | 1,09 | 6,94 | 26,51 | 2.005,68 | 1.663,27 | 2.709,84 | 44,41 | 30,1 MB | 7.040 ms |
| 100.000 | 150,74 | 999,66 | 7,46 | 7,64 | 12,62 | 118,87 | 298,14 | n/d | n/d | n/d | n/d | 189,9 MB | 2.640 ms |

Journal J1/J2/FS/recovery não rodam acima de 10k (decisão do harness para tempo e disco).

## 3. Throughput e latências derivadas

| Métrica | 1k | 10k | 100k |
|---|---:|---:|---:|
| Entradas varridas/s | 589.036 | 660.449 | 663.390 |
| Hash por arquivo p50 / p95 / p99 | ~9,1 / ~10,2 / ~14,6 µs | ~9,2 / ~12,0 / ~17,0 µs | ~9,0 / ~11,8 / ~17,5 µs |
| Pesquisa sobre o snapshot | 0,09 ms | 0,76 ms | 7,46 ms |

O scan escala aproximadamente linear a partir de 1k. A pesquisa é um filtro
sequencial simples sobre as entradas em memória.

## 4. Memória e armazenamento

- RSS: 6,6 MB (100), 10,6 MB (1k), 30,1 MB (10k), **189,9 MB (100k)**.
- ≈1,9 KB por entrada em 100k. Projeção para o teto de 200k: ≈380 MB
  (**projeção, não medida**).
- Fixture em tmpfs: 4,8 / 12,0 / 78,3 / 390,7 MB para 100/1k/10k/100k.
- `io_read_bytes` reportado é 0 porque tmpfs não passa pelo contador de I/O de
  bloco; isso **não** significa que o hash não leu os arquivos.

## 5. Comparação com a baseline 002B (10k)

| Estágio | 002B | 003 | Diferença |
|---|---:|---:|---:|
| Journal J1 | 2.051,0 ms | 2.005,7 ms | −2,2% |
| Journal J2 | 1.663,5 ms | 1.663,3 ms | ≈0% |
| Ops FS | 2.703,0 ms | 2.709,8 ms | +0,3% |

Dentro do ruído deste ambiente; nenhuma regressão material pelo critério
documentado nas operações anteriores.

## 6. Limitações (não esconder)

- tmpfs: tempos de I/O otimistas; não représentam disco, USB, NFS ou SMB.
- 100k com 1 repetição; sem intervalo de confiança estatístico.
- Arquivos minúsculos: hash de arquivos grandes é medido separadamente apenas
  em teste (16 MiB esparso), não neste bench.
- Não mede latência de cancelamento, tempo até primeiro resultado na UI,
  responsividade da WebView, nem consumo durante a UI real.
- Journal e FS ops acima de 10k não foram executados nesta rodada.
- Nenhum disco real com falha física foi usado.

## 7. Leitura de produto

O caminho somente leitura (scan, pesquisa, inventário, candidatos) é rápido o
bastante para árvores de dezenas de milhares de arquivos neste hardware. O
plano a 100k (298 ms) e a confirmação de duplicatas (119 ms só de hash já
calculado) indicam onde otimizar depois: pré-hash e estruturas de índice por
tamanho. O teto de memória é o limite mais relevante antes de aumentar o teto de
entradas do IPC.
