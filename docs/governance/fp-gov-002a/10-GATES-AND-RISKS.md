# 10 — Gates R0–R9 e riscos residuais

- **Data:** 2026-12-22
- **Nota:** estes gates pertencem à FP-GOV-002A; não se confundem com G0–G10 da FP-GOV-002. G9 continua reservado à homologação humana.

## 1. Status dos gates

| Gate | Critério | Status | Evidência | O que falta |
|---|---|---|---|---|
| **R0** | Baseline e evidências recuperadas | **PASS** | 297/297, 37/37, pacotes íntegros, suítes reproduzidas | — |
| **R1** | Correções AUD-01–05 reavaliadas | **PASS COM RESSALVAS** | `02-AUD-REASSESSMENT.md`; 01/02/03/05 verificados, 04 parcial | Teste discriminante de AUD-04; atribuição de fp-sys/fp-bench |
| **R2** | Segurança e integridade reavaliadas | **PASS COM RESSALVAS** | `03-ADVERSARIAL-EXPERIMENTS.md`; TOCTOU demonstrado, sem sobrescrita | F-03 (estado), sem USB/rede/energia |
| **R3** | Journal e desempenho reavaliados | **PASS COM RESSALVAS** | `04-JOURNAL-AND-PERFORMANCE.md`; 100k medido, WAL amplificado | Archive/prune; I/O real não medido |
| **R4** | Acessibilidade e stack contestadas | **PARTIAL** | `05-STACK-AND-ACCESSIBILITY.md`; seis respostas explícitas | **Teste humano com Orca** |
| **R5** | Pesquisa de produto e naming reavaliados | **PARTIAL** | `06-PRODUCT-AND-NAMING.md`; fatos checados, nomes reverificados | **Participantes reais**; busca de marca |
| **R6** | Experiência e direções visuais comparadas | **PARTIAL** | `07-VISUAL-COMPARISON.md`; 54 estados por DOM + 9 visualmente | Teste com usuários; WebKitGTK |
| **R7** | Conselhos e simulações concluídos | **PASS (SIMULADO)** | `08-STRATEGY-AND-COUNCILS.md` | Não são pessoas reais |
| **R8** | Condições C1–C6 examinadas | **PASS** | `09-C1-C6-AND-M1-READINESS.md` | Decisões do proprietário |
| **R9** | Relatório e pacote de decisões preparados | **PASS** | `11-FINAL-REPORT.md` e documentos acima | Homologação G9 |

Nenhum gate é aprovado por inferência. R4, R5 e R6 não passam de PARTIAL sem pessoas.

## 2. Riscos residuais (atualização)

### 2.1 Riscos herdados que continuam abertos ou pioram

| ID | Estado na 002A | Comentário |
|---|---|---|
| R-10 (a11y do webview) | **Bloqueante condicional** | Sem mudança técnica; teste humano continua pendente. |
| R-13 (TOCTOU) | **Aceito/documentado** | Agora demonstrado deterministicamente; nenhuma eliminação possível. |
| R-23 (bug no recovery) | Parcial | Recovery idempotente e conservador; sem bloqueio de sessão. |
| R-33 (teste Orca nunca acontecer) | **Alto** | Nenhum agendamento concreto. |
| R-34 (produto errado) | **Alto** | Nenhuma pesquisa autorizada ou feita. |
| R-35 (journal sem retenção) | **Reforçado** | WAL pode chegar a centenas de MB com leitor longo (F-02). |

### 2.2 Riscos novos desta reauditoria

| ID | Risco | Prob. | Impacto | Exposição | Mitigação proposta | Status |
|---|---|---|---|---|---|---|
| R-38 | `storage_bytes` subestimar WAL (F-01) | Média | Médio | Média | Corrigir o caminho (`with_file_name`) + teste | Aberto |
| R-39 | Operação presa em `EXECUTING` sem erro após falha de rename (F-03) | Média | Médio | Média | Registrar erro + transição para falha/recovery no executor | Aberto |
| R-40 | WAL amplificado por leitor longo (F-02/F-04) | Média | Médio | Alta | Snapshots curtos, paginação, checkpoint com retorno de `busy`, métricas | Aberto |
| R-41 | AUD-04 sem teste discriminante (F-11) | Média | Baixo | Média | Seam de função pura para o limite de nome | Aberto |
| R-42 | D2/D3 sem semântica tabular (F-12) | Média | Médio | Média | Alternativa tabular obrigatória; revisão de roles | Aberto |
| R-43 | Falsa confiança gerada por 67 estados axe limpos | Média | Alto | Alta | Repetir que axe não prova WCAG; teste humano | Aberto |

## 3. Gatilhos de parada

- Qualquer perda de dados → parar.
- Orca humano reprovar estruturalmente → decidir troca de apresentação.
- Pesquisa negativa → repensar produto.
- Qualquer operação fora de fixture → parar.

## 4. Riscos impeditivos

Nenhum risco é impeditivo absoluto para pesquisa/documentação. São condicionantes de M1/release: R-10/R-33 (a11y), R-34 (produto), R-06/R-07 (nome), R-08 (licença), R-35/R-40 (retenção), R-23 (recovery).
