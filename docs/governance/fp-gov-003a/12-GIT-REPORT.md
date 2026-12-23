# 12 — Relatório Git

- **Data:** 2026-12-23
- **Repositório:** inicializado nesta operação em `main`
- **Remoto:** nenhum configurado

## 1. Verificação prévia

- `git rev-parse --show-toplevel` antes da inicialização: “não é um repositório
  git” até o ponto de montagem `/` — a raiz não estava dentro de outro repo.
- Raiz correta confirmada por `pwd`.
- Baseline recuperável criada **fora** da árvore antes do `git init`:
  `/tmp/opencode/filepilot-baseline-003a.tar.gz`
  (SHA-256 `7c753d36…`, 564 entradas de tar = 455 arquivos + diretórios;
  exclui `target/`, `node_modules/`, `dist/`, `test-results/`).
  É armazenamento privado, não versionado.

## 2. Identidade

`git config` global herdado, **sem configuração fictícia**:

```
user.name  = mrjgodzilla
user.email = (e-mail pessoal do proprietário, omitido neste relatório)
```

O e-mail aparece nos metadados dos commits. Se o repositório for publicado, o
proprietário deve decidir antes se troca por um endereço noreply do GitHub. Não
foi alterado por esta operação.

## 3. Política de exclusão

- `.gitignore` versionado: builds, caches, journals, segredos, testes temporários.
- `.git/info/exclude` **local, não versionado**: 130 caminhos classificados como
  não públicos na auditoria de exposição (22 textos com caminho local, 6
  bytecodes, 102 binários em revisão: 100 PNG + 2 ZIP).
- `.gitignore` não é suficiente para arquivos já rastreados; por isso os
  originais privados nunca entram no índice.

## 4. Commits

| SHA | Mensagem | Escopo |
|---|---|---|
| `7ac5ccd` | `chore: import FilePilot read-only workspace and evidence` | 298 arquivos: código, testes, docs históricos, fundação |
| `4063e69` | `docs(governance): add FP-GOV-003A evidence, SBOM and publication plan` | Documentos e evidências da 003A (sanitizados) |
| `1d0cd08` | `ci: add type check, Python PoC and SBOM reproducibility checks` | Workflow de CI |
| `619b0d0` | `docs(governance): seal FP-GOV-003A manifests and final reports` | Relatórios finais e manifestos |

- Datas de autoria reais (não retroativas), com a identidade real.
- Nenhum histórico anterior foi simulado ou reescrito.
- Sem force push (nem remoto existe).
- Um commit posterior corrige este relatório e re-sela os manifestos; por
  construção o SHA dele não aparece nesta tabela.

## 5. Auditoria do índice

| Verificação | Resultado |
|---|---|
| Arquivos rastreados | 358 no fechamento (343 após os dois primeiros commits) |
| Arquivos não públicos rastreados | **0** |
| `.pyc`/`.zip`/`.png` rastreados | **0** |
| `target/`/`node_modules/`/`dist/` rastreados | **0** |
| `git status` | limpo no fechamento do commit |
| Parent repo | nenhum |

Verificação feita cruzando `git diff --cached --name-only` com a classificação
de exposição antes do commit.

## 6. O que não foi feito

- Nenhum remoto criado ou configurado.
- Nenhum push.
- Nenhuma tag ou release.
- Nenhuma reescrita de histórico.
- Nenhuma alteração de visibilidade.
