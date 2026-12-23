# 13 — Backlog priorizado

- **Data:** 2026-12-23
- **Tamanho:** S (horas) · M (dias) · L (semanas ou mais).
- **Gate:** o que precisa acontecer antes de começar.

## P0 — Bloqueiam o executor ou a publicação

| # | Item | Tamanho | Gate | Por que |
|---|---|---|---|---|
| P0-1 | Pesquisa de arquitetura TOCTOU: operações por descritor, variantes de rename, aceitação formal da janela | L | RR-01 | Nenhum executor honesto sem isso |
| P0-2 | Lease/heartbeat de claim com fencing token | M | RR-02 | Worker morto não pode prender operação |
| P0-3 | Política de WAL: archive/prune, métricas e teto | M | RR-03 | Retenção indefinida é risco de disco |
| P0-4 | Case folding completo (tabela Unicode) ou restringir a FS case-sensitive validado | S/M | RR-04 | Colisão silenciosa em FS case-insensitive |
| P0-5 | Teste humano com Orca e participante consentido | M | C1/RR-05 | Nenhum teste automatizado substitui |
| P0-6 | Teste manual no app Tauri/WebKitGTK | S | RR-06 | Chromium é proxy |
| P0-7 | Medir cobertura (`cargo-llvm-cov`) e definir meta | S | RR-09 | Sem cobertura não há M1 pleno |
| P0-8 | Inventário de licenças de dependências + SBOM | S | RR-10/RR-14 | Publicação e distribuição |
| P0-9 | Decidir exposição dos caminhos pessoais nas evidências | S | RR-15 | Privacidade antes do Git |
| P0-10 | Medir 200k entradas ou reduzir o teto do IPC | S | RR-13 | Memória projetada ~380 MB |
| P0-11 | Confirmar nome público e licença | S (humano) | C2/C3 | Identidade e distribuição |

## P1 — Qualidade do produto somente leitura

| # | Item | Tamanho | Por que |
|---|---|---|---|
| P1-1 | IPC assíncrono com progresso, cancelamento e orçamento por janela | M | F-IPC-02; responsividade |
| P1-2 | Histórico somente leitura no IPC (sessões/estados do journal) | M | P4 pede histórico experimental |
| P1-3 | Prévia persistida com identidade estável de operação no workspace | M | Hoje a prévia é efêmera |
| P1-4 | Pré-hash (primeiros/últimos blocos) antes do hash completo | S | Czkawka mostra o ganho |
| P1-5 | Detalhes do arquivo e estados de erro/cancelamento na UI | M | P4 |
| P1-6 | Testes de UI com IPC mockado (além do modo navegador) | M | Playwright não cobre o caminho real |
| P1-7 | Paginação por cursor na pesquisa | M | Hoje 500 linhas fixas |
| P1-8 | Scan/hash paralelos com workers limitados | M | 100k leva 150 ms; plano 298 ms |
| P1-9 | Integrar o motor de regras à prévia (com explicação por regra) | M | Regras existem, mas não decidem a prévia |
| P1-10 | Desenho de exclusão via lixeira Freedesktop (sem implementar) | L | Só depois do executor e da governança |

## P2 — Produto e publicação

| # | Item | Tamanho | Por que |
|---|---|---|---|
| P2-1 | Remover `apps/desktop/dist/` do versionamento | S | Artefato de build |
| P2-2 | Executar CI no remoto pela primeira vez | S | Workflow preparado, não verificado |
| P2-3 | i18n (pt/en) | M | Alcance |
| P2-4 | Instalador assinado e atualização | L | Distribuição |
| P2-5 | Adaptadores Windows/macOS com testes reais | L | Só com plataforma disponível |
| P2-6 | Benchmark em disco real, USB e rede | M | tmpfs superestima |
| P2-7 | Teste de energia/crash em VM controlada | M | RR-18 |

## Fora do backlog (decidido não fazer)

- Exclusão definitiva por `unlink` no produto.
- Telemetria.
- Indexação em background de diretórios pessoais.
- Matching fuzzy como “duplicata exata”.
