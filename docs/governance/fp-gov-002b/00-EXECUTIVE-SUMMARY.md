# 00 — Executive summary (FP-GOV-002B)

- **Projeto:** FilePilot (codinome interno)
- **Proprietário:** MRJGodzilla
- **Data:** 2026-12-22
- **Operação:** FP-GOV-002B — Targeted Foundation Remediation & Experience Consolidation
- **Classificação:** **REMEDIAÇÃO DIRECIONADA CONCLUÍDA COM RESSALVAS**
- **M1:** **BLOQUEADO** · **Executor de produção:** bloqueado · **G9:** humano

## 1. Resultado em uma frase

Onze achados foram trabalhados: **6 corrigidos e verificados**, **3 parcialmente corrigidos**, **2 com risco residual documentado**; a direção visual D4 foi consolidada com 18 estados e axe 0; nenhuma garantia de durabilidade foi reduzida e nenhum executor de produção foi criado.

## 2. Números verificáveis

| Métrica | Antes (002/002A) | Depois (002B) |
|---|---:|---:|
| Testes Rust | 97 | **114** |
| Cenários Python | 35 | **35** (reproduzidos) |
| Testes Playwright | 10 | **10** (reproduzidos) |
| Estados D4 avaliados por axe | — | **18 · 0 violações** |
| Journal J1 (10k, mediana) | 2.061,5 ms | **2.051,0 ms** |
| Journal J2 (10k) | 1.694,0 ms | **1.663,5 ms** |
| Ops FS (10k) | 2.733,2 ms | **2.703,0 ms** |
| Journal 100k | projetado ~100 MB | **medido 80,9 MiB · 20,07 s · 848 B/op** |
| Manifesto FP-GOV-002 | 297/297 | 285/297 (12 arquivos alterados por 002B, documentados) |

## 3. Correções

- **F-06:** `RelPath` agora serializa não-UTF8 como `{"$fp-bytes-hex":"…"}`; round-trip exato provado.
- **F-07:** backup usa a API online do SQLite com `AsRef<Path>`; grava no caminho exato não-UTF8.
- **F-01:** `storage_bytes` encontra `<db>-wal` mesmo sem extensão.
- **F-04:** `checkpoint_truncate` devolve `busy/log/checkpointed`; sucesso não é mais confundido com WAL liberado.
- **F-03:** falha de rename grava erro e transita para `FAILED`; `lstat` pós-rename falho vai para `RECOVERY_REQUIRED`.
- **F-08 (parcial):** claims órfãos são listáveis e liberáveis **por identidade explícita**; recovery nunca declara abandono.

## 4. Ressalvas materiais

- **TOCTOU (F-05):** revalidação imediatamente antes do rename foi adicionada e contém a troca anterior; a janela entre revalidação e `renameat2` permanece e é detectada só depois.
- **WAL (F-02):** um leitor longo retém **256,6 MiB** de WAL em 2.000 operações (controle: 3,9 MiB). O checkpoint agora reporta `busy`, mas retenção/arquivo histórico continuam não implementados.
- **Casefold (F-09):** heurística maiúsculas→minúsculas cobre `ß`/`SS` e sigma; **não** é `CaseFolding.txt` completo.
- **AUD-04 (F-11):** seam testável adicionada, mas a discriminação real continua impossível no Linux.
- **Rastreabilidade:** a origem histórica das mudanças em `fp-sys/linux.rs` e `fp-bench.rs` não é recuperável sem inventar fatos.

## 5. D4

D4 Unified Workspace combina D1 (operação), D2 (orientação) e D3 (inspeção visual) num sistema único: 15 px de base, tabela semântica com `caption`/`th scope`, nenhum nome em caixa alta, nenhum pill redundante, trilha só onde informa, e resultado explícito de cada opção de conflito. 18 estados, 13 tabelas semânticas, axe 0. **Não homologado por humanos.**

## 6. O que continua não testado

Teste humano com Orca, usuários reais, USB/NFS/SMB, queda de energia, Windows/macOS, I/O de bloco real, 250k+ nesta rodada, aprovação jurídica de nome/licença.
