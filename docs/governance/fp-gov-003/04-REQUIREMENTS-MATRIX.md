# 04 — Matriz de requisitos da FP-GOV-003

Estados: **A** = atendido com evidência; **P** = parcial; **B** = bloqueado
(humano/arquitetura); **N** = não aplicável nesta rodada.

| § | Requisito | Estado | Evidência | Lacuna |
|---|---|---|---|---|
| 0 | Confirmar stack real (Rust/Tauri/Svelte/TS) | **A** | `00-BASELINE` §2 | — |
| 0 | Segurança acima de velocidade/quantidade | **A** | Nenhuma capacidade destrutiva nova; `05-OPERATIONS-MATRIX` | — |
| 1 | Fatias independentes; não bloquear tudo por subsistema inseguro | **A** | Leitura, consultas, duplicatas, prévia e UI avançaram com executor bloqueado | — |
| 1 | Não habilitar destrutivo para inflar percentual | **A** | Executor inalterado; sem comando de escrita no IPC | — |
| 2 | Recuperar 001/002/002A/002B, ADRs, manifests, evidências, naming, bloqueios | **A** | `00-BASELINE` §3–7 | Atribuição histórica de T-01 segue inconclusiva |
| 2 | Verificar, não presumir, resultados de 114 testes e 35 evidências | **A** | 114 Rust reproduzidos no início; PoC Python 35 PASS; logs em `evidence/logs` | D4 axe não reexecutado |
| 2 | Riscos residuais TOCTOU/WAL/claims/Unicode/a11y/Wayland/destrutivo | **A/P** | `11-RESIDUAL-RISKS` | TOCTOU/WAL/claims/a11y continuam abertos |
| 2 | Preservar baseline e alterações legítimas; não tocar arquivos pessoais | **A** | Manifestos: 002A 29/29; 002 279 OK/18 divergências explicadas | — |
| 3 | Pesquisar ferramentas e bibliotecas; fontes/versões/licenças/limitações | **A/P** | `01-RESEARCH` | Licenças de projetos externos não reverificadas marcadas como tal |
| 3 | Não copiar código proprietário/incompatível | **A** | Nenhum código de terceiros copiado | — |
| 4 | Auditoria inicial do workspace/deps/IPC/permissões/persistência/build | **A** | `00`, `02`, `10`, `12`; `cargo audit`, `npm audit` | Sem cargo-deny/SBOM novo/cobertura |
| 4 | Verificar dependências vulneráveis com ferramentas disponíveis | **A** | `cargo audit`: 0 vulnerabilidades; `npm audit`: 0 | Base de advisories é datada |
| 4 | Não instalar ferramentas desconhecidas por script remoto | **A** | Nenhuma instalação; ferramentas ausentes foram registradas | — |
| 5 | Laboratório isolado, marcador, limites, symlinks, identidade | **A** | `Fixture` recusa fora de `/tmp/opencode` e `/dev/shm`; testes `fp_gov_003` | Não há “marcador de fixture” em arquivo; o limite é por caminho + process id |
| 5 | Sem dados reais, sudo ou comandos destrutivos amplos | **A** | Todas as fixtures descartáveis; nenhum `sudo` | — |
| 6 | Scanner: inventário, metadados, tamanho/tipo/data/extensão, erros, permissão, cancelamento, progresso, limites, incremental, navegação de árvore | **A** | `fp-core::scanner` + 10 testes; `ScanProgress`/`ScanSignal`; `max_entries/max_depth/max_errors` | “Incremental” entre varreduras não existe (snapshot completo) |
| 6 | Comportamento explícito para symlink/hardlink | **A** | Documentado no módulo e em `docs/SECURITY`; testes | Sem resolução de hardlink para path canônico na UI |
| 7 | Pesquisa por nome, extensão, tamanho, data, agrupamento, ordenação, grandes, inventário, duplicatas | **A** | `fp-core::query`, `duplicates`; IPC `workspace` | Paginação por cursor não existe (limite fixo) |
| 7 | Duplicatas distinguem tamanho/hash/confirmação; nunca excluir | **A** | `DuplicateConfidence`, `potential_reclaim_bytes`, testes; `destructive_action_taken: false` | Sem pré-hash; sem exclusão (por decisão) |
| 8 | `OperationPlan/Item`, validação origem/destino, colisões, impacto, dry run, preview, conflitos, políticas, identidade estável | **A/P** | `fp-domain::plan`, `fp-core::planner`, `report`; IPC `preview_plan` | Identidade estável de operações no journal existe, mas a prévia do workspace não persiste plano |
| 8 | Plano não implica execução; UI explica afetados | **A** | `render_preview` com “NENHUMA ALTERAÇÃO”; nenhum comando de execução | A UI real da prévia só aparece no Tauri com raiz |
| 9 | Investigar TOCTOU, ops por descritor, revalidação, symlink races, renomes, claims, leases, WAL, estados, crash, idempotência, recovery, órfãos | **A/P** | `03-TOCTOU`, `04-JOURNAL` (002B); testes de journal/executor | Lease, archive/prune e eliminação de TOCTOU **não** demonstrados |
| 9 | Não habilitar executor sem invariantes | **A** | Executor de produção inexistente | Continua bloqueado |
| 9 | Diferenças multiplataforma documentadas/restritas | **A** | `docs/SECURITY`, README | Só Linux implementado |
| 10 | Interface: navegação, lista, pesquisa, filtros, detalhes, scanner, progresso, cancelamento, duplicatas, preview, histórico, configurações, erros | **P** | Shell Svelte + `WorkspacePanel`; demo acessível | Histórico no IPC ausente; detalhes limitados; progresso incremental por evento ausente; cancelamento não exposto na UI (só API) |
| 10 | Priorizar função, acessibilidade e comunicação; sem redesign | **A** | 10 testes Playwright; axe 0; painel segue tokens existentes | Teste humano Orca pendente |
| 11 | Testes adversariais 1–28 | **P** | `08-SIMULATIONS` mapeia cada cenário | Wayland real, memória formal, a11y humana e Windows/macOS não cobertos |
| 12 | Benchmarks com escalas crescentes e métricas | **A/P** | 100/1k/10k/100k; scan, hash, pesquisa, inventário, dup, plano, RSS, CPU | Sem medição de cancelamento; tmpfs; 1 rep em 100k |
| 12 | Registrar hardware/SO/versão/config/dataset e limites | **A** | `09-BENCHMARKS` | — |
| 13 | README, LICENSE, CONTRIBUTING, SECURITY, CHANGELOG, ROADMAP, .gitignore, arquitetura, segurança, build, Actions, templates | **A** | Arquivos na raiz, `docs/`, `.github/` | CI **não executada**; licença depende de C3 |
| 13 | Informar estado experimental, funcionalidades, bloqueios, plataformas, limitações, riscos, contribuição | **A** | README; CHANGELOG; ROADMAP | Nome público pendente |
| 13 | Não distribuir binários que habilitem destrutivo não validado | **A** | Nenhum binário distribuído; `bundle.active=false` | — |
| 14 | Auditoria de exposição antes de publicar | **P** | `12-PUBLICATION-AUDIT`: segredos 0, caminhos pessoais localizados | Sanitização/aceite dos caminhos e revisão do proprietário pendentes |
| 14 | Inicializar Git só após confirmar raiz e preservar baseline; sem force push | **N/B** | Git continua inexistente; `.gitignore` preparado | Requer aprovação de exposição |
| 14 | Preparar remoto sem mudar visibilidade/publicar sem aprovação | **B** | `12-PUBLICATION-AUDIT` | Aprovação humana |
| 15 | Pareceres V1–V4 | **A** | `15-COUNCILS-V1-V4` | Simulados, não humanos |
| 15 | Falha crítica de integridade impede funcionalidade afetada | **A** | Executor bloqueado; somente leitura liberado com ressalvas | — |
| 16 | Evidências em `docs/governance/fp-gov-003/` | **A** | Este diretório + `evidence/` | Manifesto final gerado no encerramento |
| 17 | Relatório de encerramento com 14 itens | **A** | `14-MASTER-REPORT` | Percentual é estimativa explícita |

## Resumo

- **A:** 29 requisitos.
- **A/P:** 5.
- **P:** 3.
- **B:** 1.
- **N/B:** 1.
- **Total:** 39 linhas de requisito.

Nenhum requisito de segurança foi marcado como atendido sem teste ou
documento correspondente.

O percentual verificado e sua fórmula estão em `14-MASTER-REPORT` §13.
