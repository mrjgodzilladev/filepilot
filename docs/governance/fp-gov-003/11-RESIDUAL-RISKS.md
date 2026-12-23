# 11 — Riscos residuais

- **Data:** 2026-12-23
- **Escala:** **Crítica** (perda/escape de dados iminente) · **Alta** ·
  **Média** · **Baixa** · **Informativa**.
- **Regra:** risco aberto que afete integridade bloqueia a funcionalidade
  afetada, não necessariamente o projeto inteiro.

| ID | Risco | Sev. | Estado | Evidência | Próxima ação |
|---|---|---|---|---|---|
| RR-01 | TOCTOU entre revalidação e syscall por nome (herdado R-13) | **Alta** para escrita; Média no read-only | **Aberto** | `fp-gov-002b/03-TOCTOU.md`; `identity::revalidate_source` | Pesquisar operações 100% por descritor (`renameat2` não tem variante por fd) ou aceitar formalmente a janela com detecção; **bloqueia executor** |
| RR-02 | Claim sem lease/heartbeat; worker morto deixa operação presa (R-23/R-39) | Média | **Aberto** | `fp-journal`; testes de claim órfão | Desenhar lease com fencing antes do executor |
| RR-03 | WAL retido por leitor longo; sem archive/prune (R-35/R-40) | Média | **Aberto** | 002B F-02; checkpoint reporta `busy` | Política de archive/prune e métrica |
| RR-04 | Case folding aproximado, não `CaseFolding.txt` (F-09) | Média em FS case-insensitive | **Parcial** | `planner::fold_case` | Usar tabela completa ou restringir a FS validado |
| RR-05 | Acessibilidade humana não validada (Orca) (R-10/R-33) | Média | **Aberto** | `fp-gov-002a/09` C1 | Executar protocolo com participante |
| RR-06 | WebKitGTK real difere do Chromium dos testes | Média | **Aberto** | Playwright em Chromium | Teste manual no app Tauri |
| RR-07 | Produto não validado com usuários (R-34) | Média | **Aberto** | Nenhuma pesquisa executada | Autorizar pesquisa (C5) |
| RR-08 | Só Linux foi testado; energia/FS de rede não (R-26) | Média | **Aberto** | README | Não declarar suporte sem teste real |
| RR-09 | Cobertura de código não medida (R-31) | Média | **Aberto** | `cargo-llvm-cov` ausente | Adicionar medição antes de M1 pleno |
| RR-10 | Nome público e licença não homologados (R-06/R-07/R-08) | Média | **Aberto** | C2/C3 | Decisão do proprietário |
| RR-11 | DoS local: chamadas longas seguram o mutex do workspace (F-IPC-02) | Baixa/Média | Aceito com tetos | `10-IPC-AUDIT` | Async + cancelamento + orçamento por janela |
| RR-12 | Benchmarks em tmpfs superestimam I/O real | Baixa para correção; Média para expectativa | **Aberto** | `09-BENCHMARKS` | Repetir em disco real quando autorizado |
| RR-13 | 200k entradas não medido; ~380 MB projetados | Média | **Aberto** | `09-BENCHMARKS` | Medir 200k ou reduzir o teto |
| RR-14 | Advisories de dependências mudam com o tempo; sem cargo-deny/SBOM novo | Baixa | **Aberto** | `cargo audit` 0 hoje | CI de audit + SBOM |
| RR-15 | Caminhos pessoais em 23 arquivos de evidência/documentação | Baixa (privacidade) | **Aberto** | `12-PUBLICATION-AUDIT` | Sanitizar ou aceitar antes de publicar |
| RR-16 | Workflow de CI preparado mas nunca executado | Baixa | **Aberto** | `.github/workflows/ci.yml` | Rodar quando houver remoto |
| RR-17 | `apps/desktop/dist/` versionado é artefato de build | Baixa | Aceito no baseline | `.gitignore` novo | Remover do versionamento na publicação |
| RR-18 | Falha física/energia não testada | Média | **Aberto** | Sem hardware | Teste de pull-the-plug em VM/ambiente controlado |
| RR-19 | Se `cap-std` for adotado, herda RUSTSEC-2026-0482 se não fixado | Informativa hoje | Informativo | `01-RESEARCH` §5 | Fixar versão corrigida + teste |

## Resumo

- Nenhum risco **Crítico** novo foi introduzido nesta operação.
- O modo somente leitura tem riscos residuais de disponibilidade, privacidade e
  plataforma; o executor de produção continua bloqueado por RR-01, RR-02 e RR-03.
- Riscos não foram rebaixados sem evidência.
