# Registro de riscos

- **Data:** 2026-12-22
- **Escala:** probabilidade e impacto em Baixa/Média/Alta; exposição = combinação qualitativa. Não há números pseudo-precisos.
- **Status:** `aberto`, `mitigado no design`, `a validar`, `aceito`, `bloqueante condicional`.

## Riscos de produto e mercado

| ID | Risco | Prob. | Impacto | Exposição | Mitigação | Status |
|---|---|---|---|---|---|---|
| R-01 | Usuários não percebem valor na "confiança" e o produto parece só um preview lento. | Média | Alto | Alta | Teste de compreensão; prévia rápida; pequeno escopo inicial; medir execução após prévia. | A validar |
| R-02 | Mercado já coberto por Hazel/File Juggler/Mouzi/organize gratuitamente. | Alta | Médio | Alta | Nicho Linux + auditoria + entre FS; diferenciação por confiança, não por recurso. | Aberto |
| R-03 | Modelo de sustentação econômica inexistente. | Alta | Médio | Alta | Decidir doações/patrocínio/edição paga; manter escopo pequeno. | Aberto |
| R-04 | Escopo cresce e o MVP nunca sai. | Alta | Alto | Alta | Roadmap com fatias e gates; "fora do escopo" explícito. | Mitigado no design |
| R-05 | Público-alvo indefinido (dev vs pequena empresa vs iniciante). | Média | Alto | Alta | Priorizar P1–P3 + P6; validar com entrevistas antes de expandir. | A validar |

## Riscos de identidade e legal

| ID | Risco | Prob. | Impacto | Exposição | Mitigação | Status |
|---|---|---|---|---|---|---|
| R-06 | Nome FilePilot colide e gera confusão/reclamação. | Alta (já comprovada confusão de mercado) | Alto | Alta | Não publicar com esse nome; shortlist e busca de marca. | Mitigado no design (pendente decisão) |
| R-07 | Nome escolhido também colide; domínio indisponível. | Média | Médio | Média | Busca de marca + domínio antes do G2; 3 finalistas. | A validar |
| R-08 | Licença inadequada ou incompatível com dependências. | Baixa | Médio | Baixa | ADR-0006; auditar dependências antes de adicionar. | A validar |
| R-09 | Uso indevido de marca/ativo de concorrente. | Baixa | Alto | Média | Nenhum ativo copiado; revisão de fontes/ícones. | Mitigado no design |

## Riscos técnicos

| ID | Risco | Prob. | Impacto | Exposição | Mitigação | Status |
|---|---|---|---|---|---|---|
| R-10 | Acessibilidade da webview (Tauri/WebKitGTK) insuficiente. | Média | Alto | Alta | Spike de a11y antes de congelar a stack; fallback PySide6/GTK4. | Bloqueante condicional |
| R-11 | Problemas de Wayland/KDE no app final. | Média | Médio | Média | Spike na máquina do proprietário; testar antes do M1. | A validar |
| R-12 | Velocidade de desenvolvimento em Rust insuficiente. | Média | Alto | Alta | Núcleo pequeno e testável; UI em TS; fatias; fallback PySide6. | Aberto |
| R-13 | TOCTOU residual entre validação e rename. | Média | Alto | Alta | Revalidação + pós-verificação + AMBIGUOUS; nunca remover cegamente. | Aceito (residual documentado) |
| R-14 | Corrupção do journal após crash/energia. | Baixa | Alto | Média | WAL/FULL, backup, migrações, testes de kill -9; journal em disco local. | A validar |
| R-15 | Regra falsa positiva move muitos arquivos. | Média | Alto | Alta | Prévia obrigatória, seleção, explicação, undo verificado, limites por sessão. | Mitigado no design |
| R-16 | Ambiguidade entre FS (duas cópias) confunde e usuário apaga a errada. | Média | Alto | Alta | MVP bloqueia entre FS; quando implementar, UI de evidência e nada automático. | Mitigado no MVP |
| R-17 | Semântica de Unicode/caixa diferente em Windows/macOS. | Alta (se portar) | Médio | Média | Testes por plataforma; detecção de colisão; não prometer paridade. | Aberto (P2) |
| R-18 | Desempenho ruim em 100k+ ou memória da UI. | Média | Médio | Média | Streaming, virtualização, benchmark com gate. | A validar |
| R-19 | Dependência de WebKitGTK/versão da distro quebra distribuição. | Média | Médio | Média | Empacotar para distros-alvo; documentar dependências; Flatpak no futuro. | Aberto |
| R-20 | Supply chain de dependências ou update. | Baixa | Alto | Média | Lockfile, audit, releases assinadas, dependências mínimas. | Aberto |
| R-21 | XSS na webview chama IPC privilegiado. | Baixa | Alto | Média | Capabilities mínimas, CSP, validação no Rust, sem shell. | Mitigado no design |
| R-22 | Parsers de PDF/DOCX/EXIF (P1) explorados por arquivo malicioso. | Média (no P1) | Alto | Alta | P1 apenas; processo isolado, limites, sandbox; nunca no executor. | Aberto (P1) |
| R-23 | Inconsistência entre journal e FS por bug de recovery. | Média | Alto | Alta | Testes de modelo, propriedades, fault injection, revisão V4. | A validar |
| R-24 | Reutilização de inode / hardlink mal interpretado. | Baixa | Médio | Baixa | Identidade em camadas + hash; testes S13/S14. | Mitigado no design |

## Riscos de processo e documentação

| ID | Risco | Prob. | Impacto | Exposição | Mitigação | Status |
|---|---|---|---|---|---|---|
| R-25 | Documentação diverge da implementação. | Alta | Médio | Alta | Rastreabilidade + revisão por PR + doc viva. | Aberto |
| R-26 | Testes só em ambiente ideal (sem USB, NFS, Windows). | Alta | Alto | Alta | Declarar limitações; laboratório manual; não prometer o que não testou. | Aceito com limitações |
| R-27 | Bus factor (mantenedor único). | Alta | Alto | Alta | Documentação, testes, contribuição, licença aberta. | Aberto |
| R-28 | Vazamento de privacidade em logs/exportações. | Média | Médio | Média | Redigir por padrão; revisar antes de exportar. | Mitigado no design |

## Riscos impeditivos

Nenhum risco foi classificado como **impeditivo absoluto** nesta fase. Os três que condicionam a implementação são:

1. **R-10** (a11y webview): precisa de spike antes de congelar a stack.
2. **R-06/R-07** (nome): precisa de decisão humana antes de material público.
3. **R-23** (recovery): precisa de testes extensivos antes de qualquer release.

## Gatilhos de revisão

- Qualquer perda de dados em teste ⇒ parar e revisar arquitetura.
- Spike de a11y reprovar ⇒ reavaliar ADR-0001.
- 3 meses sem entregar M1 ⇒ reduzir escopo ou trocar stack.
- Nome final não decidido até G2 ⇒ não criar repositório remoto.
