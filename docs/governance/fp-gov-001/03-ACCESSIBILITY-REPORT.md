# 03 — Accessibility report

- **Data:** 2026-12-22
- **Alvo:** spike Tauri v2 + Svelte 5 em WebKitGTK 2.54.4, Wayland/KDE.
- **Distinção explícita:** teste **automatizado** (axe/Playwright, Chromium) ≠ teste de **AT real** (AT-SPI/Orca) ≠ teste **humano assistivo** (teclado + leitor de tela + escuta). Só os dois primeiros foram executados; o terceiro **não**.

## 1. O que foi executado

| Nível | Executado? | Ferramenta | Resultado |
|---|---|---|---|
| Automatizado no navegador | Sim | Playwright 1.66 + Chromium + axe-core 4.14 | **10/10 testes PASS**; axe sem violações sérias/críticas |
| Integração AT-SPI no app real | Sim | PyGObject 3.58 + Atspi 2.0 contra WebKitGTK | Árvore de 280 nós exposta; ações AT executadas |
| Leitor de tela real (Orca) | Parcial | Orca 51.2 iniciado em uma execução com debug | Nenhuma fala humana avaliada; não homologado |
| Teste humano assistivo | **Não** | Sem ferramenta de teclado virtual Wayland e sem pessoa ouvindo | Pendente |

## 2. Testes automatizados (Chromium)

Comando: `cd apps/desktop && npx playwright test` → **10 passed**.

1. axe sem violações sérias/críticas.
2. skip link é o primeiro foco e leva ao `main`.
3. tabela: seleção por teclado e checkbox sincronizado.
4. árvore: setas navegam e expandem.
5. diálogo: abre, contém foco, Escape fecha e devolve foco.
6. lista virtualizada: poucas opções no DOM e navegação por teclado.
7. escala 200% + viewport 320 px sem overflow horizontal.
8. alto contraste aplica tokens.
9. movimento reduzido zera transições.
10. foco visível.

**Limite:** Chromium não é WebKitGTK. Isso prova a semântica HTML do frontend, não o comportamento do webview do Tauri.

## 3. Integração AT-SPI no app Tauri real

Método: `org.a11y.Status IsEnabled=true`; cliente Python Atspi; árvore percorrida por papéis/nomes; ações AT executadas em botões e rádios.

### 3.1 Exposição observada (280 nós)

- `document web` com o título da página.
- Landmark de navegação, heading, panel de toolbar.
- Rádios de tema, checkbox de movimento, botões de escala.
- `tree` "Pastas autorizadas" com 6 `tree item`.
- `table` com 21 linhas, 140 células e 7 cabeçalhos.
- `listbox` virtualizado: **13 opções renderizadas de 5.000** (a virtualização funciona).
- 22 checkboxes com nomes ("Selecionar …").
- Diálogo modal com heading, rádios e botões.

### 3.2 Ações AT executadas

| Ação | Resultado |
|---|---|
| `do_action("press")` no botão "Resolver conflito" | Diálogo abriu. |
| `do_action` no rádio "Manter ambos" | Estado do rádio mudou de não marcado para marcado. |
| `do_action` no botão "Cancelar" | Diálogo fechou. |
| `grab_focus` em `tree item` e em linha de tabela | Retornou `true`. |
| `do_action("check")` em checkbox | Retornou `true`, mas o estado AT-SPI não mudou; teclado real não foi testado. |
| `do_action` em toggle button 150% | Retornou `true`, mas o estado AT-SPI não mudou; teclado real não foi testado. |

## 4. Achados

| ID | Severidade | Achado | Evidência | Mitigação |
|---|---|---|---|---|
| A11Y-01 | **Alta** | Texto estático puro (células, parágrafos, spans) **não** é exposto como Name nem como filho textual no AT-SPI do WebKitGTK. | 140 células → 0 nomes; `<p>` e `<p><span>` com 0 filhos. | Usar `aria-label` explícito em elementos que carregam informação. |
| A11Y-02 | **Alta** | Explicações de decisão em texto puro não serão anunciadas por leitor de tela. | consequência de A11Y-01 | Colocar explicações em controles/regiões com nome acessível, ou em elementos focáveis. |
| A11Y-03 | **Alta** | Células de tabela sem nome acessível. | 0/140 nomes. | **Corrigido no spike:** `aria-label` por célula/cabeçalho → **120/140** células nomeadas (as 20 restantes são células com checkbox, cujo nome vem do próprio checkbox). |
| A11Y-04 | Média | `aria-describedby` do diálogo aponta para parágrafos vazios na árvore AT-SPI. | parágrafos do diálogo com 0 filhos. | Testar com Orca real; se falhar, incorporar descrição ao nome do diálogo. |
| A11Y-05 | Média | Ação AT de checkbox/toggle não reflete no estado observável. | `check` retornou true, estado permaneceu falso. | Não concluir nada sem teste de teclado real; registrar. |
| A11Y-06 | Média | Acessibilidade do WebKitGTK exige `org.a11y.Status IsEnabled=true`; sem isso, só o `body` é exposto. | comparação com/sem a propriedade. | Requisito de ambiente e teste; documentar para QA. |
| A11Y-07 | Média | Não há injeção de teclado disponível em Wayland neste ambiente. | `wtype`, `ydotool`, `dotool` ausentes; `xdotool` não funciona. | Teste humano manual com Orca. |
| A11Y-08 | Baixa | Captura de screenshot da janela não foi possível sem expor outras janelas. | captura ativa retornou outro app; descartada. | Evidência por logs AT-SPI; screenshots só dos protótipos em Chromium headless. |

## 5. Comparação com toolkit nativo

- **GTK4 mínimo:** o app rodou, mas não apareceu no barramento AT-SPI em 5 s. **Inconclusivo**; não afirmar que GTK4 é melhor ou pior.
- **PySide6 6.12.1 (Qt 6), executado em venv isolado:** a árvore AT-SPI expôs **texto estático com nome** (`label :: "Rótulo estático do Qt"`), botão, checkbox, campo de texto e tabela com cabeçalhos de linha/coluna e **células nomeadas** (`"célula A"`, `"célula B"`, `"linha 2"`). Isso demonstra que o AT-SPI do ambiente entrega texto estático e conteúdo de tabela quando o toolkit os expõe; a limitação de A11Y-01 é do mapeamento WebKitGTK, não do Linux/AT-SPI.
  - Evidência: `evidence/scripts/qt_a11y_min.py` e log da execução.
  - Limitação: é um app mínimo, não uma UI completa; não prova que uma UI complexa em Qt seja acessível, mas prova a diferença de exposição nativa.

## 6. O que é comprovado

1. O webview do Tauri sob WebKitGTK expõe estrutura, controles, tabelas, árvores, listas virtualizadas e diálogos ao AT-SPI quando a acessibilidade está habilitada.
2. Texto estático puro não é exposto; nomes explícitos são necessários. A mitigação por `aria-label` foi verificada.
3. Ações AT podem abrir um diálogo, alterar um rádio e fechá-lo.
4. O frontend passa em testes automatizados de teclado, foco, contraste, zoom, movimento reduzido e axe em Chromium.

## 7. O que NÃO é comprovado

1. Que Orca anuncia corretamente a aplicação (nenhum humano ouviu).
2. Que a navegação por teclado funciona no WebKitGTK (não há injeção de teclas).
3. Que tabelas, árvores e listas são utilizáveis por leitores de tela reais.
4. Que alto contraste/zoom funcionam no webview (só no Chromium).
5. Que PySide6 ou GTK4 seriam melhores.

## 8. Recomendações

1. **Não homologar a acessibilidade** nesta fase.
2. Antes de M1: sessão humana de 30–60 min com Orca + teclado no spike, com roteiro (tabela, árvore, diálogo, lista virtualizada, zoom, alto contraste).
3. Se o teste humano falhar de forma estrutural, reavaliar PySide6 (a11y nativa do Qt) antes de investir na UI Tauri.
4. Adotar como regra de design: nenhuma informação crítica apenas em texto estático; sempre com nome acessível ou controle.
5. Registrar `org.a11y.Status IsEnabled` no ambiente de teste de a11y.

## 9. Evidências

- `evidence/spike-atspi-tree.log` (árvore AT-SPI).
- `evidence/spike-atspi-actions.log` (ações e medições).
- `evidence/scripts/atspi_dump.py`, `atspi_actions.py`, `webkit_a11y_min.py`.
- `apps/desktop/tests/a11y.spec.ts` (10 testes Playwright).
