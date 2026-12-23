# 36 — Artifact index

- **Data:** 2026-12-22
- **Base:** `<REPO>`
- **Hashes:** `PACKAGE-HASHES.md` (fora dos pacotes, para evitar referência circular) e manifesto `evidence/manifests/fp-gov-002-manifest.sha256`.
- **Código-fonte do produto:** permanece no workspace (`crates/`, `tools/`, `apps/`), coberto pelo manifesto; não é duplicado dentro dos zips de evidência.

## 1. Relatórios (docs/governance/fp-gov-002/)

| Arquivo | Conteúdo |
|---|---|
| `00-EXECUTIVE-SUMMARY.md` | Resumo executivo |
| `01-OPERATION-CHARTER.md` | Missão, escopo, restrições |
| `02-BASELINE-RECOVERY.md` | Baseline e verificação de integridade |
| `03-DECISION-REGISTER.md` | Decisões herdadas, novas e abertas |
| `04-FOUNDATION-AUDIT.md` | Auditoria por crate |
| `05-ARCHITECTURE-REVIEW.md` | Revisão transversal |
| `06-SECURITY-THREAT-MODEL.md` | Modelo de ameaça atualizado |
| `07-SECURITY-FINDINGS.md` | Achados de segurança |
| `08-FILESYSTEM-INVARIANTS.md` | Invariantes de FS |
| `09-JOURNAL-INVESTIGATION.md` | Journal J1/J2/J3/J4 |
| `10-RECOVERY-VALIDATION.md` | Validação de recuperação |
| `11-PERFORMANCE-BENCHMARKS.md` | Benchmarks |
| `12-MEMORY-AND-STREAMING.md` | Memória e streaming |
| `13-ACCESSIBILITY-AUDIT.md` | Acessibilidade |
| `14-STACK-COMPARISON.md` | Comparação de stacks |
| `15-ORCA-HUMAN-PROTOCOL.md` | Protocolo humano com Orca |
| `16-MARKET-AND-COMPETITORS.md` | Mercado e concorrentes |
| `17-PRODUCT-DISCOVERY.md` | Segmentos e posicionamento |
| `18-USER-RESEARCH-PROTOCOL.md` | Pesquisa com usuários |
| `19-NAMING-EXPLORATION.md` | Naming |
| `20-DESIGN-DIRECTIONS.md` | Três direções visuais |
| `21-PROTOTYPE-EVALUATION.md` | Avaliação dos protótipos |
| `22-TRUST-AND-SAFETY-UX.md` | Confiança e segurança na UX |
| `23-SIMULATION-RESULTS.md` | 16 cenários |
| `24-LICENSE-AND-SBOM.md` | Licenciamento e SBOM |
| `25-COUNCIL-V1.md` | Conselho de estratégia |
| `26-COUNCIL-V2.md` | Conselho de design |
| `27-COUNCIL-V3.md` | Conselho de engenharia |
| `28-COUNCIL-V4.md` | Contraponto crítico |
| `29-CROSS-DELIBERATION.md` | Contraditório e caminhos |
| `30-DECISION-MATRIX.md` | Matriz ponderada e sensibilidade |
| `31-RISK-REGISTER.md` | Registro de riscos |
| `32-GATE-STATUS.md` | Estado dos gates |
| `33-M1-RECOMMENDATION.md` | Recomendação sobre M1 |
| `34-HUMAN-HOMOLOGATION-PACKET.md` | Pacote de homologação |
| `35-FINAL-REPORT.md` | Relatório final |
| `36-ARTIFACT-INDEX.md` | Este índice |

## 2. Evidências

### 2.1 Manifestos
- `evidence/manifests/baseline-inherited.sha256` (159 arquivos; hash `7f5654ee…`).
- `evidence/manifests/fp-gov-002-manifest.sha256` (gerado no fechamento).

### 2.2 Logs
- `evidence/logs/cargo-test-baseline.log`, `cargo-test-final.log` (97 testes).
- `evidence/logs/clippy-baseline.log`, `clippy-final.log`.
- `evidence/logs/fmt-baseline.log`, `fmt-final.log`.
- `evidence/logs/python-poc-rerun.log` (35 PASS / 224 checks).
- `evidence/logs/playwright-rerun.log` (10 passed).
- `evidence/logs/orca-speech-tauri.log`, `orca-speech-qt.log` (falas reais capturadas).
- `evidence/logs/atspi-qt-compare.log` (árvore AT-SPI do spike Qt).

### 2.3 Benchmarks
- `evidence/benchmarks/bench-rust-gov002.json` (100/1k/10k; 3 reps; J1/J2).
- `evidence/benchmarks/bench-rust-gov002-large.json` (50k/100k/250k; 1 rep).

### 2.4 Protótipos e screenshots
- `evidence/prototypes/preview/index.html` (índice navegável).
- `evidence/prototypes/preview/d1.html`, `d2.html`, `d3.html` (18 estados cada).
- `evidence/prototypes/preview/generation-summary.json`.
- `evidence/screenshots/previews/`: **56 arquivos** = 54 PNGs (`d1|d2|d3-NN-estado.png`) + `contact-sheet.html` + `contact-sheet.png`.
- `evidence/screenshots/prototypes-rerun/`: 13 PNGs dos protótipos da FP-GOV-001 (reprodução).

### 2.5 Resultados de acessibilidade automatizada
- `evidence/axe-preview-results.json` (54 estados, 0 violações).
- `evidence/axe-prototypes-rerun.json` (13 estados, 0 violações).

### 2.6 SBOM
- `evidence/sbom/sbom-rust.cdx.json` (CycloneDX 1.5; 401 componentes + workspace).
- `evidence/sbom/sbom-npm.cdx.json` (CycloneDX 1.5; gerado por `npm sbom`).

### 2.7 Naming
- `evidence/naming-checks.tsv` (24 nomes × DNS/registries/GitHub).

### 2.8 Scripts reproduzíveis
- `evidence/scripts/generate_previews.py` — gera as três direções e 54 painéis.
- `evidence/scripts/capture_previews.mjs` — captura screenshots + axe + contact sheet.
- `evidence/scripts/prototype-axe.mjs` — reprodução axe dos protótipos anteriores.
- `evidence/scripts/naming_checks.py` — verificação preliminar de nomes.
- `evidence/scripts/qt_a11y_compare.py` — spike Qt comparável.
- `evidence/scripts/orca_focus.py`, `orca_focus_qt.py` — foco via AT-SPI para capturar fala do Orca.

## 3. Código e testes (workspace)

| Caminho | Conteúdo |
|---|---|
| `crates/fp-domain` | Tipos puros, identidade, estados, plano, regras |
| `crates/fp-sys` | Única camada `unsafe` (syscalls Linux) |
| `crates/fp-fs` | Resolução ancorada, identidade, rename sem overwrite, volumes |
| `crates/fp-journal` | Journal SQLite, máquina de estados, recovery |
| `crates/fp-core` | Scanner, planner, validação IPC |
| `tools/fp-poc-rs` | Harness experimental, 28 testes de integração, benchmark |
| `apps/desktop` | Spike Tauri/Svelte, IPC mínimo, 10 testes Playwright |
| `Cargo.toml`, `Cargo.lock` | Workspace e lockfile |

## 4. Pacotes de entrega

| Pacote | Conteúdo | Hash |
|---|---|---|
| `FP-GOV-002-EVIDENCE.zip` | Relatórios, evidências, protótipos, screenshots, SBOM, manifesto | `PACKAGE-HASHES.md` |
| `FP-GOV-002-VISUAL-PREVIEWS.zip` | Previews HTML + screenshots + contact sheet | `PACKAGE-HASHES.md` |

## 5. Leitura recomendada

1. `00-EXECUTIVE-SUMMARY.md`
2. `35-FINAL-REPORT.md`
3. `34-HUMAN-HOMOLOGATION-PACKET.md`
4. `13`–`15` (a11y) e `33` (M1)
