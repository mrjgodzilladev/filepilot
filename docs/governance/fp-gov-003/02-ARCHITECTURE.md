# 02 — Arquitetura da FP-GOV-003

Documento da operação. A visão pública está em `docs/ARCHITECTURE.md`; aqui
ficam as decisões e o contrato exato desta rodada.

## 1. Delta arquitetural

```
fp-core
  ├── scanner.rs     + ScanSignal/ScanProgress/scan_root_controlled/cancelled/max_errors
  ├── query.rs       NOVO  filtros, ordenação, agrupamento, inventário, hardlinks, grandes
  ├── duplicates.rs  NOVO  candidatos por tamanho → confirmação por hash (trait) com limites
  └── report.rs      NOVO  resumo do plano, estimativa de espaço, prévia Markdown

fp-desktop (Tauri)
  └── workspace.rs   NOVO  RootRegistry opaco + snapshot em cache + comandos read-only
        ├── list_roots
        ├── scan_root(root_id, rescan)
        ├── search_entries(root_id, filters)
        ├── storage_inventory(root_id)
        ├── find_duplicates(root_id, request)
        └── preview_plan(root_id, request)
```

Nenhum crate novo de dependência externa. `fp-desktop` passou a depender de
`fp-core` e `fp-fs` (ambos já no workspace).

## 2. Fronteiras e confiança

- **WebView → IPC:** todo payload é dado não confiável. `SearchFilters` tem
  `deny_unknown_fields`; `RelPath` rejeita absoluto, `..`, NUL; limites de
  campos são validados antes de qualquer I/O.
- **IPC → backend:** raízes só entram por inicialização do processo
  (`--root`, `FP_WORKSPACE_ROOTS`). O frontend não escolhe caminho.
- **Backend → FS:** toda operação usa `RootHandle` (descritor) e `RelPath`.
- **FS:** hostil/concorrente. Snapshots são observações; o plano revalida com
  `lstat`; o executor experimental revalida antes de efeitos.

## 3. Contrato IPC (somente leitura)

| Comando | Argumentos | Retorno | Limites |
|---|---|---|---|
| `list_roots` | — | `[{id, label}]` | `label` é basename, nunca caminho |
| `scan_root` | `rootId: u64`, `rescan: bool` | `SnapshotView` | 200.000 entradas; 1.000 erros; cache por raiz |
| `search_entries` | `rootId`, `filters: SearchFilters` | `SearchView` | 500 linhas; filtros ≤ 64 extensões, nome ≤ 1 KiB |
| `storage_inventory` | `rootId` | `InventoryView` | sobre o snapshot |
| `find_duplicates` | `rootId`, `request {max_files,max_file_bytes}` | `DuplicatesView` | ≤ 2.000 hashes; ≤ 64 MiB/arquivo; ≤ 256 MiB lidos por chamada |
| `preview_plan` | `rootId`, `request {dest_dir,names[]}` | `PlanPreviewView` | ≤ 500 nomes; nomes precisam pertencer ao snapshot |

Observação de interoperabilidade: nomes de argumentos de comando são
convertidos de camelCase pelo Tauri (`rootId` → `root_id`), mas os campos
**dentro** dos DTOs aninhados seguem serde em snake_case
(`name_contains`, `dest_dir`, `max_files`).

Nenhum comando cria, escreve, renomeia, move ou apaga. Não há plugin de
filesystem, shell, diálogo, HTTP ou processo.

## 4. Decisões e justificativa

| ID | Decisão | Motivo | Consequência |
|---|---|---|---|
| D-003-01 | Raízes vêm do operador na inicialização, com IDs 1..N | Fecha a fronteira “frontend nunca escolhe caminho” | Sem diálogo nativo; trocar raiz exige reabrir o app |
| D-003-02 | Cache de snapshot por raiz, mutex único | Evita re-scan de 100k a cada consulta e serializa uso de recursos | Snapshot pode ficar obsoleto; `scanned_at` é exposto e `rescan` existe |
| D-003-03 | Duplicatas em estágios, com hasher injetável | Testável sem I/O e extensível a pré-hash | Só grupos exatos após hash completo; hardlinks colapsados |
| D-003-04 | Nunca excluir automaticamente | Regra do proprietário e da pesquisa | Relatório é informativo; nenhum caminho de código apaga |
| D-003-05 | Sem exclusões silenciosas no scan do workspace | Inventário incompleto engana | Varre `.git`/`node_modules`; teto e truncamento explícitos |
| D-003-06 | Limites como constantes do backend | WebView não deve escolher consumo | Configuração futura exige revisão |
| D-003-07 | Não-UTF8 preservado por `RelPath` | Evitar perda por U+FFFD | UI exibe hex quando necessário |
| D-003-08 | Prévia de plano só para nomes do snapshot | Impede sondar nomes arbitrários via IPC | Requer scan antes; rejeições são listadas |

## 5. Concorrência e recursos

- Scan sequencial por diretório, sem recursão ilimitada (pilha de fds), com
  `O_NOFOLLOW` na descida e cancelamento cooperativo.
- IPC serializado pelo mutex do cache; hash roda sob o mesmo guard para
  manter o snapshot estável durante a leitura. Um cliente pode ocupar a
  chamada até os limites — é um risco de disponibilidade aceito e documentado.
- Memória medida: 30 MB (10k), 190 MB (100k). Teto de 200k entradas ≈ 380 MB
  projetados (não medidos).

## 6. Invariantes de arquitetura

1. Nenhum caminho absoluto cruza o IPC (entrada ou saída).
2. Nenhum efeito de escrita no produto.
3. Hash/identidade por descritor, com conferência de identidade.
4. Plano puro; prévia não executa.
5. Duplicata não é ordem de exclusão.
6. Limite atingido é reportado.
7. Snapshot é observação datada; efeito exige revalidação.

## 7. O que a arquitetura ainda não resolve

TOCTOU residual, lease de claims, archive/prune de WAL, case folding completo,
paralelismo de scan/hash, progresso incremental por eventos no IPC, preview de
conteúdo, plataformas não-Linux. Ver `13-BACKLOG.md`.
