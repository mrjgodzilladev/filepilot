# ADR-0002 — Estratégia de operações no filesystem

- **Status:** proposta (validada por PoC descartável)
- **Data:** 2026-12-22
- **Contexto:** invariantes 1–12 do briefing

## Contexto

Mover/copiar/renomear arquivos parece trivial (`os.rename` / `mv`), mas envolve TOCTOU, traversal por symlink, colisão de nomes, hardlinks, Unicode, permissões, volumes removíveis e falhas parciais. A promessa do produto é que nenhuma operação escape das raízes, sobrescreva silenciosamente ou seja apresentada como sucesso quando não foi.

## Alternativas

### A. Caminho em string + checagem antes + `rename()`

```python
if not os.path.exists(dst): os.rename(src, dst)
```

**Rejeitada.** Janela TOCTOU entre `exists` e `rename`; `rename` substitui o destino atomicamente se ele aparecer; symlinks no caminho podem escapar da raiz; não distingue hardlink.

### B. Delegar ao shell (`mv`, `rsync`)

**Rejeitada.** Sem journal, sem prévia, sem estados, difícil de controlar e de testar; parsing de saída frágil.

### C. Copiar sempre e apagar a origem

**Rejeitada.** Dobra o espaço, muda inode/mtime, não é atômico, e apagar a origem é a etapa mais perigosa.

### D. Só permitir renomear, nunca mover entre pastas/volumes

**Rejeitada parcialmente.** É o fallback mais seguro, mas impede o produto de organizar de verdade.

### E. Resolução ancorada por descritores + `renameat2(NOREPLACE)` + journal

**Adotada.** Cada componente é aberto relativo a um descritor da raiz, com `O_NOFOLLOW`; a publicação no mesmo FS usa `renameat2(RENAME_NOREPLACE)`; o journal registra intenção antes de efeitos; entre FS usa-se cópia temporária verificada, publicação sem sobrescrita e remoção condicionada da origem.

## Decisão

1. **Resolução:** `openat2(RESOLVE_BENEATH | RESOLVE_NO_SYMLINKS | RESOLVE_NO_MAGICLINKS)` no Linux ≥ 5.6; fallback portátil caminhando componente a componente com `O_PATH|O_NOFOLLOW|O_DIRECTORY` e `dir_fd`.
2. **Política MVP:** rejeitar `..`, caminhos absolutos, symlinks na origem/destino e tipos especiais; só arquivos regulares.
3. **Publicação no mesmo FS:** `renameat2(RENAME_NOREPLACE)`; se o kernel/FS não suportar, fallback `linkat`+`unlink` marcado como não atômico (nunca fingir atomicidade).
4. **Revalidação:** antes de cada item, comparar identidade por descritor (dev, ino, size, mtime, ctime) e hash de conteúdo quando disponível.
5. **Journal primeiro:** estado `PREPARED` durável antes da ação; estado pós-ação reconciliável.
6. **Entre FS:** bloqueado no MVP. No P1: temp no diretório de destino com `O_CREAT|O_EXCL` → `fsync` → verificar tamanho/hash → `renameat2(NOREPLACE)` → `fsync` do diretório → journal → remover origem → journal. Se a origem não puder ser removida: `AMBIGUOUS_BOTH_EXIST`, sem apagar.
7. **Desfazer:** nova operação journalada, com revalidação de destino e origem; nunca rename cego.

## Justificativa

- Elimina a classe de ataque de traversal porque cada componente é resolvido a partir de um descritor confiável.
- Elimina sobrescrita silenciosa porque `RENAME_NOREPLACE` falha com `EEXIST`.
- Torna falhas parciais visíveis porque cada transição é registrada.
- É verificável por testes de falha (o PoC demonstrou 224 verificações, incluindo crash entre publicação e remoção da origem).

## Consequências

- **Positivas:** containment, sem sobrescrita, recuperação baseada em evidência.
- **Negativas:** mais complexo; exige journal; operações entre FS não são atômicas; `renameat2` depende de suporte do FS (btrfs/tmpfs suportados; `RENAME_NOREPLACE` desde Linux 3.15–4.9 na maioria).
- **Limitações:** process crash ≠ queda de energia; `fsync` depende do hardware/FS; NFS pode retornar sucesso com efeito incerto (man7 rename BUGS).

## Condições para revisar

1. Necessidade de suportar Windows/macOS (primitivas diferentes: handles, `FILE_RENAME_INFORMATION`, `renamex_np`).
2. Necessidade de operar em NFS/SMB (semântica não confiável; exigir advertência).
3. Desempenho do journal por item tornar-se gargalo (ver ADR-0003).

## Evidências

- `rename(2)`: atomicidade de `rename`, `EXDEV` entre montagens, `RENAME_NOREPLACE`: https://man7.org/linux/man-pages/man2/rename.2.html
- `openat2(2)`: `RESOLVE_BENEATH`, `RESOLVE_NO_SYMLINKS`, `RESOLVE_NO_MAGICLINKS`: https://man7.org/linux/man-pages/man2/openat2.2.html
- PoC: `evidencias-poc/` (S01–S14, X01–X21; 35 cenários / 224 checagens aprovadas em 2026-12-22).
