# 35 — Final report (FP-GOV-002)

- **Projeto:** FilePilot (codinome interno)
- **Proprietário:** MRJGodzilla
- **Data:** 2026-12-22
- **Operação:** FP-GOV-002 — Foundation Hardening, Product Discovery & Experience Validation
- **Classificação:** **PRONTO COM RESSALVAS**
- **M1:** **BLOQUEADO**, não iniciado.

### Legenda de evidência

**EXECUTADO** = rodou nesta máquina. **VERIFICADO** = conferido com evidência reproduzível. **SIMULADO** = cenário ou falha representada, não real. **HIPÓTESE** = não validado. **NÃO EXECUTADO** = declarado e não feito. **PENDENTE DE HOMOLOGAÇÃO HUMANA** = só uma pessoa resolve.

---

## 1. Resumo executivo

A fundação M0 foi auditada, corrigida e medida de forma independente. As correções reais (AUD-01–05) eliminaram defeitos de normalização Unicode lossy, ordem de PRAGMA em schema futuro, truncamento silencioso de varredura e limite de nome dependente de plataforma, além de adicionar batching transacional seguro. A suíte Rust subiu de 89 para **97 testes**; os 35 cenários Python, 10 testes Playwright e 13 estados axe herdados foram reproduzidos. Benchmarks escalaram até **250 mil arquivos**, com memória linear (~1,8 KB/arquivo). A acessibilidade foi investigada a fundo: o WebKitGTK não expõe texto estático ao AT-SPI, o Qt expõe, o Orca falou o diálogo e a tabela nos dois, e o teste humano continua **pendente**. Nenhuma validação de produto com usuários foi possível. A operação está pronta para revisão humana, não para M1.

## 2. Objetivos

Determinar, com evidência, se a fundação sustenta M1; endurecer o que falhou; comparar stacks; preparar pesquisa, naming e design; registrar riscos e gate de homologação. **NÃO** implementar M1.

## 3. Escopo

Autorizado: auditoria, segurança, journal, benchmarks, a11y/stack, produto/concorrentes, pesquisa preparada, naming, design, simulações, conselhos, licenciamento, SBOM, evidência. Proibido: M1, executor de produção, delete, entre-FS, automação, commits, push, publicação, sudo, dados pessoais, inventar validação. Detalhe: `01-OPERATION-CHARTER.md`.

## 4. Baseline inicial

- Raiz: `<REPO>`.
- **Sem Git** (nenhum repositório, HEAD ou branch). **VERIFICADO.**
- Manifesto herdado: 158 arquivos, arquivo com SHA-256 `9991af85…`; `sha256sum -c` → **158/158 SUCESSO**.
- Phase Zero: **37/37 SUCESSO**.
- Baseline própria: **159 arquivos**, hash `7f5654eea445…`.
- Veredito G0: **PASS**.

## 5. Estado final

- Workspace Rust com 6 crates (5 de produto + harness) e app Tauri.
- **97 testes Rust**, 35 cenários Python, 10 Playwright, 54 estados de preview (axe 0 violações), 13 estados anteriores reproduzidos.
- Journal endurecido e medido; benchmarks até 250k.
- Documentação FP-GOV-002 completa (00–36) + evidências + pacotes sanitizados.
- Nenhum repositório remoto, commit, tag ou release.
- Nenhum arquivo pessoal tocado.
- M1 **não iniciado**.

## 6. Decisões herdadas

D1–D10 de FP-GOV-001 mantidas: codinome, Apache-2.0 pretendida, stack provisória condicionada a a11y, entre-FS bloqueado, sem automação/scripts/delete, público D6, pesquisa preparada, protótipos, sustentação indefinida, M0 condicional. **Nenhuma foi alterada silenciosamente.**

## 7. Decisões propostas

1. Manter Tauri provisoriamente até o teste humano; Qt como fallback.
2. M1 somente leitura, condicionado a G9.
3. Nome entre Sortanchor/Quaystone/Folderledger.
4. Apache-2.0.
5. Implementar antes de M1: IDs opacos no IPC, RootId no journal, instância única, lease de claim, streaming antes de 1M, cobertura em CI.
6. Não incluir delete, scripts, automação ou entre-FS.

## 8. Metodologia

Auditoria do código real (não dos relatórios), reprodução de testes, experimentos controlados com falhas injetadas, benchmarks em processos separados, comparação AT-SPI/Orca entre WebKitGTK e Qt, pesquisa documental de concorrentes, protótipos gerados e verificados com axe, conselhos simulados em quatro rodadas. Limitações declaradas em cada etapa.

## 9. Ambiente

CachyOS Linux, kernel 7.3.7-2, x86_64, Wayland/KDE, 16 vCPUs, 30 GiB RAM, Rust 1.100.1, Node 26.13.1, Python 3.14.10, SQLite 3.54.1 (CLI) / 3.55.0 (embarcado), WebKitGTK 2.54.4, GTK4 4.24.2, Orca 51.2, AT-SPI 2.62.2, Chromium do sistema. `/home` btrfs; `/tmp` e `/dev/shm` tmpfs.

## 10. Auditoria de arquitetura

Grafo de dependências acíclico; `unsafe` só em `fp-sys`; domínio independente de UI; journal separado do planner. Achados: RootId não chega ao journal, DTO JSON perde nomes não-UTF8, planner e scanner no mesmo crate, claim sem lease, app sem instância única. Pontos fortes: coesão, erros tipados, costuras de teste. **VERIFICADO** por `cargo metadata`/`cargo tree` e revisão. Detalhe: `04`, `05`.

## 11. Segurança

Verificado: `openat2(RESOLVE_BENEATH|NO_SYMLINKS|NO_MAGICLINKS)`, `O_NOFOLLOW`, `renameat2(NOREPLACE)`, sem comandos de FS no IPC, capabilities `core:default`, CSP, validação de payload, `unsafe` isolado, `cargo audit` 0 e `npm audit` 0. Residual: janela TOCTOU detectável mas não eliminável; journal tamper-evident não é garantido contra o mesmo UID; semântica de USB/rede/energia não testada. Nenhuma declaração de segurança absoluta.

## 12. Integridade

Identidade em camadas (caminho, objeto, conteúdo); hardlinks como uma réplica; nomes não-UTF8 preservados em BLOB; sem sobrescrita; recovery conservador. Invariantes I-01–I-25 verificadas; I-26–I-30 declaradas não verificadas. Detalhe: `08-FILESYSTEM-INVARIANTS.md`.

## 13. Journal

WAL/FULL, CAS, eventos append-only, claim concorrente, backup, corrupção detectada, schema versionado e não modificado quando futuro. Custo: J1 2.061 ms para 10k (7 commits/op); J2 (pós-efeito em lote) 1.694 ms (~13% melhor, não adotado). Armazenamento ~1 KB/op (9,94 MB/10k). Retenção e archive propostos, não implementados. Detalhe: `09`.

## 14. Recovery

Idempotente, auditável, nunca apaga. Matriz de decisão conservadora. Crash durante recovery completado em nova passada. Limitações: sem bloqueio de sessão, sem integridade automática, sem corrupção sutil, sem queda de energia. Detalhe: `10`.

## 15. Desempenho

10k: scan 14 ms, hash 100 ms, plano 26 ms, journal 2.061 ms, ops FS 2.733 ms, recovery 44 ms, RSS 29 MB. 100k: scan 143 ms, hash 976 ms, plano 286 ms, RSS 184 MB. 250k: scan 365 ms, hash 2.456 ms, plano 782 ms, RSS 451 MB. Números herdados reproduzidos dentro do ruído. I/O de bloco não medido (tmpfs). 500k/1M não executados. Detalhe: `11`, `12`.

## 16. Acessibilidade

**EXECUTADO:** 10 testes Playwright (Chromium), AT-SPI no Tauri (280 nós), AT-SPI no Qt (células nomeadas, 5.000 itens de lista), fala real do Orca nos dois. **ACHADOS:** texto estático não exposto no WebKitGTK; `aria-label` mitiga (120/140 células); linha de tabela e item de árvore não falados no Tauri; ação AT em checkbox não refletiu; sem teclado virtual Wayland. **PENDENTE DE HOMOLOGAÇÃO HUMANA:** teste com Orca e teclado real. **Não homologado.**

## 17. Comparação tecnológica

Matriz com pesos explícitos: Tauri 6,95 · Qt 7,09 · GTK4 6,77 (cobertura 78% para GTK4, a11y NÃO AVALIADA). Sensibilidade: com peso de a11y 12% Tauri lidera (7,20); com 22% Qt lidera (7,09); com 32% Qt lidera (7,34). **Nenhuma stack homologada.** Recomendação: manter Tauri até o teste humano; Qt se falhar. Detalhe: `14`.

## 18. Pesquisa de mercado

Concorrentes mapeados: Hazel, File Juggler, Mouzi, organize, DropIt, Advanced Renamer, Bulk Rename Utility, FileBot, F2, fclones, Czkawka, Dolphin, File Pilot, scripts. **FATO:** todos existem e cobrem partes do problema. **HIPÓTESE:** confiança/auditoria é o espaço defensável. **NÃO VALIDADO:** demanda e disposição de pagar. Detalhe: `16`.

## 19. Pesquisa humana

**NÃO EXECUTADA.** Pacote completo em `18`: consentimento, recrutamento, roteiro, tarefas, questionário, análise, template, consolidação. Nenhum participante contatado. Personas não contam como participantes.

## 20. Naming

30 nomes avaliados (6 anteriores + 24 novos). 12 semifinalistas, 6 finalistas, **3 recomendações: Sortanchor, Quaystone, Folderledger**. Filedger e Foldwright demovidos por colisões reais. Nenhum nome homologado; sem busca jurídica. Detalhe: `19`.

## 21. Design

Três direções substancialmente distintas: D1 Precision Workspace (densa, técnica), D2 Guided Organization (calma, guiada), D3 Visual File Studio (espacial, visual). Recomendação: D1 base + D2 modo de revisão + D3 explorador de histórico/duplicatas. **Não homologado.** Detalhe: `20`.

## 22. Protótipos

54 estados (18 × 3), screenshots, contact sheet, axe **0 violações WCAG A/AA**, preview local em `index.html`. **EXECUTADO:** geração e captura. **NÃO EXECUTADO:** teste com usuários, teste no WebKitGTK, teste com leitor de tela. Detalhe: `21`.

## 23. Simulações

16 cenários em `23`, separados em EXPERIMENTO e ANÁLISE. Nenhuma simulação conceitual é apresentada como teste de software.

## 24. Licenciamento

Apache-2.0 recomendada (MIT alternativa). SBOM Rust (401 componentes) e npm gerados. Nenhuma incompatibilidade conhecida; MPL-2.0 sem modificação; LGPL do sistema por link dinâmico. Sem aprovação jurídica. Detalhe: `24`.

## 25. Pareceres dos conselhos

V1 6,5 GO CONDICIONAL · V2 6,0 GO CONDICIONAL · V3 7,5 GO CONDICIONAL · V4 5,0 NO-GO para M1 agora. Média 6,25. São **perspectivas simuladas**, não pessoas. Detalhe: `25`–`28`.

## 26. Divergências

CD-01 stack (não resolvida) · CD-02 M1 agora ou depois (não resolvida; G9 decide) · CD-03 nome · CD-04 licença · CD-05 otimização do journal (resolvida: depois de M2) · CD-06 direção visual · CD-07 pesquisa em paralelo (parcial). Detalhe: `29`.

## 27. Matriz de avaliação

Nota agregada **6,74/10** com os pesos do briefing; cobertura 100% dos critérios com alguma avaliação. Sensibilidade: validação de produto a 20% → 6,14; a11y a 24% → 6,56. Nenhuma nota compensa os bloqueios críticos. Detalhe: `30`.

## 28. Riscos residuais

A11y humana pendente (R-10/R-33), validação de produto ausente (R-34), TOCTOU residual (R-13), recovery sem bloqueio de sessão (R-23), journal sem retenção (R-35), memória em 1M (R-36), nome/licença (R-06/R-07/R-08). Nenhum impeditivo absoluto; vários condicionam M1/release. Detalhe: `31`.

## 29. Limitações

- Sem teste humano de a11y.
- Sem usuários reais.
- Sem USB, NFS/SMB, queda de energia, Windows/macOS, > PATH_MAX.
- Benchmarks em tmpfs e arquivos pequenos; I/O não medido.
- Journal em 100k não medido; 500k/1M não executados.
- Comparação Qt mínima, não equivalente ao app completo.
- Conselhos são simulação.
- Nenhuma aprovação jurídica.

## 30. Alterações realizadas

Código: correções AUD-01–05, `transition_many`, `checkpoint_truncate`, `storage_bytes`, teste de profundidade, 3 testes de segurança adicionais, 97 testes. Documentação: 37 relatórios FP-GOV-002. Evidência: logs, benchmarks, screenshots, SBOMs, protótipos. Nenhum commit, push, release. Detalhe: `36-ARTIFACT-INDEX.md`.

## 31. Evidências

`docs/governance/fp-gov-002/evidence/` com logs, benchmarks brutos e consolidados, screenshots, protótipos, scripts reproduzíveis, SBOMs, manifestos. Manifesto SHA-256 verificado ao final. Pacotes `FP-GOV-002-EVIDENCE.zip` e `FP-GOV-002-VISUAL-PREVIEWS.zip` com hashes em `PACKAGE-HASHES.md`.

## 32. Gates

G0 PASS · G1 PASS · G2 PASS COM RESSALVAS · G3 PASS COM RESSALVAS · G4 PASS COM RESSALVAS · G5 PARTIAL/PENDING · G6 PARTIAL · G7 PARTIAL · G8 PASS (simulação) · **G9 PENDING** · G10 PASS no fechamento. Detalhe: `32-GATE-STATUS.md`.

## 33. Recomendações

1. Teste humano Orca antes de qualquer UI de M1.
2. Se falhar, trocar a apresentação (Qt), mantendo o núcleo Rust.
3. Pesquisa com 8–12 usuários em paralelo, se autorizada.
4. Resolver nome e licença.
5. M1 somente leitura, com IDs opacos, RootId, instância única, lease, streaming e cobertura.
6. Manter entre-FS bloqueado e automação fora do MVP.
7. Não declarar segurança absoluta nem WCAG integral.

## 34. Decisões necessárias do proprietário

1. Nome público: Sortanchor, Quaystone, Folderledger ou nova rodada?
2. Licença: Apache-2.0, MIT ou MPL-2.0?
3. Stack: manter Tauri após o teste Orca ou trocar?
4. Autorizar pesquisa com usuários?
5. Aprovar escopo P0?
6. Modelo de sustentação?
7. Autorizar G9 e M1 somente leitura?

## 35. Recomendação formal sobre M1

**GO CONDICIONAL**, com as condições C1–C6 de `33-M1-RECOMMENDATION.md` (teste Orca, nome, licença, escopo, pesquisa, G9). Se qualquer condição falhar, **NO-GO**.

**M1 não foi iniciado e não será iniciado por esta operação.** A decisão é humana.

---

### Classificação final

**PRONTO COM RESSALVAS** — investigação substancialmente concluída, com limitações relevantes (a11y humana, produto, plataformas), testes pendentes e decisões não homologadas.
