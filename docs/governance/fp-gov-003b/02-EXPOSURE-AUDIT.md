# 02 — Auditoria final de exposição (FP-GOV-003B)

- **Data:** 2026-12-23
- **Escopo:** 358 arquivos rastreados no início + todo o histórico Git
  (5 commits) + binários presentes na árvore.
- **Regra:** não reescrever histórico automaticamente; propor snapshot
  sanitizado separado.

## 1. Método

1. `git ls-files` para o índice inicial.
2. `git grep` no HEAD e em **todas as revisões** (`git rev-list --all`) para o
   caminho local, o e-mail pessoal e padrões de segredo.
3. `file` em cada arquivo rastreado para detectar binários.
4. Conferência de bytecode rastreado.
5. Revisão das cópias sanitizadas (resíduo de `/home/`).
6. Metadados de commit (`git log --format='%an <%ae>'`).

## 2. Achados

| ID | Achado | Onde | Severidade | Ação |
|---|---|---|---|---|
| H-1 | Log de `cargo-audit` rastreado contendo o caminho local | HEAD e commits `619b0d0`/`bfd9953` | Média (privacidade) | Removido do **índice** nesta operação; arquivo preservado em disco; cópia sanitizada já rastreada; histórico não reescrito |
| H-2 | E-mail pessoal do proprietário na autoria dos 5 commits | Metadados de commit | Média (privacidade) | Não reescrever; recomendar identidade noreply no snapshot público |
| H-3 | Hostname da máquina em `results.json` do PoC da phase-zero | Arquivo rastreado e selado (002A) | Baixa | Original intocado; cópia sanitizada em `sanitized/`; decidir no snapshot |
| H-4 | 100 PNG + 2 ZIP | Não rastreados | Revisão | Fora do candidato público até revisão individual |
| H-5 | 6 bytecodes `.pyc` com caminho local | Não rastreados | Baixa | Confirmado: 0 no índice |
| H-6 | Credenciais, tokens, chaves | Nenhum achado por padrão | — | Revisão manual continua recomendada |
| H-7 | Resíduo `/home/` nas cópias sanitizadas | Apenas placeholders `/home/<usuario>` | Nenhuma | Intencional |

## 3. Verificação do histórico

- `git grep` do caminho local em todas as revisões: **2 ocorrências**, ambas do
  mesmo arquivo (H-1) em `619b0d0` e `bfd9953`.
- Nenhum outro blob do histórico contém o caminho local.
- E-mail pessoal aparece em **todos os 5 commits** (autoria), por herança da
  configuração global real do Git.
- Nenhum `force push` ou reescrita foi feito; a história é a real.

## 4. Estado do HEAD após a remoção

Com o commit de remoção do H-1, o índice não contém mais nenhum arquivo com o
caminho local. A árvore de trabalho ainda contém os originais privados
intencionalmente preservados (fora do índice por `.git/info/exclude`).

## 5. Por que um snapshot sanitizado

Não é possível remover H-1 do histórico nem trocar o e-mail de autoria sem
reescrever os 5 commits, o que a operação proíbe. A solução recomendada é um
**novo snapshot** (árvore sanitizada, um commit inicial, identidade escolhida
pelo proprietário), publicado em vez do histórico atual. O histórico atual
continua preservado localmente.

## 6. Classificação do candidato público

| Classe | Itens |
|---|---|
| PUBLIC SAFE | Código, testes, docs sem dados locais, SBOM, avisos, benchmarks, relatórios |
| PUBLIC AFTER SANITIZATION | H-1 (log), H-3 (hostname); cópias prontas |
| PRIVATE ONLY | 6 bytecodes; originais privados |
| REVIEW REQUIRED | 100 PNG, 2 ZIP |

## 7. Conclusão

**Nenhum segredo** foi encontrado. Há **dados pessoais em metadados de commit**
e **um caminho local no histórico**, que um snapshot sanitizado resolve sem
reescrever o passado. A decisão de identidade e de aceitar/omitir os binários é
humana. Nada foi publicado.
