# 08 — Gates B0–B9 e relatório final

- **Data:** 2026-12-22
- **Classificação:** **REMEDIAÇÃO DIRECIONADA CONCLUÍDA COM RESSALVAS**
- **M1:** **BLOQUEADO** · **Executor de produção:** bloqueado · **G9:** humano · **Publicação:** bloqueada

## 1. Gates

| Gate | Critério | Status | Evidência | O que falta |
|---|---|---|---|---|
| **B0** | Baseline preservada | **PASS** | 002: 297/297 e 002A: 29/29 no início; 97 testes; sem Git | — |
| **B1** | Fidelidade de paths e backups | **PASS** | F-06 e F-07 corrigidos e verificados; L2/L3; 6 testes novos | IDs opacos no IPC (M1) |
| **B2** | Claims, estados e recovery | **PASS COM RESSALVAS** | F-03 corrigido; F-08 parcial (release explícito, sem lease) | Lease/heartbeat e instância única |
| **B3** | Investigação TOCTOU | **PASS COM RESSALVAS** | `03-TOCTOU.md`; revalidação contém troca anterior; janela residual documentada | Eliminação não é possível sem privilégio/arquitetura |
| **B4** | WAL, checkpoints e métricas | **PASS COM RESSALVAS** | F-01/F-04 corrigidos; F-02 documentado; 100k medido | Archive/prune e snapshots curtos na UI |
| **B5** | Unicode e rastreabilidade | **PASS COM RESSALVAS** | F-09 parcial; F-11 parcial; T-01 inconclusivo | Case folding completo; atribuição histórica perdida |
| **B6** | Testes e benchmarks | **PASS** | 114 Rust, 35 Python, 10 Playwright, clippy/fmt limpos, critério de benchmark | 250k+ nesta rodada |
| **B7** | Protótipo D4 | **PASS COM RESSALVAS** | 18 estados, 13 tabelas semânticas, axe 0, screenshots | Teste no WebKitGTK, leitor de tela e humanos |
| **B8** | Conselhos e C1–C6 | **PASS (SIMULADO) / C1–C6 PENDENTES** | `06`, `07` | Decisões humanas |
| **B9** | Encerramento e relatório | **PASS** | Este documento + `00` | Homologação G9 |

Nenhum gate substitui G9 da FP-GOV-002.

## 2. Estado da baseline após a 002B

- Manifesto FP-GOV-002: **285/297 OK, 12 divergências intencionais** documentadas; o manifesto anterior é preservado como evidência histórica e **não** foi regenerado.
- Manifesto FP-GOV-002A: **29/29** (não foi tocado).
- Git: continua inexistente.

Arquivos alterados (12):

| Arquivo | Mudança |
|---|---|
| `crates/fp-domain/src/path.rs` | serde lossless de `RelPath` + testes |
| `crates/fp-domain/Cargo.toml` | `serde_json` como dev-dependency |
| `crates/fp-core/src/planner.rs` | casefold, seam de limite de nome, testes |
| `crates/fp-fs/src/identity.rs` | `revalidate_source` + teste |
| `crates/fp-journal/src/journal.rs` | `storage_bytes`, `CheckpointResult`, backup online, órfãos/`release_claim`, testes |
| `crates/fp-journal/src/lib.rs` | exporta `CheckpointResult` |
| `crates/fp-journal/Cargo.toml` | feature `backup` do `rusqlite` |
| `tools/fp-poc-rs/src/executor.rs` | revalidação, falha de rename, testes |
| `tools/fp-poc-rs/src/main.rs` | `release-claim` + relato de órfãos |
| `tools/fp-poc-rs/src/bin/fp-bench.rs` | verificação de `CheckpointResult` |
| `tools/fp-poc-rs/tests/m0_matrix.rs` | teste de interação 002B |
| `Cargo.lock` | dependência dev de `fp-domain` |

## 3. Testes e verificações finais

| Suíte | Resultado |
|---|---|
| `cargo test --workspace` | **114 passed / 0 failed** |
| `cargo clippy --workspace --all-targets -- -D warnings` | limpo |
| `cargo fmt --check` | limpo |
| PoC Python | **35 PASS / 0 FAIL** |
| Playwright | **10 passed** |
| D4 axe | **0 violações em 18 estados** |
| Bench 10k/100k | reproduzido; nenhuma regressão material pelo critério definido |

Distribuição dos 114: fp-domain 21, fp-fs 4, fp-journal 28, fp-core 25, fp-poc-rs 30 (1 unitário + 29 de integração), fp-desktop 6. Nenhum teste existente foi substituído por verificação trivial.

## 4. Placar dos achados

| Achado | Status |
|---|---|
| F-01, F-03, F-04, F-06, F-07 | **CORRIGIDO E VERIFICADO** |
| F-10 | **CORRIGIDO E VERIFICADO** (lacuna de medição preenchida) |
| F-08, F-09, F-11 | **PARCIALMENTE CORRIGIDO** |
| F-02, F-05 | **RISCO RESIDUAL DOCUMENTADO** |
| T-01 | **INCONCLUSIVO** |
| Nenhum | **NÃO CORRIGIDO** (nenhum achado ficou intocado) |

## 5. Riscos residuais

TOCTOU residual (R-13), claim sem lease (R-23/R-39), WAL retido (R-35/R-40), a11y humana (R-10/R-33), produto não validado (R-34), D2/D3 históricos (R-42), nome/licença (R-06/R-07/R-08), plataformas reais e energia (R-26), cobertura não medida (R-31).

## 6. Recomendação formal sobre M1

**NO-GO neste momento.** C1–C6 continuam sem atendimento pleno. Se o proprietário executar o teste Orca com sucesso, decidir nome/codinome, licença e P0, autorizar ou adiar formalmente a pesquisa e assinar G9, a recomendação passa a **GO CONDICIONAL** para M1 somente leitura (`09-C1-C6-AND-M1-READINESS` da 002A).

**M1 não foi iniciado. Nenhum executor de produção foi criado. Nada foi publicado ou empacotado.**
