# 02 — Baseline recovery

- **Data:** 2026-12-22
- **Operação:** FP-GOV-002
- **Projeto:** `<REPO>`
- **Autoridade:** MRJGodzilla

## 1. Localização e estado Git

| Item | Observação |
|---|---|
| Raiz do projeto | `<REPO>` (verificada por `pwd`) |
| Repositório Git | **Não existe**. `git status` → "não é um repositório git". Sem HEAD, branch, working tree ou remotos. |
| Consequência | A preservação é verificada por manifesto SHA-256, não por Git. Nenhum commit/tag/push foi criado. |

## 2. Manifesto herdado

O hash informado no relatório da FP-GOV-001 é o SHA-256 **do arquivo de manifesto**, não um hash agregado dos artefatos:

```
9991af854a64bf394b36e33f9091082fde42508555cb068db7fa7f1229f17891  docs/governance/fp-gov-001/evidence/manifest-final.sha256
```

Verificação: `sha256sum -c` sobre os 158 caminhos listados → **158/158 SUCESSO**. Nenhuma divergência material.

> O manifesto não se auto-referencia (o próprio arquivo é excluído da lista).

## 3. Verificação da Phase Zero

`sha256sum -c docs/governance/fp-gov-001/evidence/baseline.sha256` → **37/37 SUCESSO**.

Conteúdo conferido: documentos 00–19, README, 7 ADRs, PoC Python, `results.json`, `run.log`.

## 4. Baseline própria da FP-GOV-002

Gerada antes de iniciar experimentos, em `evidence/manifests/baseline-inherited.sha256`:

- **159 arquivos** = 158 do manifesto herdado + o próprio manifesto herdado.
- Hash do arquivo de manifesto: `7f5654eea44659f779ebb1bfe19f1d1e2b222202c8a44eb2b2ed1708c310e982`.
- Excluídos: `target/`, `node_modules/`, `apps/desktop/dist/`, `test-results/`, `playwright-report/`, `__pycache__/`, `*.pyc` e o novo `docs/governance/fp-gov-002/`.
- Verificação: **159/159 SUCESSO**.

## 5. Estrutura recuperada

| Área | Estado herdado |
|---|---|
| Workspace Rust | `Cargo.toml` com membros de `crates/*`, `tools/*` e `apps/desktop/src-tauri`; `Cargo.lock` presente |
| Crates | `fp-domain`, `fp-sys`, `fp-fs`, `fp-journal`, `fp-core` |
| Harness | `fp-poc-rs` (executor experimental, 24 testes de integração na baseline, bench `fp-bench`) |
| App | `apps/desktop` (Tauri 2.13.1, Svelte 5, Vite 8, `package-lock.json`) |
| Relatórios | `docs/governance/fp-gov-001/` com 00–20 e 7 ADRs da fase zero |
| Evidências | logs AT-SPI, benchmarks, axe dos protótipos, scripts, manifestos |
| Decisões | D1–D10 em `fp-gov-001/01-OWNER-DECISIONS.md` |
| Protótipos | `direcao-a.html`, `modo-b.html`, 13 screenshots |
| Restrições | M1 bloqueado; sem executor de produção exposto; sem delete/scripts/entre-FS no MVP |

## 6. Estado dos testes na baseline

Reproduzidos nesta operação antes de qualquer alteração:

| Suíte | Resultado |
|---|---|
| `cargo test --workspace` | 89 passed / 0 failed |
| PoC Python (35 cenários) | 35 PASS / 224 verificações |
| Playwright/Chromium | 10 passed |
| axe nos 13 estados dos protótipos | 0 violações WCAG A/AA |
| `cargo clippy -- -D warnings` | limpo |
| `cargo fmt --check` | limpo |

Logs em `evidence/logs/`.

## 7. Divergências e reconciliação

Nenhuma divergência material. Observações menores:

1. `target/` e `apps/desktop/node_modules/` existem como artefatos de build (excluídos dos manifestos).
2. O ambiente reiniciou durante a operação, limpando `/tmp/opencode` (inclusive um venv local do spike Qt). Nenhum arquivo do projeto foi perdido; o venv é recriado localmente.
3. A propriedade transitória `org.a11y.Status IsEnabled` é de sessão, não persistente.

## 8. Gate G0

**PASSA.** Baseline localizada, documentada, verificada e preservada; nenhuma alteração antes da conferência.
