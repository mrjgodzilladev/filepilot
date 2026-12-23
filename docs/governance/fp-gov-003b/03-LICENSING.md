# 03 — Licenciamento e atribuições (FP-GOV-003B)

- **Data:** 2026-12-23
- **Fonte:** `fp-gov-003a/evidence/sbom-fp-gov-003a.cdx.json` e
  `license-review.json` (regenerados sem diff).

## 1. Licença do projeto

- **Apache-2.0** declarada no workspace e adotada no `LICENSE` canônico.
- **C3 continua pendente**: a homologação é do proprietário. Nada foi trocado.
- `NOTICE` cobre o trabalho próprio; `THIRD_PARTY_NOTICES.md` cobre terceiros.

## 2. Componentes

| Ecossistema | Componentes | Sem licença declarada | Copyleft forte |
|---|---:|---:|---:|
| Cargo | 394 | 0 | 0 |
| npm | 103 | 0 | 0 |
| **Total** | **497** | **0** | **0** |

## 3. Os 21 componentes sinalizados

| Classe | Quantidade | Detalhe | Obrigação/Decisão |
|---|---:|---|---|
| MPL-2.0 (Cargo) | 5 | `cssparser`, `cssparser-macros`, `dtoa-short`, `option-ext`, `selectors` | Copyleft fraco **por arquivo**: manter aviso e disponibilizar a fonte dos arquivos MPL. Não foram modificados. Nada foi presumido como incompatível. |
| MPL-2.0 (npm, dev) | 14 | `axe-core`, `@axe-core/playwright`, `lightningcss` + alvos | Ferramentas de teste/build; não vão no runtime do app. |
| Dupla licença com opção LGPL | 2 | `r-efi` (`MIT OR Apache-2.0 OR LGPL-2.1-or-later`) | O projeto **escolhe MIT/Apache-2.0**; a opção LGPL não é exercida. Decisão registrada. |

Nenhuma incompatibilidade foi presumida pela simples existência de MPL/LGPL, e
nenhuma compatibilidade foi presumida só pelos metadados. A análise é técnica,
não jurídica.

## 4. Avisos de atribuição

- `THIRD_PARTY_NOTICES.md` gerado do SBOM: 497 componentes, 28 licenças
  distintas, resumo por licença e obrigações específicas.
- **Lacuna declarada:** os textos de licença e as linhas de copyright de cada
  pacote não foram coletados individualmente. Isso é pré-requisito para
  distribuir **binário**, não para publicar o código-fonte.
- Dados Unicode derivados (normalização e tabela de case folding) exigem aviso
  Unicode-3.0.

## 5. Ícone

| Item | Estado |
|---|---|
| Ícone anterior | Origem **não comprovada**; preservado em armazenamento privado com SHA-256 |
| Substituto | `icons/icon.svg` original do projeto + `icon.png` 512×512 gerado com `rsvg-convert` |
| Licença | Apache-2.0, mesma do projeto |
| Redesign de UI | Nenhum; o ícone não é referenciado pela interface |

## 6. Fontes e recursos visuais

- Nenhuma fonte embutida (`@font-face`/`url()` ausentes): usa fontes do sistema.
- Nenhum material de terceiros copiado para a UI.

## 7. Bloqueios de publicação

| Bloqueio | Resolve com |
|---|---|
| C3 não homologada | Decisão do proprietário |
| Textos de licença por pacote | Coleta antes de distribuir binário |
| Origem dos PNGs/ZIPs de evidência | Revisão ou exclusão |
| Parecer jurídico | Fora do escopo de um agente |

O código-fonte pode ser publicado com os avisos atuais; a distribuição de binário permanece bloqueada.
