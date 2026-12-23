# 20 — Design directions

- **Data:** 2026-12-22
- **Status:** três direções **substancialmente distintas**, prototipadas com 18 estados cada em `evidence/prototypes/preview/` (D1/D2/D3). Nenhuma homologada.
- **Regra:** dados fictícios; nenhuma execução real; não copiar Hazel, Mouzi, Finder, Explorer ou File Pilot.

---

## D1 — Precision Workspace

**Conceito:** sala de controle para operações de arquivo. O usuário vê o plano inteiro e decide como um revisor técnico.

**Fundamentação:** usuários avançados precisam de densidade, comparação e estado por item; o medo diminui quando tudo está visível e explicado.

**Público:** desenvolvedores, power users, bibliotecas grandes.

**Arquitetura da informação:**
```
Header (título, estado do workspace)
├─ Rail esquerda: raízes, filtros, atalhos
├─ Centro: tabela do plano (status, origem, destino, regra, motivo)
└─ Inspetor direita: identidade, motivos, risco, recuperação
Status bar: nada foi alterado · contagem · atalhos
```

**Tipografia:** sans humanista para UI (14 px base), monoespaçada para caminhos/hashes/estados.

**Paleta:** slate escuro `#0d1315`, painéis `#141c1f`, tinta `#e6edf0`, acento teal `#4fd1c5`, aviso âmbar `#ffc857`, perigo coral `#ff8a8a`, sucesso menta `#7ee2a8`.

**Espaçamento:** grade 4/8, linhas de 32–36 px, painéis com 6–8 px.

**Componentes:** tabela nativa com caption, badges textuais, toolbar, inspetor `dl`, banners, barra de status, command palette.

**Iconografia:** ícones de linha monocromáticos; **texto sempre presente**; nunca só ícone.

**Estados:** os 18 estados de `preview/d1.html` (boas-vindas, workspace, vazio, scan, resultado, diretórios, tabela, regras, regra inválida, prévia, diff, explicação, conflito, bloqueado, histórico, settings, erro, recovery).

**Interações:** foco por linha (roving tabindex), setas, Espaço marca, Shift+seta estende, Enter abre detalhe, filtros, `Esc` fecha inspetor.

**Erros:** inline por item; nunca só toast; sempre com motivo e próximo passo.

**Acessibilidade:** tabela semântica, `aria-label` em células (devido ao achado A11Y-G2-01), alto contraste, zoom 200%, foco visível, movimento reduzido, atalhos documentados.

**Riscos:** densidade intimida iniciantes; excesso de estados.

---

## D2 — Guided Organization

**Conceito:** um assistente calmo que explica uma decisão por vez. O usuário aprende enquanto organiza.

**Fundamentação:** iniciantes temem automação; reduzir carga cognitiva e manter "nada foi alterado" visível aumenta confiança.

**Público:** iniciantes cautelosos, pequena empresa, pessoas que raramente usam automação.

**Arquitetura da informação:**
```
Indicador de passo (1 de N)
Card único: título, explicação, linhas com tags, nota, ações
Rodapé: voltar / agora não / continuar
```

**Tipografia:** 16–18 px, altura de linha 1,6, títulos grandes, sem jargão.

**Paleta:** papel quente `#faf7f1`, tinta `#22282c`, acento verde-petróleo `#0f6f66`, tons suaves de aviso/sucesso/perigo.

**Espaçamento:** 12/16/24, cartões arredondados (14 px), muito respiro.

**Componentes:** card de passo, linha com tag, nota, pills de ação, indicador de progresso.

**Iconografia:** mínima, com rótulo.

**Estados:** os 18 de `preview/d2.html`.

**Interações:** uma ação primária por tela; progressão linear; "por quê?" expande detalhe; nada acontece sem confirmação.

**Erros:** explicados em linguagem simples, com botão "corrigir".

**Acessibilidade:** alvo grande, contraste, foco previsível, texto grande, um foco por vez, sem pressa.

**Riscos:** lento para lotes grandes; pode infantilizar usuários avançados.

---

## D3 — Visual File Studio

**Conceito:** estúdio visual para explorar a biblioteca: tiles, antes/depois, trilha do tempo.

**Fundamentação:** criadores pensam visualmente; comparação espacial e histórico visual ajudam a entender o que aconteceu.

**Público:** designers, fotógrafos, editores, criadores.

**Arquitetura da informação:**
```
Rail biblioteca (Downloads, Documentos, Projetos, Fotos, Mídia)
Centro: canvas de tiles / diff visual / estado
Direita: trilha (timeline) e estado
```

**Tipografia:** títulos com peso display, corpo 15 px, mono para hash.

**Paleta:** quase-preto `#111014`, painéis `#19171f`, coral `#ff7a59`, violeta `#b48cff`, menta `#7ee2a8`, âmbar `#ffc857`.

**Espaçamento:** 8/12/16, tiles com 10–12 px.

**Componentes:** tiles, chips, badges, timeline, diff lado a lado, canvas de estado.

**Iconografia:** formas geométricas próprias (sem ícones de terceiros).

**Estados:** os 18 de `preview/d3.html`.

**Interações:** seleção por tile, hover com detalhe, comparação antes/depois, timeline clicável.

**Erros:** cor + rótulo + motivo; nunca só cor.

**Acessibilidade:** **desafio:** visual por natureza. Cada tile é botão com nome; visão alternativa obrigatória em tabela/lista para leitores de tela; nenhuma informação só por posição/cor.

**Riscos:** pode virar "bonito mas inútil"; a a11y exige esforço extra.

---

## Comparação

| Critério | D1 | D2 | D3 |
|---|---|---|---|
| Densidade | Alta | Baixa | Média |
| Clareza para iniciante | Média | **Alta** | Média |
| Eficiência para power user | **Alta** | Baixa | Média |
| Potencial visual | Média | Média | **Alto** |
| A11y estrutural | Boa (tabela) | **Boa (foco único)** | Difícil |
| Risco de "genérico" | Médio | Médio | Baixo |
| Aderência ao produto | **Alta** | Alta | Média |

## Recomendação

**D1 como base**, **D2 como modo de revisão guiada** e **D3 como explorador visual de histórico/duplicatas**. A combinação cobre os públicos D6 sem transformar o app em três produtos. Nenhuma direção está homologada; a escolha depende de teste com usuários.

## Acessibilidade transversal às três

- Nenhuma informação só por cor.
- Foco visível e ordem previsível.
- Teclado completo.
- Texto redimensionável até 200%.
- Nomes acessíveis em todo elemento informativo (por causa de A11Y-G2-01).
- Contraste AA.
- Movimento reduzido.
- Diálogos nativos com retorno de foco.
- Tabela/listbox com contagem e posição.
- Estados nomeados em texto.

## O que os protótipos não são

Não são o design final, não foram testados no WebKitGTK, não foram homologados e não executam nada. São HTML estático com dados fictícios.
