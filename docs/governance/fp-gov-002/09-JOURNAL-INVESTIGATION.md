# 09 — Journal investigation

- **Data:** 2026-12-22
- **Baseline:** `fp-journal` com SQLite 3.55.0 embarcado, WAL, `synchronous=FULL`.
- **Método:** medições no `fp-bench` release, 3 repetições (mediana), fixtures tmpfs, um processo por tamanho.

## 1. Propriedades reproduzidas

| Propriedade | Resultado | Evidência |
|---|---|---|
| WAL ativo | `journal_mode=wal` | `configura_wal_full_e_schema` |
| `synchronous=FULL` | `PRAGMA synchronous` = 2 | idem |
| CAS de estados | Transição só com `WHERE state=?` e checagem de `rowcount` | `caminho_feliz_persistido`, `transicao_invalida_rejeitada` |
| Claim concorrente | 40 itens, 2 workers, cada um reivindicado 1× | `dois_workers_nunca_reivindicam_o_mesmo_item`; X08 |
| Recovery idempotente | 2ª passada não faz nada | `crash_durante_recovery_e_idempotente` |
| Backup consistente | `VACUUM INTO` + reabertura | `backup_restauravel_e_consistente` |
| Corrupção detectada | Arquivo inválido falha sem panic | `arquivo_corrompido_falha_sem_panic` |
| Schema futuro | Rejeitado sem modificar o arquivo | `abrir_schema_futuro_nao_altera_o_arquivo` |

## 2. Custo medido (10.000 operações)

| Métrica | J1 baseline | J2 batching seguro |
|---|---|---|
| Journal (7 commits/op) | **2.045,5 ms** | **1.777,3 ms** (5 commits/op) |
| Ganho | — | ~13% |
| Durabilidade da intenção antes do efeito | Sim (`PREPARED`) | Sim (`PREPARED`) |
| Estados pós-efeito | 3 commits separados | 1 transação (`APPLIED+VERIFIED+COMMITTED`) |
| Recuperação após crash | Sim | Sim (evidência pós-efeito pode se concentrar; `PREPARED` permanece) |
| Complexidade | Baseline | Baixa (um método novo) |
| Risco de regressão | — | Médio: menos granularidade de eventos |

**Interpretação:** o ganho é modesto. O custo do journal é dominado por commits `FULL`, não pela quantidade de estados em si. J2 **não** foi adotado como padrão; fica como experimento documentado, dependente de decisão do proprietário e de teste de crash com a variante.

## 3. Retenção e armazenamento (J4)

- Após 10k operações e checkpoint: **journal.db ≈ 9,94 MB**, **WAL ≈ 0 MB** após `wal_checkpoint(TRUNCATE)`.
- Ordem de grandeza: ~1 KB por operação (operação + eventos).
- Para 100k operações: projeção ~100 MB (extrapolação, não medido).
- **Política proposta (não implementada):**
  1. Sessões terminais antigas exportadas para um arquivo histórico e resumidas.
  2. Journal de trabalho mantém apenas o horizonte de undo (ex.: 30 dias ou N operações).
  3. Checkpoint ao encerrar e após lotes.
  4. Nunca apagar sem exportação prévia; o histórico é evidência.
- **Não implementado:** ferramenta de archive/prune. Requer decisão de produto.

## 4. Streaming (J3)

- O consumidor atual materializa plano e operações em memória (`Vec`/`BTreeMap`).
- Proposta: produzir `PlanItem` e inseri-lo no journal em fluxo, mantendo apenas uma janela limitada para a UI.
- Ganho esperado: RSS deixa de crescer com o número total de arquivos; a UI recebe páginas.
- **Não implementado nem medido** nesta operação. É a melhoria de maior impacto para 1M de arquivos.

## 5. Alternativa J5

Nenhuma alternativa foi considerada superior o suficiente para justificar substituir a baseline. Reflink/dedupe de journal não faz sentido; KV store não traz benefício comprovado.

## 6. Matriz de decisão

| Critério | J1 | J2 | J3 | J4 |
|---|---|---|---|---|
| Durabilidade | Alta | Alta (intenção) / média (pós-efeito) | Alta | Alta |
| Consistência | Alta | Alta | Alta | Alta |
| Recuperabilidade | Alta | Alta | Alta | Alta |
| Throughput | Base | +13% | Não medido | N/A |
| Latência | Base | Menor | Não medido | N/A |
| Memória | Alta em escala | Alta | **Menor (esperado)** | N/A |
| Complexidade | Base | Baixa | **Alta** | Média |
| Risco de regressão | Base | Médio | Alto | Baixo |

**Recomendação:** manter J1 no MVP; investigar J3 antes de M1 tardio; J4 como requisito de manutenção; J2 somente com aprovação e teste de crash dedicado.

## 7. Limitações

- Uma única máquina, tmpfs, sem queda de energia.
- Sem medição de contenção com mais de 2 workers.
- Sem medição de WAL durante carga longa.
- 100k de journal não medido (só projetado).
