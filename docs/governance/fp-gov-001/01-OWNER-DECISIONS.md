# 01 — Owner decisions

Registro das diretrizes D1–D10 recebidas e do que foi feito com cada uma. Nenhuma decisão do proprietário foi ampliada por conta própria.

| ID | Diretriz | Implicação em M0 | Status |
|---|---|---|---|
| D1 | FilePilot é codinome interno; autorizar nova rodada de naming; nenhuma marca/publicação | 20 nomes avaliados em `14-NAMING-SHORTLIST.md`; nenhum domínio comprado, nenhuma conta criada; toda a UI diz "codinome interno" | Respeitado |
| D2 | Apache-2.0 pretendida, condicionada à compatibilidade das dependências | Auditoria de licenças em `16-DEPENDENCY-AUDIT.md`; nenhuma dependência incompatível encontrada; licença **pretendida**, ainda não homologada | Respeitado |
| D3 | Rust + Tauri v2 + Svelte/TS estrito, condicionado ao spike de acessibilidade/Wayland | Spike construído e executado; Wayland OK para janela; a11y com limitações reais; stack **não homologada** | Respeitado (condição não satisfeita plenamente) |
| D4 | Bloquear movimento entre FS no MVP; staged só no P1 | Política implementada no harness (teste `movimento_entre_fs_e_bloqueado_no_mvp`) e nas ADRs/documentos | Respeitado |
| D5 | Sem automação agendada, scripts arbitrários, execução autônoma irrestrita ou exclusão permanente | Nenhum executor exposto via IPC; nenhuma ação de delete existe no domínio; sem agendador | Respeitado |
| D6 | Priorizar devs, power users e iniciantes cautelosos; pequena empresa em P1 | Registrado em PRD/personas; protótipo B foca o iniciante, A o power user | Respeitado |
| D7 | Preparar pesquisa com 8–12 participantes reais, com consentimento; não inventar entrevistas nem resultados | `15-USER-RESEARCH-PLAN.md` criado; **nenhum participante contatado**; nenhum resultado fabricado | Respeitado (plano apenas) |
| D8 | Autorizar protótipos locais A e modo B, sem homologação visual | `evidence/prototypes/` com 13 estados capturados; axe sem violações WCAG A/AA; design **não homologado** | Respeitado |
| D9 | Sustentação econômica indefinida; avaliar doações/patrocínio/edição comercial só após validação | Nenhum modelo de negócio foi decidido; risco R-03 mantido | Respeitado |
| D10 | Autorizar condicionalmente M0 após gates técnicos; não estende a M1 | Fundação M0 implementada; M1 **não** iniciado | Respeitado |

## Decisões ainda pendentes do proprietário (G9)

1. Nome público (shortlist em `14-NAMING-SHORTLIST.md`).
2. Homologar ou não a stack Tauri após o resultado de a11y (recomendação: manter Tauri com ressalvas e teste humano com Orca antes de M1).
3. Confirmar Apache-2.0 como licença final.
4. Aprovar o escopo P0 do MVP.
5. Autorizar a pesquisa com usuários (contatos reais).
6. Modelo de sustentação (indefinido é aceitável no curto prazo).
7. Autorizar G9 → início de M1.

Nada acima foi decidido pelo agente.
