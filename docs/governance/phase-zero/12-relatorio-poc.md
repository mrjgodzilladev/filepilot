# Relatório de provas de conceito (G4)

- **Data da execução canônica:** 2026-12-22T12:44:51-03:00
- **Natureza:** PoC descartável em Python, **fora da arquitetura definitiva**. Não é a implementação de produção e seus números não são promessa de desempenho do produto.
- **Fonte e resultados arquivados:** `evidencias-poc/` (`fp_*.py`, `results.json`, `run.log`)

---

## 1. Objetivo

Verificar, com fixtures fictícias e isoladas, se as invariantes de segurança do projeto são realizáveis e quais modos de falha aparecem quando o filesystem, o journal, o processo ou o usuário mudam no meio da operação.

## 2. Ambiente observado

| Item | Valor |
|---|---|
| Sistema | CachyOS Linux, kernel 7.3.7-2-cachyos, x86_64, glibc 2.44 |
| Sessão | Wayland (KDE) — sem relação com o PoC de terminal |
| Python | 3.14.10 (GCC 16.2.1) |
| SQLite | 3.54.1 |
| Execução | usuário uid 1000, sem privilégios administrativos |
| FS de trabalho | `/tmp` (tmpfs), `st_dev=57` |
| FS de destino cruzado | `/dev/shm` (tmpfs), `st_dev=28` |
| Conclusão do ambiente | `cross_fs=true`: são montagens distintas, portanto `rename` entre elas retorna `EXDEV` de verdade |

> Os dois são tmpfs. Isso exercita a **fronteira de montagem** e o protocolo de cópia, mas não a lentidão, desconexão ou semântica de um USB, NTFS, exFAT, NFS ou SMB reais.

## 3. O que o PoC implementa

- Resolução ancorada por descritores: `openat2(RESOLVE_BENEATH|RESOLVE_NO_SYMLINKS|RESOLVE_NO_MAGICLINKS)`, com fallback de caminhada `O_PATH|O_NOFOLLOW`.
- Publicação sem sobrescrita: `renameat2(RENAME_NOREPLACE)` via libc; fallback `linkat`+`unlink` marcado como não atômico.
- Journal SQLite em WAL com `synchronous=FULL`, eventos append-only e claim transacional por item.
- Planner com validação de raiz, tipo, conflito, ciclo, cadeia topológica, duplicidade, normalização Unicode e colisão por caixa.
- Executor com revalidação por descritor, hash de conteúdo, journal antes/depois da ação, protocolo entre FS (temp → fsync → verificar → publicar → journal → remover origem).
- Recovery que reconcilia journal × filesystem e nunca apaga quando ambíguo.
- Undo como nova operação journalada, com recusa motivada.
- Mini rule engine com prioridade e conflito.
- Injeção de falhas: crash por `os._exit(42)` em pontos definidos, falha de journal, ENOSPC, permissão, destino desconectado (renomeado).

**Não** há UI, IPC, Tauri, Rust, Windows, macOS, rede ou arquivos reais do usuário.

## 4. Isolamento dos dados

- Fixtures criadas exclusivamente em `/tmp/opencode/filepilot-poc/work/<cenário>` e `/dev/shm/filepilot-poc/<cenário>`.
- Nenhum arquivo pessoal foi lido, movido ou apagado.
- Nenhum repositório remoto, commit ou publicação.
- Os diretórios de fixture são recriados a cada cenário e removidos ao final.

## 5. Comandos executados

```bash
# execução completa (canônica)
cd /tmp/opencode/filepilot-poc
python3 fp_run.py run

# execuções parciais durante o desenvolvimento
python3 fp_run.py run --only S
python3 fp_run.py run --only X15
```

`run.log` contém a saída completa da execução canônica.

## 6. Resultado global

```
35 cenários
224 verificações
35 PASS / 0 FAIL
duração total da suíte: ~6,4 s (medida externa com `time`)
```

Os 14 cenários de conceito do briefing foram executados (S01–S14) e passaram. Mais 21 cenários estendidos (X01–X21) foram adicionados.

## 7. Resultados por cenário

| ID | Cenário | Checks | Duração | Evidência-chave |
|---|---|---|---|---|
| S01 | Prévia somente leitura | 4 | 0,00 s | Árvore idêntica antes/depois; journal vazio; nenhum destino criado |
| S02 | Movimento com integridade e desfazer | 8 | 0,00 s | Conteúdo preservado; undo é operação `UNDO` journalada e COMMITTED |
| S03 | Destino existente | 4 | 0,00 s | Plano marca conflito; executor recusa; ambos preservados |
| S04 | Destino criado após a prévia | 3 | 0,00 s | Falha limpa; destino tardio e origem preservados |
| S05 | Origem modificada após a prévia | 3 | 0,00 s | Invalidada; nenhum destino criado |
| S06 | Escape por symlink | 4 | 0,00 s | Symlink final e diretório symlink rejeitados; segredo intacto |
| S07 | Symlink quebrado no destino | 5 | 0,00 s | Nome ocupado; alvo não criado; origem intacta |
| S08 | Tentativas de traversal | 6 | 0,00 s | `..`, absoluto e meio rejeitados; `.`/`//` normalizados |
| S09 | Downloads incompletos | 3 | 0,01 s | `.part/.crdownload/.download/.tmp` ignorados; prontos movidos |
| S10 | Destino modificado antes do undo | 4 | 0,00 s | Undo recusado (`DEST_MODIFIED`); recusa journalada |
| S11 | Origem recriada antes do undo | 3 | 0,00 s | Undo recusado (`SOURCE_RECREATED`); ambos preservados |
| S12 | Interrupção entre nova referência e remoção da origem | 9 | 0,09 s | Mesmo FS: recuperado como COMMITTED. Entre FS: `AMBIGUOUS_BOTH_EXIST`, duas cópias íntegras, nada apagado |
| S13 | Hardlinks vs cópias | 5 | 0,00 s | Mesmo inode após mover um nome; 3 nomes = 2 réplicas |
| S14 | Movimento para o próprio arquivo | 5 | 0,00 s | `SELF_MOVE` e `SELF_NOOP`; executor recusa o no-op |
| X01 | Falha de permissão | 3 | 0,00 s | `FAILED`; origem intacta; destino não criado |
| X02 | Falta de espaço (injetada) | 5 | 0,05 s | Temp limpo; sem destino final; origem intacta |
| X03 | Origem removida externamente | 3 | 0,00 s | `FAILED`; nenhum destino |
| X04 | Destino removível desconectado (simulado) | 4 | 0,00 s | `FAILED`; origem intacta |
| X05 | Falha de journal | 13 | 0,17 s | A: ABORTED; B: COMMITTED reconhecido; C: temp limpo e ABORTED |
| X06 | Reinício inesperado | 7 | 0,09 s | Sem retry cego; reconciliação correta |
| X07 | Repetição da mesma operação | 3 | 0,00 s | Nenhum estado alterado; origem ausente detectada |
| X08 | Duas operações concorrentes | 7 | 0,19 s | 40/40 COMMITTED, cada item uma vez; disputa pela mesma origem tem um único vencedor |
| X09 | Regras contraditórias | 6 | 0,00 s | Empate → CONFLICT; prioridade → vencedora explicada |
| X10 | Ciclos de movimentação | 5 | 0,00 s | Ciclo rejeitado; cadeia ordenada topologicamente |
| X11 | Nomes Unicode | 4 | 0,00 s | Bytes preservados; NFC/NFD coexistem; colisão NFC detectada |
| X12 | Caracteres especiais e nomes longos | 4 | 0,01 s | Nomes exatos preservados; > NAME_MAX sinalizado |
| X13 | 100 arquivos | 3 | 0,05 s | plano 0,02 s; execução 0,02 s; RSS 25,7 MB |
| X14 | 1.000 arquivos | 3 | 0,45 s | plano 0,16 s; execução 0,24 s; RSS 29,2 MB |
| X15 | 10.000 arquivos | 3 | 4,45 s | plano 1,62 s; execução 2,35 s; RSS 57,2 MB |
| X16 | Cancelamento | 4 | 0,07 s | 10–99 concluídos, restante CANCELLED, sem estado pendente; undo do subconjunto |
| X17 | Interrupções em pontos diferentes | 10 | 0,24 s | PREPARED→ABORTED; AFTER_RENAME→COMMITTED; TEMP_READY→ABORTED; AFTER_PUBLISH→AMBIGUOUS; SRC_REMOVED→COMMITTED |
| X18 | Propriedades (20 rodadas, seed 424242) | 54 | 0,49 s | Nenhum conteúdo perdido; journal reconciliado; destinos commitados existem |
| X19 | Movimento real entre FS + desfazer | 8 | 0,01 s | 1 MiB preservado, journal com `cross_fs=true`, undo entre FS concluído |
| X20 | Caminho profundo (~3,3k) | 4 | 0,00 s | Planejado e movido |
| X21 | Tipos especiais, colisões e leitura | 5 | 0,00 s | FIFO rejeitado; diretório = conflito; caixa detectada; ilegível reportado |

## 8. Métricas de escala (contexto, não benchmark de produto)

| Arquivos | Planejamento | Execução | RSS máximo |
|---|---|---|---|
| 100 | 0,02 s | 0,02 s | 25,7 MB |
| 1.000 | 0,16 s | 0,24 s | 29,2 MB |
| 10.000 | 1,62 s | 2,35 s | 57,2 MB |

Medido em Python puro, arquivos minúsculos, tmpfs, um único processo. Não extrapolar para Rust/Tauri nem para arquivos grandes em HDD/SSD real.

## 9. O que o PoC **prova**

1. É possível resolver caminhos ancorados por descritor e rejeitar traversal/symlink sem tocar fora das raízes (S06/S08).
2. É possível publicar sem sobrescrita com `RENAME_NOREPLACE` e detectar colisões tardias (S03/S04/S07).
3. É possível registrar estados suficientes para reconciliar crash em pontos distintos, inclusive entre FS, sem apagar quando ambíguo (S12/X05/X06/X17).
4. É possível recusar undo quando o mundo mudou (S10/S11).
5. Hardlink, Unicode, nomes hostis e escala de 10k são tratáveis (S13/X11/X12/X15).
6. Duas instâncias concorrentes não executam o mesmo item duas vezes (X08).

## 10. O que o PoC **não prova**

1. Nada sobre a implementação definitiva em Rust/Tauri, acessibilidade, Wayland ou IPC.
2. Nada sobre Windows/macOS (semântica de nomes, case-insensitive, normalização, primitivas de rename).
3. Nada sobre queda de energia (só crash de processo), nem sobre fsync mentiroso de hardware.
4. Nada sobre USB real, NTFS/exFAT, NFS/SMB, quota ou FS somente-leitura.
5. Nada sobre caminhos > PATH_MAX, arquivos > 4 GB, esparsos, sockets/devices.
6. Nada sobre 100k+ arquivos ou memória da UI.
7. Nada sobre regras por conteúdo/EXIF, agendamento ou automação contínua.
8. Nada sobre segurança de marca, licença ou nome.

## 11. Defeitos encontrados no próprio PoC durante o desenvolvimento

Três defeitos do PoC (não do produto) foram encontrados e corrigidos antes da execução canônica:

1. Cadeia de movimentos com destino ocupado era classificada como conflito em vez de ordenada.
2. Conexão SQLite usada em thread diferente da que a criou (corrigido abrindo conexão no worker).
3. Asserção de teste malformada (tupla sem detalhe) quebrava o relatório.

Isso é registrado para deixar claro que os resultados finais são de uma suíte iterada, não de uma execução única.

## 12. Reprodução

```bash
mkdir -p /tmp/opencode/repro && cp -r docs/governance/phase-zero/evidencias-poc/* /tmp/opencode/repro/
cd /tmp/opencode/repro
python3 fp_run.py run
```

**Requisitos:** Linux x86_64, Python 3.14+ (stdlib apenas), kernel com `openat2` e `renameat2` (fallbacks existem), `/dev/shm` gravável para os cenários entre FS. Duração ~7 s.

## 13. Conclusão do G4

As invariantes centrais são **realizáveis** e os modos de falha são **representáveis no journal**. O PoC reduz o risco técnico de forma significativa, mas **não** substitui a implementação de produção nem os testes em plataformas reais. O gate G4 é considerado **cumprido com limitações declaradas**.
