# 05 — Filesystem safety

- **Data:** 2026-12-22
- **Implementação M0:** `fp-sys`, `fp-fs`, `fp-domain`, `fp-journal`; experimentos em `tools/fp-poc-rs`.
- **Regra:** nenhuma garantia abaixo é retórica; cada uma aponta para código ou teste, ou é marcada como **PENDENTE**.

## 1. Raízes autorizadas

- Uma raiz é aberta **uma vez** como descritor (`RootHandle`, `O_PATH|O_DIRECTORY|O_CLOEXEC`).
- Todo acesso é relativo a esse descritor; a UI nunca envia caminho absoluto.
- `RelPath` rejeita vazio, NUL, absoluto e qualquer componente `..`.
- Raízes vivem na configuração do backend (IDs opacos para a UI).
- **PENDENTE:** validação de que a raiz não foi substituída entre abertura e uso (mitigação: abrir e manter o fd durante a sessão; identidade da raiz registrada no journal é requisito de M1).

## 2. Identidade de arquivo por plataforma

| Plataforma | Identidade de objeto | Implementação |
|---|---|---|
| Linux | `st_dev`, `st_ino`, `st_size`, `st_mtime_ns`, `st_ctime_ns`, `st_mode`, `st_nlink` + hash BLAKE3 | `fp-domain::FileIdentity`, `fp-fs::identity` |
| Windows | volume serial + file ID (128-bit) + tamanho/tempos + hash | **PENDENTE** (M2+) |
| macOS | volume UUID + file ID + tamanho/tempos + hash | **PENDENTE** (M2+) |

Três identidades distintas e nunca intercambiáveis:

1. **Caminho** (`root_id` + `rel_path`): onde está.
2. **Objeto** (`dev+ino+tempos`): qual arquivo é.
3. **Conteúdo** (`BLAKE3`): o que há dentro.

## 3. Identidade temporal e reutilização de inode

- Inode pode ser reutilizado após remoção. Por isso a comparação de objeto inclui `mtime`, `ctime`, tamanho e modo, não só `dev+ino`.
- `ctime` é change time, não criação; não é usado como "data de criação".
- Ainda assim, reutilização com todos os campos iguais é teoricamente possível. A defesa final é o hash de conteúdo e a revalidação pelo descritor aberto.
- **PENDENTE:** teste adversarial de reutilização de inode (difícil de forçar de forma determinística).

## 4. Symlinks

- **Política MVP:** rejeitar symlink como origem, como destino ocupado e em qualquer componente do caminho.
- Implementação: `RESOLVE_NO_SYMLINKS | RESOLVE_NO_MAGICLINKS | RESOLVE_BENEATH`; fallback com `O_NOFOLLOW` componente a componente.
- Symlink quebrado no destino conta como **nome ocupado** (nunca é seguido).
- Magic links (`/proc/*/fd`) são proibidos na resolução de caminhos de usuário.
- Testes: S06, S07, Rust `symlink_introduzido_apos_planejamento_nao_e_seguido`.

## 5. Hardlinks

- Mesmo `(dev, ino)` = **uma réplica**, por mais nomes que tenha.
- Mover um nome não afeta os outros (`rename(2)`); `nlink` é registrado.
- Mover um nome sobre outro hardlink do mesmo objeto é no-op; recusado.
- Duplicatas: agrupar por hash e subdividir por inode; hardlink não é cópia independente.
- Testes: S13, S14, Rust `hardlink_permanece_uma_unica_replica`.

## 6. Montagens e sistemas de arquivos

`fp-fs::volume` lê `/proc/self/mountinfo`, casa `major:minor` de `st_dev` e classifica:

| Tipo observado | Classe | Política de mutação |
|---|---|---|
| btrfs, ext4, xfs, tmpfs, zfs, exfat, ntfs, ... | Local | Permitida |
| Dispositivo com `/sys/dev/block/.../removable=1` | Removível | Exige confirmação explícita |
| nfs, cifs, smb3, sshfs, 9p, ceph, ... | Rede | **Bloqueada** |
| `fuse*` | FUSE | **Bloqueada** |
| Desconhecido | Unknown | **Bloqueada** |

- **`st_dev` sozinho não é suficiente.** Ele identifica a montagem, mas não diz se é rede, FUSE, removível, se suporta `renameat2(NOREPLACE)` ou se a semântica de rename é confiável. A classificação combina `st_dev`, `mountinfo`, tipo de FS e `sysfs`.
- Casamento de mount point usa o prefixo mais longo, com unescape octal (`\040` etc.).
- **PENDENTE:** teste real com USB, NFS, SMB, FUSE.

## 7. Caminhos não UTF-8

- No Unix, nomes são bytes; `RelPath` preserva os bytes originais.
- Persistência em **BLOB**, não TEXT: nunca fazer `to_string_lossy` antes de gravar.
- Exibição usa `to_string_lossy` apenas para a UI, com aviso de que o nome exibido pode não ser o nome real.
- Windows usa UTF-16; o codec de persistência é plataforma-específico.
- Testes: `fp-domain::preserva_bytes_nao_utf8`, Rust `nome_nao_utf8_preservado`.

## 8. Unicode e normalização

- Nomes são preservados **byte a byte**; o app nunca "corrige" o nome automaticamente.
- Colisões são detectadas em duas dimensões:
  - **NFC:** dois destinos que se tornam iguais após normalização;
  - **casefold:** dois destinos que colidem em FS case-insensitive (macOS/Windows).
- Essas colisões exigem decisão humana; não são executadas em silêncio.
- Caracteres invisíveis (zero-width, RTL) são preservados e devem ser sinalizados na UI (P1).
- Testes: X11, `fp-core::planner::tests::colisao_nfc`, `colisao_por_caixa`.

## 9. Nomes reservados e limites

- Windows: `CON`, `PRN`, `AUX`, `NUL`, `COM1..9`, `LPT1..9`, `:`, nomes terminados em espaço/ponto → sinalizados por `windows_portability_issues`.
- `NAME_MAX` (255 bytes típico) é sinalizado no plano; nunca truncado.
- `PATH_MAX` (4096 no Linux): o PoC resolve caminhos relativos em uma chamada `openat2`, limitada a PATH_MAX. Um caminho profundo de 3,3k funciona (X20); **> PATH_MAX é PENDENTE** e exigirá resolução componente a componente.
- Nomes vazios, NUL e separadores alternativos são rejeitados.

## 10. Case sensitivity

- Linux/btrfs: case-sensitive; `Report.txt` e `report.txt` coexistem.
- macOS/Windows: tipicamente case-insensitive.
- O plano sinaliza colisões por caixa (`DEST_COLLISION_CASE`) mesmo no Linux, como aviso de portabilidade.
- Nunca assumir qual é o caso do FS atual; detectar/testar.

## 11. Mudanças entre planejamento e execução

Antes de cada item, o executor:

1. resolve novamente origem e destino por descritor;
2. faz `lstat` da origem e compara **objeto** (dev, ino, size, mtime, ctime);
3. abre a origem com `O_NOFOLLOW` e confere **pelo descritor** (não pelo caminho);
4. calcula o hash e compara com o planejado;
5. confere que o destino continua ausente;
6. só então registra `PREPARED` e executa.

Mudanças detectadas → `FAILED` com motivo, sem mover. Testes: S05, X03, `origem_substituida_apos_planejamento_e_invalidada`, `conteudo_alterado_no_mesmo_objeto_e_invalidado`.

## 12. Arquivos modificados externamente

- Origem: invalidada (acima).
- Destino antes de undo: undo recusado (`DEST_MODIFIED`, S10).
- Origem recriada antes de undo: undo recusado (`SOURCE_RECREATED`, S11).
- Durante cópia entre FS: o hash da cópia é comparado com o planejado; divergiu → temporário removido, origem intacta, falha registrada.
- **PENDENTE:** modificação durante o próprio `rename` (janela não eliminável).

## 13. Falsos positivos de duplicidade

| Fonte | Tratamento |
|---|---|
| Mesmo inode (hardlink) | Uma réplica; não é duplicata. |
| Arquivos vazios | Mesmo hash, mas não sugerir limpeza automática. |
| Colisão de hash | Hash criptográfico de 256 bits; em caso de dúvida, comparação byte a byte (P1). |
| Conteúdo igual, metadados diferentes | É duplicata de conteúdo; decidir por contexto. |
| Hash obsoleto | Cache invalidado por identidade (dev, ino, size, mtime, ctime). |

## 14. Permissões e propriedade

- O app roda como o usuário; **nunca** pede root/admin.
- Falta de permissão → falha explícita, origem intacta (X01).
- Diretórios com sticky bit, ACLs e ownership são respeitados pelo kernel; o app não contorna.
- Metadados preservados: no rename, tudo é preservado pelo kernel; na cópia (P1), modo e tempos precisam ser copiados explicitamente.
- Teste de arquivo somente-leitura: **PENDENTE**.

## 15. Limites e capacidades por FS

Antes de operar, é preciso saber (por teste real, não por suposição):

| Capacidade | Linux MVP | Como testar |
|---|---|---|
| `renameat2(NOREPLACE)` | Suportado em btrfs/tmpfs/ext4/xfs modernos | Teste de integração; `EINVAL` → falha fechada. |
| Esparsos | Suportado | X: arquivo > 4 GB esparso movido. |
| Nomes longos | Depende do FS | X20 + pendente > PATH_MAX. |
| Hardlinks | Depende do FS | S13. |
| Reflink/dedupe | btrfs/xfs; **não usado** | N/A. |
| Xattrs/ACLs | Depende | Pendente. |
| Tamanho máximo | Depende | Pendente. |

**Nunca** fazer fallback silencioso para uma combinação insegura. Se `RENAME_NOREPLACE` não for suportado: `FsError::RenameNoReplaceUnsupported`, e a operação não acontece.

## 16. Corridas que `renameat2` não elimina

1. **Validação → rename:** entre o `fstat` do descritor aberto e o `renameat2` pelo nome, outro processo pode substituir o nome. O rename moverá o objeto que estiver lá. **Mitigação:** pós-verificação comparando o destino com o descritor aberto; divergiu → `RECOVERY_REQUIRED`, sem remoção cega. A janela não é eliminável com `rename` por nome no Linux.
2. **Criação concorrente do destino:** `RENAME_NOREPLACE` garante `EEXIST`, mas o conteúdo do destino pode mudar depois.
3. **Origem removida após validação:** `ENOENT`, falha limpa.
4. **Volume desmontado:** erro de resolução/I/O; origem intacta; estado registrado.
5. **Hardlink concorrente:** `nlink` pode mudar; não invalida o conteúdo.
6. **Diretórios-pai substituídos:** a resolução por descritor pega o diretório atual; se ele foi movido, a operação ocorre no objeto aberto (correto) ou falha. Registrar o mount/dev no plano.

O produto **detecta e reporta**; não promete eliminar todas as corridas.

## 17. Entre sistemas de arquivos

- **MVP:** bloqueado. `rename(2)` retorna `EXDEV`; o executor marca `CROSS_FILESYSTEM_BLOCKED` e nada é movido.
- **P1:** protocolo staged documentado em `07-RECOVERY-PROTOCOL.md` e `ADR-0005`: copiar para temporário no destino → `fsync` → verificar tamanho/hash → `renameat2(NOREPLACE)` → `fsync` do diretório → journal → remover origem → journal.
- **Nunca** afirmar que renomear entre volumes é atômico.

## 18. Matriz de invariantes

| ID | Invariante | Onde é garantido |
|---|---|---|
| I-01 | Toda operação referencia raiz autorizada e caminho relativo válido | `RelPath`, `RootHandle`, `ScopedPath` |
| I-02 | Nenhuma resolução escapa da raiz (`..`, symlink, absoluto) | `open_parent` + testes S06/S08 |
| I-03 | Nenhuma sobrescrita | `renameat2(NOREPLACE)` + S03/S04 |
| I-04 | Prévia não escreve | Planner puro; S01 |
| I-05 | Revalidação imediatamente antes | `open_verified_source` + S05 |
| I-06 | Intenção durável antes de efeito | `Journal::transition(PREPARED)` |
| I-07 | Nenhuma remoção de origem antes de publicação durável | Executor entre FS + X17 |
| I-08 | Hardlink ≠ cópia; nome ≠ identidade | S13/S14 |
| I-09 | Undo é nova operação validada | `plan_undo` |
| I-10 | Undo só com destino íntegro e origem ausente | S10/S11 |
| I-11 | Estados finais representam a realidade | Recovery + X05/X06/X17 |
| I-12 | Operações destrutivas ausentes | Enum de ações sem delete |
| I-13 | Um item executado no máximo uma vez | Claim transacional + X08 |
| I-14 | Falha de um item não altera os demais | Executor por item + lote parcial |
| I-15 | Configuração e journal independentes e locais | `config.db`/`journal.db` (M1) + WAL local |

## 19. Lacunas declaradas

- Windows/macOS não implementados.
- USB/NFS/SMB/FUSE não testados.
- Queda de energia não testada.
- > PATH_MAX, > 4 GB com hash completo, sockets/devices, ACL/xattr, quota: pendentes.
- Janela TOCTOU: detectável, não eliminável.
