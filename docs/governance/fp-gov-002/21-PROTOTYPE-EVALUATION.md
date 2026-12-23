# 21 — Prototype evaluation

- **Data:** 2026-12-22
- **Artefatos:** `evidence/prototypes/preview/{index,d1,d2,d3}.html`; 54 screenshots em `evidence/screenshots/previews/`; contact sheet `contact-sheet.png`; `evidence/axe-preview-results.json`.
- **Natureza:** protótipos estáticos descartáveis, dados fictícios, nenhuma execução real.

## 1. Cobertura

Cada direção (D1, D2, D3) contém os **18 estados** exigidos:

1. Boas-vindas
2. Seleção de workspace
3. Workspace vazio
4. Scan em andamento
5. Resultado do scan
6. Navegação por diretórios
7. Visualização tabular
8. Editor de regras
9. Regra inválida
10. Prévia de reorganização
11. Comparação antes/depois
12. Explicação de uma operação
13. Conflito de nomes
14. Operação bloqueada por segurança
15. Histórico experimental
16. Configurações
17. Estado de erro
18. Recuperação experimental

Total: **54 painéis**.

## 2. Verificação automatizada

- Chromium headless, viewport 1360×900, cada estado capturado em página completa.
- axe-core com regras WCAG 2.0/2.1/2.2 A/AA.
- Resultado: **0 violações em 54 estados**.
- O JS de navegação entre estados é local e sem chamadas externas.

**Limite:** axe não prova conformidade WCAG; não houve teste com leitor de tela nos protótipos.

## 3. Avaliação das direções

### D1 — Precision Workspace

- **Pontos fortes:** densidade útil, hierarquia clara, inspetor contextual, estados visíveis, identidade de ferramenta profissional (não de landing page).
- **Pontos fracos:** pode intimidar iniciantes; muito texto pequeno; risco de sobrecarga.
- **A11y:** tabela semântica é a melhor base; células precisam de nomes explícitos (lição do WebKitGTK).
- **Uso ideal:** revisão em lote, power users.

### D2 — Guided Organization

- **Pontos fortes:** linguagem clara, foco único, excelente para iniciantes, progressão compreensível, visual calmo e distinto.
- **Pontos fracos:** lento para volume; pode parecer infantil; muitos cliques.
- **A11y:** melhor estrutura de foco por natureza; alvos grandes.
- **Uso ideal:** primeira regra, resolução de conflito, onboarding.

### D3 — Visual File Studio

- **Pontos fortes:** identidade mais autoral, comparação espacial, timeline útil, bom para criadores.
- **Pontos fracos:** risco de "bonito mas inútil"; a11y mais difícil (tiles); menos eficiente para tarefas administrativas.
- **A11y:** exige alternativa textual/tabular obrigatória; nenhuma informação só por cor.
- **Uso ideal:** explorar histórico, duplicatas, bibliotecas de mídia.

## 4. Comparação

| Critério | D1 | D2 | D3 |
|---|---|---|---|
| Distinção visual entre direções | Alta | Alta | Alta |
| Clareza para iniciante | Média | **Alta** | Média |
| Eficiência em lote | **Alta** | Baixa | Média |
| Identidade autoral | Média | Média | **Alta** |
| Facilidade de a11y | **Alta** | Alta | Baixa |
| Risco de sobrecarga | Alto | Baixo | Médio |
| Aderência ao núcleo (prévia/journal) | **Alta** | Alta | Média |

## 5. Recomendação

**D1 como base**, **D2 como modo de revisão guiada**, **D3 como explorador de histórico/duplicatas**. Nenhuma direção foi homologada; a decisão final exige teste com usuários.

## 6. O que não foi avaliado

- Renderização no WebKitGTK (protótipos só em Chromium).
- Interação real por teclado (os botões são de estado, não fluxos completos).
- Leitor de tela nos protótipos.
- Contraste medido além do axe.
- Preferência estética com pessoas.
- Desempenho com milhares de linhas (os protótipos são estáticos; o app tem lista virtualizada).
- Gravações de interação não foram produzidas (sem ferramenta de gravação configurada nesta operação); os 54 estados estáticos e o preview navegável cobrem a avaliação.

## 7. Como abrir

```bash
python3 -m http.server 4173 --bind 127.0.0.1 \
  --directory docs/governance/fp-gov-002/evidence/prototypes/preview
# http://127.0.0.1:4173/index.html
# encerrar com Ctrl+C
```

O servidor foi iniciado, verificado (HTTP 200) e encerrado nesta operação.
