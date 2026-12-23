# 09 — Unicode na FP-GOV-003B

- **Data:** 2026-12-23
- **Mudança principal:** o case folding deixou de ser heurística
  (`NFC → maiúsculas → minúsculas`) e passou a usar uma tabela de dobras
  especiais derivada da base Unicode do Python.

## 1. Camadas (não confundir)

| Camada | Uso | Nunca usar para |
|---|---|---|
| Normalização NFC/NFD | Chave de pesquisa e colisão de destino | Identidade de arquivo, autorização |
| Case folding Unicode | Comparação textual (pesquisa/colisão) | Decidir se dois nomes são o mesmo objeto |
| Case sensitivity do FS | Comportamento real do filesystem | Substituir por suposição de plataforma |
| Identidade por descritor | `(dev, ino, tamanho, mtime, ctime)` | Derivar do nome |
| Bytes não-UTF8 | Nome real no Unix, preservado | Conversão lossy silenciosa |

## 2. Implementação

- `crates/fp-core/src/casefold.rs`: **297** pares `(codepoint, dobra)` gerados
  por `evidence/scripts/generate_casefold.py` a partir de **Unicode 16.0.0**
  (Python 3.14 / `unicodedata`). Só entram caracteres cujo `casefold()` difere
  de `lower()`.
- `crates/fp-core/src/fold.rs`: `fold_case(text)` = NFC → `to_lowercase` →
  aplicação da tabela especial. Usado pelo planner e pela pesquisa.
- O caminho efetivo **não é reescrito**: `RelPath` continua com os bytes
  originais.

## 3. Casos representativos testados

`ß`/`ẞ` → `ss`; `Straße` → `strasse`; `ς`/`Σ` → `σ`; `ΟΣ` → `οσ`; ligaduras
`ﬁ`/`ﬀ`; `İ` → `i` + ponto combinante; NFC × NFD; idempotência; ASCII puro;
contagem da tabela (297). Na pesquisa: consulta `STRASSE` encontra
`straße.txt`, e `ΟΔΟΣ` encontra `οδος.txt`.

## 4. Diferenças de plataforma (conhecidas; só Linux testado)

| Plataforma | Caixa | Normalização |
|---|---|---|
| Linux ext4/btrfs | Sensível | Preserva bytes |
| macOS APFS | Insensível por padrão | Insensível à normalização |
| macOS HFS+ | Insensível | Armazena NFD |
| Windows NTFS | Insensível | Sem normalização; nomes reservados |

Nenhum teste real foi feito fora do Linux; nenhuma compatibilidade é declarada.

## 5. Limitações

- A tabela é derivada de dados Unicode e depende da versão do Python que a
  gerou; regenerar exige atualizar o teste de contagem.
- Continua sendo uma **aproximação** de `CaseFolding.txt` em casos exóticos,
  embora cubra as dobras que `lower()` não faz.
- Case folding não é equivalente à semântica de case de um FS específico.
- Nomes não-UTF8 são exibidos de forma lossy (mas preservados por bytes).

## 6. Evidência

`cargo test -p fp-core` → 71 testes, incluindo 7 de `fold` e o de pesquisa
`ß/σ`. Cobertura de `fold.rs`: **100%** de linhas.
