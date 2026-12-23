# 16 — Dependency audit

- **Data:** 2026-12-22
- **Ferramentas:** `cargo metadata`, `cargo tree`, `cargo audit` (RustSec DB 2026-12-22), `npm audit`, `npm ls`.
- **Resultado geral:** nenhuma vulnerabilidade conhecida nas dependências resolvidas; nenhuma licença incompatível com Apache-2.0 encontrada para uso como dependência.

## 1. Toolchain observada

| Ferramenta | Versão |
|---|---|
| Rust / Cargo | 1.100.1 |
| Node / npm | 26.13.1 / 12.2.3 |
| SQLite embarcado (libsqlite3-sys 0.41) | 3.55.0 |
| WebKitGTK (sistema) | 2.54.4 |
| glibc | 2.44 |

## 2. Dependências Rust diretas

| Crate | Versão resolvida | Onde | Finalidade | Licença |
|---|---|---|---|---|
| serde | 1.0.230 | domain/journal/core/desktop | Serialização | MIT OR Apache-2.0 |
| serde_json | 1.0.157 | journal/core/desktop/harness | JSON | MIT OR Apache-2.0 |
| thiserror | 2.0.21 | domain/fs/journal/core/harness | Erros tipados | MIT OR Apache-2.0 |
| unicode-normalization | 0.1.26 | core | NFC para colisões | MIT OR Apache-2.0 |
| libc | 0.2.192 | sys | Syscalls Linux | MIT OR Apache-2.0 |
| blake3 | 1.8.9 | fs | Hash de conteúdo | CC0-1.0 OR Apache-2.0 |
| rusqlite | 0.44.0 | journal | SQLite | MIT |
| tauri | 2.13.1 | desktop | Framework desktop | Apache-2.0 OR MIT |
| tauri-build | 2.8.1 | desktop (build) | Build script | Apache-2.0 OR MIT |
| tempfile | 3.27.0 | dev | Fixtures de teste | MIT OR Apache-2.0 |

Nenhuma dependência de rede, HTTP, shell, criptografia de segredo ou parser de documento foi adicionada.

## 3. Dependências transitivas

- **401 crates** em `Cargo.lock` (incluindo o grafo do Tauri).
- `cargo audit`: **0 vulnerabilidades** conhecidas contra 1.683 avisos do RustSec.
- Versões duplicadas observadas (ex.: `bitflags`, `hashbrown`, `getrandom`, `miniz_oxide`, `semver`): custo de build/tamanho, não risco de segurança por si.
- Distribuição de licenças (contagem aproximada de pacotes): majoritariamente `MIT OR Apache-2.0`, `MIT`, `Apache-2.0 OR MIT`, `Unicode-3.0`, `Zlib OR Apache-2.0 OR MIT`.
- **MPL-2.0** (5 pacotes: `cssparser`, `cssparser-macros`, `dtoa-short`, `option-ext`, `selectors`): copyleft em nível de arquivo. Usados sem modificação; se algum arquivo MPL for modificado, as obrigações se aplicam. Compatível com distribuição junto de Apache-2.0.
- Nenhuma licença GPL/AGPL observada no grafo Rust.

## 4. Dependências de sistema (Linux)

| Biblioteca | Versão | Licença | Observação |
|---|---|---|---|
| WebKitGTK 4.1 | 2.54.4 | LGPL-2.1+ / BSD (partes) | Link dinâmico; obrigações de aviso/relink |
| GTK3 / GTK4 | 3.24.52 / 4.24.2 | LGPL-2.1+ | Sistema |
| libsoup | 3.8.1 | LGPL-2.1+ | Sistema |
| SQLite | embarcado 3.55.0 | Domínio público | Compilado via `rusqlite`/`libsqlite3-sys` |

Apache-2.0 é compatível com uso de dependências LGPL por link dinâmico, mantendo avisos e a possibilidade de substituição das bibliotecas. Não foi gerado um pacote de distribuição nesta fase.

## 5. npm (frontend)

Top-level: `@axe-core/playwright 4.14.1`, `@playwright/test 1.66.1`, `@sveltejs/vite-plugin-svelte 7.4.0`, `@tauri-apps/api 2.13.0`, `@tauri-apps/cli 2.13.1`, `svelte 5.63.0`, `typescript 7.1.2`, `vite 8.4.5`.

- `npm audit` (produção e desenvolvimento): **0 vulnerabilidades**.
- `package-lock.json` presente (reprodutibilidade).
- Playwright foi configurado para usar o Chromium do sistema; **nenhum browser foi baixado** pela Playwright nesta operação.
- TypeScript 7.1.2 é usado apenas como ferramenta de desenvolvimento; o build do Vite não depende de typecheck.

## 6. Política de licença

- Licença pretendida do projeto: **Apache-2.0** (D2), pendente de aprovação final do proprietário.
- Critério para novas dependências: licença permissiva (MIT/Apache/BSD/ISC/Zlib/CC0/Unicode) ou MPL-2.0 sem modificação; **proibido** GPL/AGPL/SSPL no núcleo distribuído, salvo decisão explícita.
- Toda nova dependência precisa de: finalidade, versão resolvida, licença, `cargo audit`/`npm audit` e revisão humana.
- Lockfiles (`Cargo.lock`, `package-lock.json`) são versionados.

## 7. Pendências

- `cargo-deny` em CI para política de licenças e bans (não instalado).
- SBOM (CycloneDX) e assinatura de release em M1.
- Auditoria de scripts de instalação npm (nenhum script suspeito observado, mas não formalmente revisado).
- Revisão periódica do RustSec.

## 8. Reprodução

```bash
cargo audit
cargo tree --workspace --duplicates
cargo metadata --format-version 1 | jq '.packages[] | {name, version, license}'
cd apps/desktop && npm audit && npm ls --depth=0
```
