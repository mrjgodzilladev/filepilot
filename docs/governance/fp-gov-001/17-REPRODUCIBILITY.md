# 17 — Reproducibility

- **Data:** 2026-12-22
- **Objetivo:** permitir que outra pessoa (ou o proprietário, em outra sessão) reconstrua e verifique os resultados desta operação.

## 1. Ambiente de referência

| Item | Valor observado |
|---|---|
| SO / kernel | CachyOS Linux, 7.3.7-2-cachyos, x86_64, glibc 2.44 |
| Sessão | Wayland/KDE (necessária para o spike de UI) |
| Rust / Cargo | 1.100.1 |
| Node / npm | 26.13.1 / 12.2.3 |
| Python | 3.14.10 |
| SQLite CLI / embarcado | 3.54.1 / 3.55.0 |
| WebKitGTK | 2.54.4 |
| Orca / AT-SPI | 51.2 / 2.62.2 |
| Chromium | `/usr/bin/chromium` |
| CPUs / RAM | 16 / 30 GiB |

## 2. Lockfiles e versões

- `Cargo.lock` (Rust) e `apps/desktop/package-lock.json` (npm) estão presentes e são a fonte das versões resolvidas.
- Versões de dependências nos manifestos são faixas (`serde = "1"`, etc.); o lockfile fixa o resultado.
- O toolchain do sistema não é fixado por `rust-toolchain.toml`; a versão observada é 1.100.1.
- Dependências de sistema (WebKitGTK, GTK, Orca) não são fixadas pelo projeto.

## 3. Comandos verificados nesta operação

Todos os comandos abaixo foram realmente executados nesta máquina em 2026-12-22.

```bash
# Rust
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo build --release -p fp-poc-rs --bins
cargo build -p fp-desktop
cargo audit

# Frontend
cd apps/desktop
npm install
npm run build
npx playwright test

# PoC Python (evidência arquivada)
cp -r docs/governance/phase-zero/evidencias-poc /tmp/opencode/repro-m0
cd /tmp/opencode/repro-m0 && python3 fp_run.py run

# Benchmarks
target/release/fp-bench --sizes 100,1000,10000 --reps 3 --out /tmp/bench.json
```

Resultados: fmt OK; clippy sem avisos no conjunto padrão; **89 testes Rust**; build release OK; audit 0 vulnerabilidades; build Svelte OK; **10 testes Playwright**; **35 cenários Python**; benchmarks em `12-BENCHMARKS.md`.

Não executados: `npm ci` (foi usado `npm install`), teste com Orca por um humano, Windows/macOS, USB/NFS/SMB, queda de energia.

## 4. O que é determinístico

- Builds Rust reproduzíveis em termos de comportamento (não foi verificada bit-for-bit).
- Testes de unidade e integração: determinísticos, exceto os de concorrência (que verificam invariantes, não ordem).
- Plano de arquivos: determinístico para a mesma entrada (propriedade testada no Python X18; no Rust, testes fixos).
- Benchmarks: **não** determinísticos; medianas variam com a máquina.

## 5. O que não é determinístico

- Tempos e RSS dos benchmarks.
- Ordem de conclusão em testes concorrentes (a asserção é sobre unicidade, não ordem).
- Conteúdo de `results.json` no campo `date`.
- Nomes únicos de fixtures (incluem PID e nanos), mas os caminhos são removidos ao final.
- Árvore AT-SPI: depende da sessão, apps abertos e da propriedade `IsEnabled`.

## 6. Reprodução limpa (passo a passo)

```bash
# 1. Copiar o projeto para uma máquina Linux x86_64 com Rust e Node.
# 2. Verificar pré-requisitos de sistema do Tauri (webkit2gtk-4.1, gtk3, libsoup3).
pkg-config --exists webkit2gtk-4.1 && echo ok

# 3. Rust
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings

# 4. Frontend
cd apps/desktop
npm install
npm run build
npx playwright test

# 5. Tauri (requer sessão gráfica Wayland/X11 para executar)
cd ../..
cargo build -p fp-desktop

# 6. Benchmarks
cargo build --release -p fp-poc-rs --bin fp-bench
target/release/fp-bench --sizes 1000 --reps 3
```

## 7. Verificação de integridade

- Manifesto final: `evidence/manifest-final.sha256` (número de arquivos rastreados; exclui `target/`, `node_modules/`, `dist/`, `test-results/`, `playwright-report/`, `__pycache__` e o próprio manifesto).
- Hash do manifesto final: não é embutido aqui para evitar auto-referência; é calculado no fechamento da operação.
- Baseline da Phase Zero preservada: 37/37 arquivos conferem com `evidence/baseline.sha256`.

## 8. Limitações

- Não há container/ambiente declarativo (Nix, Docker) nesta fase; a reprodutibilidade depende da máquina e das versões de sistema.
- Acessibilidade real com leitor de tela exige sessão gráfica, Orca e uma pessoa; não é totalmente automatizável.
- Resultados de benchmark não são transferíveis entre máquinas.
