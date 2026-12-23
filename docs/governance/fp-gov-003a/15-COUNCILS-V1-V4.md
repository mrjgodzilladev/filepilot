# 15 — Conselhos simulados V1–V4 (FP-GOV-003A)

> **Natureza:** pareceres **simulados** por papéis de IA. Não são pessoas,
> organizações ou homologação humana. O termo G9 continua pendente.
> Regra: nenhuma aprovação geral pode esconder um bloqueio crítico.

## 0. Avaliação por dimensão (separada)

| Dimensão | Veredito | Base | Bloqueio crítico? |
|---|---|---|---|
| Núcleo somente leitura | **GO COM RESSALVAS** | 176 testes, cobertura 82,1% total (dups 100%, query 92,9%), E2E real | Não |
| Integração desktop | **GO** (Linux) | Tauri real via WebDriver, IPC mockado + real | Não para leitura; a11y humana pendente |
| Segurança do executor | **NO-GO** | TOCTOU residual, sem lease, WAL | **Sim** para escrita |
| Prontidão de publicação | **BLOCKED** | Exposição sanitizada, mas C2/C3, PNG/ZIP, CI remota | **Sim** para publicar |
| Qualidade da documentação | **GO COM RESSALVAS** | 17 documentos + evidência; volume alto e autorreferente | Não |
| Reprodutibilidade | **GO COM RESSALVAS** | Comandos e ambiente documentados; benchmarks em tmpfs; CI não executada | Não |
| Sustentabilidade técnica | **CONDITIONAL** | Mantenedor solo, escopo grande, governança pesada | Não |

## V1 — Utilidade e sustentabilidade

**Composição simulada:** estrategista de produto, mantenedor open source,
advogado do usuário.

**Veredito: GO CONDICIONAL para leitura; NO-GO para escrita.**

- **Sustenta:** o produto resolve uma dor concreta (organizar árvores grandes
  com segurança), agora com E2E real e evidência reprodutível; a postura de
  declarar limites aumenta a confiança; o núcleo Rust é pequeno e testável.
- **Condena:** escopo muito amplo para mantenedor solo; grande parte do esforço
  foi documental; utilidade para usuários ainda não foi validada (C5); o nome
  público está indefinido e já ocupado em npm.
- **Recomendação:** lançar primeiro como ferramenta de leitura/inventário,
  validar com usuários, e só depois discutir automação. Reduzir o volume de
  governança por entrega.

## V2 — Experiência, produto e portfólio

**Composição simulada:** designer de interação, especialista em acessibilidade,
revisor de portfólio.

**Veredito: GO CONDICIONAL.**

- **Sustenta:** transparência de estado (progresso, cancelamento, limites,
  “nada foi alterado”), tabelas semânticas, foco visível, 13 testes Playwright e
  axe 0; a evidência real Tauri/WebKitGTK é um diferencial de portfólio.
- **Condena:** o painel novo convive com demonstrações fictícias na mesma tela;
  histórico e detalhes ainda faltam; o progresso é polling, não evento; o teste
  com leitor de tela humano não existe; o fluxo real depende de raízes passadas
  por linha de comando (sem seletor de pasta).
- **Recomendação:** um caminho principal único (workspace real) com demo em
  página separada; seletor nativo de pasta como capacidade de backend (sem
  caminho vindo da WebView); teste Orca.

## V3 — Engenharia de sistemas, Rust e segurança

**Composição simulada:** engenheiro de sistemas, revisor Rust, engenheiro de
segurança.

**Veredito: GO para leitura; NO-GO para escrita.**

- **Sustenta:** `unsafe` confinado; operações ancoradas em descritor; DTOs
  fechados; nenhum comando de escrita; 176 testes; clippy/fmt limpos; cobertura
  medida; SBOM e auditoria; IPC assíncrono isolado por operação.
- **Condena:** TOCTOU residual; claims sem lease; WAL sem poda; casefold
  aproximado; erros de IPC como `String`; `core:default` amplo; comparador de
  ordenação aloca; sem `join` de threads; dependência de `/proc/self/fd`.
- **Recomendação:** manter escrita desligada; resolver P0-1..P0-4; tipar erros;
  reduzir permissões; medir frontend.

## V4 — Perda de dados, corridas e riscos residuais

**Composição simulada:** engenheiro de integridade, especialista em
concorrência, respondedor de incidentes.

**Veredito: NO-GO para o executor; GO COM RESSALVAS para leitura.**

- **Sustenta (leitura):** sem caminho de escrita, o pior caso é DoS local ou
  leitura de metadados dentro de raízes autorizadas; limites e cancelamento
  foram exercitados; duplicatas nunca apagam.
- **Condena (escrita):** janela TOCTOU não eliminada; sem fencing; WAL sem
  política; recuperação não testada sob energia real; nenhum teste em disco com
  falha física. Cada um basta para bloquear operações destrutivas.
- **Regra aplicada:** falha crítica de integridade impede a funcionalidade
  afetada; scanner/consultas seguem independentes.
- **Recomendação:** P0-1..P0-3 + teste de energia antes de qualquer executor;
  revisar o risco de duplicatas em arquivo que muda durante o hash (mitigado por
  revalidação pós-hash, não eliminado).

## Síntese

| Conselho | Leitura | Escrita | Publicação |
|---|---|---|---|
| V1 | GO CONDICIONAL | NO-GO | Bloqueada |
| V2 | GO CONDICIONAL | NO-GO | Bloqueada |
| V3 | GO | NO-GO | Bloqueada (CI/licença) |
| V4 | GO COM RESSALVAS | NO-GO | Bloqueada |

**Consenso:** o modo somente leitura é defensável; a escrita não; a publicação
está tecnicamente preparada, mas depende de decisões humanas.
