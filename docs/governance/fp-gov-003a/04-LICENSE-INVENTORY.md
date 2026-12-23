# 04 — Inventário de licenças

- **Data:** 2026-12-23
- **Dados brutos:** `evidence/license-review.json`
- **SBOM:** `evidence/sbom-fp-gov-003a.cdx.json` (ver `05-SBOM`)
- **Gerador:** `evidence/scripts/generate_sbom.py` (metadados reais, não parecer jurídico)

## 1. Licença do projeto

- **Apache-2.0**, declarada no `Cargo.toml` do workspace e em todos os pacotes
  do workspace, e adotada no `LICENSE` (texto canônico Apache 2.0, 202 linhas,
  SHA-256 `cfc7749b…`).
- `NOTICE` preparado com atribuição ao proprietário.
- **C3 continua pendente**: o proprietário ainda deve confirmar a licença final.
  Nada foi trocado unilateralmente.

## 2. Componentes inventariados

| Ecossistema | Componentes | Fonte |
|---|---:|---|
| Cargo (crates externos) | **394** | `cargo metadata` sobre `Cargo.lock` |
| npm (inclui dev) | **103** | `package-lock.json` v3 |
| **Total** | **497** | — |

Pacotes do próprio workspace (7) não entram como dependências: são cobertos
pelo `LICENSE` raiz.

## 3. Distribuição das licenças (texto declarado)

| Licença declarada | Componentes |
|---|---:|
| MIT OR Apache-2.0 | 170 |
| MIT | 144 |
| Apache-2.0 OR MIT | 47 |
| Apache-2.0 | 30 |
| MPL-2.0 | 19 |
| Unicode-3.0 | 18 |
| Zlib OR Apache-2.0 OR MIT | 16 |
| MIT/Apache-2.0 (expressão não SPDX) | 13 |
| Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT | 5 |
| Unlicense OR MIT | 4 |
| outras permissivas | … |

Nenhum componente ficou **sem licença declarada**. Nenhum componente com
**copyleft forte** (GPL/AGPL/SSPL) foi encontrado.

## 4. Sinalizados para revisão (21)

| Classe | Componentes | Observação |
|---|---|---|
| MPL-2.0 (Cargo) | 5: `cssparser`, `cssparser-macros`, `dtoa-short`, `option-ext`, `selectors` | Copyleft fraco por arquivo; não foram modificados |
| MPL-2.0 (npm, dev) | 14: `axe-core`, `@axe-core/playwright`, `lightningcss` + alvos | Ferramentas de teste/build |
| Dupla licença com opção LGPL | 2: `r-efi` | Pode-se escolher MIT/Apache; registrar a escolha |

Obrigações práticas: manter os avisos de copyright, disponibilizar o SBOM, e se
algum arquivo MPL for modificado, publicar a fonte modificada daquele arquivo.
Nenhuma modificação de dependência foi feita.

## 5. Recursos não-código

| Recurso | Licença/origem | Estado |
|---|---|---|
| Fontes | Nenhuma embutida (usa fontes do sistema) | OK |
| Imagens/ícones | `apps/desktop/src-tauri/icons/icon.png` sem origem documentada | **REVIEW REQUIRED** |
| Screenshots de protótipo | Produzidos no projeto | Sanitização/inspeção pendente |
| Documentação externa | Citada nos docs; nenhum material copiado | OK |
| Fixtures de terceiros | Nenhuma | OK |

## 6. Limitações da análise

- Baseada em metadados declarados, não em leitura dos arquivos `LICENSE` de
  cada pacote.
- Não é parecer jurídico.
- Expressões como `MIT/Apache-2.0` não são SPDX válido; foram registradas como
  texto.
- Versões refletem o lockfile de 2026-12-23.
- Dependências de desenvolvimento npm estão incluídas (scope `excluded`).

## 7. Bloqueios de publicação

Bloqueiam a publicação até resolução: licença do projeto não confirmada (C3),
origem do ícone não documentada, e eventuais pacotes MPL cuja obrigação de
atribuição não esteja coberta. Não há bloqueio por copyleft forte.
