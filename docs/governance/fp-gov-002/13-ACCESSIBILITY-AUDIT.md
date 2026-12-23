# 13 — Accessibility audit

- **Data:** 2026-12-22
- **Alvo:** spike Tauri v2 + Svelte 5 em WebKitGTK 2.54.4 (Wayland/KDE), comparado a Qt 6.12.1 (PySide6) e GTK4.
- **Distinção obrigatória:** automatizado ≠ AT-SPI ≠ teste assistivo humano. Só os dois primeiros foram executados; o terceiro **não**.

## 1. Métodos executados

| Nível | Ferramenta | Resultado |
|---|---|---|
| Automatizado web | Playwright 1.66 + Chromium + axe | 10/10 testes; axe sem violações sérias/críticas |
| AT-SPI no app Tauri | PyGObject + Atspi 2.0 | 280 nós; tabela, árvore, listbox, diálogo; ações AT |
| AT-SPI no app Qt | Mesmo cliente | label e células nomeados; lista com 5.000 filhos |
| Fala do Orca | Orca 51.2 + `--debug-file`, foco via AT-SPI | Falas reais capturadas (abaixo) |
| Teclado real | — | **NÃO EXECUTADO**: sem ferramenta de teclado virtual Wayland |
| Teste humano assistivo | — | **PENDENTE** (ver `15-ORCA-HUMAN-PROTOCOL.md`) |

## 2. Falas reais do Orca (capturadas do log, não ouvidas por humano)

**Tauri/WebKitGTK:**
```
'FilePilot A11y Spike'
'conteúdo principal'
'Plano fictício de organização · 20 itens · 4 selecionados'
'tabela com 21 linhas 7 colunas'
'Modo de navegação'
'Resolver conflito de destino'
'diálogo'
'O destino de logo-final.png já existe. Nada foi alterado até aqui.'
'Como proceder?'
'painel'
'Pular este arquivo'
'selecionado botão de opção'
'Manter ambos (sufixo numérico)'
'não selecionado botão de opção'
```

**Qt:**
```
'Qt A11y Compare'
'Plano fictício de organização'
'tabela com 10 linhas 4 colunas'
'Resolver conflito botão'
'Resolver conflito de destino diálogo O destino já existe. Nada foi alterado até aqui.'
'Pular este arquivo selecionado botão de opção'
```

**Leitura honesta:** o Orca anunciou a janela, o landmark, a tabela (dimensões), o diálogo (título, descrição, rádios) nos dois toolkits. No Tauri, o foco em linha da tabela e em item da árvore **não produziu fala**. No Qt, a célula não era focável via AT-SPI (`grab_focus` retornou `False`), então não foi possível comparar anúncio de célula. Isso é evidência de integração AT real, mas **não** é homologação humana: ninguém ouviu.

## 3. Achados

| ID | Severidade | Achado | Evidência | Mitigação |
|---|---|---|---|---|
| A11Y-G2-01 | **Alta** | Texto estático puro (células, parágrafos, spans) não é exposto como Name nem filho textual no WebKitGTK. | 140 células → 0 nomes; `<p>` e `<p><span>` sem filhos. | `aria-label` explícito nos elementos informativos. |
| A11Y-G2-02 | **Alta** | Explicações em texto puro podem não ser anunciadas. | Consequência de 01; Orca leu a descrição do diálogo via `aria-describedby`, mas não o conteúdo de linhas. | Regiões/controles com nome acessível; testar com Orca humano. |
| A11Y-G2-03 | **Alta** | Células de tabela sem nome acessível no Tauri. | 0/140. | Corrigido no spike: 120/140 nomeadas; as 20 restantes têm checkbox nomeado. |
| A11Y-G2-04 | Média | Linha de tabela e item de árvore focados não geraram fala no Orca. | Log acima. | Investigar com teclado real; talvez role/estado precise ser explícito. |
| A11Y-G2-05 | Média | Ação AT em checkbox/toggle retornou sucesso sem mudar o estado observável. | `check` → estado falso. | Não concluir; testar tecla real. |
| A11Y-G2-06 | Média | WebKitGTK só expõe conteúdo se `org.a11y.Status IsEnabled=true`. | Comparação com/sem. | Requisito de ambiente de teste. |
| A11Y-G2-07 | Média | Sem injeção de teclado Wayland. | `wtype`/`ydotool`/`dotool` ausentes; `xdotool` não opera. | Protocolo humano. |
| A11Y-G2-08 | Média | Screenshot privado da janela não foi obtido (captura ativa pegou outra janela e foi descartada). | Limitação de KWin/spectacle. | Evidência por logs. |
| A11Y-G2-09 | Média | Qt materializa 5.000 itens de lista na árvore AT-SPI. | `list [children=5000]`. | Virtualização explícita na UI Qt, se adotada. |
| A11Y-G2-10 | Baixa | GTK4 mínimo não apareceu no bus AT-SPI em 5 s. | Inconclusivo. | Repetir com investigação dedicada; não afirmar que GTK4 é pior. |
| A11Y-G2-11 | Baixa | `aria-describedby` do diálogo depende do Orca buscar texto que o AT-SPI não expõe como filho. | Orca leu a descrição; funcionou nesse caso. | Validar com mais leitores. |

## 4. Tauri vs Qt (estruturas equivalentes)

| Estrutura | Tauri/WebKitGTK | Qt/PySide6 |
|---|---|---|
| Texto estático | **Não exposto** (Name vazio, sem filho) | **Exposto** ("Rótulo estático do Qt") |
| Cabeçalhos de tabela | Nomeados após mitigação | Nomeados |
| Células de tabela | 0/140 → 120/140 após `aria-label` | **Todas nomeadas** |
| Linhas de tabela | Existem, sem nome | Row headers "1", "2"… |
| Árvore | `tree` + `tree item` corretos | `tree` mapeada como `column header`/`table cell` (semântica pior) |
| Lista longa | 13 opções renderizadas (virtualizada) | 5.000 filhos (sem virtualização de a11y) |
| Diálogo | Exposto, rádios operáveis | Exposto, rádios operáveis |
| Foco em célula via AT | Linha focável | Célula não focável |

**Conclusão:** nenhum toolkit é estritamente superior. O Qt expõe melhor texto e tabela; o webview virtualiza melhor e tem semântica de tabela mais correta; a árvore do Qt é semanticamente fraca.

## 5. Teste automatizado (Chromium) versus teste real

- Os 10 testes Playwright provam semântica HTML, foco, contraste, zoom e movimento reduzido **no Chromium**.
- Eles **não** provam o comportamento no WebKitGTK.
- axe não prova conformidade WCAG; nenhuma declaração de conformidade integral é feita.

## 6. Recomendação

1. **Não homologar** a acessibilidade.
2. Manter Tauri como stack provisória, condicionada ao protocolo humano com Orca.
3. Se o teste humano falhar de forma estrutural, avaliar Qt (com virtualização de a11y) ou GTK4.
4. Regra de design: nenhuma informação crítica apenas em texto estático; sempre nome acessível.
5. Repetir o AT-SPI no app final, não só no spike.

## 7. Evidências

- `evidence/logs/orca-speech-tauri.log`, `orca-speech-qt.log`.
- `evidence/scripts/orca_focus.py`, `orca_focus_qt.py`, `qt_a11y_compare.py`.
- `apps/desktop/tests/a11y.spec.ts` (10 testes).
- Logs AT-SPI da FP-GOV-001 em `docs/governance/fp-gov-001/evidence/`.
