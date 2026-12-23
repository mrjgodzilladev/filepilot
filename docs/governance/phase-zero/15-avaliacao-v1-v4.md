# Avaliação V1–V4

- **Data:** 2026-12-22
- **Natureza:** exercício estruturado de múltiplas perspectivas sobre a mesma proposta. **Não é deliberação independente de pessoas reais** nem parecer de especialistas externos. As vozes abaixo são papéis analíticos simulados, com contrapontos explícitos.
- **Entrada:** PRD, escopo, modelo de domínio, ADRs, threat model, PoC.

---

## V1 — Necessidade, estratégia, viabilidade, diferenciação, sustentabilidade

**Parecer:** favorável com condições.

- **Necessidade:** há dor documentada em organização de arquivos (seção 1), mas a dor específica de "confiança/auditoria" é inferida, não medida.
- **Estratégia:** entrar por um nicho (Linux desktop + power users/devs) e expandir depois é mais realista do que competir de frente com Hazel/File Juggler.
- **Viabilidade:** stack única pequena equipe; Rust+Tauri é viável, mas o escopo de produto é grande para uma pessoa.
- **Diferenciação:** a **combinação** prévia explicada + journal + recovery verificado + conflitos é defensável; cada peça existe isolada no mercado.
- **Sustentabilidade:** modelo de receita não definido. Open source com doações/patrocínio é possível, mas manutenção de app desktop é caro. Precisa de decisão.

**Condições:** validar a hipótese de valor com 8–12 usuários antes de investir meses; definir modelo de sustentação; não prometer 3 plataformas no início.

**Risco estratégico principal:** ser "mais um organizador" e não conseguir comunicar a diferença.

---

## V2 — Experiência, clareza, produtividade, identidade, simplicidade

**Parecer:** favorável, com alerta de complexidade.

- **Experiência:** a promessa "controle antes da ação" é boa, mas precisa ser sentida, não só exibida. A tela não pode parecer um painel de controle de avião.
- **Clareza:** a explicação por item é o melhor ativo; linguagem simples, não jargão de engenharia.
- **Produtividade:** a direção A é rápida para volume; B é melhor para entender; C é para auditar. Não misturar tudo na mesma tela sem hierarquia.
- **Identidade:** "calmo, honesto, auditável" é distinto do "mágico" dos concorrentes. Paleta sóbria, sem gradiente de landing page.
- **Simplicidade:** o MVP deve esconder estados raros atrás de "detalhes", mas **nunca** esconder que algo falhou ou é ambíguo.

**Condições:** teste de compreensão com iniciantes; revisão de acessibilidade antes do design final; no máximo um conceito novo por tela.

**Risco de experiência:** mostrar tantas salvaguardas que o usuário sinta que precisa de um curso.

---

## V3 — Arquitetura, implementação, testes, confiabilidade, desempenho, empregabilidade

**Parecer:** favorável com forte ressalva de esforço.

- **Arquitetura:** separação Domain/Scanner/Rule Engine/Planner/Resolver/Executor/Journal/Recovery/Persistence/IPC/UI é correta e testável. O domínio independente de framework é a melhor decisão técnica do plano.
- **Implementação:** Rust+Tauri+Svelte é sólido, mas duas linguagens e um webview aumentam o custo. O PoC provou o protocolo em Python, não a stack final.
- **Testes:** o núcleo é altamente testável; a UI E2E e a a11y são os pontos difíceis.
- **Confiabilidade:** journal + reconciliation é o coração; precisa de mais testes de corrupção e concorrência do que o PoC fez.
- **Desempenho:** 10k em 4,4 s no PoC Python é confortável; Rust deve ser melhor. O gargalo real será UI com 100k linhas (virtualização).
- **Empregabilidade:** Rust+Tauri é stack valorizada; PySide6 também é empregável, mas menos moderna.

**Condições:** spike obrigatório de acessibilidade/Wayland antes de congelar a stack; fatia M1 somente-leitura antes de qualquer execução real; cobertura de estados do journal.

**Risco técnico principal:** acessibilidade da webview e complexidade de distribuição no Linux.

---

## V4 — Perda de dados, permissões, falsos positivos, concorrência, complexidade, limitações, fracasso

**Parecer:** risco aceitável **somente** com escopo restrito.

- **Perda de dados:** mitigada por nunca sobrescrever, nunca excluir, journal e undo verificado. Residuais: TOCTOU detectável mas não eliminável; queda de energia; volume removível; bug no recovery.
- **Permissões:** rodar como usuário, sem admin, com raízes explícitas. Correto.
- **Falsos positivos:** são o maior risco prático. Uma regra errada em 10 mil arquivos é um desastre percebido. Prévia + seleção + undo ajudam; a responsabilidade final é dividida com o usuário.
- **Concorrência:** claim e revalidação reduzem, mas há janela. Instância única de UI é obrigatória.
- **Complexidade:** muitos estados e transições; um bug na máquina de estados pode mentir no histórico. Testes de modelo e invariantes são obrigatórios.
- **Limitações:** não prometer NFS/SMB, Windows/macOS no MVP, nem "desfazer tudo".
- **Cenários de fracasso:**
  1. Regra mal configurada move muitos arquivos → undo em massa pode ser parcial; UI precisa ser honesta.
  2. Journal corrompido após queda → precisa de backup e detecção.
  3. Volume removível desaparece → AMBIGUOUS, sem apagar.
  4. Webview comprometida → IPC mínimo limita o dano.
  5. Usuário ignora a prévia → reduzir atrito, não culpar.

**Condições inegociáveis:** sem `delete` no MVP; movimento entre FS bloqueado no MVP; nenhum estado ambíguo resolvido automaticamente; testes de recuperação antes de qualquer release.

---

## Contrapontos e divergências

### C1 — V4 × V1: "vale automatizar?"
- **V4:** o risco de uma regra errada é alto; talvez o produto deva ser só um revisor.
- **V1:** um revisor sem ação não resolve a dor; o valor está em agir com segurança.
- **Síntese:** estratégia B (sugerir → revisar → executar → supervisionar) responde aos dois.

### C2 — V2 × V4: quanta verdade mostrar?
- **V2:** a tela não pode expor todos os estados raros.
- **V4:** esconder ambiguidade é perigoso.
- **Síntese:** hierarquia: resumo sempre visível; detalhes sob demanda; **nunca** esconder falha/ambiguidade.

### C3 — V3 × V2: acessibilidade da webview
- **V3:** se o leitor de tela falhar em WebKitGTK, a direção A fica inviável.
- **V2:** melhor descobrir antes de construir meses de UI.
- **Decisão:** spike de a11y/Wayland como condição do ADR-0001.

### C4 — V1 × V3: Rust vs PySide
- **V1:** velocidade de entrega importa.
- **V3:** segurança de FS é o núcleo; Rust é melhor; PySide é fallback se a11y for bloqueante.
- **Divergência mantida:** depende do spike.

### C5 — V4 × V1: mercado de confiança
- **V4:** concorrentes gratuitos já entregam automação; o usuário pagaria por confiança?
- **V1:** é uma hipótese a testar, não uma certeza.
- **Divergência mantida:** exige pesquisa com usuários.

### Divergências registradas (não resolvidas)

| ID | Divergência | Situação |
|---|---|---|
| D1 | Stack: Rust+Tauri vs Python+PySide6 | Pendente de spike de a11y/Wayland. |
| D2 | Movimento entre FS no MVP | Recomendação: bloquear; V1/V2 preferem incluir. |
| D3 | Nome público | Pendente do proprietário. |
| D4 | Público inicial: devs/power users vs pequena empresa | Pendente de validação. |
| D5 | Agendamento no MVP | Recomendação: não; V1/V2 veem valor. |
| D6 | Densidade da UI (direção A vs B) | Recomendação: A com modo B. |
| D7 | Licença MIT vs Apache-2.0 | Pendente do proprietário. |

---

## Estratégias de produto

### A. MVP estritamente manual e seguro

- **Escopo:** usuário escolhe cada arquivo e cada destino; sem regras automáticas; sem execução em lote além do que foi selecionado.
- **Prós:** menor risco; mais rápido de lançar; confiança máxima.
- **Contras:** pouco difere de um gerenciador de arquivos; não resolve a dor de volume; não justifica um produto novo.
- **Veredito:** bom como **primeira fatia técnica**, insuficiente como MVP de produto.

### B. MVP com sugestões e revisão, seguido de automação supervisionada

- **Escopo:** regras geram sugestões; usuário revisa e executa; automação agendada só depois, com limites e journal.
- **Prós:** equilibra valor e confiança; cria o hábito de revisão; permite medir compreensão; é o que o PoC e o PRD sustentam.
- **Contras:** atrito; pode parecer "só um preview".
- **Veredito:** **recomendada**.

### C. Produto completo com automação em tempo real

- **Escopo:** watch folders, execução contínua, agendamento, entre FS, regras ricas desde o início.
- **Prós:** experiência "mágica"; concorre de igual para igual em recursos.
- **Contras:** repete os modos de falha dos concorrentes; difícil de testar; contradiz o posicionamento de confiança; maior chance de perda de dados no primeiro contato.
- **Veredito:** rejeitada para o MVP; reconsiderar somente após B validado e journal/undo estáveis.

---

## Recomendação final

**Estratégia B**, com escopo P0 de `07-escopo-mvp.md`:

1. Sugerir → revisar → executar → registrar.
2. Sem exclusão permanente, sem scripts, sem automação irrestrita.
3. Movimento entre FS bloqueado no MVP.
4. Automação supervisionada somente no P1, com limites por execução.

**Condições para reconsiderar:**
- Se testes com usuários mostrarem confusão com regras → voltar para A por um incremento.
- Se B provar confiança e segurança por pelo menos um ciclo de release → avançar para automação supervisionada (C limitada).
- Se a a11y ou Wayland inviabilizar Tauri → reconsiderar stack, não o produto.

**Classificação para entrada em implementação:** **GO CONDICIONAL** (ver `19-relatorio-mestre.md`).
