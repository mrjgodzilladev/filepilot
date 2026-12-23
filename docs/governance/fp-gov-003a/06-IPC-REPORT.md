# 06 — Relatório de IPC e integração desktop

- **Data:** 2026-12-23
- **Contrato:** `apps/desktop/src-tauri/src/lib.rs`, `workspace.rs`,
  `capabilities/default.json`, `tauri.conf.json`.

## 1. Camadas de teste (não são equivalentes)

| Camada | O que prova | O que NÃO prova | Evidência |
|---|---|---|---|
| **1. Funções Rust diretas** | Lógica, validação, limites, estados, concorrência | Serialização Tauri, WebView, permissões reais | `workspace::tests` (22), `fp-core` |
| **2. IPC mockado (frontend)** | Código Svelte + API `invoke` + contrato de argumentos + tratamento de erro/estado | Backend Rust, permissões Tauri, WebKitGTK | `tests/ipc-mock.spec.ts` (3) |
| **3. Playwright no navegador** | Renderização, teclado, axe, modo demo | Qualquer coisa de Tauri | `tests/a11y.spec.ts` (10) |
| **4. Tauri real (WebDriver)** | Processo real, IPC real, backend real, permissões reais | Metas humanas de acessibilidade | Transcrição abaixo |
| **5. WebKitGTK real** | É a WebView usada na camada 4 | Diferenças de leitor de tela/AT-SPI | Mesma execução |

Mock não é runtime. Navegador não é WebKitGTK. Teste automatizado não é teste humano.

## 2. Contrato IPC atual (11 comandos)

Puros: `app_info`, `validate_rule`.
Workspace somente leitura: `list_roots`, `scan_root`, `start_scan`,
`scan_status`, `cancel_scan`, `search_entries`, `storage_inventory`,
`find_duplicates`, `preview_plan`.

Regras:
- nenhum caminho absoluto entra ou sai; raízes são IDs `u64` opacos;
- argumentos de comando em camelCase (`rootId`), DTOs aninhados em snake_case
  (`name_contains`, `dest_dir`);
- `deny_unknown_fields` em todos os DTOs de entrada do workspace;
- `RelPath` rejeita absoluto, `..` e NUL;
- limites: 200k entradas, 500 resultados, 500 nomes de prévia, 2k hashes,
  64 MiB/arquivo, 256 MiB lidos/chamada, 2 varreduras simultâneas.

## 3. Assincronia, progresso e cancelamento

| Requisito | Implementação | Teste |
|---|---|---|
| Varredura sem bloquear a UI | `start_scan` cria thread e retorna `operation_id` | `varredura_assincrona_conclui…` |
| Progresso incremental | Contadores atômicos (`entries`, `errors`, `visited`) consultados por polling | idem |
| Cancelamento cooperativo | `AtomicBool` consultado a cada entrada pelo scanner | `cancelamento_e_isolado…`; scanner `cancelamento_para_cedo` |
| Isolamento entre operações | Uma flag por operação; cache por raiz | `cancelamento_e_isolado…` |
| Limite de concorrência | No máximo 2 varreduras simultâneas | validado ao iniciar |
| Backpressure | Sem fila de eventos; polling de contadores → nenhum crescimento ilimitado | desenho |
| Controle de memória | Limite de entradas e poda de operações | idem |
| Limpeza | Máximo de 32 operações finalizadas; as antigas são podadas; ID podado retorna erro explícito | `scan_status(9999)` |
| Eventos atrasados | Não há evento: consumidor consulta por ID e vê o estado mais recente | desenho |
| Encerramento | Sessão WebDriver encerrada fechou o app; não há join explícito de threads | ver §6 |

**Limite honesto:** a corrida exata “cancelar no último instante” não é testada
de forma determinística; o teste aceita explicitamente as duas terminações e a
semântica de flag é testada isoladamente.

## 4. Execução real (Tauri + WebKitGTK via WebDriver)

Ambiente: sessão Wayland/KDE, `tauri-driver` + `WebKitWebDriver`, app
`target/debug/fp-desktop` (carrega a `devUrl` do Vite em debug),
`FP_WORKSPACE_ROOTS` apontando para uma fixture sintética em `/tmp/opencode`.
Nenhum dado pessoal. A transcrição completa está em
`evidence/tauri-e2e-transcript.log`.

Trechos verificados:

```
[raiz] fp-e2e-root (#1)
[progresso] Varredura #1: done · 7 entrada(s) · 0 erro(s) · 8 visitada(s)
[snapshot] Entradas8 Arquivos5 Pastas3 Links0 Erros0 Truncadonão
[pesquisa] docs/relatorio.md regular 37 B … Links1
[inventario] Arquivos5 Bytes aparentes54 B Bytes únicos54 B Economia por hardlink0 B Extensões3
[duplicatas] 1 grupo(s) · 2 arquivo(s) hasheados · recuperação potencial 3 B (estimativa; nada é apagado).
[previa] ### Prévia do plano **NENHUMA ALTERAÇÃO FOI FEITA.** … | 1 | `Ok` | Move | docs/relatorio.md | organizados/relatorio.md | Low | nenhum conflito detectado |
[erros] (nenhum)
```

O que isso demonstra de ponta a ponta: raiz opaca sem caminho absoluto, scan
assíncrono com progresso, pesquisa, inventário, duplicatas sem exclusão e prévia
de plano read-only, com o backend Rust real e permissões Tauri reais.

O que **não** demonstra: acessibilidade humana (Orca), comportamento em outras
plataformas, nem operações de escrita.

## 5. Por que a UI debug precisa do Vite

O build `cargo build` em debug usa `devUrl` (`http://localhost:1420`); sem o
servidor Vite a WebView mostra “Could not connect”. Isso é configuração de
desenvolvimento, não bug de produto. O bundle de release usa `frontendDist`.

## 6. Riscos e lacunas do IPC

| ID | Risco | Estado |
|---|---|---|
| IPC-01 | `core:default` pode ser mais amplo que o necessário | Aberto (revisar) |
| IPC-02 | Chamadas síncronas (`search`, `duplicates`, `preview`) ainda podem segurar o worker | Aberto |
| IPC-03 | Erros são `String`, não códigos tipados | Backlog |
| IPC-04 | Sem `join` de threads no encerramento; seguro porque o scan não escreve no FS | Aceito/documented |
| IPC-05 | Duas varreduras da mesma raiz podem competir pelo cache (a última vence) | Aceito (snapshots read-only) |
| IPC-06 | WebView/WebKitGTK é superfície externa | Aberto |

## 7. Veredito

A integração desktop foi exercitada de verdade nesta operação e funciona no
Linux. O IPC continua estritamente somente leitura. Riscos IPC-01/02/03/06
permanecem no backlog.
