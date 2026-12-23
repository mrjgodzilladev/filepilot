# 13 — Design prototypes

- **Data:** 2026-12-22
- **Autorização:** D8 (protótipos locais, dados fictícios, sem homologação visual).
- **Artefatos:** `evidence/prototypes/direcao-a.html`, `modo-b.html`, `prototypes.css`, `screenshots/` (13 PNGs) e `axe-prototypes.json`.

## 1. Direções

| Direção | Conceito | Uso |
|---|---|---|
| **A — Mesa de trabalho** | Workspace denso: árvore de pastas, tabela de plano, inspetor contextual. Para power user. | Inventário, prévia, conflitos, confirmação, histórico, bloqueio. |
| **B — Fila de revisão** | Uma decisão por vez, com origem → destino lado a lado, motivos e ações. Para iniciante cauteloso. | Sugestões, prévia individual, motivos, conflito, revisão de lote, recovery. |

Ambas usam identidade visual própria (papel quente, tinta escura, acento verde-petróleo, tipografia do sistema), sem copiar Hazel, Mouzi, Finder, Explorer ou File Pilot.

## 2. Cobertura dos 11 estados exigidos

| # | Estado | Onde | Screenshot |
|---|---|---|---|
| 1 | Seleção de pasta autorizada | A-1 | `direcao-a-1.png` |
| 2 | Inventário inicial | A-2 | `direcao-a-2.png` |
| 3 | Sugestões de organização | B-3 | `modo-b-3.png` |
| 4 | Prévia antes/depois | A-4 e B-4 | `direcao-a-4.png`, `modo-b-4.png` |
| 5 | Motivos de cada sugestão | B-5 | `modo-b-5.png` |
| 6 | Conflitos | A-6 e B-6 | `direcao-a-6.png`, `modo-b-6.png` |
| 7 | Revisão de lote | B-7 | `modo-b-7.png` |
| 8 | Confirmação | A-8 | `direcao-a-8.png` |
| 9 | Histórico | A-9 | `direcao-a-9.png` |
| 10 | Recovery | B-10 | `modo-b-10.png` |
| 11 | Estado bloqueado | A-11 | `direcao-a-11.png` |

## 3. Princípios aplicados

- Controle e previsibilidade: "Nada foi alterado" aparece antes de qualquer ação.
- Explicação por decisão, não só por regra.
- Conflito é estado explícito, não erro genérico.
- Nada de cards decorativos, badges sem função ou dashboard genérico.
- Cores nunca são a única informação: sempre há rótulo textual.
- Ações perigosas nunca são o default.
- Recovery com evidência e escolha humana; nenhum botão "consertar tudo".
- Estado bloqueado comunica o motivo e desabilita ações.

## 4. Verificação automatizada

- Chromium headless (`/usr/bin/chromium`) via Playwright.
- axe-core com regras WCAG 2.0/2.1/2.2 A e AA em **13 estados**.
- Resultado: **nenhuma violação** reportada em todos os 13 estados (`axe-prototypes.json`).
- Cada estado foi capturado em 1360×900, página completa.

**Limite:** axe não substitui teste com usuários nem leitor de tela; os protótipos foram testados em Chromium, não no WebKitGTK.

## 5. O que não está homologado

1. Nenhum humano revisou o design.
2. Nenhum teste de usabilidade com participantes reais foi feito.
3. Os protótipos não foram testados no webview do Tauri.
4. A escolha entre A, B ou A+B é do proprietário.
5. Tokens, tipografia e componentes são descartáveis; não são o design system de produção.

## 6. Próximos passos

1. Revisão humana de A e B.
2. Teste de compreensão com 8–12 participantes usando os protótipos (ver `15-USER-RESEARCH-PLAN.md`).
3. Consolidar a direção escolhida em um `DESIGN.md` próprio, com tokens acessíveis.
4. Validar a UI no WebKitGTK com Orca antes de tratá-la como base de produção.
