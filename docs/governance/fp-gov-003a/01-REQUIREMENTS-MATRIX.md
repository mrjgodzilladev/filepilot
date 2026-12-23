# 01 — Matriz de requisitos da FP-GOV-003A

Estados: **A** atendido com evidência; **A/P** atendido em uma dimensão e parcial no todo;
**P** parcial; **B** bloqueado; **N** não aplicável.

| # | § | Requisito | Estado | Evidência / lacuna |
|---:|---|---|---|---|
| 1 | 0 | Continuar preservando baseline e restrições | **A** | `00-BASELINE`; manifestos verificados |
| 2 | 0 | Não autorizar executor, deploy, exposição pessoal ou destrutivo | **A** | Nada publicado; nenhum comando de escrita novo |
| 3 | 1 | Confirmar todos os dados relatados | **A** | `00-BASELINE` §1 |
| 4 | 2 | Executar, não apenas planejar | **A** | Código, testes, benchmarks, Git, E2E real |
| 5 | 2 | Diante de bloqueio: causa raiz, alternativas, experimento, validação, preservação | **A/P** | Executor: investigação herdada; sem experimento novo de TOCTOU/lease/WAL |
| 6 | 2 | Não reduzir critérios de segurança para subir percentual | **A** | Nenhuma capacidade destrutiva habilitada |
| 7 | 2 | Não repetir tentativas improdutivas | **A** | Bloqueios humanos registrados, não martelados |
| 8 | 3 | Ler e recuperar relatórios, manifestos, C1–C6, ADRs, riscos, naming | **A/P** | Documentos centrais lidos/escritos; leitura integral de cada página não é demonstrável |
| 9 | 3 | Verificar manifestos e explicar divergências | **A** | 003: 29/29; projeto 422/422 na abertura |
| 10 | 3 | Preservar históricos e criar camada 003A | **A** | Nada selado foi alterado; este diretório |
| 11 | 4 | Investigar e classificar todos os candidatos | **A** | `02-EXPOSURE-AUDIT`; `evidence/exposure-classification.json` |
| 12 | 4 | Inspecionar caminhos, nomes, usuários, IDs, credenciais, tokens, chaves, configs, logs, screenshots, fixtures, backups, binários, metadados, relatórios, docs | **A/P** | Metadados EXIF de 100 PNG não auditados |
| 13 | 4 | Produzir versões sanitizadas | **A/P** | 22 textos; PNG/ZIP pendentes de revisão humana |
| 14 | 4 | Preservar originais em armazenamento privado fora do Git público | **A** | Originais fora do índice (`.git/info/exclude`); arquivo de baseline privado |
| 15 | 4 | Não expor informação privada no relatório de sanitização | **A** | `03-SANITIZATION-REPORT` usa placeholders |
| 16 | 5 | Inventariar crates, npm, transitivas, Tauri, assets, fontes, código, fixtures, docs, build | **A/P** | 497 componentes; ícone sem origem documentada; nenhuma fonte embutida |
| 17 | 5 | Verificar compatibilidade de licenças | **A/P** | Triagem técnica: 0 copyleft forte; não é parecer jurídico |
| 18 | 5 | Produzir SBOM SPDX/CycloneDX | **A** | CycloneDX 1.5, 497 componentes |
| 19 | 5 | Preparar avisos de atribuição | **P** | `NOTICE` pronto; obrigações MPL/Unicode/Zlib a revisar |
| 20 | 5 | Bloquear componente de origem/licença indeterminada | **A** | Publicação bloqueada até C3 e revisão do ícone |
| 21 | 6 | Confirmar que não está dentro de outro repositório | **A** | `git rev-parse` falhou até `/` |
| 22 | 6 | Baseline recuperável antes do Git | **A** | Arquivo privado em `/tmp/opencode`, SHA-256 em `12-GIT-REPORT` |
| 23 | 6 | Preparar/revisar `.gitignore` e exclusões | **A** | `.gitignore` + `.git/info/exclude` (130 caminhos) |
| 24 | 6 | `git init` após verificar raiz e política | **A** | `main`, 2 commits |
| 25 | 6 | Verificar identidade sem configurar fictícia | **A** | Identidade global real; nada inventado |
| 26 | 6 | Inspecionar candidatos, sem `git add .` | **A** | Pathspecs explícitos + cruzamento com classificação |
| 27 | 6 | Commits coerentes, sem histórico retroativo/datas simuladas | **A** | Dois commits reais; nenhuma data alterada |
| 28 | 7 | Confirmar nome, conflitos, sem renomear | **A/P** | Repo livre; GitHub concorrido; npm ocupado; sem parecer de marca |
| 29 | 7 | Preparar README, LICENSE, CONTRIBUTING, SECURITY, CHANGELOG, ROADMAP, Actions, templates, instalação, arquitetura, limitações, política de vulnerabilidade | **A** | Arquivos na raiz, `docs/` e `.github/` |
| 30 | 7 | README honesto (funciona/testado/não funciona/plataformas/bloqueios/execução/contribuição) sem declarar estabilidade ou multiplataforma | **A** | `README.md` |
| 31 | 7 | Preparar remoto e plano condicionados à aprovação; não encerrar a fabricação | **A** | `13-PUBLICATION-PLAN`; nenhum remoto criado |
| 32 | 8 | Diferenciar testes diretos, mock, navegador, Tauri real e WebKitGTK | **A** | `06-IPC-REPORT` §1 |
| 33 | 8 | Priorizar contratos, serde, validação, erros, inconsistências, cancelamento, progresso, eventos, timeout, concorrência, encerramento | **A/P** | Erros são `String`; sem eventos/timeout; sem `join` no encerramento |
| 34 | 8 | Usar mocks no frontend sem chamá-los de integração Tauri | **A** | `ipc-mock.spec.ts` declarado como mock |
| 35 | 8 | Executar o app real e validar ponta a ponta se o ambiente permitir | **A** | Tauri/WebKitGTK real via WebDriver |
| 36 | 9 | Async com ID, progresso, cancelamento, limites, backpressure, memória, limpeza, eventos atrasados, isolamento | **A/P** | Polling sem fila de eventos (por desenho); sem `join` explícito |
| 37 | 9 | Não bloquear a UI; cancelamento isolado; sem escrita no IPC | **A** | `start_scan` retorna imediatamente; teste de isolamento; nenhum comando de escrita |
| 38 | 10 | Investigar e medir cobertura quando possível; priorizar módulos; sem testes artificiais; diferenciar linhas/branches/comportamento | **A** | 82,12% de linhas; dups 100%; branches indisponível para Rust |
| 39 | 10 | Não declarar cobertura sem ferramenta | **A** | Medida de verdade; nenhuma invenção |
| 40 | 11 | Preservar histórico, novas fixtures, escalas 100–200k | **A** | 100/1k/10k/50k/100k/200k |
| 41 | 11 | Variantes: tmpfs, FS físico, cache quente/frio, tamanhos, profundo, largo, duplicatas, hardlinks, permissões | **A/P** | Sem disco físico nem cache quente/frio |
| 42 | 11 | Orçamento antes; múltiplas repetições (≥5 quando viável) | **A/P** | 5 repetições só para cancelamento; 3 para ≤50k; 1 em 100k/200k |
| 43 | 11 | Registrar mediana, min, max, dispersão, percentis, RSS, CPU, arquivos/s, cancelamento, responsividade | **A/P** | Responsividade da WebView não medida; percentis só de hash |
| 44 | 11 | Não apresentar tmpfs como SSD/HDD; não extrapolar | **A** | `09-BENCHMARKS` §5 |
| 45 | 12 | Investigar NFC/NFD, case, não-UTF8, especiais, colisões, plataformas | **A/P** | Documentado; só Linux testado |
| 46 | 12 | Preservar nomes reais; não usar normalização como identidade; diferenciar chave/path; não renomear; registrar diferenças | **A** | `10-UNICODE`; teste NFC da chave de pesquisa |
| 47 | 12 | Não declarar suporte Windows/macOS sem testes | **A** | README e docs |
| 48 | 13 | Investigar C1–C6 e priorizar TOCTOU, ops por fd, identidade, claims, leases, fencing, WAL, archive, prune, crash, recovery | **A/P** | Investigação herdada; nenhum experimento novo nesta operação |
| 49 | 13 | Harness isolado, sem IPC, sem Delete/escrita no produto, sem confundir lab com garantia | **A** | `05-OPERATIONS-MATRIX`; nenhuma variante nova |
| 50 | 14 | Investigar a11y e rodar automação; técnico com AT se possível; não vender automação como humano; sem redesign | **A/P** | axe + WebDriver; sem AT-SPI/Orca técnico |
| 51 | 15 | Preparar CI completa; permissões mínimas; sem segredos/runners privilegiados; reexecutar testes; preservar; não contar herdados como novos | **A/P** | Workflow preparado; **não executado no remoto** |
| 52 | 16 | V1–V4; dimensões separadas; aprovação geral sem esconder bloqueio; publicação favorável só se exposição/licença satisfatórias | **A/P** | Conselhos simulados; licença ainda pendente |
| 53 | 17 | Usar `fp-gov-003a/`; produzir as evidências; separar privado/público; não inflar docs em detrimento de fabricação | **A** | Este diretório; código avançou junto |
| 54 | 18 | Encerrar com os 20 itens | **A** | `16-MASTER-REPORT` |
