# FilePilot

**FilePilot — open-source desktop filesystem analysis and planning toolkit.**

**Codinome interno.** O nome público ainda não foi decidido (condição C2 da
governança). Não trate "FilePilot" como marca homologada. Versão em inglês:
[README.en.md](README.en.md).

Ferramenta de organização de arquivos para árvores grandes, com operações de
filesystem **ancoradas em descritores** e uma regra acima de todas: não perder
dados do usuário importa mais do que velocidade, quantidade de recursos ou
aparência.

> **Estado: pré-alfa, sem release.** Nenhum binário é distribuído. O executor
> de produção está **bloqueado**. A única superfície funcional integrada é de
> **leitura**.

## O que existe hoje (verificado neste repositório)

| Área | Estado | Evidência |
|---|---|---|
| Varredura somente leitura, sem seguir symlinks, com limites e cancelamento | Funcional | `crates/fp-core/src/scanner.rs` + testes |
| Pesquisa por nome/extensão/tamanho/data/tipo, ordenação e agrupamento | Funcional | `crates/fp-core/src/query.rs` |
| Inventário de armazenamento (hardlinks contados uma vez) | Funcional | `fp-core::query::inventory` |
| Detecção de possíveis duplicatas (tamanho → hash), **nunca apaga** | Funcional | `crates/fp-core/src/duplicates.rs` |
| Planejador com colisões, ciclos, NFC/caixa, ordem topológica | Funcional (puro) | `crates/fp-core/src/planner.rs` |
| Prévia de plano em Markdown + estimativa de espaço | Funcional | `crates/fp-core/src/report.rs` |
| Serviço IPC somente leitura com raízes opacas e caminhos relativos | Funcional | `apps/desktop/src-tauri/src/workspace.rs` |
| Varredura assíncrona com ID de operação, progresso e cancelamento isolado | Funcional | `start_scan`/`scan_status`/`cancel_scan` + testes |
| Casca desktop Tauri v2 + Svelte 5 (demo acessível + painel real) | Funcional em Linux | `apps/desktop/` |
| Journal, claims, recuperação e executor experimental | Laboratório | `crates/fp-journal/`, `tools/fp-poc-rs/` |

## O que está bloqueado ou não existe

- **Executor de produção:** bloqueado até invariantes críticas serem
  demonstradas. O harness experimental não é o produto.
- **Qualquer escrita via IPC:** não existe comando de mover, copiar, renomear,
  apagar ou criar diretório na interface.
- **Delete:** não existe no domínio por decisão de escopo e segurança
  (`OperationKind` só tem `Move`, `Copy`, `Rename`, `Undo`).
- **Undo pela interface, automação, movimentação entre sistemas de arquivos,
  instalador e empacotamento:** não implementados.
- **Windows e macOS:** não testados. As operações ancoradas em descritor
  retornam `UnsupportedPlatform` fora do Linux.

## Segurança em uma frase

O frontend é tratado como não confiável: nenhum caminho absoluto atravessa o
IPC, raízes são abertas pelo operador no backend e identificadas por IDs
opacos, e o componente final é resolvido com `openat2`/`O_NOFOLLOW` a partir do
descritor da raiz. Isso reduz a classe de ataques de symlink e escape de raiz;
**não elimina** TOCTOU entre validação e a syscall final. Leia
[`docs/SECURITY.md`](docs/SECURITY.md) e o
[`threat model`](docs/governance/fp-gov-003/03-THREAT-MODEL.md) antes de confiar
algo a este código.

## Plataformas

- **Linux:** única plataforma validada (CachyOS, kernel 7.3.7, sessão KDE
  Wayland; WebView WebKitGTK). Testes automatizados de UI rodam em Chromium
  como proxy, não em WebKitGTK.
- **Outras:** não declaradas compatíveis.

## Requisitos e build

```bash
# Rust 1.100.1 (edition 2024) e Node 26 foram usados na validação.
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all -- --check

npm --prefix apps/desktop install
npm --prefix apps/desktop run build
npm --prefix apps/desktop run test:a11y
```

Instruções completas, dependências de sistema do Tauri v2 e como rodar o app:
[`BUILDING.md`](BUILDING.md).

## Rodando o painel somente leitura

O operador autoriza raízes na inicialização do processo; o frontend nunca
recebe esses caminhos:

```bash
# via variável de ambiente (separador de caminho do Unix)
FP_WORKSPACE_ROOTS="$HOME/Documentos:$HOME/Downloads" cargo run -p fp-desktop

# ou repetindo --root
cargo run -p fp-desktop -- --root "$HOME/Documentos"
```

O painel "Workspace real" lista as raízes por ID e nome curto, escaneia, pesquisa,
agrupa duplicatas e gera prévia de plano. Nada é movido ou apagado.

## Estrutura do repositório

| Caminho | Papel |
|---|---|
| `crates/fp-domain` | Tipos de domínio: identidade, caminhos escopados, plano, regras, estados |
| `crates/fp-fs` | Operações ancoradas por descritor: resolução, lstat, hash, rename, volume |
| `crates/fp-sys` | Syscalls Linux encapsuladas com `unsafe` auditável |
| `crates/fp-journal` | Journal SQLite, WAL, claims, recuperação |
| `crates/fp-core` | Scanner, planejador puro, consultas, duplicatas, prévia |
| `tools/fp-poc-rs` | Harness experimental de execução e benchmark |
| `apps/desktop` | Tauri v2 + Svelte 5 + TypeScript |
| `docs/governance` | Operações de governança, ADRs, evidências e riscos |

## Testes e benchmarks medidos

- **192 testes Rust**, **35 cenários Python** e **14 testes Playwright**
  passando; axe sem violações sérias/críticas nos estados avaliados.
- Cobertura Rust e de frontend medidas (ver documentos da FP-GOV-003B).
- Execução real do app Tauri/WebKitGTK via WebDriver (10 passos: scan
  assíncrono, progresso, pesquisa, inventário, duplicatas, prévia, cancelamento,
  erro tipado e encerramento) registrada em
  `docs/governance/fp-gov-003b/evidence/logs/`.
- Benchmarks usam **somente fixtures sintéticas**. tmpfs e disco físico local
  são reportados separadamente e **não** representam SSD/HDD não testados.

Tempos em **tmpfs** (não são desempenho de disco):

| Arquivos | Scan | Pesquisa | Inventário | Dup. confirmação | Plano | RSS |
|---:|---:|---:|---:|---:|---:|---:|
| 100 | 0,2 ms | 0,0 ms | 0,0 ms | 0,0 ms | 0,2 ms | 6,6 MB |
| 1.000 | 1,7 ms | 0,1 ms | 0,1 ms | 0,5 ms | 2,3 ms | 10,6 MB |
| 10.000 | 15,1 ms | 0,8 ms | 0,7 ms | 6,9 ms | 26,5 ms | 30,1 MB |
| 50.000 | 76,0 ms | 16,4 ms | 3,9 ms | 55,0 ms | 140,6 ms | 97,5 MB |
| 100.000 | 150,7 ms | 7,5 ms | 7,6 ms | 118,9 ms | 298,1 ms | 189,9 MB |
| 200.000 | 294,2 ms | 65,2 ms | 15,8 ms | 303,2 ms | 608,1 ms | 374,8 MB |

Mediana de 3 repetições até 50k; 1 repetição em 100k/200k. Hardware e
metodologia em
[`docs/governance/fp-gov-003a/09-BENCHMARKS.md`](docs/governance/fp-gov-003a/09-BENCHMARKS.md)
e, para disco físico e formas de árvore, nos documentos da FP-GOV-003B em
[`docs/governance/fp-gov-003b/`](docs/governance/fp-gov-003b/).

## Contribuindo

Leia [`CONTRIBUTING.md`](CONTRIBUTING.md). Contribuições que habilitem operações
destrutivas sem demonstração de invariantes são recusadas.

## Segurança

Não abra issue pública com exploit. Veja [`SECURITY.md`](SECURITY.md).

## Licença

Apache-2.0 ([`LICENSE`](LICENSE), [`NOTICE`](NOTICE)). A confirmação final da
licença é a condição C3 da governança e pertence ao proprietário.
