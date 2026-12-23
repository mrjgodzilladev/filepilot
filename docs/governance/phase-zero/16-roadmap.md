# Roadmap incremental

- **Data:** 2026-12-22
- **Princípio:** cada incremento entrega uma fatia vertical verificável e não avança sem os critérios de saída. Nenhuma implementação começa antes do G7.
- **Dimensionamento:** S/M/L relativo (não são prazos em dias).

---

## Visão

| Marco | Objetivo | Tam. | Gate |
|---|---|---|---|
| M0 | Fundação técnica e governança | S | G3 |
| M1 | Só leitura: scan, regras, prévia explicada | M | G4/G5 |
| M2 | Execução segura no mesmo FS + histórico | L | G4 |
| M3 | Recuperação verificada e reconciliação | M | G4 |
| M4 | Desempenho, cancelamento e concorrência | M | G4 |
| M5 | Duplicatas, acessibilidade, i18n, empacotamento | M | G5 |
| M6 (P1) | Entre FS staged + automação supervisionada | L | nova ADR |

---

## M0 — Fundação (S)

**Entregas**
- Estrutura do repositório (monorepo: núcleo Rust + app Tauri + docs).
- Licença aprovada, README inicial, CONTRIBUTING, CODE_OF_CONDUCT.
- Crate de domínio sem dependência de Tauri.
- Schema do journal + migrações + backup.
- Primitivas ancoradas (`openat2`/fallback, `renameat2`).
- Gerador de fixtures e harness de testes.
- CI: fmt, lint, typecheck, unit, integração, audit de dependências.
- Threat model e ADRs aceitos.

**Critérios de saída**
1. Testes de journal (WAL/FULL) e de containment passam.
2. Nenhuma operação destrutiva implementada.
3. ADR-0001/0002/0003 aceitos pelo proprietário.
4. Versões de toolchain verificadas, não presumidas.

**Não avançar se:** stack sem spike de a11y/Wayland concluído.

---

## M1 — Só leitura (M)

**Entregas**
- Scanner com metadados e classificação por tipo real.
- Exclusões padrão e raízes autorizadas.
- Rule engine v1 (nome, extensão, tamanho, idade, tipo, download incompleto).
- Planner com conflito/ciclo/ordem topológica e colisões Unicode/caixa.
- Prévia com explicação por item; filtros; sumário.
- UI direção A (esqueleto) + inspetor.
- Teste de 10k somente leitura.

**Critérios de saída**
1. S01 e S09 reproduzidos na implementação real.
2. Nenhuma escrita de arquivo fora do journal/config.
3. 10.000 arquivos previstos em < 5 s e UI responsiva.
4. Teste de compreensão da explicação com pelo menos 3 pessoas (interno).

**Não avançar se:** a prévia alterar qualquer metadado relevante ou vazar escrita.

---

## M2 — Execução segura (L)

**Entregas**
- Executor no mesmo FS com `RENAME_NOREPLACE` e revalidação.
- Conflitos e resolução (pular/manter ambos).
- Integração com journal; histórico de sessões/itens.
- Undo verificado (sem UI completa ainda).
- Testes de falha e concorrência básicos.

**Critérios de saída**
1. S02–S08, S13, S14, X01, X03 e X05 reproduzidos.
2. Nenhuma sobrescrita em 100% dos testes.
3. Nenhum conteúdo perdido no oráculo de hashes.
4. Journal sempre terminal após recuperação.

**Não avançar se:** qualquer teste de perda de dados falhar.

---

## M3 — Recuperação (M)

**Entregas**
- Recovery engine completo.
- UI de operações ambíguas com evidências.
- Fluxo de undo com elegibilidade e recusa explicada.
- Matriz de crash `kill -9` em pontos definidos.
- Backup/restauração do journal.

**Critérios de saída**
1. S10, S11, S12, X06 e X17 reproduzidos.
2. Ambiguidade nunca resolvida automaticamente.
3. Relatório de recuperação separa desfeitos, recusados e pendentes.

---

## M4 — Desempenho e concorrência (M)

**Entregas**
- Lotes, streaming, virtualização de tabela.
- Cancelamento seguro.
- Dois workers/instâncias.
- Benchmarks 100/1k/10k/100k.
- Testes de propriedade com seeds registradas.

**Critérios de saída**
1. X08, X13–X16, X18 reproduzidos.
2. 10k < 10 s e RSS < 300 MB; 100k com progresso e cancelamento.
3. Nenhum teste instável sem issue.

---

## M5 — Duplicatas e polimento (M)

**Entregas**
- Grupos de duplicatas integrados (hash + inode).
- Acessibilidade: teclado, foco, contraste, leitor de tela, zoom.
- i18n pt-BR/en; temas; movimento reduzido.
- Empacotamento AppImage/DEB/RPM, assinatura quando aplicável.
- Documentação de usuário e limitações.
- E2E dos fluxos F1–F5.

**Critérios de saída**
1. WCAG 2.2 AA verificado no escopo.
2. Fluxos completos em Wayland/KDE.
3. Pacote instalável e reproduzível.
4. Nenhum P0 pendente na matriz de rastreabilidade.

---

## M6 (P1) — Entre FS e automação supervisionada (L)

**Pré-condições:** M3/M4 estáveis; ADR-0005 revisada; testes com USB real; UI de ambiguidade.

**Entregas**
- Protocolo staged entre FS.
- Testes com USB desconectado, exFAT/NTFS quando possível.
- Automação agendada supervisionada com limites e janela de revisão.
- Exportação de plano/histórico.

**Critérios de saída**
1. Nenhuma perda em testes de desconexão real.
2. Toda ambiguidade visível e não resolvida automaticamente.
3. Limite por execução e possibilidade de pausar.
4. Nova revisão V4 aprovada.

---

## Depois (P2)

Windows/macOS, parsers de conteúdo/EXIF, dedupe por reflink, regras compartilhadas assinadas, CLI, integração com gerenciadores de arquivos.

---

## Gates desta fase

| Gate | Estado em 2026-12-22 |
|---|---|
| G0 Inventário | **Cumprido** (`00-inventario-inicial.md`) |
| G1 Pesquisa | **Cumprido** (`01`, `02`) |
| G2 Naming/posicionamento/escopo | **Pendente do proprietário** (`03`, `04`, `07`) |
| G3 Arquitetura e ameaça | **Proposto**, aguardando aceite (`08`, `09`, `10`) |
| G4 PoC | **Cumprido com limitações** (`12`) |
| G5 Design e fluxo | **Proposto** (`14`), aguardando escolha |
| G6 Pareceres | **Simulação concluída** (`15`), aguardando revisão |
| G7 Revisão humana | **Pendente** |
