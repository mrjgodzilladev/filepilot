# 20 — Master report (FP-GOV-001 / M0)

- **Projeto:** FilePilot (codinome interno)
- **Proprietário:** MRJGodzilla
- **Operação:** FP-GOV-001 — M0 Foundation, Safety & Platform Validation
- **Data:** 2026-12-22
- **Ambiente:** CachyOS Linux, KDE/Wayland, Rust 1.100.1, Node 26.13.1, Python 3.14.10, WebKitGTK 2.54.4
- **Classificação:** **PRONTO COM RESSALVAS**
- **M1:** **NÃO INICIADO** (bloqueado até homologação humana G9)

---

## 1. Por que "pronto com ressalvas"

**Pronto:** baseline recuperada e preservada; decisões D1–D10 registradas; arquitetura modular implementada; núcleo de domínio independente de UI; primitivas de FS ancoradas; journal com máquina de estados e recovery; 89 testes Rust; benchmarks; IPC mínimo; protótipos A/B; 21 relatórios; evidências com hashes.

**Ressalvas:** (a) acessibilidade real com leitor de tela **não foi homologada** por humano; (b) pesquisa com usuários **não foi executada**; (c) nome, licença final e stack dependem de decisão do proprietário; (d) vários casos extremos (USB, NFS, queda de energia, Windows/macOS, > PATH_MAX, 100k com journal) permanecem não testados; (e) V1–V4 são perspectivas simuladas, não pareceres independentes de pessoas reais.

Nenhuma ressalva invalida o trabalho produzido; várias impedem release e algumas impedem M1.

---

## 2. Gates

| Gate | Critério | Status | Evidência |
|---|---|---|---|
| G0 | Baseline recuperada e preservada | **PASSA** | `00-BASELINE-AUDIT.md`; 37/37 hashes |
| G1 | Decisões e escopo reconciliados | **PASSA** | `01-OWNER-DECISIONS.md` |
| G2 | Spike de acessibilidade e stack avaliados | **PARCIAL** | `02`, `03`; a11y humana pendente |
| G3 | Modelo de segurança e concorrência definidos | **PASSA** | `05`, `06`, `07`, `08`, `09` |
| G4 | Journal e recovery analisados experimentalmente | **PASSA** | 19 testes de journal; crash/recovery; PoC |
| G5 | Testes de fundação reproduzidos | **PASSA** | 89 Rust; 35 Python; 10 Playwright |
| G6 | Arquitetura M0, protótipos e qualidade avaliados | **PASSA COM RESSALVAS** | `04`, `13`; design não homologado |
| G7 | Parecer consolidado dos quatro conselhos | **SIMULAÇÃO CONCLUÍDA** | `18-COUNCIL-REVIEW.md` |
| G8 | Evidências e relatório final | **PASSA** | este documento; `evidence/` |
| G9 | Homologação humana | **PENDENTE** | aguarda o proprietário |

---

## 3. O que foi entregue

### Código e testes

- Workspace Rust com 5 crates de produto + harness experimental + app Tauri.
- `unsafe` isolado em `fp-sys`; todos os demais crates com `deny(unsafe_code)`.
- **89 testes Rust** (16 domínio, 3 fs, 19 journal, 21 core, 24 integração do harness, 6 IPC).
- **35 cenários / 224 verificações** do PoC Python reproduzidos.
- **10 testes Playwright** de acessibilidade no frontend.
- `cargo clippy --workspace --all-targets -- -D warnings` limpo no conjunto padrão; `cargo fmt` aplicado.

### Evidência de segurança

- `renameat2(RENAME_NOREPLACE)` sem fallback silencioso.
- Resolução `openat2(RESOLVE_BENEATH|NO_SYMLINKS|NO_MAGICLINKS)` com fallback `O_NOFOLLOW`.
- Journal SQLite WAL/`synchronous=FULL`, CAS de estados, recovery idempotente, backup e detecção de corrupção.
- Movimento entre FS **bloqueado** no MVP, testado.
- Executor experimental confinado a fixtures por guard de caminho.

### Documentação

- 21 relatórios em `docs/governance/fp-gov-001/` (00–20).
- Protótipos A/B: 13 estados, screenshots, axe sem violações WCAG A/AA.
- 20 nomes avaliados preliminarmente.
- Plano de pesquisa com 8–12 participantes (não executado).

---

## 4. Testes executados

| Suíte | Resultado |
|---|---|
| Rust workspace | 89 passed / 0 failed |
| PoC Python (35 cenários) | 35 PASS / 0 FAIL / 224 checks |
| Playwright/Chromium | 10 passed |
| axe nos protótipos (13 estados) | 0 violações WCAG A/AA |
| AT-SPI no app Tauri | árvore de 280 nós; diálogo e rádio operados; texto estático não exposto |
| `cargo audit` | 0 vulnerabilidades (401 crates) |
| `npm audit` | 0 vulnerabilidades |
| Benchmarks Rust | 100/1k/10k completos; 100k scan/hash/plan |

## 5. Simulações e resultados não reais

- ENOSPC injetado, desconexão de volume por renomeação, falha de journal injetada, crash de processo (não queda de energia), perspectivas V1–V4 e personas.
- Benchmarks em tmpfs com arquivos minúsculos; não representam HDD, arquivos grandes ou a UI.
- Números do PoC Python **não** são comparáveis diretamente com os do Rust.

## 6. Limitações conhecidas

1. Acessibilidade real com Orca não validada por humano; WebKitGTK não expõe texto estático como texto acessível sem nomes explícitos.
2. Sem teste de teclado real no webview (não há injeção de teclado Wayland disponível).
3. Sem Windows/macOS, USB real, NFS/SMB, FUSE, queda de energia, > PATH_MAX, 100k com journal.
4. TOCTOU residual entre revalidação e rename: detectável, não eliminável por nome.
5. Journal domina o custo de execução e cresce com eventos; retenção/compactação pendente.
6. RSS de 185 MB em 100k sugere necessidade de streaming para 1M.
7. Sem pesquisa com usuários; valor e disposição de uso são hipóteses.
8. Nome e licença não homologados.

---

## 7. Conselhos V1–V4 (síntese)

| Perspectiva | Parecer | Principal preocupação |
|---|---|---|
| V1 Estratégia | Continuar com condições | Valor de mercado não validado; sustentação indefinida |
| V2 Experiência | Cauteloso | A11y da webview; densidade de A |
| V3 Engenharia | Fundação sólida | Custo do journal; escala; plataformas ausentes |
| V4 Risco | Sem bloqueio para M0; bloqueios para release | TOCTOU, corrupção, teste humano, premissas não validadas |

Divergências registradas: homologação da stack (pendente), pesquisa antes de M1 (pendente), nome, licença, direção visual, otimização do journal.

---

## 8. Recomendações para M1

Somente após G9:

1. **Sessão humana de Orca** no spike (teclado, tabela, árvore, diálogo, lista virtualizada, zoom, alto contraste). Se falhar de forma estrutural, decidir entre manter Tauri com nomes explícitos ou migrar para PySide6.
2. **Pesquisa com 8–12 usuários** usando os protótipos (autorização necessária).
3. Aprovar nome, licença e escopo P0.
4. M1 restrito a **scan + regras + prévia explicada + UI somente leitura**, sem executor de produção.
5. Manter os limites: sem delete, scripts, entre-FS ou automação irrestrita.
6. Antes de M2: ampliar testes de corrupção/recuperação e medir retenção do journal.

## 9. Decisões do proprietário necessárias

1. Homologar a stack Tauri após o teste humano de Orca? (Recomendação: aguardar o teste.)
2. Autorizar a pesquisa com usuários?
3. Nome público: Filedger, Quaystone, Foldwright, Rhumb, Filewright ou nova rodada?
4. Confirmar Apache-2.0?
5. Aprovar o escopo P0?
6. Manter entre-FS bloqueado no MVP e automação fora?
7. Autorizar G9 e o início de M1?

## 10. Encerramento

A fundação M0 está implementada, testada e documentada. A acessibilidade e o valor de produto exigem validação humana antes de M1. Não há evidência de perda de dados nos cenários executados, mas também não há evidência suficiente para declarar o produto seguro para uso real.

**Classificação: PRONTO COM RESSALVAS.** Aguardo a decisão humana.
