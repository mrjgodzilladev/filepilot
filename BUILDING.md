# Como compilar e executar

Este documento descreve apenas o que foi realmente exercitado neste repositório.
Onde algo não foi verificado, está dito.

## Ambiente validado

| Item | Valor observado |
|---|---|
| Sistema | CachyOS (Linux), kernel 7.3.7-2-cachyos |
| CPU / RAM | AMD Ryzen 7 5700G (16 threads) / 30 GiB |
| WebView | WebKitGTK (Tauri v2 no Linux) |
| Rust | 1.100.1, edition 2024 |
| Node / npm | 26.13.1 / 12.2.3 |
| Fixtures de teste | `/tmp/opencode` (tmpfs) e `/dev/shm` |

Windows e macOS **não** foram testados. O código de filesystem ancorado em
descritor é Linux-only e retorna erro explícito em outras plataformas.

## Dependências de sistema (Linux)

O build desktop usa Tauri v2 e WebKitGTK. Em distribuições com `apt`, a lista
usual é:

```bash
sudo apt install build-essential curl wget file libssl-dev libxdo-dev \
  libwebkit2gtk-4.1-dev libayatana-appindicator3-dev librsvg2-dev
```

Neste ambiente (Arch/CachyOS) as bibliotecas já estavam instaladas; nenhum
pacote foi adicionado durante a operação. Consulte a documentação oficial do
Tauri v2 para a sua distribuição: <https://v2.tauri.app/start/prerequisites/>.

## Rust

```bash
cargo build --workspace          # build de desenvolvimento
cargo test --workspace          # 172 testes na validação registrada
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all -- --check
cargo audit                     # avisos do RustSec (0 na validação)
```

Para um teste isolado:

```bash
cargo test -p fp-core
cargo test -p fp-poc-rs --test fp_gov_003
```

## Frontend desktop

```bash
npm --prefix apps/desktop install
npm --prefix apps/desktop run build
npm --prefix apps/desktop run test:a11y   # Playwright + axe (10 testes)
```

O servidor de desenvolvimento do Vite escuta em `http://localhost:1420`. Fora
do Tauri, o painel de workspace declara "modo navegador" e não chama IPC.

## Aplicativo desktop

```bash
# autorizando raízes pelo operador (o frontend nunca vê estes caminhos)
FP_WORKSPACE_ROOTS="$HOME/Documentos:$HOME/Downloads" cargo run -p fp-desktop
cargo run -p fp-desktop -- --root "$HOME/Documentos"
```

O bundle/instalador está desativado (`bundle.active = false`).

## Harness experimental (laboratório)

Só opere em fixtures sintéticas descartáveis. Os helpers recusam caminhos fora
de `/tmp/opencode` e `/dev/shm/fp-m0-rs-*`.

```bash
# benchmark com fixtures sintéticas
cargo run --release --bin fp-bench -- --sizes 100,1000,10000 --reps 3

# journal/executor experimental (não é o produto)
cargo run -p fp-poc-rs -- --help
```

## Variáveis de ambiente

| Variável | Uso |
|---|---|
| `FP_WORKSPACE_ROOTS` | Raízes autorizadas do app desktop (separadas por `:` no Unix) |
| `FP_FIXTURE_BASE` | Base das fixtures de teste (precisa ser temporária) |
| `PLAYWRIGHT_CHROMIUM` | Executável do Chromium para os testes de UI, se necessário |

## Limitações conhecidas do build

- `apps/desktop/dist/` é uma saída de build versionada no estado atual; rode
  `npm run build` depois de mudar o frontend.
- A WebView real é WebKitGTK; o Playwright usa Chromium como proxy. Diferenças
  de acessibilidade entre os dois não são detectáveis por esses testes.
- Nenhum teste roda em Windows/macOS, em disco externo, rede (NFS/SMB) ou com
  queda de energia real.
