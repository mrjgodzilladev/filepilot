# 10 — Regression matrix

- **Data:** 2026-12-22
- **Regra:** cada item exigido pela operação é mapeado para uma evidência executada, uma evidência parcial ou uma lacuna declarada. Nada é marcado como coberto sem prova.

## 1. Reprodução dos 35 cenários anteriores

Comando: cópia de `docs/governance/phase-zero/evidencias-poc/` para `/tmp/opencode/repro-m0` e `python3 fp_run.py run`.

Resultado: **35 PASS / 0 FAIL / 35 cenários**, 224 verificações. Log: `evidence/python-poc-rerun.log`.

> Isso reproduz o PoC Python, não a implementação Rust nem o produto.

## 2. Testes Rust de fundação

| Suíte | Testes | Arquivo |
|---|---|---|
| `fp-domain` | 16 | unidade em `path`, `identity`, `state`, `rule` |
| `fp-fs` | 3 | `volume` |
| `fp-journal` | 19 | journal + recovery |
| `fp-core` | 21 | planner + validation |
| `fp-poc-rs` (integração) | 24 | `tests/m0_matrix.rs` |
| `fp-desktop` | 6 | comandos IPC |
| **Total** | **89** | `cargo test --workspace` → 89 passed, 0 failed |

## 3. Matriz dos casos exigidos na operação (Rust e afins)

| Caso exigido | Cobertura | Evidência |
|---|---|---|
| Destino existente | **Sim** | Rust `destino_existente_e_recusado`; Python S03 |
| Origem desaparecida | **Sim** | Rust `origem_ausente_falha_sem_criar_destino`; Python X03 |
| Origem substituída após planejamento | **Sim** | Rust `origem_substituida_apos_planejamento_e_invalidada` |
| Alteração de conteúdo | **Sim** | Rust `conteudo_alterado_no_mesmo_objeto_e_invalidado`; Python S05 |
| Alteração de permissões | **Sim** | Rust `permissao_negada_no_destino_falha_limpo`; Python X01 |
| Dois executores concorrentes | **Sim** | Rust `dois_executores_concorrentes_nao_duplicam_itens`; Python X08 |
| Substituição de diretórios pais | **Sim** | Rust `diretorio_pai_substituido_falha_sem_tocar_origem`; Python X04 |
| Symlink introduzido durante a operação | **Parcial** | Rust `symlink_introduzido_apos_planejamento_nao_e_seguido` (após o plano, antes da execução; não no meio do rename) |
| Hardlinks | **Sim** | Rust `hardlink_permanece_uma_unica_replica`; Python S13/S14 |
| Caminhos longos | **Parcial** | Rust `caminho_longo_funciona_ate_path_max` (~3,3k); > PATH_MAX **PENDENTE** |
| Unicode | **Sim** | Rust `nomes_unicode_preservam_bytes`; Python X11 |
| Nomes não UTF-8 | **Sim** | Rust `nome_nao_utf8_preservado` |
| Mudança de capitalização | **Sim** | Rust `mudanca_de_caixa_preserva_nome_exato`; detecção de colisão em fp-core |
| Movimentações circulares | **Sim** | Rust `ciclo_de_movimentacao_e_recusado_pelo_planner`; Python X10 |
| Conflitos em lotes parcialmente executados | **Sim** | Rust `lote_parcialmente_executado_e_honesto` |
| Interrupção durante gravação do journal | **Sim** | Rust `falha_de_journal_antes_do_efeito_nao_move`; Python X05 (3 variantes) |
| Crash após movimentação, antes da confirmação | **Sim** | Rust `crash_apos_mover_antes_de_confirmar_e_reconciliado` |
| Crash durante recovery | **Sim** | Rust `crash_durante_recovery_e_idempotente` |
| Journal corrompido | **Sim** | Rust `journal_corrompido_falha_e_backup_restaura` |
| Dupla tentativa de desfazer | **Sim** | Rust `duplo_undo_e_recusado` |
| Destino ocupado durante rollback | **Sim** | Rust `rollback_recusado_se_destino_mudou_ou_origem_foi_recriada` |
| Arquivos > 4 GB | **Parcial** | Rust `arquivo_esparso_maior_que_4gb_e_movido_sem_inchar_o_disco` (rename + tamanho; hash completo não executado) |
| 100 mil arquivos | **Parcial** | Bench: scan/hash/plano medidos; execução/journal não medidos em 100k |
| Parâmetros inválidos pelo IPC | **Sim** | `fp-core::validation` (9 testes) + `fp-desktop` (6 testes) |

## 4. Testes de UI (Playwright/Chromium)

`npx playwright test` → **10 passed**. Cobre axe, skip link, tabela, árvore, diálogo/foco, lista virtualizada, zoom/overflow, contraste, movimento reduzido e foco visível.

## 5. Protótipos

13 estados (A e B) em Chromium headless; axe sem violações WCAG A/AA; screenshots em `evidence/prototypes/screenshots/`.

## 6. Regressões de PoC (defeitos encontrados e corrigidos no PoC)

1. Ordenação de cadeia com destino ocupado.
2. Conexão SQLite usada em thread diferente.
3. Asserção de teste malformada.

## 7. Lacunas

- Windows/macOS, USB real, NFS/SMB, queda de energia, > PATH_MAX, 100k com journal/execução, sockets/devices, ACL/xattr/quota, teste humano com Orca.
- Nenhuma dessas lacunas é declarada coberta.
