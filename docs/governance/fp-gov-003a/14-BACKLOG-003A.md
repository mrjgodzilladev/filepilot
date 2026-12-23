# 14 — Backlog residual da FP-GOV-003A

- **Data:** 2026-12-23
- **Tamanho:** S/M/L. **Gate** = o que precisa acontecer antes.

## Resolvidos nesta operação

| Item anterior | Prova |
|---|---|
| P0-7 cobertura medida | 82,12% de linhas no workspace (`08-COVERAGE`) |
| P0-10 medir 200k | 294,2 ms de scan, 374,8 MB de RSS (`09-BENCHMARKS`) |
| P0-8 SBOM/inventário de licenças (parcial) | 497 componentes, 0 sem licença, 0 copyleft forte (`04`, `05`) |
| P0-9 exposição dos caminhos: auditoria e cópias | 22 sanitizados; decisão final ainda é humana (`02`, `03`) |
| P1-1 IPC assíncrono/progresso/cancelamento | `start_scan`/`scan_status`/`cancel_scan` + UI + 3 testes mockados |
| P1-6 testes de UI com IPC mockado | `tests/ipc-mock.spec.ts` |
| Integração desktop real não demonstrada | Fluxo real completo via WebDriver (`06-IPC`) |

## P0 — Bloqueiam M1/executor/publicação

| # | Item | Tam. | Gate |
|---|---|---|---|
| P0-1 | Arquitetura TOCTOU (rivalizar com rename por nome) | L | RR-01 |
| P0-2 | Lease/fencing de claims | M | RR-02 |
| P0-3 | WAL archive/prune + métricas | M | RR-03 |
| P0-4 | Case folding Unicode completo | S/M | RR-04 |
| P0-5 | Teste humano com Orca | M | C1 |
| P0-6 | Teste manual WebKitGTK já feito via WebDriver; falta leitor de tela | S | C1 |
| P0-7 | Cobertura do frontend | S | RR-09 |
| P0-8 | Gerar SBOM/atribuições no release | S | C3 |
| P0-9 | Decisão sobre caminhos pessoais e ZIPs/PNGs | S | RR-15 |
| P0-10 | Confirmar nome/licença | S | C2/C3 |
| P0-11 | Automação de CI executada no remoto | S | RR-16 |

## P1 — Qualidade da leitura

| # | Item | Tam. | Por quê |
|---|---|---|---|
| P1-2 | Histórico somente leitura no IPC | M | P4 da 003 |
| P1-3 | Prévia persistida com ID estável de operação | M | Hoje é efêmera |
| P1-4 | Pré-hash de duplicatas | S | Ganho em árvores grandes |
| P1-5 | Detalhes/erros/cancelamento completos na UI | M | Estados de erro |
| P1-7 | Paginação por cursor | M | 500 linhas fixas |
| P1-8 | Scan/hash paralelos com workers limitados | M | Plano de 100k = 298 ms |
| P1-9 | Motor de regras integrado à prévia | M | Regras não decidem a prévia |
| P1-10 | Pré-computar chaves de ordenação | S | Pesquisa em árvore profunda 65,8 ms |
| P1-11 | Erros de IPC tipados (código + mensagem) | S | Hoje são `String` |
| P1-12 | `join`/shutdown limpo das threads de scan | S | Sem risco atual (sem escrita) |
| P1-13 | Reduzir `core:default` ao mínimo necessário | S | IPC-01 |
| P1-14 | Async também para search/duplicates/preview | M | IPC-02 |

## P2 — Produto e publicação

| # | Item | Tam. | Por quê |
|---|---|---|---|
| P2-1 | Revisar/regenerar PNGs e ZIPs | S | Binários |
| P2-2 | Documentar origem do ícone | S | Licença |
| P2-3 | i18n | M | Alcance |
| P2-4 | Instalador assinado/updater | L | Distribuição |
| P2-5 | Adaptadores Windows/macOS com testes reais | L | Plataforma |
| P2-6 | Bench em disco real, USB e rede | M | tmpfs superestima |
| P2-7 | Teste de energia em VM controlada | M | Crash consistency |
| P2-8 | Lixeira Freedesktop (desenho antes de código) | L | Futuro |

## Fora de escopo (decidido)

Exclusão definitiva, telemetria, indexação em background de dados pessoais,
matching fuzzy como duplicata exata.
