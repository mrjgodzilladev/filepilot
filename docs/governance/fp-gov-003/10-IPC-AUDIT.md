# 10 — Auditoria de IPC

- **Data:** 2026-12-23
- **Escopo:** comandos Tauri registrados, DTOs, validação, caminhos, permissões,
  capacidade de uma WebView comprometida.
- **Arquivos:** `apps/desktop/src-tauri/src/lib.rs`,
  `apps/desktop/src-tauri/src/workspace.rs`,
  `apps/desktop/src-tauri/capabilities/default.json`,
  `apps/desktop/src-tauri/tauri.conf.json`.

## 1. Superfície

| Comando | Entrada | Saída | Efeito |
|---|---|---|---|
| `app_info` | — | nome/versão/fase | Nenhum |
| `validate_rule` | `payload: String` ≤ 1 MiB | `{ok, rules}` | Nenhum (parse/validação) |
| `list_roots` | — | `[{id,label}]` | Nenhum |
| `scan_root` | `rootId: u64`, `rescan: bool` | `SnapshotView` | Nenhum (lê metadados) |
| `search_entries` | `rootId`, `SearchFilters` | `SearchView` | Nenhum (filtra snapshot) |
| `storage_inventory` | `rootId` | `InventoryView` | Nenhum (agrega snapshot) |
| `find_duplicates` | `rootId`, `{max_files,max_file_bytes}` | `DuplicatesView` | Nenhum (lê conteúdo até o teto) |
| `preview_plan` | `rootId`, `{dest_dir,names}` | `PlanPreviewView` | Nenhum (lstat + plano) |

**Nenhum comando de escrita.** Não há `move`, `copy`, `rename`, `delete`,
`create_dir`, `open_for_write`, `shell`, `dialog` ou `http`.

## 2. Permissões e configuração

- `capabilities/default.json`: `permissions: ["core:default"]`, janela `main`.
- Sem plugins de filesystem, shell, diálogo, HTTP ou processo.
- `tauri.conf.json`: CSP
  `default-src 'self'; style-src 'self' 'unsafe-inline'; img-src 'self' data:; connect-src ipc: http://ipc.localhost`.
  Não há `script-src 'unsafe-inline'` nem origem de rede.
- `bundle.active = false` (nenhum binário/instalador distribuído).

Observação: `style-src 'unsafe-inline'` é uma concessão para estilos gerados pelo
Svelte. Não amplia execução de script.

## 3. Política de caminhos

- Entrada: apenas `RelPath` (rejeita absoluto, `..`, NUL) e IDs `u64` de raízes já abertas.
- Saída: `RelPath` (relativo por construção) e `label` = **basename** da raiz.
- Erros: mensagens de `FsError`/`io::Error` não carregam caminho absoluto; as
  rejeições de raiz na inicialização vão para `stderr`, nunca para o IPC.
- `error_samples` do snapshot contém apenas o texto do erro, sem o caminho.

Não foi encontrado nenhum caminho absoluto em entrada ou saída de comando.

## 4. Validação de payload

- `RelPath` no desserializador (campos `dest_dir`, `names`, filtros).
- `deny_unknown_fields` em `SearchFilters`, `DuplicateRequest`,
  `PlanPreviewRequest` e nos DTOs de `fp-core`.
- `validate_rule`: 1 MiB, JSON tipado, `RuleSet::validate` (IDs duplicados,
  destino absoluto/traversal rejeitados).
- Workspace: nome ≤ 1 KiB; ≤ 64 extensões de ≤ 64 bytes; ≤ 8 tipos;
  `min_size ≤ max_size`; datas coerentes; ≤ 500 nomes na prévia; números de
  duplicatas limitados por `clamp`; nomes da prévia precisam existir no snapshot.
- Tetos: 200k entradas de scan, 500 resultados, 2k hashes, 64 MiB/arquivo e
  256 MiB lidos por chamada de duplicatas.

## 5. O que uma WebView comprometida consegue

Dentro das raízes já autorizadas:
- listar nomes e metadados (tamanho, mtime, tipo, nlink);
- pedir hash de conteúdo de arquivos regulares (até os tetos) e inferir igualdade;
- gerar prévias de plano (só leitura);
- consumir CPU/IO dentro dos tetos (DoS local);
- inferir o basename das raízes.

Fora das raízes: nada, pelos caminhos de código auditados.
Escrever/mover/apagar: nada, porque não existe comando.

## 6. Achados

| ID | Severidade | Achado | Recomendação |
|---|---|---|---|
| F-IPC-01 | Baixa | `core:default` é um conjunto amplo de permissões core; nem todas podem ser necessárias | Revisar em M1 e reduzir ao mínimo real |
| F-IPC-02 | Baixa/Média | Comandos síncronos podem segurar o mutex por varredura/hash longos (DoS local pelo próprio WebView) | Async + cancelamento + orçamento por janela no backlog |
| F-IPC-03 | Baixa | `label` expõe o basename do diretório autorizado | Necessário para usabilidade; não é caminho completo |
| F-IPC-04 | Informativa | Não há diálogo nativo de seleção de pasta | Decisão de segurança: raízes vêm do operador |
| F-IPC-05 | Baixa | `error_samples` expõem detalhes de erro dentro da raiz | Aceito; revisar se detalhes virarem caminho |
| F-IPC-06 | Média (externo) | WebView/WebKitGTK é superfície de terceiros e não é atualizada por este projeto | Manter deps atualizadas e permissões mínimas |

Nenhum achado crítico ou de escape de raiz foi encontrado no IPC.

## 7. Veredito

**PASS para o modo somente leitura**, com F-IPC-02 e F-IPC-06 no backlog.
Não há evidência que sustente adicionar comandos de escrita: a avaliação de
TOCTOU/claims/WAL continua aberta.
