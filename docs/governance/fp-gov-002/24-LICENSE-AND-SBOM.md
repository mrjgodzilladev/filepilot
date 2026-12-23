# 24 — License and SBOM

- **Data:** 2026-12-22
- **Licença candidata:** Apache-2.0 (D2), condicionada a revisão jurídica e de dependências.
- **Nenhuma aprovação jurídica é declarada.** Nenhum pacote foi publicado.

## 1. Comparação das candidatas

| Critério | Apache-2.0 | MIT | MPL-2.0 |
|---|---|---|---|
| Permissividade | Alta | Máxima | Média (copyleft por arquivo) |
| Concessão de patentes | **Explícita** | Ausente | Explícita (parcial) |
| Cláusula de marca | Sim (não concede uso de nome) | Não | Não |
| Obrigação de NOTICE | Sim | Não | Não |
| Compatibilidade com deps MIT/Apache/BSD | Alta | Alta | Alta |
| Complexidade para contribuidores | Média | Baixa | Média |
| Aderência ao ecossistema Rust/JS | Alta | Alta | Menor |

**Recomendação:** Apache-2.0. **Alternativa:** MIT se a prioridade for simplicidade máxima.

## 2. Inventário de licenças (resumo)

- Rust (401 crates no lock): predominantemente MIT OR Apache-2.0; algumas MIT, Apache-2.0 OR MIT, Unicode-3.0, Zlib, BSD-3-Clause, ISC, CC0, Unlicense. **MPL-2.0:** `cssparser`, `cssparser-macros`, `selectors`, `dtoa-short`, `option-ext` (usados sem modificação).
- Nenhuma GPL/AGPL/SSPL observada no grafo Rust.
- npm: Svelte (MIT), Vite (MIT), TypeScript (Apache-2.0), Playwright (Apache-2.0), axe-core (MPL-2.0), Tauri API/CLI (MIT/Apache-2.0). Detalhe no SBOM npm.
- Sistema: WebKitGTK (LGPL-2.1+), GTK3/4 (LGPL-2.1+), libsoup (LGPL-2.1+), SQLite embarcado (domínio público).
- Projeto: Apache-2.0 (pretendida).

## 3. SBOMs gerados

| SBOM | Caminho | Ferramenta | Conteúdo |
|---|---|---|---|
| Rust | `evidence/sbom/sbom-rust.cdx.json` | gerador local a partir de `cargo metadata` | CycloneDX 1.5; 401 componentes de crates + membros do workspace, com purl e licença declarada |
| npm | `evidence/sbom/sbom-npm.cdx.json` | `npm sbom --sbom-format cyclonedx` | CycloneDX do frontend |

Os SBOMs registram componentes e licenças **declaradas pelos pacotes**; não substituem análise jurídica.

## 4. Obrigações a cumprir se Apache-2.0

1. Incluir `LICENSE` (Apache-2.0) e `NOTICE` com atribuições.
2. Preservar avisos de copyright e licença de terceiros.
3. Indicar mudanças em arquivos modificados (quando distribuídos).
4. Não usar o nome/logo do projeto para endossar derivados (sem concessão de marca).
5. Para dependências MPL-2.0: manter os arquivos MPL intactos ou disponibilizar suas modificações.
6. Para bibliotecas LGPL do sistema: link dinâmico, avisos e possibilidade de substituição.
7. Incluir avisos de licença no pacote/instalador.

## 5. Ativos do projeto

- Ícone do spike: gerado originalmente nesta operação (formas geométricas próprias), sem ativos de terceiros.
- Nenhuma fonte externa foi embutida; a UI usa fontes do sistema.
- Nenhum ícone, imagem ou trecho de UI de concorrente foi usado.
- Os protótipos usam apenas HTML/CSS próprios.

## 6. Dependências desconhecidas ou incompatíveis

- **Nenhuma incompatibilidade conhecida** com Apache-2.0 para uso como dependência.
- **Pendências:** revisão jurídica formal, `cargo-deny` em CI, aviso de licenças no instalador, verificação de assets futuros.
- **Risco:** licenças podem mudar em versões futuras; lockfile fixa as atuais.

## 7. Distribuição

- Nenhum binário foi empacotado para distribuição pública nesta operação além do app de spike não publicado.
- Se distribuído: incluir LICENSE, NOTICE, SBOM, avisos LGPL e código-fonte correspondente quando exigido.

## 8. Limitações

Não houve aconselhamento jurídico. A compatibilidade é uma análise técnica preliminar. A escolha final é do proprietário.
