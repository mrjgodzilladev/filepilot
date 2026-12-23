# 15 — Backlog residual da FP-GOV-003B

- **Data:** 2026-12-23

## Resolvidos nesta operação

| Item | Evidência |
|---|---|
| Capabilities amplas (`core:default`) | `permissions: []` + E2E real |
| Erros IPC como `String` | `IpcError` tipado |
| Case folding heurístico | Tabela Unicode 16 + testes |
| Cobertura de frontend não medida | 93,91% de bytes JS (CDP) |
| Benchmarks só em tmpfs | btrfs físico 1k–100k |
| Origem do ícone desconhecida | Ícone original + original preservado |
| Avisos de atribuição ausentes | `THIRD_PARTY_NOTICES.md` |
| Backup dependente de `/tmp` | Cópia durável verificada |
| E2E real sem cancelamento/erros/encerramento | Fluxo de 10 passos |

## P0 — Publicação

| # | Item | Tam. | Bloqueio |
|---|---|---|---|
| P0-1 | Proprietário escolher snapshot sanitizado × histórico atual e identidade de commit | S | H-1/H-2 |
| P0-2 | C2: nome público (ou codinome autorizado) | S | Humano |
| P0-3 | C3: licença | S | Humano |
| P0-4 | Revisar/aceitar/excluir 100 PNG e 2 ZIP | M | Binários |
| P0-5 | Coletar textos de licença e copyright por pacote distribuído | M | Só para binário |
| P0-6 | Criar remoto privado e rodar CI | S | Autorização |
| P0-7 | Definir meta de cobertura | S | Humano |

## P1 — Produto de leitura

| # | Item | Tam. | Por quê |
|---|---|---|---|
| P1-1 | `search`/`duplicates`/`preview` assíncronos | M | Ainda seguram worker |
| P1-2 | Timeout por comando IPC | S | Falta |
| P1-3 | `join`/shutdown limpo das threads | S | Sem risco atual (sem escrita) |
| P1-4 | Pré-computar chaves de ordenação | S | Pesquisa profunda 65,8 ms |
| P1-5 | 200k em disco físico | M | Só tmpfs medido |
| P1-6 | Cobertura de branches/JS por fonte | M | Limitação de ferramenta |
| P1-7 | Teste humano Orca/AT-SPI | M | C1 |
| P1-8 | Histórico somente leitura no IPC | M | P4 da 003 |
| P1-9 | Seletor nativo de pasta no backend | M | UX; sem caminho vindo da WebView |
| P1-10 | Metadados EXIF dos PNGs | S | Exposição |

## P2

`i18n` além de README, instalador assinado, updater, adaptadores Windows/macOS,
lixeira Freedesktop, paralelismo de scan/hash.

## Executor

Bloqueios E-1..E-8 em `06-FP-EXEC-001`. Nada aqui promove o executor.
