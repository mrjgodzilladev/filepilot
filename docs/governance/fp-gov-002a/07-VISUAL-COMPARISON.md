# 07 — Comparação visual independente das três direções

- **Data:** 2026-12-22
- **Artefatos:** `docs/governance/fp-gov-002/evidence/prototypes/preview/{index,d1,d2,d3}.html`; 54 screenshots em `.../screenshots/previews/`.
- **Método:** estrutura DOM dos **54** painéis analisada programaticamente (`evidence/logs/dom-structure-54.json`) + inspeção visual de **9** screenshots (estados 01, 07 e 13 de cada direção) + leitura dos resultados axe. Não houve teste humano.
- **Limite:** preferência estética e compreensão não foram medidas com pessoas. Renderização no WebKitGTK não foi testada.

## 1. Resultado estrutural (54/54)

| Direção | Estrutura por estado | Semântica tabular | Listas | aria em conteúdo |
|---|---|---|---|---|
| **D1** | Shell completo (rail + conteúdo + inspetor) em 18/18; `<table>` em 16/18 (ausente só em boas-vindas e vazio) | **Sim**: `table`, `caption`, `thead`, `th`, `tbody`, `td` | `ul/li` na navegação | 2 por painel (nav + objetivo) |
| **D2** | Card único em 18/18; só `div`, `p`, `h2`, `strong`, `span`, `button` | **Não**: nenhum `table`, `ul`, `ol`, `dl` ou role | nenhuma | **0** |
| **D3** | Shell studio em 18/18; `ul/li` (biblioteca e trilha) + `ol` na trilha | **Não**: tiles em `div` | sim (navegação/trilha) | 2 por painel |

**Achado F-12:** nos estados "visualização tabular", apenas D1 entrega uma tabela de verdade. D2 é uma coleção de cartões e D3 é uma grade de tiles. O axe não acusa nada porque verifica o que existe, não a estrutura que falta. Isso é exatamente o limite de "axe sem violações ≠ acessível".

## 2. Avaliação por direção

### D1 — Precision Workspace

- **Hierarquia:** forte. Título → lead → conteúdo → ações; inspetor contextual à direita; status bar.
- **Legibilidade:** boa em desktop, mas o corpo é pequeno (12–13 px) e há muito texto cinza-azulado.
- **Densidade:** alta e útil para revisão em lote; risco de sobrecarga para iniciantes.
- **Identidade:** ferramenta técnica, não landing page. Coerente.
- **Tipografia/cores/espaçamento:** sans para UI, mono para caminhos/hashes, grade 4/8 consistente; contraste visualmente bom no tema escuro (axe sem violações).
- **Consistência:** alta; o mesmo shell em todos os estados.
- **Navegação/descoberta:** atalhos documentados no inspetor; filtros na rail.
- **Eficiência:** a melhor das três para tabela e comparação.
- **Carga cognitiva:** alta para novatos.
- **Acessibilidade:** melhor base semântica (tabela real). Pontos fracos: texto pequeno; nomes acessíveis dependem de `aria-label`; não testada no WebKitGTK.
- **Erros/estados vazios/riscos:** o estado 13 rotula a coluna "ESTADO" com datas (F-14) e "Manter ambos" não mostra o nome resultante (F-13).
- **Preview explicada:** estado 12 e inspetor são o ponto mais forte do produto.

### D2 — Guided Organization

- **Hierarquia:** excelente; uma decisão por tela.
- **Legibilidade:** melhor das três: tipo grande, contraste alto, muito respiro.
- **Densidade:** baixa por desenho; ruim para lotes grandes.
- **Identidade:** calma, quase editorial; distinta.
- **Tipografia/cores/espaçamento:** consistente e agradável; cartões arredondados.
- **Consistência:** alta, mas todos os estados são o mesmo card com conteúdo diferente.
- **Navegação/descoberta:** linear; pouca descoberta de atalhos.
- **Eficiência:** a pior para volume.
- **Carga cognitiva:** a menor.
- **Acessibilidade:** foco simples e alvos grandes são vantagens; **falta estrutura semântica** em tabela/listas e não há aria no conteúdo. O julgamento "a11y estrutural boa" do relatório anterior **não se sustenta** para o estado tabular.
- **Erros/estados vazios/riscos:** linguagem clara, mas o status pill vem antes do nome e os nomes são alinhados à direita (varredura pior).
- **Preview explicada:** razoável, mas resumida.

### D3 — Visual File Studio

- **Hierarquia:** boa; rail de biblioteca, canvas e trilha.
- **Legibilidade:** nomes em CAIXA ALTA reduz a legibilidade de caminhos; corpo médio.
- **Densidade:** média; tiles gastam espaço.
- **Identidade:** a mais autoral; timeline dá sensação de estúdio.
- **Tipografia/cores/espaçamento:** paleta própria (coral/violeta/menta), consistente.
- **Consistência:** alta; a trilha se repete em todos os estados, mesmo quando irrelevante.
- **Navegação/descoberta:** trilha boa para histórico; fraca para edição de regras.
- **Eficiência:** média-baixa para comparação de muitas linhas.
- **Carga cognitiva:** média.
- **Acessibilidade:** a mais difícil: tiles, sem tabela, muita informação visual. Exige alternativa tabular obrigatória.
- **Erros/estados vazios/riscos:** comunicação de risco por cor + rótulo (ok), mas o estado "tabela" não é tabela.
- **Preview explicada:** diffs lado a lado são o ponto forte.

## 3. Simulação de fluxos complexos (julgamento sobre protótipos estáticos)

| Fluxo | D1 | D2 | D3 |
|---|---|---|---|
| 1. Primeira utilização | Médio | **Forte** | Médio |
| 2. Biblioteca grande | **Forte** | Fraco | Médio |
| 3. Configurar regra | **Forte** | Forte | Fraco |
| 4. Identificar conflito | Forte (rótulo errado) | Médio | **Forte** (visual) |
| 5. Explicação de operação | **Forte** | Médio | Médio |
| 6. Interrupção | Médio | **Forte** | Médio |
| 7. Recuperação experimental | **Forte** | Forte | Médio |
| 8. Só teclado | **Forte** (documentado) | Médio | Médio |
| 9. Interface ampliada | Fraco (texto pequeno) | **Forte** | Médio |
| 10. Usuário não técnico | Fraco | **Forte** | Médio |

## 4. Combinação recomendada (revisada)

A recomendação anterior era "D1 base + D2 modo de revisão + D3 explorador". Eu **discordo em parte**:

- **D1** como base do workspace, tabela, prévia e revisão — sim.
- **D2** para onboarding e primeira regra, e para explicações de recovery — **não** como modo de revisão em lote, porque não tem semântica tabular e é lenta.
- **D3** para histórico/duplicatas e comparação antes/depois — sim, com alternativa tabular obrigatória.

Essa revisão não é um redesign; é uma reordenação de papéis baseada na análise estrutural.

## 5. Elementos genéricos, redundantes ou decorativos

- D2: pills de status antes do nome duplicam a informação da cor da linha; alinhamento do nome à direita.
- D1: inspetor repete "Modo/Dados fictícios" em todos os estados; coluna "ESTADO" com datas.
- D3: trilha permanente em estados em que ela não informa nada; nomes em caixa alta; tiles sem visão tabular alternativa.
- Comum aos três: a barra de 18 estados é chrome de protótipo, não de produto.

## 6. Preview local

```bash
# iniciar (porta 4174; a 4173 estava ocupada por outro projeto no momento da avaliação)
python3 -m http.server 4174 --bind 127.0.0.1 \
  --directory docs/governance/fp-gov-002/evidence/prototypes/preview

# abrir
# http://127.0.0.1:4174/index.html   → índice
# http://127.0.0.1:4174/d1.html      → Precision Workspace
# http://127.0.0.1:4174/d2.html      → Guided Organization
# http://127.0.0.1:4174/d3.html      → Visual File Studio

# encerrar: Ctrl+C no terminal do servidor
```

**Procedimento de comparação:** abra os três em abas separadas, use os botões de estado numerados no topo (1–18) e compare o **mesmo número** nas três abas. Para a11y de teclado, percorra com Tab/Shift+Tab e setas. O servidor foi iniciado, verificado (HTTP 200 nos quatro arquivos) e encerrado nesta operação; ele deve permanecer ligado apenas durante a avaliação.

## 7. O que esta avaliação não é

Não é teste de usuário, não é homologação visual, não é teste com leitor de tela e não cobre oscilações estéticas subjetivas com pessoas. Os protótipos são HTML estático com dados fictícios.
