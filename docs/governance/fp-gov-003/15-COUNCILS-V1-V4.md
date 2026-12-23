# 15 — Conselhos simulados V1–V4

> **Natureza:** pareceres **simulados** por agentes de IA em papéis distintos.
> Não são pessoas reais, não representam organizações e não substituem a
> homologação humana G9. Cada conselho lê a mesma evidência por um filtro
> diferente e deve dizer em que discorda.

## V1 — Utilidade e sustentabilidade

**Composição simulada:** estrategista de produto, mantenedor de projeto aberto,
advogado do usuário.

**Veredito: GO CONDICIONAL para o modo somente leitura; NO-GO para operações destrutivas.**

- **Sustenta:** o problema é real (organizar árvores grandes sem perder dados);
  a transparência (status por item, limites declarados, “nunca apaga”) é
  diferenciada; o custo de manutenção do núcleo Rust é concentrado e testável.
- **Condena:** escopo amplo para mantenedor solo (5 operações de governança,
  UI, journal, executor, publicação); governança pesada pode consumir o tempo de
  produto; sem validação com usuários, a utilidade é hipótese.
- **Recomendação:** estreitar M1 para leitura + uma história de organização
  clara; só ampliar após teste com usuários. Sustentabilidade exige releases
  pequenos e documentação já iniciada.

## V2 — Experiência, produto e portfólio

**Composição simulada:** designer de interação, especialista em acessibilidade,
revisor de portfólio técnico.

**Veredito: GO CONDICIONAL.**

- **Sustenta:** a UI comunica estado com honestidade (“Nada foi alterado”,
  prévia explicada, modo demonstração explícito no navegador); a arquitetura de
  acessibilidade (tabela semântica, teclado, axe 0) é acima da média; o
  portfólio ganha por mostrar evidência e limites, não só telas.
- **Condena:** o caminho real de IPC **não** é exercitado pelos testes de UI;
  histórico, detalhes e cancelamento não têm interface; o teste humano de
  leitor de tela está pendente; há muitos painéis de demonstração concorrentes
  na mesma página.
- **Recomendação:** uma tarefa de ponta a ponta na UI real (escolher raiz já
  autorizada → scan → pesquisar → duplicatas → prévia) com teste de UI
  mockando IPC. Não redesenhar antes disso.

## V3 — Engenharia de sistemas, Rust e segurança

**Composição simulada:** engenheiro de sistemas, revisor Rust, engenheiro de
segurança.

**Veredito: GO para leitura com achados; NO-GO para escrita.**

- **Sustenta:** `unsafe` isolado em `fp-sys` e negado nos demais crates;
  operações ancoradas em descritor; DTOs tipados com `deny_unknown_fields`;
  ausência real de comandos de escrita; 172 testes, clippy `-D warnings` e fmt
  limpos; limites de recurso explícitos; dependências auditadas.
- **Condena:** TOCTOU residual; claim sem lease; WAL sem archive; case folding
  aproximado; IPC síncrono segurando mutex; helpers de fixture duplicados em
  três crates; `/proc/self/fd` é Linux-específico (documentado, mas limita
  portabilidade); cobertura não medida; a CI preparada não foi executada.
- **Recomendação:** manter o executor desligado. Antes de M1 pleno: cobertura,
  async/cancelamento no IPC e teste WebKitGTK. Antes de escrita: P0-1..P0-3.

## V4 — Perda de dados, condições de corrida e riscos residuais

**Composição simulada:** engenheiro de integridade de dados, especialista em
concorrência, respondedor de incidentes.

**Veredito: NO-GO para o executor; GO COM RESSALVAS para leitura.**

- **Sustenta (leitura):** não existe caminho de escrita no produto; o pior caso
  é DoS local ou leitura de metadados dentro de raízes autorizadas; o IPC não
  aceita caminho absoluto; snapshots e limites são declarados.
- **Condena (executor):** a janela TOCTOU entre revalidação e `renameat2` não
  foi eliminada; não há lease/fencing; WAL pode crescer; a recuperação foi
  testada, mas não sob falha de energia real; não há teste em disco com falha.
  Qualquer um desses é suficiente para impedir a habilitação de operações
  destrutivas.
- **Regra aplicada:** falha crítica relacionada à integridade dos arquivos
  impede a funcionalidade afetada. O scanner e as consultas seguem
  independentes e utilizáveis.
- **Recomendação:** manter o harness separado do produto; exigir P0-1..P0-3 e
  teste de energia em ambiente controlado antes de discutir executor.

## Síntese dos conselhos

| Conselho | Leitura | Escrita/destrutivo |
|---|---|---|
| V1 | GO CONDICIONAL | NO-GO |
| V2 | GO CONDICIONAL | NO-GO |
| V3 | GO com achados | NO-GO |
| V4 | GO COM RESSALVAS | NO-GO |

**Concordância:** avançar somente leitura é defensável; escrita não é.
**Discordância registrada:** V2 prioriza UI/teste de IPC; V3 prioriza
cobertura/async; V4 prioriza prova de concorrência. Nenhum conselho propôs
habilitar o executor.
