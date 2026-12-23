# 01 — Matriz de requisitos (FP-GOV-003B)

## 1. Matriz de 54 requisitos da 003A

**Preservada sem alteração** em `docs/governance/fp-gov-003a/01-REQUIREMENTS-MATRIX.md`
(selada no manifesto de 003A, 60/60). Nenhum estado foi reescrito.

## 2. Revisão dos 18 requisitos não integrais da 003A

| # | Requisito (resumo) | 003A | Resultado na 003B |
|---:|---|---|---|
| 5 | Diante de bloqueio: causa raiz, alternativas, experimento, validação | A/P | **Sem avanço**: FP-EXEC-001 registra os bloqueios; nenhum experimento novo de TOCTOU/lease/WAL |
| 8 | Ler/recuperar documentos, ADRs, riscos, naming | A/P | **Melhorado**: baseline, C1–C6, licenças, exposição, IPC, benchmarks e plano relidos; não é prova de leitura integral |
| 12 | Inspecionar categorias de exposição | A/P | **Parcial**: caminhos, credenciais, logs e binários auditados; metadados EXIF dos 100 PNG continuam não auditados |
| 13 | Produzir versões sanitizadas | A/P | **Melhorado**: 22 textos sanitizados + cópia sanitizada do hostname; PNG/ZIP excluídos do candidato público |
| 16 | Inventariar crates, npm, assets, fontes… | A/P | **Melhorado**: SBOM 497, sem fontes embutidas; ícone agora tem origem própria verificável |
| 17 | Compatibilidade de licenças | A/P | **Melhorado, não concluído**: 0 copyleft forte, MPL-2.0 revisada; **C3 ainda pendente**, sem parecer jurídico |
| 19 | Avisos de atribuição | P | **Melhorado**: `THIRD_PARTY_NOTICES.md` gerado; textos de licença por pacote ainda precisam ser coletados antes de distribuir binário |
| 28 | Nome, conflitos, sem renomear | A/P | **Melhorado**: `05-NAMING` com fatos e recomendação; C2 continua humano |
| 33 | Contratos, serde, erros, eventos, timeout, concorrência, encerramento | A/P | **Parcialmente resolvido**: erros IPC tipados; sem eventos (polling por desenho), sem timeout, sem `join` explícito |
| 36 | Async: progresso, cancelamento, limites, memória, limpeza, eventos atrasados | A/P | **Melhorado**: 6 testes novos; eventos atrasados não se aplicam ao polling; encerramento documentado |
| 41 | Benchmarks: física, profunda, larga, duplicatas, hardlinks, permissões | A/P | **Resolvido em parte**: btrfs físico 1k–100k, formas profundas/largas/dups/hardlinks/permissões em tmpfs |
| 42 | Múltiplas repetições (≥5 quando viável) | A/P | **Melhorado**: 5 repetições até 10k no físico; 3 em 50k; 1 em 100k |
| 43 | Percentis, cancelamento, responsividade | A/P | **Parcial**: cancelamento e percentis de hash medidos; responsividade da UI ainda não |
| 45 | Investigar Unicode e plataformas | A/P | **Melhorado**: case folding completo implementado e testado; plataformas não testadas |
| 48 | Investigar C1–C6 e TOCTOU/claims/WAL… | A/P | **Sem avanço material**: linha separada FP-EXEC-001 |
| 50 | A11y: automação + AT técnico se possível | A/P | **Parcial**: automação e E2E real; teste técnico Orca/AT-SPI não executado; protocolo curto preparado em `docs/governance/fp-gov-003b/14-A11Y-PROTOCOL.md` |
| 51 | CI completa, permissões mínimas, sem segredos | A/P | **Parcial**: workflow ampliado e reproduzido localmente; **CI remota não executada** (sem remoto autorizado) |
| 52 | V1–V4 e prontidão de publicação | A/P | **Melhorado**: gate A–F separado; licença ainda impede decisão favorável plena |

## 3. Nova matriz da 003B

Estados: A = atendido; A/P = parcial no todo; P = parcial; B = bloqueado.

| # | Requisito | Estado | Evidência / lacuna |
|---:|---|---|---|
| B1 | Continuidade preservando baseline e restrições | **A** | `00-BASELINE` |
| B2 | Não habilitar executor/deploy/exposição ou publicação sem licença | **A** | Nenhum comando de escrita novo; nada publicado |
| B3 | Confirmar a baseline real | **A** | `00-BASELINE` §1 |
| B4 | Executar o máximo de progresso válido | **A** | Código, testes, cobertura, benchmarks, E2E, Git |
| B5 | Não repetir auditorias completas nem reduzir critérios | **A** | Reuso das evidências 003A; nenhum critério afrouxado |
| B6 | Recuperar contexto e manter C1–C6 literais | **A/P** | Relidos os documentos centrais; não é demonstrável leitura integral de cada página |
| B7 | Backup privado durável verificado, original mantido | **A** | `00-BASELINE` §2; SHA idêntico; `0700/0600` |
| B8 | Auditoria de exposição do HEAD **e** histórico Git | **A** | `02-EXPOSURE`; histórico inspecionado |
| B9 | Caminhos sanitizados sem resíduo | **A/P** | Placeholders intencionais; hostname sanitizado; PNG/ZIP excluídos |
| B10 | Confirmar que os 6 bytecodes não estão rastreados | **A** | `git ls-files` = 0 |
| B11 | PNG/ZIP fora do candidato sem bloquear o código | **A** | Excluídos; código não depende deles |
| B12 | Licenças e atribuições investigadas | **A/P** | 497 componentes, 0 sem licença, 0 copyleft forte; C3 e textos por pacote pendentes |
| B13 | Origem do ícone resolvida ou substituto original | **A** | SVG+PNG originais; original preservado privadamente |
| B14 | MPL/LGPL sem presunção automática | **A** | MPL-2.0: copyleft fraco por arquivo, sem modificação; r-efi escolhido MIT/Apache |
| B15 | Naming investigado, alternativas de namespace, sem renomear | **A** | `05-NAMING` |
| B16 | Capabilities minimizadas e testadas | **A** | `permissions: []` + E2E real completo |
| B17 | Erros IPC tipados | **A** | `ipc.rs`; 9 códigos; teste real `OPERATION_NOT_FOUND` como objeto |
| B18 | Nenhum comando de escrita ou variante destrutiva | **A** | `OperationKind` inalterado |
| B19 | Testes do scanner assíncrono ampliados | **A/P** | 6 testes novos; limites de memória e encerramento documentados, não testados |
| B20 | Case folding Unicode completo e sem identidade | **A** | Tabela Unicode 16 (297 dobras), 7 testes, `fold.rs`; caminho efetivo intacto |
| B21 | Cobertura frontend medida com metodologia | **A/P** | 93,91% de bytes JS via CDP; não é cobertura de linhas nem runtime Tauri |
| B22 | Integração desktop real reexecutada | **A** | 10 passos via `tauri-driver`/`WebKitWebDriver` |
| B23 | A11y automatizada + AT técnico se disponível + protocolo humano | **A/P** | Sem execução Orca/AT-SPI; protocolo preparado |
| B24 | Benchmarks em armazenamento físico com orçamento e repetições | **A** | btrfs 1k–100k; 5/5/3/1 repetições; 1ª × quente |
| B25 | Linha do executor separada (FP-EXEC-001) sem fabricar executor | **A** | `06-FP-EXEC-001` |
| B26 | CI revisada e reproduzida localmente, sem inventar resultado remoto | **A/P** | Jobs reproduzidos localmente; remoto não autorizado |
| B17b | Varredura de segredos no CI | **A** | `tools/check-secrets.sh` |
| B27 | Fundação pública bilíngue e honesta | **A** | `README.en.md` + `README.md` |
| B28 | Commits incrementais sem reescrever/pushar/publicar | **A** | `11-GIT-AND-PUBLICATION` |
| B29 | Matriz de 54 preservada + 18 investigados + matriz separada | **A/P** | 14 dos 18 tiveram algum avanço; 4 sem avanço material (5, 12, 43, 48); sem comparação entre denominadores |
| B30 | Gate final A–F separado, comandos, sem mudar visibilidade | **A** | `11-GIT-AND-PUBLICATION` §5–6 |
| B31 | Evidências proporcionais e separadas | **A** | Este diretório + `sanitized/` |
| B32 | Encerramento com os 22 itens | **A** | `13-MASTER-REPORT` |

## 4. Percentuais

Os denominadores são diferentes dos da 003A (54 linhas). **Não comparar diretamente.**

- Integral (só A): calculado no fechamento.
- Ponderado (A = 1, A/P = 0,5, P = 0,5): calculado no fechamento.

Ver `13-MASTER-REPORT` §18 para os valores e a fórmula.
