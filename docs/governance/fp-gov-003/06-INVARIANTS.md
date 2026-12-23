# 06 — Invariantes

Cada invariante tem: afirmação, como é imposta, evidência e estado.
**D** = demonstrada por teste; **P** = parcial/limitada; **N** = não demonstrada.

| ID | Invariante | Imposição | Evidência | Estado |
|---|---|---|---|---|
| I-01 | Toda operação de FS do produto ocorre dentro de uma raiz autorizada | `RootHandle` + `RelPath` + `openat2 RESOLVE_BENEATH` | `symlink_para_fora…`, `traversal_pelo_payload…`, workspace tests | **D** (Linux) |
| I-02 | A varredura nunca segue symlink | `lstat_at` + `open_dir_child(O_NOFOLLOW)` | `symlink_nao_e_seguido…`, `symlink_para_fora_e_circular…` | **D** |
| I-03 | Identidade e conteúdo são lidos do descritor aberto, conferidos contra o nome | `identify_at` (`fstat` × `lstat`) | fp-fs, m0_matrix | **D** |
| I-04 | Nenhuma operação sobrescreve destino existente | `RENAME_NOREPLACE` + checagem de destino | `destino_existente_e_recusado` | **D** |
| I-05 | Nenhum efeito irreversível sem intenção durável no journal | Estados `Prepared → Executing` | m0_matrix, fp-journal | **D** no harness |
| I-06 | `Delete` não existe no domínio | Tipo `OperationKind` sem variante | Revisão de código | **D** por construção |
| I-07 | Um plano nunca executa a si mesmo | `build_plan` puro; IPC só prévia | `render_preview` + ausência de comando | **D** |
| I-08 | Nenhum caminho absoluto cruza o IPC | `RelPath`; `RootInfo` só id/label | `10-IPC-AUDIT` | **D** |
| I-09 | Raízes são identificadas por IDs opacos e imutáveis na sessão | `Workspace::roots` sem mutação pós-start | `id_de_raiz_e_estavel…` | **D** |
| I-10 | Todo limite atingido é reportado (nada truncado em silêncio) | `truncated`, `limited`, `skipped_*`, `cancelled` | Testes de limite; bench | **D** |
| I-11 | Nomes não-UTF8 são preservados sem U+FFFD na persistência | `RelPath` serde `$fp-bytes-hex` | `nao_utf8_preservado_no_dto`, fp-domain | **D** |
| I-12 | Nenhuma duplicata é apagada ou marcada para exclusão automaticamente | API sem efeito; `destructive_action_taken=false` | `duplicatas_confirma_conteudo_e_nunca_apaga` | **D** |
| I-13 | Hardlinks do mesmo objeto não são tratados como cópias independentes | Colapso por `(dev,ino)` | `hardlink_nao_e_duplicata…` | **D** |
| I-14 | Destinos que colidem após normalização NFC são sinalizados | Chave NFC no planner | `colisao_nfc`, `nfc_e_nfd_coexistem…` | **D** |
| I-15 | Destinos que colidem por caixa são sinalizados | Chave de case fold aproximada | `colisao_por_caixa`, `caixa_distinta…` | **P** (não é CaseFolding completo) |
| I-16 | Um snapshot é observação datada; efeito exige revalidação | Probe real + revalidação no executor | `mutacao_e_remocao…`, `origem_substituida…` | **P** (janela TOCTOU) |
| I-17 | Recuperação não declara abandono nem libera claim sozinha | `recovery_nao_libera_claim_orfao_sozinho` | fp-journal | **D** |
| I-18 | Cancelamento devolve relatório parcial honesto | `cancelled` + entradas já vistas | `cancelamento_para_cedo…` | **D** |
| I-19 | Erro em uma entrada não aborta a árvore inteira | Erros acumulados com limite | `permissao_negada…`, `limite_de_erros…` | **D** |
| I-20 | Transição em lote do journal é tudo-ou-nada | Transação + validação prévia | `transicao_em_lote_valida_tudo_ou_nada` | **D** |
| I-21 | O frontend é não confiável e tem privilégio mínimo | DTOs validados; Tauri `core:default`; sem plugins | `capabilities/default.json`, `10-IPC-AUDIT` | **D** |
| I-22 | Testes de escrita só usam fixtures descartáveis | `Fixture::allowed` + canonicalização | `fixture.rs`; revisão dos testes | **D** |
| I-23 | O executor de produção não existe enquanto invariantes estiverem abertas | Ausência de código/UI de escrita | `05-OPERATIONS-MATRIX` | **D** |

## Invariantes abertas que impedem o executor

- **I-16** (TOCTOU): a janela entre revalidação e syscall por nome permanece.
- Claim sem **lease/heartbeat**: um worker morto pode deixar operação presa.
- WAL sem **archive/prune**: retenção indefinida com leitor longo.
- Case folding incompleto (**I-15**).
- Sem teste real em outras plataformas e em disco com falha física.

Nenhuma dessas foi mascarada como resolvida.
