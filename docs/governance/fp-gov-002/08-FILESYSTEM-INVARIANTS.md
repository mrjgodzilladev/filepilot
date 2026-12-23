# 08 — Filesystem invariants

- **Data:** 2026-12-22
- **Formalização:** cada invariante tem dono (camada), mecanismo de imposição e evidência. Sem evidência = NÃO VERIFICADO.

## 1. Contenção e caminhos

| ID | Invariante | Dono | Mecanismo | Evidência |
|---|---|---|---|---|
| I-01 | Todo caminho de arquivo é `(root_id, rel_path)` válido. | Domínio | `RelPath` rejeita vazio/absoluto/`..`/NUL | 5 testes de `RelPath` |
| I-02 | Nenhuma resolução sai da raiz. | FS | `openat2(RESOLVE_BENEATH|NO_SYMLINKS|NO_MAGICLINKS)`; fallback `O_NOFOLLOW` por componente | S06/S08; `pai_do_destino_trocado_por_symlink_falha` |
| I-03 | Nenhum symlink é seguido por padrão. | FS | `O_NOFOLLOW` + `NO_SYMLINKS`; `lstat` | S06/S07 |
| I-04 | Nenhum destino existente é sobrescrito. | FS | `renameat2(RENAME_NOREPLACE)`; falha fechada | S03/S04; `destino_existente_e_recusado` |
| I-05 | Caminhos não-UTF8 são preservados. | Domínio/Journal | `OsStr` bytes + BLOB | `preserva_bytes_nao_utf8`, `nome_nao_utf8_preservado` |
| I-06 | Nomes nunca são truncados ou "corrigidos" automaticamente. | Domínio | Nenhuma normalização de rename; só detecção | X11/X12 |

## 2. Identidade

| ID | Invariante | Mecanismo | Evidência |
|---|---|---|---|
| I-07 | Mesmo `(dev, ino)` = uma réplica. | Agrupamento por hash + subgrupo por inode | S13; `hardlink_permanece_uma_unica_replica` |
| I-08 | Mesmo hash = mesmo conteúdo; nome não é identidade. | `FileFingerprint` | `drift_distingue_objeto_de_conteudo` |
| I-09 | Inode reutilizado não engana a validação. | Comparar dev+ino+size+mtime+ctime+hash | Teste de drift |
| I-10 | Nomes não-UTF8 não colidem por representação lossy. | Chaves de normalização em bytes originais | `nomes_nao_utf8_distintos_nao_colidem_por_lossy` |

## 3. Execução

| ID | Invariante | Mecanismo | Evidência |
|---|---|---|---|
| I-11 | Revalidação imediatamente antes do efeito. | `open_verified_source` + `lstat` destino | S05/X03 |
| I-12 | Intenção durável antes do efeito. | `PREPARED` commitado (`synchronous=FULL`) | X05 |
| I-13 | Nenhuma remoção de origem antes de publicação durável. | Ordem do protocolo entre FS | S12/X17 |
| I-14 | Um item é executado no máximo uma vez. | Claim transacional + CAS | X08; `dois_executores...` |
| I-15 | Falha de um item não altera os demais. | Execução por item + lote parcial | `lote_parcialmente_executado_e_honesto` |
| I-16 | Pós-condição é verificada. | Destino comparado ao descritor/conteúdo | `crash_apos_mover...` |

## 4. Journal

| ID | Invariante | Mecanismo | Evidência |
|---|---|---|---|
| I-17 | Toda transição é validada pela máquina de estados. | `can_transition_to` + CAS | 4 testes de estado |
| I-18 | Eventos são append-only. | Sem API de update/delete; inserts apenas | Revisão de API |
| I-19 | Schema futuro não é aberto nem modificado. | Checar `user_version` antes de WAL | `abrir_schema_futuro_nao_altera_o_arquivo` |
| I-20 | Lote de transições é tudo-ou-nada. | `transition_many` em uma transação | `transicao_em_lote_valida_tudo_ou_nada` |
| I-21 | Decisão de recuperação exige estado não terminal e grava evidência. | `recovery_decision_allowed` + `recovery_records` | `decisao_de_recuperacao_e_auditada` |
| I-22 | Estado terminal não é reaberto por recovery. | `is_terminal` | `planejado_nao_pode_ser_decidido...` |
| I-23 | Falha injetada não grava estado parcial. | Checagem antes do UPDATE | `falha_injetada_nao_grava_estado` |

## 5. Varredura

| ID | Invariante | Mecanismo | Evidência |
|---|---|---|---|
| I-24 | Varredura não segue symlink. | `lstat` + `O_NOFOLLOW` | Revisão + testes |
| I-25 | Limites são explícitos e reportados. | `max_entries`/`max_depth` → `truncated` | `profundidade_maxima_sinaliza_truncamento` |

## 6. Invariantes ainda não verificadas (declaradas)

| ID | Invariante | Motivo |
|---|---|---|
| I-26 | Queda de energia preserva journal+FS. | Requer hardware/laboratório. |
| I-27 | Volume removível mantém identidade. | Requer USB real. |
| I-28. | Semântica de rede não engana. | Requer NFS/SMB. |
| I-29 | Janela TOCTOU é detectada em todas as ordens do kernel. | Impossível exaustivamente; testes determinísticos cobrem casos. |
| I-30 | Nenhum vazamento de fd sob limite. | Requer teste com `RLIMIT_NOFILE`. |

## 7. Regra de ouro

Um invariante só pode ser declarado **VERIFICADO** quando existe evidência reproduzível no repositório. Os demais são **DESENHADOS** ou **NÃO VERIFICADOS**. Nenhuma garantia de segurança é inferida de ausência de falha em teste que não a exercita.
