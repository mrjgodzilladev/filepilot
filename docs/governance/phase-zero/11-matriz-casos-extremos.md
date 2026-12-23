# Matriz de casos extremos

- **Data:** 2026-12-22
- **Legenda de status:** **PoC PASS** = exercitado no PoC desta fase (ID entre parênteses); **IMPL** = regra implementada no PoC, mas sem cenário dedicado; **PENDENTE** = não testado; **DOC** = limitação documentada por decisão de escopo.
- A ausência de teste não é evidência de que funciona.

## 1. Caminhos, nomes e Unicode

| ID | Caso | Comportamento esperado | Status |
|---|---|---|---|
| E-01 | `..` na origem | Rejeitar | PoC PASS (S08) |
| E-02 | Caminho absoluto | Rejeitar | PoC PASS (S08) |
| E-03 | `..` no destino | Rejeitar | PoC PASS (S08) |
| E-04 | `.` e `//` redundantes | Normalizar | PoC PASS (S08) |
| E-05 | Symlink final na origem | Rejeitar | PoC PASS (S06) |
| E-06 | Diretório symlink no caminho | Rejeitar (NO_SYMLINKS) | PoC PASS (S06) |
| E-07 | Symlink quebrado no destino | Tratar como nome ocupado; não seguir | PoC PASS (S07) |
| E-08 | NFC vs NFD | Preservar bytes; sinalizar colisão normalizada | PoC PASS (X11) |
| E-09 | Caractere invisível / RTL / emoji | Preservar e exibir com cuidado | PoC PASS (X11) |
| E-10 | Newline, aspas, `;`, `$()`, crase, barra invertida, `-` inicial | Operar via `dir_fd`, nunca shell | PoC PASS (X12) |
| E-11 | Nome > 255 bytes | Sinalizar `NAME_TOO_LONG`, não mover | PoC PASS (X12) |
| E-12 | Caminho profundo ~3,3k | Resolver e mover | PoC PASS (X20) |
| E-13 | Caminho > PATH_MAX (~4096) | Resolver componente a componente | PENDENTE (DOC; PoC usa openat2 com path único) |
| E-14 | Colisão por caixa em FS case-insensitive | Sinalizar conflito de portabilidade | PoC PASS (X21, detecção) |
| E-15 | Arquivo vazio | Tratar como conteúdo válido; não sugerir “limpeza” | PENDENTE |
| E-16 | Nome reservado do Windows (`CON`, `NUL`, `COM1`, ADS `:`) | Rejeitar na portabilidade Windows | PENDENTE |
| E-17 | Nome com bytes inválidos em UTF-8 | Exibir escapado, preservar bytes | PENDENTE |

## 2. Tipos de arquivo e links

| ID | Caso | Comportamento esperado | Status |
|---|---|---|---|
| E-18 | Arquivo regular | Operar | PoC PASS (todos) |
| E-19 | Diretório como origem | Rejeitar no MVP | IMPL (`SRC_NOT_REGULAR`) |
| E-20 | FIFO | Rejeitar | PoC PASS (X21) |
| E-21 | Socket / device | Rejeitar | PENDENTE (mesma regra, não exercitado) |
| E-22 | Hardlink | Uma réplica; mover um nome não afeta o outro | PoC PASS (S13) |
| E-23 | Mover nome sobre outro hardlink do mesmo inode | No-op recusado, ambos preservados | PoC PASS (S14) |
| E-24 | Origem ilegível (permissão) | Reportar, não mover | PoC PASS (X21) |
| E-25 | Arquivo somente-leitura | Mover se o diretório permitir; copiar preservando modo | PENDENTE |
| E-26 | Arquivo esparso (sparse) | Preservar buracos na cópia | PENDENTE |
| E-27 | Arquivo > 4 GB | Suportar com streaming e hash incremental | PENDENTE |
| E-28 | Arquivo aberto por outro processo | Sinalizar e não mover por padrão | PENDENTE (P1) |

## 3. Operações, conflitos e falhas

| ID | Caso | Comportamento esperado | Status |
|---|---|---|---|
| E-29 | Destino existe | Conflito; nunca sobrescrever | PoC PASS (S03) |
| E-30 | Destino criado após a prévia | Falhar limpo; preservar ambos | PoC PASS (S04) |
| E-31 | Origem modificada após a prévia | Invalidar | PoC PASS (S05) |
| E-32 | Origem removida externamente | Falhar limpo | PoC PASS (X03) |
| E-33 | Destino removível desconectado | Falhar; origem intacta | PoC PASS (X04, simulado) |
| E-34 | Falha de permissão no destino | Falhar; origem intacta | PoC PASS (X01) |
| E-35 | Falta de espaço | Limpar temporário; origem intacta; journal da falha | PoC PASS (X02, ENOSPC injetado) |
| E-36 | Falha do journal antes do rename | Nada muda; recuperação ABORTED | PoC PASS (X05-A) |
| E-37 | Falha do journal após o rename | Recuperação reconhece COMMITTED | PoC PASS (X05-B) |
| E-38 | Falha do journal entre FS com temp pronto | Recuperação limpa temp e ABORTA | PoC PASS (X05-C) |
| E-39 | Crash após PREPARED | ABORTED, origem intacta | PoC PASS (X06/X17) |
| E-40 | Crash após rename antes do journal | COMMITTED verificado | PoC PASS (S12/X17) |
| E-41 | Crash entre publicação e remoção da origem | AMBIGUOUS_BOTH_EXIST; nada apagado | PoC PASS (S12/X17) |
| E-42 | Crash após remover origem antes do journal | COMMITTED verificado | PoC PASS (X17) |
| E-43 | Reinício da aplicação | Reconciliação automática, sem retry cego | PoC PASS (X06) |
| E-44 | Repetir a mesma operação | Não duplicar; origem ausente detectada | PoC PASS (X07) |
| E-45 | Duas operações concorrentes | Cada item uma vez; uma vence a disputa | PoC PASS (X08) |
| E-46 | Cancelamento no meio | Itens concluídos válidos; restante CANCELLED | PoC PASS (X16) |
| E-47 | Mover para si mesmo | Rejeitar | PoC PASS (S14) |
| E-48 | Movimento real entre FS + desfazer | Copiar/verificar/publicar/remover; undo journalado | PoC PASS (X19) |
| E-49 | Desfazer após destino modificado | Recusar com motivo | PoC PASS (S10) |
| E-50 | Desfazer após origem recriada | Recusar com motivo | PoC PASS (S11) |
| E-51 | Desfazer após destino ausente | Recusar (`DEST_MISSING`) | IMPL |
| E-52 | Diretório de destino inexistente no plano | Sinalizar `DEST_PARENT_MISSING` | IMPL |
|  E-53 | FS somente-leitura / quota excedida | Falhar limpo | PENDENTE |
| E-54 | NFS/SMB | Não prometer semântica de rename; advertir | PENDENTE (DOC) |
| E-55 | Queda de energia | Journal reconciliável; hardware/fsync são premissa | PENDENTE (não simulável sem hardware) |

## 4. Regras e planos

| ID | Caso | Comportamento esperado | Status |
|---|---|---|---|
| E-56 | Regras contraditórias de mesma prioridade | CONFLITO; decisão humana | PoC PASS (X09) |
| E-57 | Prioridade resolve contradição | Regra vencedora explicada | PoC PASS (X09) |
| E-58 | Ciclo de movimentação | Rejeitar com explicação | PoC PASS (X10) |
| E-59 | Cadeia a→b, b→c | Ordem topológica correta | PoC PASS (X10) |
| E-60 | Origem/destino duplicados no plano | Sinalizar duplicidade | IMPL |
| E-61 | Download incompleto | Ignorar por padrão | PoC PASS (S09) |
| E-62 | Regra alterada entre prévia e execução | Fingerprint do plano invalida | PENDENTE |
| E-63 | Plano salvo e retomado após reinício | Revalidar cada item | PENDENTE |

## 5. Escala e recursos

| ID | Caso | Comportamento esperado | Status |
|---|---|---|---|
| E-64 | 100 arquivos | Completar | PoC PASS (X13) |
| E-65 | 1.000 arquivos | Completar | PoC PASS (X14) |
| E-66 | 10.000 arquivos | Completar | PoC PASS (X15: plano 1,62 s, execução 2,35 s, RSS 57,2 MB em Python) |
| E-67 | 100.000+ arquivos | Completar com streaming e UI virtualizada | PENDENTE |
| E-68 | Árvore com milhões de arquivos | Limites, cancelamento, progresso | PENDENTE |
| E-69 | Disco cheio durante journal | Falhar antes de efeito destrutivo | PENDENTE |

## 6. Journal e concorrência

| ID | Caso | Comportamento esperado | Status |
|---|---|---|---|
| E-70 | Leitura concorrente com escrita | WAL permite | PoC PASS (X16 polling + X08) |
| E-71 | Journal em pasta sincronizada/rede | Recusar; WAL não suporta rede | DOC (SQLite WAL) |
| E-72 | Journal corrompido | Detectar, restaurar backup, nunca “adivinhar” | PENDENTE |
| E-73 | Journal adulterado por outro processo do usuário | Detectar inconsistências; não é proteção contra o próprio UID | PENDENTE |

## 7. Plataforma e UI

| ID | Caso | Comportamento esperado | Status |
|---|---|---|---|
| E-74 | Wayland/KDE | UI funcional, foco e atalhos corretos | PENDENTE (UI não construída) |
| E-75 | Leitor de tela na webview | Navegável e anunciado | PENDENTE |
| E-76 | Zoom 200% / contraste | Layout não quebra | PENDENTE |
| E-77 | Windows: caminhos, caixa, ADS, reservados | Semântica própria documentada | PENDENTE |
| E-78 | macOS: normalização e case-insensitive | Semântica própria documentada | PENDENTE |
| E-79 | Tema claro/escuro, movimento reduzido | Respeitar preferências | PENDENTE |

---

## Resumo

- **Exercitados no PoC:** os casos marcados como PoC PASS — 35 cenários, 224 verificações, todas aprovadas em 2026-12-22.
- **Não exercitados:** tudo que depende de UI, Windows/macOS, USB físico, NFS/SMB, queda de energia, > PATH_MAX, 100k+ arquivos.
- **Nenhum caso PENDENTE foi declarado “funciona”.**
