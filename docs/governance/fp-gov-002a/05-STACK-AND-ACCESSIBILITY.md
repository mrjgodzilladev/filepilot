# 05 — Stack e acessibilidade: reavaliação contestada

- **Data:** 2026-12-22
- **Regra:** não presumir que Tauri deve vencer. Nenhuma homologação é declarada.
- **Evidência recuperada:** `13-ACCESSIBILITY-AUDIT`, `14-STACK-COMPARISON`, `15-ORCA-HUMAN-PROTOCOL`, logs `orca-speech-tauri.log`, `orca-speech-qt.log`, `atspi-qt-compare.log`.

## 1. O que a evidência realmente mostra

| Estrutura | Tauri/WebKitGTK | Qt/PySide6 |
|---|---|---|
| Texto estático | **Não exposto** como Name nem filho textual | **Exposto** |
| Células de tabela | 0/140 → **120/140** após `aria-label` (20 restantes têm checkbox nomeado) | **Todas nomeadas** |
| Linhas de tabela | Existem, sem nome | Row headers "1", "2"… |
| Árvore | `tree` + `tree item` corretos | Semântica fraca (célula/cabeçalho) |
| Lista longa | 13 opções renderizadas (virtualizada) | **5.000 filhos** materializados |
| Diálogo | Exposto, rádios operáveis | Exposto, rádios operáveis |
| Foco em célula via AT | Linha focável | Célula **não** focável (`grab_focus=False`) |
| Fala real do Orca | Janela, landmark, tabela (dimensões), diálogo, rádios | Mesmos elementos; descrição do diálogo completa |

Conferi os logs: as falas citadas existem literalmente (por exemplo `SPEECH OUTPUT: 'tabela com 21 linhas 7 colunas'` e `'tabela com 10 linhas 4 colunas'`). Ninguém as ouviu; são saída sintetizada registrada.

**Limite crítico:** o app Qt é mínimo e em Python; o app Tauri é o spike completo. A comparação é estrutural, não de esforço equivalente. Isso enfraquece qualquer conclusão numérica de "Qt é melhor", mas não enfraquece o achado de que o WebKitGTK não expõe texto estático.

## 2. Crítica da matriz ponderada

| Crítica | Avaliação |
|---|---|
| O peso de acessibilidade (22%) decide a ordem | Procede: com 12% Tauri lidera (7,20), com 32% Qt lidera (7,34). A decisão depende do peso, que é um julgamento. |
| Notas de a11y 5 vs 9 | Procede em parte: a nota Qt se apoia em app mínimo. A direção do achado é sólida; a magnitude é incerta. |
| GTK4 normalizado só pelo avaliado | Procede: 78% de cobertura com a11y NÃO AVALIADA não é comparável; o 6,77 não deve ser lido como "quase empatado". |
| Consumo de recursos | Fraco: mede o spike Tauri vs Qt/Python, não o produto final. |
| Distribuição/licenciamento | Razoável; Qt LGPL exige cumprimento (link dinâmico), Tauri MIT/Apache, GTK LGPL. |
| Qualidade visual | Subjetivo; os três protótipos são HTML, não renderizam no toolkit nativo. |

A diferença 7,09 (Qt) vs 6,95 (Tauri) é menor que a incerteza das notas. **A matriz não decide; ela mostra que a acessibilidade decide.**

## 3. Respostas explícitas

1. **Tauri é a melhor escolha técnica ou a mais conveniente?**
   É a mais conveniente e a mais produtiva para o stack atual (Rust + web + portabilidade), e é tecnicamente viável. **Não** está demonstrado que seja a melhor para acessibilidade. Com peso de a11y ≥ ~20%, o Qt pontua mais. A resposta honesta: "melhor em portabilidade/ecossistema/integração; não comprovadamente melhor em a11y".

2. **As limitações do WebKitGTK podem ser mitigadas satisfatoriamente?**
   Parcialmente. Mitigações possíveis: nunca depender de texto estático para informação crítica, `aria-label`/`aria-describedby` em todo elemento informativo, roles explícitos, tabelas com cabeçalhos e nomes, foco gerenciado. A não exposição de texto estático é uma limitação da ponte WebKitGTK→AT-SPI e não é corrigível pelo app. Se a mitigação é *suficiente* só um humano com Orca pode dizer.

3. **Qual o custo real de substituir a apresentação?**
   Médio, não catastrófico. O frontend atual é um spike Svelte pequeno; a matriz de estados e a semântica teriam de ser reimplementadas em Qt (widgets nativos, virtualização de modelo). O custo maior é a integração Rust↔Qt (cxx-qt, QML ou híbrido Python) e a perda de produtividade web. Não medi esse custo em horas; qualquer número seria inventado.

4. **É possível preservar integralmente o core Rust em uma migração?**
   **Sim.** `cargo metadata` mostra que `fp-desktop` depende apenas de `fp-domain`; `fp-core`, `fp-fs`, `fp-journal` e `fp-sys` não dependem de Tauri nem de UI. A camada de apresentação é substituível sem tocar no núcleo.

5. **Quais resultados dependem exclusivamente de teste humano?**
   Compreensão da fala pelo usuário; anúncio de linha/célula/árvore; navegação por teclado real; foco após diálogos; zoom 200% com leitor de tela; alto contraste com AT; usabilidade geral. Nenhum axe ou AT-SPI resolve isso.

6. **Qual alternativa manter como fallback?**
   **Qt 6 nativo** (melhor a11y observada), preservando o núcleo Rust. GTK4 permanece não avaliado e não deve ser promovido sem medição.

## 4. O que mudou em relação à FP-GOV-002

- Mantenho: Tauri provisório, Qt como fallback, nenhuma homologação.
- Reforço: a nota de acessibilidade do Qt deve ser lida como "direção melhor observada", não como 9/10 medido.
- Reforço: GTK4 deve aparecer como NÃO AVALIADO, não como 6,77 comparável.
- Novo: nos protótipos, só D1 tem semântica tabular real; isso importa para a escolha da UI e para a a11y futura (ver `07-VISUAL-COMPARISON.md`).

## 5. Limitações

WebKitGTK 2.54.4, Qt 6.12.1, Orca 51.2, AT-SPI 2.62.2, Wayland/KDE, uma máquina. Sem teste humano, sem NVDA/JAWS/VoiceOver, sem X11, sem outras distros.
