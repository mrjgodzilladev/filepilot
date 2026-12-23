# 31 — Risk register (FP-GOV-002)

- **Data:** 2026-12-22
- **Atualiza** `fp-gov-001/17-REGISTRO-RISCOS.md`.
- **Escala:** probabilidade/impacto Baixa/Média/Alta; exposição qualitativa. Sem números pseudo-precisos.

## 1. Riscos herdados (estado atualizado)

| ID | Risco | Prob. | Impacto | Exposição | Mitigação | Status |
|---|---|---|---|---|---|---|
| R-01 | Valor da "confiança" não percebido | Média | Alto | Alta | Teste de compreensão; protótipos; posicionamento H-A | **Aberto** (sem usuários) |
| R-02 | Mercado coberto por concorrentes gratuitos | Alta | Médio | Alta | Nicho Linux + auditoria + entre FS | Aberto |
| R-03 | Modelo de sustentação indefinido | Alta | Médio | Alta | D9: decidir depois | Aberto |
| R-04 | Escopo cresce e MVP não sai | Média | Alto | Média | M1 bloqueado; escopo P0; gates | **Mitigado nesta operação** |
| R-05 | Público-alvo difuso | Média | Alto | Alta | Prioridade D6; hipótese a validar | Aberto |
| R-06 | Colisão do nome FilePilot | Alta | Alto | Alta | Codinome; 3 finalistas | Mitigado parcialmente |
| R-07 | Nome final também colide | Média | Médio | Média | Busca de marca pendente | Aberto |
| R-08 | Licença incompatível | Baixa | Médio | Baixa | SBOM + revisão jurídica pendente | Aberto |
| R-09 | Uso indevido de ativo de concorrente | Baixa | Alto | Média | Nenhum ativo copiado | Mitigado |
| R-10 | A11y do webview insuficiente | Média | Alto | **Alta** | Nomes acessíveis; teste humano; fallback Qt | **Bloqueante condicional** |
| R-11 | Wayland/KDE quebra o app | Média | Médio | Média | Spike rodou; falta UI real | Parcial |
| R-12 | Velocidade de desenvolvimento em Rust | Média | Alto | Alta | Núcleo pequeno; fatias | Aberto |
| R-13 | TOCTOU residual | Média | Alto | Alta | Revalidação + pós-checagem + recovery | **Aceito/documentado** |
| R-14 | Corrupção do journal | Baixa | Alto | Média | WAL/FULL, backup, testes; falta queda de energia | Parcial |
| R-15 | Falso positivo move muitos arquivos | Média | Alto | Alta | Prévia, seleção, undo, limites | Mitigado no design |
| R-16 | Ambiguidade entre FS | Média | Alto | Alta | Bloqueado no MVP | Mitigado no MVP |
| R-17 | Unicode/caixa diferente em outras plataformas | Alta (se portar) | Médio | Média | Detecção + testes por plataforma | Aberto (P2) |
| R-18 | Desempenho em 1M | Média | Médio | Média | Streaming proposto; 250k medido | Aberto |
| R-19 | Dependência WebKitGTK/distro | Média | Médio | Média | Empacotamento e documentação | Aberto |
| R-20 | Supply chain | Baixa | Alto | Média | Lockfiles, audit, SBOM; falta assinatura | Parcial |
| R-21 | XSS na WebView chama IPC | Baixa | Alto | Média | Capabilities mínimas, CSP, validação | Mitigado no design |
| R-22 | Parser malicioso (P1) | Média | Alto | Alta | Fora do P0 | Aberto (P1) |
| R-23 | Bug no recovery | Média | Alto | Alta | 97 testes, matriz de crash; falta bloqueio de sessão | Parcial |
| R-24 | Inode reutilizado/hardlink | Baixa | Médio | Baixa | Identidade em camadas | Mitigado no design |
| R-25 | Docs divergem do código | Alta | Médio | Alta | Rastreabilidade; revisão | Aberto |
| R-26 | Testes só em ambiente ideal | Alta | Alto | Alta | Limitações declaradas; laboratório humano | **Aceito com limitações** |
| R-27 | Bus factor | Alta | Alto | Alta | Documentação, testes, licença | Aberto |
| R-28 | Privacidade em logs | Média | Médio | Média | Redigir por padrão; não implementado | Aberto |

## 2. Riscos novos desta operação

| ID | Risco | Prob. | Impacto | Exposição | Mitigação | Status |
|---|---|---|---|---|---|---|
| R-29 | axe/AT-SPI aprovados gerarem falsa confiança de conformidade | Média | Alto | Alta | Relatórios dizem explicitamente o que não provam; teste humano | **Aberto** |
| R-30 | D3 visualmente atraente mas inacessível | Média | Médio | Média | Alternativa tabular; nomes acessíveis; teste | Aberto |
| R-31 | SBOM/licenças ficarem desatualizados | Média | Médio | Média | Regenerar em CI; cargo-deny | Aberto |
| R-32 | Evidência com hash circular/desatualizado | Baixa | Médio | Baixa | Manifesto exclui a si mesmo; verificação final | Mitigado no processo |
| R-33 | Teste com Orca nunca acontecer | Alta | Alto | **Alta** | Protocolo pronto; agendar com o proprietário | **Aberto** |
| R-34 | Construir o produto errado por falta de validação | Alta | Alto | **Alta** | Pesquisa pronta; não iniciar M1 amplo | **Aberto** |
| R-35 | Journal crescer sem retenção | Média | Médio | Média | Política J4 proposta; archive não implementado | Aberto |
| R-36 | RSS alto em 1M | Média | Médio | Média | Streaming J3 proposto | Aberto |
| R-37 | Superfície IPC crescer silenciosamente | Média | Médio | Média | Revisão de `invoke_handler` em CI (proposto) | Aberto |

## 3. Gatilhos de parada

- Qualquer perda de dados em teste → parar e revisar.
- Orca humano reprovar estruturalmente → decidir troca de stack.
- Pesquisa negativa → repensar posicionamento/escopo.
- Nome não decidido → não criar material público.
- Qualquer operação fora de fixturas → interromper imediatamente.

## 4. Riscos impeditivos atuais

Nenhum risco é **impeditivo absoluto** para continuar a fase de fundação.
São **condicionantes de M1/release**: R-10 (a11y), R-33 (teste humano), R-34 (validação), R-23 (recovery), R-06/R-07 (nome), R-08 (licença).
