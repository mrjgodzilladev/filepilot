# 05 — Matriz de operações

Distinção central: **existir no domínio/harness** não é o mesmo que **estar
exposta no produto**. O produto (IPC do desktop) não tem nenhuma operação de
escrita.

Legenda de “Expõe no produto”: `—` não existe; `R` somente leitura; `W` escrita
(proibida nesta fase).

| Operação | Domínio (`OperationKind`/API) | Expõe no produto (IPC) | Executa efeito? | Onde é testada | Estado/gate |
|---|---|---|---|---|---|
| Varredura/inventário | `fp-core::scanner` | **R** `scan_root` | Não | fp-core, fp_gov_003, workspace | Habilitado (leitura) |
| Pesquisa/filtros/ordenação | `fp-core::query` | **R** `search_entries` | Não | fp-core, workspace, bench | Habilitado (leitura) |
| Inventário de armazenamento | `fp-core::query::inventory` | **R** `storage_inventory` | Não | fp-core, workspace, bench | Habilitado (leitura) |
| Detecção de duplicatas | `fp-core::duplicates` | **R** `find_duplicates` | Não (só lê/hash) | fp-core, workspace, bench | Habilitado (leitura) |
| Prévia de plano | `fp-core::planner`/`report` | **R** `preview_plan` | Não | fp-core, workspace | Habilitado (leitura) |
| Histórico de operações | `fp-journal` | **—** | Não | fp-journal (Rust) | Lacuna do produto (`13-BACKLOG`) |
| Mover | `OperationKind::Move` | **W — ausente** | Só no harness experimental | m0_matrix | Executor de produção **bloqueado** |
| Copiar | `OperationKind::Copy` | **W — ausente** | Só no harness | m0_matrix | Bloqueado |
| Renomear | `OperationKind::Rename` | **W — ausente** | Só no harness | m0_matrix | Bloqueado |
| Desfazer | `OperationKind::Undo` | **W — ausente** | Só no harness | m0_matrix | Bloqueado |
| Apagar | **Não existe** | **Não** | Não | Auditoria de código | Proibido por escopo |
| Lixeira Freedesktop | Não implementada | Não | Não | Nenhum | Futuro, somente após desenho |
| Restauração de lixeira | Não | Não | Não | Nenhum | Futuro |
| Automação por regras | `RuleSet` (validação) | **R** `validate_rule` | Não | fp-desktop, fp-domain | Sem execução |
| Movimento entre sistemas de arquivos | Bloqueado no MVP | Não | Não | m0_matrix | Gate explícito |
| Worker do journal | `fp-poc-rs worker` | Não (CLI de laboratório) | Sim, em fixtures | m0_matrix | Experimental |
| Recuperação | `fp-journal::recover` | Não | Não cria efeito; decide estado | fp-journal, m0_matrix | Experimental |
| Liberar claim órfão | `release_claim` | Não | Metadado do journal | fp-journal, CLI com `--confirm` | Experimental |

## Superfície IPC atual (8 comandos)

1. `app_info` (leitura informativa)
2. `validate_rule` (validação pura)
3. `list_roots` (leitura)
4. `scan_root` (leitura)
5. `search_entries` (leitura)
6. `storage_inventory` (leitura)
7. `find_duplicates` (leitura)
8. `preview_plan` (leitura)

Nenhum recebe caminho absoluto; nenhum escreve. A permissão Tauri é
`core:default`, sem plugins de filesystem, shell, diálogo, HTTP ou processo.

## Regra de habilitação

Uma operação de escrita só passa a existir no produto quando, cumulativamente:
1. o efeito for atômico ou recuperável com evidência;
2. TOCTOU tiver mitigação aceita e documentada;
3. claims/leases e WAL tiverem política demonstrada;
4. testes adversariais cobrirem falha, crash e recuperação;
5. houver aprovação de governança e do proprietário.

Hoje nenhuma atende a todos os critérios. Por isso a matriz de escrita é vazia.
