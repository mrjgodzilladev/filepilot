# 07 — Resultados de testes (FP-GOV-003A)

- **Data:** 2026-12-23
- **Ambiente:** CachyOS, kernel 7.3.7-2-cachyos, Ryzen 7 5700G, 30 GiB,
  Rust 1.100.1, Node 26.13.1.
- **Logs:** `evidence/logs/` (gerados no fechamento).

## 1. Resumo

| Suíte | Início da 003A | Final | Executados nesta operação |
|---|---:|---:|---|
| Rust | 172 | **176** | Todos (172 herdados + 4 novos) |
| Python PoC | 35 | **35** | Sim (reexecutado) |
| Playwright | 10 | **13** | Todos (10 herdados + 3 novos) |
| Tauri E2E real | não existia | **1 fluxo conduzido** | Sim (WebDriver real) |
| Clippy `-D warnings` | limpo | **limpo** | Sim |
| Rustfmt | limpo | **limpo** | Sim |
| Cargo audit | 0 | **0** | Sim |
| npm audit | 0 | **0** | Sim |

Não trate os 172 herdados como “novos”: eles foram **reexecutados**, e o total
inclui 4 testes novos.

## 2. Distribuição final dos 176 testes Rust

| Pacote | Testes | Novos na 003A |
|---|---:|---:|
| fp-domain | 21 | 0 |
| fp-fs | 4 | 0 |
| fp-journal | 28 | 0 |
| fp-core | 63 | **1** (`pesquisa_normaliza_nfc_mas_nao_altera_o_caminho`) |
| fp-poc-rs | 38 | 0 |
| fp-desktop | 22 | **3** (async, isolamento de cancelamento, corrida de cancelamento) |
| fp-sys | 0 | 0 |
| **Total** | **176** | **4** |

## 3. Playwright: 13

10 herdados (acessibilidade, teclado, diálogo, virtualização, contraste,
movimento, foco, overflow em 320 px) + 3 novos de **IPC mockado**:

1. raiz, progresso e resultado da varredura assíncrona, com axe sem violações
   sérias/críticas no estado populado;
2. contrato de argumentos (`rootId` numérico; `filters.name_contains` em
   snake_case; rejeição de camelCase aninhado) e exibição de caminho não-UTF8;
3. erro de IPC vira `role="alert"` acessível.

## 4. Integração real

Fluxo completo em Tauri/WebKitGTK real via `tauri-driver` + `WebKitWebDriver`
(ver `06-IPC-REPORT` §4 e `evidence/tauri-e2e-transcript.log`):

- raiz opaca `fp-e2e-root (#1)`;
- scan assíncrono `done` com progresso;
- pesquisa real de `docs/relatorio.md`;
- inventário de 5 arquivos / 54 B;
- 1 grupo de duplicatas, 2 arquivos hasheados, nada apagado;
- prévia de plano `Ok` explicada, nenhuma alteração.

## 5. O que não foi testado

- Teste humano com leitor de tela (Orca) e participante.
- Windows, macOS, X11 real, NFS/SMB/USB.
- Queda de energia ou disco com falha física.
- Cancelamento determinístico na corrida de fronteira.
- Cobertura do frontend JavaScript (só Rust foi medido).

## 6. Falhas observadas e corrigidas durante a operação

| Falha | Correção |
|---|---|
| `ScanOperation::view` usado com `Option<&Arc<…>>` | Closure `|op| op.view()` |
| Sessão WebDriver apontava para Vite ausente | Servidor Vite iniciado antes da sessão |
| Script E2E final chamou `text()` sobre texto | Fluxo consolidado corrigido e rerodado |
| Seletor `table` pegou a tabela demo | Seletor `.workspace table` |
| Campo de pesquisa acumulou texto entre execuções | `clear` antes de digitar |
| Benchmark `deep` truncava em 64 níveis | `max_depth: 300` no bench; entradas passaram de 3.265 para 10.200 |
| `hardlinks`/`mixed` com diretório e placeholder ausentes | `create_dir_all` e argumento do `format!` |

Nenhuma falha foi escondida.
