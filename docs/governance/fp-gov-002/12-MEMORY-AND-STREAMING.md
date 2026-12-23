# 12 — Memory and streaming

- **Data:** 2026-12-22
- **Fonte:** `fp-bench` (release), VmHWM do processo filho por tamanho.

## 1. Medições

| Arquivos | RSS (pico) | KB por arquivo* |
|---|---|---|
| 100 | 6,5 MB | ~25 (base domina) |
| 1.000 | 10,4 MB | ~6 (base domina) |
| 10.000 | 29,3 MB | ~2,5 |
| 50.000 | 94,6 MB | ~1,8 |
| 100.000 | 184,0 MB | ~1,8 |
| 250.000 | 450,5 MB | ~1,8 |

\* descontando ~4 MB de base: `(RSS - 4 MB) / N`.

**Conclusão medida:** o consumo cresce **linearmente** com o número de arquivos, com coeficiente de ~1,8 KB por arquivo na faixa de 50k–250k. A projeção para 1M é ~1,8 GB (extrapolação, **não medido**).

## 2. Estruturas responsáveis (análise, não medição por estágio)

O processo do bench mantém simultaneamente:

1. `ScanReport.entries: Vec<ScannedEntry>` — `RelPath` (PathBuf), `EntryKind`, `FileIdentity` (~112 B + alocação do caminho).
2. `fingerprints: BTreeMap<Vec<u8>, FileFingerprint>` — bytes do caminho + `ContentHash` (String de 64 hex) + identidade.
3. `requests: Vec<PlanRequest>` — dois `ScopedPath` clonados por item.
4. `plan: Vec<PlanItem>` — dois caminhos, `Vec<String>` de motivos, `Option<FileFingerprint>`.
5. `ops: Vec<NewOperation>` — caminhos + `expected` serializado em JSON.

Cada estrutura mantém sua própria cópia dos caminhos e identidades; somadas, explicam a ordem de grandeza observada. A atribuição exata por estágio **não foi medida** (exigiria medir RSS após cada estágio em processos separados).

## 3. Streaming (J3)

**Problema:** a UI e o journal recebem o plano depois de ele estar inteiro em memória.

**Proposta:**
1. Scanner como iterador (callback por entrada), sem `Vec` global.
2. Hash e avaliação de regra por entrada; `PlanItem` gravado no journal em fluxo.
3. UI pagina a partir do journal (keyset pagination).
4. Janela limitada em memória (ex.: 500 itens) para prévia e inspetor.
5. Ordenação topológica em duas passadas (ou índice no journal), não em memória.

**Ganho esperado:** memória O(janela), não O(N). Para 1M, de ~1,8 GB para algumas dezenas de MB.

**Custo:** mais escrita no journal durante o planejamento, UI assíncrona, necessidade de cancelar/progresso.

**Status:** proposto, **não implementado nem medido** nesta operação. É a melhoria de maior impacto para a próxima fase.

## 4. Comparação materializado vs streaming

| Critério | Materializado (atual) | Streaming (proposto) |
|---|---|---|
| Memória | O(N) | O(janela) |
| Latência para o primeiro item | Alta (espera o plano inteiro) | Baixa |
| Complexidade | Baixa | Alta |
| Facilidade de ordenar globalmente | Alta | Requer índice/segunda passada |
| Risco de regressão | Base | Alto |
| Benefício em 10k | Irrelevante (29 MB) | Marginal |
| Benefício em 1M | Crítico | Necessário |

## 5. Recomendação

- Não reescrever agora: em 10k/100k o consumo é confortável.
- Antes de M1 tardio (ou ao mirar 1M), prototipar o streaming em um branch experimental e medir com as mesmas cargas.
- Manter o limite `max_entries` e o cancelamento como proteção de DoS enquanto o materializado existir.

## 6. Limitações

- RSS é o pico do processo inteiro, não por estágio.
- Uma única máquina e um único alocador.
- Projeção para 1M é hipótese, não resultado.
