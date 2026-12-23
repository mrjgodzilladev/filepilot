# Modelo de domínio

- **Data:** 2026-12-22
- **Status:** proposta inicial (sujeita a ADR)
- **Linguagem de implementação:** ainda não decidida; o modelo é independente de linguagem.

---

## 1. Visão geral

```
Workspace ──< AuthorizedRoot ──< FileEntry >── ScanSession
    │                │
    │                └──< ExclusionPattern
    ├──< RuleSet ──< Rule ──< Condition
    │                    └──< Action
    ├──< Plan ──< PlanItem ──< Conflict
    │                │
    │                └──< Operation ──< JournalEvent
    │                        │
    │                        └──< RecoveryRecord
    └──< DuplicateGroup >── FileEntry
Settings / ShortcutMap / Locale / A11yPreferences ── Workspace
```

- **Configuração** (workspace, regras, preferências) e **journal** (planos, operações, eventos) ficam em bancos SQLite **separados**: uma corrupção no journal não deve inutilizar as regras, e vice-versa.
- O journal fica em diretório local do app, nunca dentro de pasta sincronizada (WAL exige memória compartilhada no mesmo host, doc SQLite).

## 2. Entidades

### Workspace
Conjunto nomeado de raízes autorizadas + exclusões + regras + preferências.
`id, nome, criado_em, atualizado_em`.

### AuthorizedRoot
`id, workspace_id, path_canonico, volume_id(dev), fs_type, removível(bool), modo(leitura/escrita), criado_em, último_acesso`.
Invariante: `path_canonico` é absoluto, resolvido no momento da autorização, sem `..`; a raiz é aberta por descritor e nunca re-resolvida por string solta.

### ExclusionPattern
`id, root_id, padrão, tipo(glob/regex), motivo`.
Padrões default: `.git`, `node_modules`, `target`, `dist`, `__pycache__`, lixeira do sistema, `.Trash-*`.

### FileEntry
`id, root_id, rel_path, name, type(regular/dir/symlink/fifo/socket/device/other), size, mtime_ns, ctime_ns, dev, ino, nlink, mode, content_hash(nullable), scan_id`.
- `rel_path` é relativo à raiz; nunca absoluto.
- `content_hash` é calculado sob demanda (duplicatas / verificação).

### ScanSession
`id, workspace_id, root_ids, iniciado_em, finalizado_em, contagem, erros(json), cancelado(bool)`.
Somente leitura.

### RuleSet / Rule / Condition / Action
- `RuleSet: id, nome, versao, criado_em`.
- `Rule: id, ruleset_id, nome, habilitada, prioridade(int), descricao`.
- `Condition: id, rule_id, tipo(nome|extensao|tamanho|idade|tipo_real|hash|duplicata|download_incompleto|conteudo), operador, valor(json)`.
- `Action: id, rule_id, tipo(move|copy|rename), destino_template, politica_conflito(skip|keep_both)`.
- Regra é **dado serializável**; nenhuma condição ou ação executa código.

### Plan / PlanItem / Conflict
- `Plan: id, workspace_id, ruleset_version, scan_id, fingerprint, criado_em, resumo(json), status(draft|reviewed|executing|done|abandoned)`.
- `PlanItem: id, plan_id, file_id, rule_id, decisao(ok|conflito|invalido|ciclo|duplicata|ignorado), destino_root_id, destino_rel, motivos(json), risco(baixo|medio|alto), selecionado(bool)`.
- `Conflict: id, plan_item_id, tipo(dest_exists|dest_collision_norm|dest_collision_case|dup_src|dup_dst), identidade_destino(json), resolucao(skip|keep_both|outro_destino|pendente), decidido_por, decidido_em`.

### Operation
`id, plan_item_id, kind(move|copy|rename|undo), src_root_id, src_rel, dst_root_id, dst_rel, src_ident_esperada(json), dst_ident_resultante(json), state, worker, erro, criado_em, atualizado_em`.
- Toda operação executada deriva de um PlanItem revisado.
- `undo` referencia a operação original (`undo_of`).

### JournalEvent
`id, operation_id, state, at, detail(json)`.
Append-only; nunca se atualiza um evento; o estado atual da operação é derivado/materializado, mas o histórico de eventos é imutável.

### RecoveryRecord
`id, operation_id, observado_src(json), observado_dst(json), decisão, justificativa, at, operador`.
Toda reconciliação deixa evidência do que foi observado.

### DuplicateGroup
`id, content_hash, size, membros(json file_ids), inode_groups(json), recomendado_manter(file_id), criado_em`.
- Membros com o mesmo `(dev, ino)` são **uma réplica**, não duplicatas independentes.

## 3. Objetos de valor

| Objeto | Campos | Regra |
|---|---|---|
| `FileIdentity` | dev, ino, size, mtime_ns, ctime_ns, mode, nlink | Compara objeto, não nome. |
| `ContentHash` | algoritmo, valor, size | Compara conteúdo; nunca substitui identidade de objeto. |
| `PathRef` | root_id, rel_path, normalizado | Nunca guarda caminho absoluto arbitrário. |
| `VolumeRef` | dev, mount_point, fs_type, removable, online | Detecta troca de volume/desconexão. |
| `PlanFingerprint` | hash do plano + identidades | Revalidação imediatamente antes de executar. |
| `RiskLevel` | baixo, médio, alto | Guia a UI e o default de seleção. |

## 4. Máquina de estados da operação

```
PLANNED → CLAIMED → PREPARED → [TEMP_READY] → PUBLISHED → SRC_REMOVED → COMMITTED
   │         │          │            │             │            │
   │         │          ├────────────┴─────────────┴────────────┴→ FAILED
   │         │          └────────────────────────────────────────→ ABORTED
   ├─────────┴───────────────────────────────────────────────────→ CANCELLED
   │                                                             
   └── (reconciliação) → AMBIGUOUS_BOTH_EXIST | AMBIGUOUS_DST_MISMATCH | AMBIGUOUS_MISSING_BOTH
```

Transições permitidas (resumo):

| De | Para | Condição |
|---|---|---|
| PLANNED | CLAIMED | Um único worker reivindica via transação. |
| CLAIMED | PREPARED | Revalidação de origem e ausência de destino OK. |
| PREPARED | TEMP_READY | Cópia temporária completa, fsync e hash conferem (só entre FS). |
| TEMP_READY | PUBLISHED | `RENAME_NOREPLACE` do temporário para o nome final. |
| PREPARED/PUBLISHED | COMMITTED | Mesmo FS: rename atômico; entre FS: só após remover origem. |
| PUBLISHED | SRC_REMOVED | Origem removida após journal durável. |
| PUBLISHED | AMBIGUOUS_BOTH_EXIST | Origem não pôde ser removida. |
| qualquer não terminal | FAILED | Erro real, com motivo. |
| qualquer não terminal | ABORTED | Nada foi publicado; origem intacta. |
| AMBIGUOUS_* | (resolvido por humano) | Nunca automático. |

**Proibido:** COMMITTED sem destino verificado; remover origem antes de PUBLISHED durável; AMBIGUOUS → apagar automaticamente; FAILED apresentado como sucesso.

## 5. Invariantes de domínio

| ID | Invariante |
|---|---|
| I-01 | Toda operação referencia uma raiz autorizada e um caminho relativo válido. |
| I-02 | Nenhuma resolução de caminho atravessa `..`, symlink não autorizado, ou sai da raiz. |
| I-03 | Nenhuma operação sobrescreve nome existente. |
| I-04 | A prévia não cria, move, renomeia, trunca nem altera conteúdo. |
| I-05 | O plano é revalidado por identidade imediatamente antes de cada operação. |
| I-06 | O journal registra intenção antes de efeitos irreversíveis. |
| I-07 | Nenhuma remoção de origem antes de publicação durável e verificada. |
| I-08 | Mesmo `(dev, ino)` = uma réplica; mesmo hash = mesmo conteúdo; nome não é identidade. |
| I-09 | Desfazer é nova operação, validada, nunca rename cego. |
| I-10 | Desfazer só é oferecido se o destino confere e a origem está ausente. |
| I-11 | Estados finais representam a realidade observada, inclusive falha e ambiguidade. |
| I-12 | Operações destrutivas não existem no MVP. |
| I-13 | Um item é executado no máximo uma vez, mesmo com múltiplos workers. |
| I-14 | Falha de um item não altera o estado dos demais. |
| I-15 | Configuração e journal são independentes e ambos locais. |

## 6. Esquema proposto do journal (SQLite)

```sql
PRAGMA journal_mode=WAL;
PRAGMA synchronous=FULL;
PRAGMA foreign_keys=ON;

CREATE TABLE operations (
  id INTEGER PRIMARY KEY,
  plan_item_id INTEGER NOT NULL,
  undo_of INTEGER REFERENCES operations(id),
  kind TEXT NOT NULL CHECK (kind IN ('move','copy','rename','undo')),
  src_root_id INTEGER NOT NULL, src_rel TEXT NOT NULL,
  dst_root_id INTEGER NOT NULL, dst_rel TEXT NOT NULL,
  src_ident TEXT NOT NULL,          -- JSON
  dst_ident TEXT,                  -- JSON, pós-operação
  state TEXT NOT NULL,
  worker TEXT,
  error TEXT,
  created_at INTEGER NOT NULL,
  updated_at INTEGER NOT NULL
);
CREATE TABLE journal_events (
  id INTEGER PRIMARY KEY,
  operation_id INTEGER NOT NULL REFERENCES operations(id),
  state TEXT NOT NULL,
  at INTEGER NOT NULL,
  detail TEXT                     -- JSON
);
CREATE TABLE recovery_records (
  id INTEGER PRIMARY KEY,
  operation_id INTEGER NOT NULL REFERENCES operations(id),
  observed_src TEXT, observed_dst TEXT,
  decision TEXT NOT NULL,
  rationale TEXT,
  at INTEGER NOT NULL
);
CREATE INDEX idx_operations_state ON operations(state);
CREATE INDEX idx_events_op ON journal_events(operation_id, id);
```

**Observações:**
- `synchronous=FULL` porque o journal precisa sobreviver a crash; WAL porque leitores não bloqueiam o executor.
- O journal nunca guarda **conteúdo** de arquivos, apenas identidades, caminhos e estados.
- Caminhos podem ser sensíveis: exportação de diagnóstico deve redigir por padrão.

## 7. Regras de fronteira

- **Domain** não conhece SQLite, Tauri, Qt ou Wails.
- **Scanner** produz `FileEntry`; não decide regra.
- **Rule Engine** produz decisões puras.
- **Operation Planner** transforma decisões em plano e detecta conflitos/ciclos.
- **Conflict Resolver** é interativo, mas a decisão final é serializada no plano.
- **File Executor** só conhece operações validadas e o journal.
- **Recovery Engine** lê journal + filesystem; nunca adivinha.
- **Persistence** isola SQL.
- **Desktop IPC** expõe comandos mínimos.
- **UI** não tem acesso direto ao filesystem.

## 8. Questões de modelagem abertas

1. `FileEntry` guarda identidade de objeto por scan ou por operação? (Proposta: por scan, revalidada na operação.)
2. Hash de conteúdo: calculado sempre ou sob demanda? (Proposta: sob demanda, com cache por identidade.)
3. Como representar um grupo de duplicatas com hardlinks? (Proposta: grupo por hash + subgrupos por inode.)
4. Um plano pode ser retomado após reinício? (Proposta: sim, mas cada item é revalidado.)
5. O journal guarda o plano inteiro ou referencia? (Proposta: referência + fingerprint; itens no journal de execução.)
