# 05 — D4 Unified Workspace

- **Data:** 2026-12-22
- **Artefato:** `evidence/preview/d4.html` (gerado por `evidence/scripts/generate_d4.py`)
- **Verificação:** `evidence/scripts/capture_d4.cjs` → axe por estado + 18 screenshots
- **Resultado axe:** **0 violações em 18/18 estados**
- **Natureza:** protótipo estático, dados fictícios, nenhum executor conectado. **Não homologado.**

## 1. Conceito

D4 não é uma quarta estética: é a consolidação de papéis que a FP-GOV-002A identificou como complementares.

| Papel | Direção de origem | Como aparece em D4 |
|---|---|---|
| Operação densa | **D1** | Shell rail + conteúdo + inspetor; tabela semântica; estados por item |
| Orientação e primeira regra | **D2** | Modo guiado de cartão único nos estados 1–3; linguagem simples; um passo por tela |
| Inspeção visual de conflito/histórico | **D3** | Cartões lado a lado no conflito; trilha no histórico/recovery; comparação antes/depois |

A regra de combinação: **cada estado usa o modo adequado à tarefa**, não uma mistura de widgets. Estados guiados não têm tabela; estados operacionais não têm cartão de onboarding; a trilha só aparece onde informa.

## 2. Sistema visual

| Token | Valor | Justificativa |
|---|---|---|
| Base tipográfica | 15 px (16 px no `<html>`) | D1 usava 11–14 px; a 002A apontou legibilidade como fraqueza |
| Tabela | 13,5 px; cabeçalhos 12,5 px | Abaixo disso só rótulos auxiliares |
| Nomes de arquivo | Caixa original, nunca `text-transform` | Corrige a caixa alta de D3 |
| Fundo / painel | `#0f1418` / `#151c21` | Escuro, distinto de D1 (`#0d1315`/`#141c1f`) |
| Acento | âmbar `#e8b04b` | D1 teal, D2 verde, D3 coral: D4 tem identidade própria |
| Semânticos | ok `#6fd3a6`, aviso `#e8b04b`, perigo `#ff8f7a`, info `#8bb8ff` | Sempre com texto, nunca só cor |
| Alvo mínimo | 32 px | Teclado e toque |
| Foco | `:focus-visible` 2 px âmbar | Visível em todos os interativos |
| Movimento | `prefers-reduced-motion` zera tudo | Sem animação decorativa |
| Contraste | `prefers-contrast: more` aumenta tinta/linha | Sem depender de cor |

## 3. Semântica e estrutura

Análise do HTML gerado:

- **18 painéis de estado** (`data-panel`), 1 índice de navegação com `aria-label`.
- **13 tabelas**, todas com `<caption>`, `<thead>`, `<th scope="col">` (**42** ocorrências).
- **49** rótulos acessíveis (`aria-label`/`aria-labelledby`).
- Formulários com `<label for>`, `fieldset`/`legend`, `aria-invalid` + `aria-describedby` no estado inválido.
- `role="progressbar"` com valores no scan; `role="status"` para o estado exibido.
- Nenhum nome de arquivo em caixa alta; nenhum U+FFFD; nenhuma informação só por cor.

## 4. Os 18 estados e as correções que cada um demonstra

| # | Estado | Influência | Correção demonstrada |
|---:|---|---|---|
| 1 | Boas-vindas | D2 | Cartão guiado com passos, sem densidade prematura |
| 2 | Seleção de workspace | D2 | Tabela semântica de raízes + política de volume visível |
| 3 | Workspace vazio | D2 | Estado vazio honesto, sem números inventados |
| 4 | Scan em andamento | D1 | Progresso acessível, erros por diretório, cancelar |
| 5 | Resultado do scan | D1 | Tipos por objeto real, KPIs sem pills redundantes |
| 6 | Navegação por diretórios | D1 | Breadcrumb em raiz, nota sobre symlink |
| 7 | Visualização tabular | D1 | **Tabela real** com item, destino, regra, motivo, risco e estado |
| 8 | Editor de regras | D1 + D2 | Formulário rotulado + lista de regras |
| 9 | Regra inválida | D2 | Erro inline com causa e correção |
| 10 | Prévia de reorganização | D1 | Sumário + explicação por item + executor bloqueado |
| 11 | Antes e depois | D3 | Comparação lado a lado, marcada como simulação |
| 12 | Explicação de operação | D1 | Fatores da decisão + identidade + journal |
| 13 | Conflito de nomes | D3 + D1 | **Resultado exato de cada opção** (“logo-final (1).png”) |
| 14 | Operação bloqueada | D2 + D1 | Motivo, política e próximo passo, sem botão de contorno |
| 15 | Histórico experimental | D3 | Trilha só nesta tela + tabela de sessões |
| 16 | Configurações | D2 | Opções bloqueadas explicadas como escopo |
| 17 | Estado de erro | D2 | Causa, o que foi preservado, próximo passo, detalhes copiáveis |
| 18 | Recuperação experimental | D3 + D1 | Evidência observada, decisão explícita, nada apagado |

## 5. Comparação D1–D4 (parecer)

| Critério | D1 | D2 | D3 | **D4** |
|---|---|---|---|---|
| Hierarquia | Forte | Excelente | Boa | **Forte e consistente** |
| Legibilidade | Fraca (texto pequeno) | Excelente | Média (caixa alta) | **Boa** |
| Densidade | Alta | Baixa | Média | **Média-alta adaptativa** |
| Semântica tabular | Sim | Não | Não | **Sim (13 tabelas)** |
| Eficiência em lote | Alta | Baixa | Média | **Alta na tabela; guiada fora dela** |
| Carga cognitiva | Alta | Baixa | Média | **Média, por modo** |
| Identidade autoral | Média | Média | Alta | **Alta (âmbar + modos)** |
| A11y estrutural | Boa | Fraca no tabular | Fraca | **Boa (axe 0 + estrutura)** |

**Crítica honesta de D4:**

- É um protótipo estático: o JS só troca de estado; não há fluxo real, edição persistente, virtualização ou teste com leitor de tela.
- O modo guiado ainda não tem progressão real entre os passos.
- A trilha do inspetor é conteúdo estático; em produção precisa vir do journal.
- 0 violações de axe **não** provam conformidade WCAG.
- Não foi testado no WebKitGTK, com Orca humano ou com usuários.

## 6. Elementos removidos/evitados em relação às direções anteriores

- Pills de status antes do nome (D2) → status uma vez, na coluna própria.
- Caixa alta em nomes de arquivo (D3).
- Trilha permanente mesmo quando irrelevante (D3) → só em histórico/recovery/conflito.
- Coluna “ESTADO” com datas (D1-13).
- Texto abaixo de 12,5 px (D1).
- Estruturas visualmente tabulares sem `<table>` (D2/D3).

## 7. Preview

```bash
python3 -m http.server 4174 --bind 127.0.0.1 --directory docs/governance

# índice comparativo D1–D4:
# http://127.0.0.1:4174/fp-gov-002b/evidence/preview/index.html
# D4 direto:
# http://127.0.0.1:4174/fp-gov-002b/evidence/preview/d4.html
# D1–D3 (evidência preservada):
# http://127.0.0.1:4174/fp-gov-002/evidence/prototypes/preview/d1.html
# http://127.0.0.1:4174/fp-gov-002/evidence/prototypes/preview/d2.html
# http://127.0.0.1:4174/fp-gov-002/evidence/prototypes/preview/d3.html

# encerrar: Ctrl+C
```

A raiz é `docs/governance` para que o índice alcance D1–D3 sem duplicar evidência. As cinco URLs foram verificadas com HTTP 200. Porta 4174 para evitar a 4173 que estava ocupada por outro projeto.
