# Direções visuais e de UX

- **Data:** 2026-12-22
- **Status:** propostas textuais. **Nenhum protótipo visual foi construído** (não houve autorização específica). Wireframes em ASCII, dados fictícios.
- **Anti-referência:** não copiar Hazel, Mouzi, Finder, Windows Explorer nem File Pilot. A inspiração é estrutural (ferramentas de revisão, diff, IDEs), não visual.

O produto deve transmitir **controle e previsibilidade**, não "dashboard de SaaS".

---

## Direção A — "Mesa de trabalho"

**Conceito:** uma bancada densa e profissional: pastas à esquerda, tabela no centro, inspetor à direita. O usuário vê o plano inteiro e age como um revisor.

```
┌────────────────────────────────────────────────────────────────────────────┐
│  FilePilot  [Codnome]        Downloads ▾      Buscar…        ⌘K   ● 3 conflitos │
├───────────┬──────────────────────────────────────────────┬─────────────────┤
│ RAIZES    │  Plano 2026-12-22 14:02  ·  312 itens         │ INSPETOR        │
│ ▸ Downloads│ [Tudo] [OK 287] [Conflitos 3] [Inválidos 2]   │ baixa_fiscal.pdf│
│   Projetos│ ┌──────────────────────────────────────────┐ │ Tipo: PDF 2.1 MB│
│   Fotos   │ │ ☑ Origem              → Destino       Regra│ │ Regra: Notas   │
│           │ │ ☑ baixa_fiscal.pdf    → 2026/…        NF  │ │ Por que:       │
│           │ │ ☑ contrato_v3.pdf     → Jurídico/…   CT  │ │  casou nome    │
│           │ │ ☐ logo-final.png      ⚠ conflito     DS  │ │  casou extensão│
│           │ │ ☑ IMG_0421.jpg        → Fotos/2026   FOT │ │ Destino:       │
│           │ │ …                                    …   │ │  …/2026/NF/    │
│           │ └──────────────────────────────────────────┘ │ ⚠ destino existe│
│           │  287 selecionados · 1,4 GB · 0 inválidos      │ [Comparar]      │
├───────────┴──────────────────────────────────────────────┴─────────────────┤
│  Última varredura 14:01 · Somente leitura · Nada foi alterado   [Executar 287]│
└────────────────────────────────────────────────────────────────────────────┘
```

- **Tipografia:** sans humanista de UI + monoespaçada só para caminhos/hashes.
- **Cor:** neutros frios, um acento único para ação primária; vermelho/âmbar só para risco; nunca cor como única informação.
- **Força:** escala e comparação; poder para power users.
- **Fraqueza:** intimida iniciantes; risco de sobrecarga.
- **A11y:** tabela navegável por linhas, cabeçalhos semânticos, foco por linha, atalhos documentados.

---

## Direção B — "Fila de revisão"

**Conceito:** uma decisão por vez, como revisar um diff. Para o iniciante cauteloso, mostra origem → destino lado a lado e por que.

```
┌────────────────────────────────────────────────────────────────────────────┐
│  Revisar 312 arquivos                             1 de 312     [Pular] [Aprovar]│
│  ▓▓▓▓░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░  │
├────────────────────────────────────────────────────────────────────────────┤
│                                                                            │
│   BAIXA_FISCAL.PDF                                    Nível de risco: baixo │
│   ┌─────────────────────────┐        ┌─────────────────────────┐          │
│   │ /Downloads              │  ───▶  │ /Documentos/2026/…      │          │
│   │ baixa_fiscal.pdf        │        │ NotasFiscais/           │          │
│   │ 2,1 MB · 12/12/2026     │        │ baixa_fiscal.pdf        │          │
│   └─────────────────────────┘        └─────────────────────────┘          │
│                                                                            │
│   Por que este arquivo foi escolhido                                        │
│   ✓ nome termina com "fiscal"     ✓ extensão .pdf     ✓ pasta Downloads     │
│   Regra vencedora: "Notas fiscais" (prioridade 20)                          │
│   Outras regras que casaram: "PDFs" (10)                                    │
│                                                                            │
│   O destino já existe?  Não                                               │
│   Recuperação:  este item poderá ser desfeito se nada mudar               │
│                                                                            │
├────────────────────────────────────────────────────────────────────────────┤
│  [◀ Anterior]   [Pular]   [Aprovar]   [Aprovar todos os 287 restantes…]      │
└────────────────────────────────────────────────────────────────────────────┘
```

- **Tipografia:** editorial, títulos grandes, corpo legível; monoespaçado só em caminhos.
- **Cor:** fundo claro quente, tinta escura, verde discreto para aprovação, âmbar para atenção.
- **Força:** compreensão; reduz medo; excelente onboarding.
- **Fraqueza:** lento para 10 mil arquivos; precisa de modo em lote.
- **A11y:** um foco por vez, texto grande, contraste alto, leitura por leitor de tela natural.

---

## Direção C — "Mapa e trilha"

**Conceito:** mostra o espaço e o tempo. Árvore de origem à esquerda, destinos à direita, operações como trilhas; histórico como linha do tempo. Para entender ciclos, cadeias e recuperação.

```
┌────────────────────────────────────────────────────────────────────────────┐
│  Mapa do plano                                    [Tabela] [Mapa] [Histórico]│
├──────────────────────┬─────────────────────────────────────────────────────┤
│ ORIGEM               │ DESTINO                                             │
│ Downloads/           │ Documentos/                                         │
│  ├ baixa_fiscal.pdf ─┼──▶ 2026/NotasFiscais/                             │
│  ├ contrato_v3.pdf ──┼──▶ Jurídico/Contratos/                            │
│  ├ logo-final.png ───┼──▶ ⚠ Projetos/Logos/ (conflito)                   │
│  └ IMG_0421.jpg ─────┼──▶ Fotos/2026/                                    │
│                      │                                                     │
│                      │ Trilha de execução (ordem segura)                   │
│                      │  1. c2.txt → c3.txt  (libera nome)                  │
│                      │  2. c1.txt → c2.txt                                │
├──────────────────────┴─────────────────────────────────────────────────────┤
│  Histórico: ● 14:02 executado (287)   ● 13:40 desfeito (12)   ● 13:10 falha │
│  ▸ Sessão 14:02 · 287 COMMITTED · 3 recusados no undo · [Exportar]          │
└────────────────────────────────────────────────────────────────────────────┘
```

- **Tipografia:** geométrica, arejada; caminhos em mono.
- **Cor:** fundo escuro ardósia, trilhas com cores semânticas por estado (não só cor: ícone + rótulo).
- **Força:** explica ciclos, cadeias e recuperação; ótimo para auditoria.
- **Fraqueza:** ruim para operação em massa; pode virar "bonito e inútil" se não for preciso.
- **A11y:** o grafo deve ter equivalente textual/tabela; nunca depender de posição espacial.

---

## Recomendação

**Direção A como base**, com **B como modo de revisão guiada** e **C como visualização secundária de plano/histórico**. A combinação cobre power users, iniciantes e auditoria sem transformar o app em três produtos.

---

## Fluxos detalhados

### F1 Primeiro uso
1. Tela de boas-vindas com uma promessa concreta ("nada será alterado sem sua revisão").
2. Escolher raiz (diálogo nativo; nunca varrer o home por padrão).
3. Varredura somente leitura com progresso e opção de cancelar.
4. Resumo: quantos arquivos, tipos, tamanho, possíveis duplicatas.
5. Sugestão de regras a partir de exemplos (opt-in), com explicação.
6. Prévia → seleção → executar.

**Estados vazios:** explicam o que fazer e por que; nunca só "nenhum dado".

### F2 Prévia
Filtros por status; agrupamento por regra/destino; coluna de explicação; resumo agregado; botão de executar só com itens válidos selecionados.

### F3 Conflito
Comparação lado a lado (nome, tamanho, data, hash quando disponível); opções "pular", "manter ambos com sufixo", "escolher outro destino"; decisão por item e por lote.

### F4 Execução
Progresso por item; falhas destacadas; botão cancelar; nunca esconder falha atrás de "concluído".

### F5 Histórico/Desfazer
Lista de sessões com estados reais; detalhe por item; elegibilidade clara; recusa explicada.

### F6 Recuperação
Ao abrir com operações não terminais: banner → assistente → evidências (origem, destino, hash) → decisão humana → registro.

---

## Inventário de componentes

| Componente | Função |
|---|---|
| `AppShell` | Estrutura de três painéis, barra de status, comandos globais. |
| `RootRail` | Raízes autorizadas, exclusões, estado de volume. |
| `FileTable` | Tabela virtualizada, seleção, ordenação, colunas configuráveis. |
| `FilterBar` | Filtros por status, regra, tipo, tamanho, pasta. |
| `Inspector` | Detalhe do item: regra vencedora, motivos, destino, risco, identidade. |
| `OriginDestDiff` | Comparação lado a lado de origem/destino. |
| `RuleEditor` | Lista de regras, prioridade, condições tipadas, ação, destino. |
| `ConditionRow` | Editor de uma condição (campo, operador, valor). |
| `ConflictCard` | Conflito e opções de resolução. |
| `PlanSummary` | Contagens, bytes, conflitos, inválidos, ciclos. |
| `ExecutionProgress` | Progresso, falhas, cancelamento. |
| `JournalTimeline` | Sessões e eventos ao longo do tempo. |
| `UndoDialog` | Elegibilidade, motivo de recusa, confirmação. |
| `RecoveryWizard` | Reconciliação de estados ambíguos com evidências. |
| `EmptyState` | Explicação + ação sugerida. |
| `Banner` | Aviso persistente (pasta sincronizada, volume removível, falha de journal). |
| `CommandPalette` | Ações por teclado. |
| `SettingsPanel` | Idioma, aparência, a11y, journal, raízes. |
| `StatusBar` | Estado de leitura/execução, contagem, último evento. |

---

## Critérios de usabilidade

1. **Compreensão:** ≥ 90% dos participantes explicam corretamente 10 decisões do plano sem ajuda.
2. **Segurança percebida:** ninguém acredita que "executar" aconteceu sem revisão; a UI nunca sugere que algo foi feito antes de ser.
3. **Erro recuperável:** todo erro tem mensagem com causa e próximo passo; undo encontrável em ≤ 2 cliques após execução.
4. **Teclado:** completar F1–F5 apenas com teclado.
5. **Leitor de tela:** F1–F3 anunciados de forma compreensível.
6. **Contraste/zoom:** AA e 200% sem perda de conteúdo.
7. **Sem cor como única informação:** status sempre com ícone + texto.
8. **Sem animação essencial:** respeitar movimento reduzido.
9. **Sem "dark pattern":** botão perigoso nunca é o default; nada de contagem enganosa.
10. **Tempo:** primeira prévia útil em < 10 min para um novo usuário.

Nenhum desses critérios foi medido ainda; são metas de teste.
