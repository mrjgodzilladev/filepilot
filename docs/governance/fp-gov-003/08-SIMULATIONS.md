# 08 — Simulações adversariais (28 cenários)

- **Data:** 2026-12-23
- **Legenda:** **C** coberto por teste/evidência; **P** parcial; **N** não
  coberto neste ambiente.
- Nenhum cenário usou disco real para simular falha física, dados pessoais ou
  `sudo`.

| # | Cenário | Estado | Evidência | Limite honesto |
|---|---|---|---|---|
| 1 | Diretório vazio | **C** | `scanner::tests::diretorio_vazio`; `fp_gov_003::diretorio_e_arquivo_vazios` | — |
| 2 | Arquivo vazio | **C** | idem; `duplicates::arquivos_vazios_sao_candidatos_reais` | Hash de arquivo vazio coberto |
| 3 | Arquivo grande | **P** | `arquivo_grande_esparso_e_hasheado_por_descritor` (16 MiB); bench 100k | Não foi testado arquivo maior que a RAM nem interrupção no meio do hash |
| 4 | Permissão negada | **C** | `scanner::permissao_negada…`; `workspace::permissoes_negadas…`; m0_matrix | Se rodado como root, o teste se declara inaplicável em vez de fingir |
| 5 | Symlink circular | **C** | `scanner::symlink_nao_e_seguido…`; `fp_gov_003::symlink_para_fora_e_circular…` | Termina por não descer no link |
| 6 | Symlink para fora da raiz | **C** | idem + `resolve_parent`/openat2 + m0_matrix `symlink_introduzido…` | Linux apenas |
| 7 | Hardlinks | **C** | `scanner::hardlinks…`; `fp_gov_003::hardlink_nao_e_duplicata…`; m0_matrix | nlink em outros FS não testado |
| 8 | Arquivo alterado durante scan | **P** | `fp_gov_003::mutacao_e_remocao_durante_scan…` | A ordem de `readdir` decide qual identidade entra no snapshot; por isso o teste também prova que o snapshot obsoleto é detectado, não que ele é consistente |
| 9 | Arquivo removido durante scan | **P** | idem | O arquivo removido pode simplesmente deixar de aparecer; não há garantia de erro |
| 10 | Destino alterado após planejamento | **C** (harness) | m0_matrix: `destino_vira_hardlink…`, `pai_do_destino_trocado…`, `origem_substituida…`, rollback | Não se aplica ao IPC atual (sem escrita) |
| 11 | Colisão de nomes | **C** | planner `conflito_de_destino`, `duplicidade_de_destino`; workspace `previa_do_plano…` | Colisão entre raízes diferentes na UI não é exercitada |
| 12 | Unicode NFC/NFD | **C** | `planner::colisao_nfc`; `fp_gov_003::nfc_e_nfd…` | Não testado em FS que normaliza automaticamente (APFS/NTFS) |
| 13 | Diferenças de case sensitivity | **P** | `planner::colisao_por_caixa`; `fp_gov_003::caixa_distinta…` | Nenhum FS case-insensitive real foi testado; o folding é aproximado |
| 14 | Caminhos longos | **C** (harness) | `m0_matrix::caminho_longo_funciona_ate_path_max`; planner `nome_longo_sinalizado` | Limite específico de Windows não é testado |
| 15 | Caracteres especiais | **C** | `m0_matrix::caracteres_de_controle…`; `nomes_nao_utf8…`; `report::pipe_e_quebra…` | Renderização na UI para todos os controles não é testada |
| 16 | Espaço insuficiente simulado | **C** (simulação) | `report::espaco_conta…` com `free_bytes` fake | `ENOSPC` real não foi injetado; sem disco real com falha |
| 17 | Interrupção durante operação | **C** (harness) | m0_matrix `crash_apos_mover…`, `crash_durante_recovery…` | Falha de energia real não é testável sem hardware |
| 18 | WAL incompleto | **P** | `journal_corrompido…`, backup/restauração, crash tests | Truncamento específico do arquivo WAL não tem teste dedicado |
| 19 | Claim órfão | **C** | `journal::claim_orfao_e_listado…`, `release_claim_recusa…`, `recovery_nao_libera…` | Sem lease/heartbeat (lacuna conhecida) |
| 20 | Cancelamento | **C** (API) | `scanner::cancelamento_para_cedo…` | Não há botão de cancelar na UI |
| 21 | Falha de recuperação | **C** (harness) | `journal_corrompido…`, `crash_durante_recovery…`, recovery decisions | Não cobre falha no meio da escrita do journal com energia |
| 22 | Operação duplicada | **C** (harness) | `dois_executores_concorrentes…`, `duplo_undo_e_recusado` | Sem teste de retry idempotente em toda operação |
| 23 | Grande quantidade de arquivos sintéticos | **C** | Bench 100/1k/10k/100k; teto IPC 200k | 200k não foi medido |
| 24 | Consumo de memória | **P** | RSS no bench: 30 MB/10k, 190 MB/100k | Sem teste automatizado de teto de memória; 200k é projeção |
| 25 | Isolamento IPC | **C** | `workspace` (raiz, traversal, DTO, limites); `10-IPC-AUDIT` | Não há teste de fuzzing do IPC |
| 26 | Tentativa de escapar da raiz | **C** | symlink, traversal, openat2, `payload_com_traversal…` | TOCTOU residual não é escape de raiz por caminho, mas permanece |
| 27 | Regressões de acessibilidade | **P** | 10 testes Playwright + axe | Sem teste humano, sem WebKitGTK real, sem AT-SPI nesta rodada |
| 28 | Compatibilidade Wayland | **N** | Sessão é Wayland/KDE | Sem teste específico de protocolo, atalhos ou leitor de tela |

## Contagem

- **C:** 16
- **P:** 11
- **N:** 1

## Leitura correta

“C” significa que existe um teste ou evidência reproduzível para o cenário no
ambiente declarado; não significa garantia universal em todos os sistemas de
arquivos ou plataformas. “P” e “N” estão no backlog e não devem ser citados como
resolvidos.
