# Matriz de rastreabilidade

- **Data:** 2026-12-22
- **Regra:** cada requisito deve ter destino de teste. "PoC" não é teste de produção; é evidência de viabilidade.

## 1. Requisitos funcionais

| Requisito | Documento | ADR / modelo | Evidência PoC | Teste planejado | Status |
|---|---|---|---|---|---|
| REQ-F-01 raízes autorizadas | PRD §7, MVP | ADR-0002 | S06, S08 | Integração + E2E | PoC (não produção) |
| REQ-F-02 inventário/metadados | PRD §7 | ADR-0004 | S01, X13–X15 | Unidade + integração | PoC |
| REQ-F-03 motor declarativo | PRD §7 | ADR-0004 | X09 | Unidade + propriedades | PoC |
| REQ-F-04 prioridade/conflito/ciclo | PRD §7 | — | X09, X10 | Unidade | PoC |
| REQ-F-05 prévia sem efeito | PRD §7 | ADR-0002 | S01 | Integração (snapshot) | PoC |
| REQ-F-06 explicação individual | PRD §7 | Modelo §4 | X09 (rule engine) | E2E de compreensão | Parcial |
| REQ-F-07 seleção de operações | PRD §7 | Modelo §4 | — | E2E | Pendente UI |
| REQ-F-08 execução controlada | PRD §7 | ADR-0002 | S02–S08, X01, X03, X19 | Integração + falha | PoC |
| REQ-F-09 destino existente | PRD §7 | ADR-0002 | S03, S04, S07 | Integração | PoC |
| REQ-F-10 duplicatas/hardlink | PRD §7 | ADR-0004 | S13 | Unidade + integração | PoC |
| REQ-F-11 journal | PRD §7 | ADR-0003 | X05, X06, X17 | Integração + crash | PoC |
| REQ-F-12 recuperação | PRD §7 | ADR-0002/0003 | S02, S10, S11, X19 | Integração | PoC |
| REQ-F-13 config/atalhos/i18n/a11y | PRD §7 | ADR-0001 | — | E2E + manual | Pendente UI |
| REQ-F-14 download incompleto/em uso | PRD §7 | — | S09 | Unidade + integração | Parcial (em uso pendente) |
| REQ-F-15 exclusões padrão | PRD §7 | Modelo §2 | — | Unidade | Pendente |
| REQ-F-16 entre FS staged (P1) | PRD §7 | ADR-0005 | S12, X17, X19 | Integração com USB real | PoC / bloqueado no MVP |
| REQ-F-17 criar diretório de destino (P1) | PRD §7 | — | — | Integração | Pendente |
| REQ-F-18 exportar plano/histórico (P1) | PRD §7 | ADR-0003 | — | Integração | Pendente |
| REQ-F-19 duplicatas integradas (P1) | PRD §7 | ADR-0004 | S13 | E2E | Pendente |
| REQ-F-20 conteúdo/EXIF (P1) | PRD §7 | — | — | Integração + fuzz | Pendente |
| REQ-F-21 agendamento (P1) | PRD §7 | ADR-0005 | — | Integração | Pendente |

## 2. Requisitos não funcionais

| Requisito | Documento | Evidência | Teste | Status |
|---|---|---|---|---|
| REQ-NF-01 local-first | PRD §8 | Nenhum PoC usa rede | Auditoria de rede + revisão | Design |
| REQ-NF-02 não destrutivo | PRD §8 | Nenhuma ação de delete no PoC | Revisão de enum + teste | Design |
| REQ-NF-03 consistência após falha | PRD §8 | X05, X06, X17 | Matriz kill -9 | PoC |
| REQ-NF-04 desempenho | PRD §8 | X15: 10k em 4,45 s, RSS 57 MB (Python) | Benchmark de produto | PoC (referência) |
| REQ-NF-05 responsividade | PRD §8 | — | E2E de UI | Pendente |
| REQ-NF-06 acessibilidade | PRD §8 | — | axe + manual | Pendente (bloqueante condicional) |
| REQ-NF-07 Linux/Wayland primeiro | PRD §8 | Ambiente do proprietário | Spike + E2E | Pendente |
| REQ-NF-08 IPC mínimo | PRD §8 | ADR-0001 | Teste de contrato + revisão | Pendente |
| REQ-NF-09 journal durável | PRD §8 | ADR-0003; X05/X06 | Crash + corrupção | Parcial |
| REQ-NF-10 recuperabilidade | PRD §8 | S02, S10, S11 | Integração | PoC |
| REQ-NF-11 observabilidade | PRD §8 | Journal de eventos | Revisão + teste | Parcial |
| REQ-NF-12 i18n | PRD §8 | — | E2E | Pendente |
| REQ-NF-13 movimento reduzido | PRD §8 | — | Manual | Pendente |

## 3. Ameaças → evidência

| Ameaça | Teste/evidência | Status |
|---|---|---|
| T-01 symlink escape | S06, S07 | PoC |
| T-02 traversal | S08 | PoC |
| T-03 TOCTOU | S05, X03, X08 | PoC parcial (janela residual documentada) |
| T-04 sobrescrita | S03, S04, S07 | PoC |
| T-05 origem trocada | S05, X03 | PoC parcial |
| T-06 hardlink | S13, S14 | PoC |
| T-07 Unicode | X11 | PoC |
| T-08 caminho longo | X20; > PATH_MAX pendente | Parcial |
| T-09 permissões | X01 | PoC |
| T-10 especiais | X21 | PoC parcial |
| T-11 removível | X04 (simulado) | Simulado |
| T-12 concorrência | X08 | PoC |
| T-13 crash | X05, X06, X17 | PoC (sem queda de energia) |
| T-14 journal adulterado | — | Pendente |
| T-15 disco cheio | X02 (injetado) | Simulado |
| T-16 regra maliciosa | X09 (parcial) | Pendente |
| T-17 IPC/XSS | — | Pendente (UI) |
| T-18 supply chain | — | Pendente (processo) |
| T-19 parser malicioso | — | Pendente (P1) |
| T-20 privacidade em logs | — | Pendente |
| T-21 DoS | X13–X15 | PoC parcial |
| T-22 falso positivo | S01, X09, X10 | PoC parcial (sem teste com usuários) |
| T-23 undo perigoso | S10, S11 | PoC |
| T-24 exclusão fora do escopo | Escopo sem delete | Design |

## 4. Oportunidades → requisitos

| Oportunidade | Requisitos |
|---|---|
| OPP-01 explicação | REQ-F-06 |
| OPP-02 undo verificado | REQ-F-12, REQ-NF-10 |
| OPP-03 entre FS | REQ-F-16 (P1), ADR-0005 |
| OPP-04 downloads incompletos | REQ-F-14 |
| OPP-05 conflitos/ciclos | REQ-F-04 |
| OPP-06 identidade | REQ-F-10, ADR-0004 |
| OPP-07 Wayland | REQ-NF-07 |
| OPP-08 journal auditável | REQ-F-11, ADR-0003 |
| OPP-09 duplicatas | REQ-F-19 (P1) |
| OPP-10 acessibilidade | REQ-NF-06 |

## 5. Documentos → gates

| Gate | Documentos |
|---|---|
| G0 | 00 |
| G1 | 01, 02 |
| G2 | 03, 04, 05, 06, 07 |
| G3 | 08, 09 (ADRs), 10, 11 |
| G4 | 12, evidencias-poc |
| G5 | 14 |
| G6 | 15, 16, 17 |
| G7 | 19 + decisão humana |

## 6. Lacunas de rastreabilidade (honestas)

- REQ-F-06 e REQ-F-13 dependem de UI que não existe.
- T-14, T-17, T-18, T-19, T-20 não têm teste ainda.
- Acessibilidade (REQ-NF-06) é a maior lacuna condicional.
- Nenhum requisito foi validado com usuários reais; apenas simulado.
