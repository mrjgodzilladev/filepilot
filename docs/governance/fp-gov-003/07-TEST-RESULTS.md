# 07 — Resultados de testes

- **Data:** 2026-12-23
- **Ambiente:** CachyOS, kernel 7.3.7-2-cachyos, Ryzen 7 5700G (16 threads),
  30 GiB, Rust 1.100.1, Node 26.13.1.
- **Logs brutos:** `evidence/logs/` (este diretório).

## 1. Resumo

| Suíte | Início da 003 | Final da 003 | Resultado |
|---|---:|---:|---|
| Rust (`cargo test --workspace`) | 114 | **172** | **172 passed / 0 failed** |
| Python PoC (35 cenários) | 35 | **35** | **35 PASS / 0 FAIL** |
| Playwright + axe | 10 | **10** | **10 passed** |
| `cargo clippy -D warnings` | limpo | **limpo** | 0 avisos |
| `cargo fmt --check` | limpo | **limpo** | — |
| `cargo audit` | 0 vuln. | **0 vuln.** | 401 crates no lockfile |
| `npm audit` | 0 vuln. | **0 vuln.** | 0 vulnerabilidades |

## 2. Distribuição dos 172 testes Rust

| Pacote | Testes | Novos na 003 |
|---|---:|---:|
| fp-domain | 21 | 0 |
| fp-fs | 4 | 0 |
| fp-journal | 28 | 0 |
| fp-core | 62 | **37** |
| fp-poc-rs | 38 (1 unit + 29 M0 + 8 gov003) | **8** |
| fp-desktop | 19 | **13** |
| fp-sys | 0 | 0 |
| **Total** | **172** | **58** |

## 3. Testes novos e o que cobrem

### fp-core (37)

- `query` (13): lista vazia; nome sem caixa; extensão com ponto/caixa; limites
  inclusivos de tamanho e data; tipo; ocultos explícitos; ordenação determinística
  com desempate; agrupamento por extensão/tipo; extensão não-UTF8 sem colisão;
  hardlink contado uma vez; arquivos grandes ordenados; consulta sem I/O.
- `duplicates` (9): colapso de hardlink; confirmação por hash; erro rebaixa para
  “mesmo tamanho”; limite de hashing; limite de tamanho de arquivo; limite de
  grupos explícito; arquivos vazios; hashes distintos não viram grupo; diretórios
  e symlinks ignorados.
- `report` (6): plano vazio; contagem por status/risco; espaço para cópia e move
  entre raízes; caminho não-UTF8 marcado; pipe/quebra de linha não quebram a
  tabela; determinismo.
- `scanner` (9): diretório vazio; árvore + exclusões; symlink externo/circular
  não seguido; hardlinks; cancelamento; limite de entradas; profundidade;
  permissão negada vira erro; limite de erros.

### fp-desktop (13)

Recusa de `/` e arquivo comum; IDs estáveis sem caminho absoluto; scan sem
seguir symlink e cache; pesquisa/limite; filtros inválidos rejeitados; inventário;
duplicatas sem apagar; arquivo removido após snapshot vira erro de hash; não-UTF8
no DTO; prévia explica conflito e não executa; self-move e nome desconhecido;
traversal/absoluto/campo extra não desserializam; permissões negadas viram erro.

### fp-poc-rs (8, `tests/fp_gov_003.rs`)

Diretório e arquivo vazios; arquivo esparso grande hasheado por fd; mutação e
remoção durante o scan (sem pânico; snapshot obsoleto detectado por `Drift`);
symlink externo/circular; nomes não-UTF8 distintos; NFC/NFD coexistem e colidem
no destino; caixa distinta colide em destino case-insensitive; hardlink não é
duplicata.

## 4. Frontend

- `npm run build`: sucesso (122 módulos; bundle ~78,8 kB / 29,3 kB gzip).
- `npm run test:a11y`: **10 passed**. Cobre axe (sem violações sérias/críticas),
  skip link, teclado na tabela e árvore, diálogo com foco contido/Escape, lista
  virtualizada, 200% de texto em 320 px sem overflow, alto contraste, movimento
  reduzido e foco visível.
- O painel novo declara explicitamente o “modo navegador” quando não há backend
  Tauri; o caminho IPC real é coberto por testes Rust, não por Playwright.

## 5. Falhas observadas durante a operação (corrigidas)

| Ocorrência | Correção |
|---|---|
| Empréstimos temporários em testes de `query` | `let entries = sample();` antes do filtro |
| Teste de tabela contava pipes escapados | Contagem de separadores `" | "` e conteúdo escapado |
| Fixture de symlink estava dentro da raiz e contava 5 arquivos | Raiz externa separada (`TempTree` adicional) |
| Teste supunha `Cycle` ao mover para o próprio diretório | Comportamento real é `SelfMove`; teste corrigido para o real |
| Teste de mutação durante scan dependia da ordem de `readdir` | Mutação adicional após o scan torna a obsolescência determinística |
| Aviso Svelte de `tabindex` em `<pre>` | Região rolável focável documentada com ignore explícito |
| Overflow horizontal em 320 px após aninhar painel com padding | Seção sem a classe `panel`; teste voltou a passar |

Nenhuma falha foi escondida ou convertida em teste trivial.

## 6. Não testado (declarado, não simulado)

- Windows e macOS; WebKitGTK real (usa Chromium como proxy).
- Teste humano com Orca/leitor de tela.
- Queda de energia real, disco com falha física, USB/NFS/SMB.
- Wayland real com ferramentas AT-SPI (o ambiente é Wayland, mas não houve teste humano).
- Cancelamento na UI (a API existe; não há botão).
- Cobertura de código medida (`cargo-llvm-cov` ausente).

## 7. Reprodutibilidade

Os comandos estão em `BUILDING.md`. As fixtures são criadas e removidas por
`Drop`; os benchmarks usam tmpfs e são reprodutíveis em escala, não em
milissegundos exatos.
