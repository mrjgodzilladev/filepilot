# 10 — Pesquisa Unicode e portabilidade

- **Data:** 2026-12-23
- **Escopo:** nomes de arquivo no Linux (validado) e diferenças conhecidas de
  outras plataformas (não validadas).

## 1. Conceitos que não podem ser confundidos

| Conceito | Uso no FilePilot |
|---|---|
| **NFC/NFD** | Formas de normalização. Usadas só em **chaves de comparação** (pesquisa e colisão de destino), nunca para reescrever o caminho efetivo |
| **Case sensitivity** | Se `A.txt` e `a.txt` são objetos distintos no FS. Linux ext4/btrfs: sim; macOS/Windows: não por padrão |
| **Case folding** | Equivalência de caixa para comparação (mais forte que lowercase: `ß`/`SS`, `ς`/`σ`) |
| **Identidade de arquivo** | `(dev, ino, tamanho, mtime, ctime)` observada por descritor. **Não** deriva do nome |
| **Bytes não-UTF8** | Nome válido no Unix. Preservado por `RelPath`, serializado como `{"$fp-bytes-hex":…}` |

A normalização textual **nunca** substitui a identidade do arquivo.

## 2. Comportamento por plataforma (conhecido; só Linux testado)

| Plataforma | Case | Normalização | Observações |
|---|---|---|---|
| Linux ext4/btrfs/xfs | Sensível | Preserva bytes, sem normalizar | Nomes não-UTF8 válidos; NUL proibido; 255 bytes por componente |
| macOS APFS | Insensível por padrão | Insensível à normalização (preserva a forma usada) | Nome pode conter não-UTF8? APIs Cocoa expõem UTF-8; tratar como não suportado |
| macOS HFS+ | Insensível | Armazena em NFD decomposto | Legado |
| Windows NTFS | Insensível (preserva caixa) | Sem normalização | Nomes reservados (`CON`, `NUL`…), ponto/espaço final, limite por unidade UTF-16 e caminhos longos com prefixo |

Linux foi o único ambiente executado. Windows/macOS não são declarados
suportados.

## 3. O que o código faz hoje

| Regra | Implementação | Teste |
|---|---|---|
| Caminho efetivo preserva bytes | `RelPath` sobre `PathBuf`/bytes do Unix | `persiste_caminhos_nao_utf8`, `nomes_nao_utf8_distintos…` |
| Pesquisa: NFC + minúsculas | `search_key` em `fp-core::query` | `pesquisa_normaliza_nfc_mas_nao_altera_o_caminho` |
| Colisão de destino NFC/NFD | `normalized_key` no planner | `colisao_nfc`, `nfc_e_nfd_coexistem…` |
| Colisão por caixa | `fold_case` = NFC→maiúsculas→minúsculas (aproximação) | `colisao_por_caixa`, `eszett`, `sigma`, `caixa_distinta…` |
| Não reescreve nomes | Nenhuma função de rename automático | Revisão |

## 4. Limitações declaradas

1. `fold_case` **não** é `CaseFolding.txt` completo; cobre `ß/SS` e sigma por composição, mas não
   garante equivalência universal.
2. A chave de pesquisa normalizada pode gerar falso positivo de filtro (dois
   nomes diferentes exibidos igualmente). Isso afeta só a lista, não a identidade
   nem qualquer operação.
3. Não há tratamento especial para o “I” turco nem para todas as expansões de
   caixa.
4. Nomes não-UTF8 são exibidos de forma lossy; a persistência e o IPC são lossless.
5. Nenhum teste em FS que normaliza automaticamente (APFS/HFS+) ou
   case-insensitive (NTFS/APFS).

## 5. Recomendações

- Adotar tabela completa de case folding (backlog P0-4) antes de declarar suporte a
  FS case-insensitive.
- Criar adaptadores por plataforma com testes reais antes de mencionar Windows/macOS.
- Manter a regra: chaves de pesquisa ≠ caminhos efetivos; colisão é **relatada**,
  nunca resolvida por renomeação automática.
