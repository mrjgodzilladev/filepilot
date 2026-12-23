# 08 — Simulações estratégicas e conselhos V1–V4

> As vozes V1–V4 são **perspectivas analíticas simuladas**, não pessoas. As estimativas são qualitativas e não têm probabilidades inventadas.

## Parte I — Caminhos A–F

| Dimensão | A: manter Tauri | B: manter Rust, trocar apresentação | C: corrigir riscos antes de M1 | D: reduzir escopo de M1 | E: suspender até pesquisa | F: nova arquitetura |
|---|---|---|---|---|---|---|
| Benefícios | Produtividade, portabilidade, stack já implementada | Melhor a11y observada (Qt), núcleo intacto | Reduz surpresas de integridade/estado | Entrega leitura mais cedo, menos risco | Não constrói o produto errado | Só se evidência exigir |
| Custos | A11y incerta; possível retrabalho | Reimplementar UI/IPC; integração Rust↔Qt | Tempo; adia M1 | Menos valor por entrega | Nada é entregue; momentum | Altíssimo |
| Riscos | Reprovação no Orca depois de investir | Perder produtividade web e 18 estados | Risco de nunca "terminar" | Escopo pode ficar inútil | Oportunidade e motivação | Over-engineering |
| Dependências | Teste humano | Teste humano reprovado + decisão | Lista de pendências, recursos | Aprovação do proprietário | Autorização de pesquisa | Evidência forte |
| Retrabalho | Baixo agora, alto se falhar | Alto na UI, zero no núcleo | Médio | Baixo | Nenhum | Total |
| Reversibilidade | Alta (núcleo separado) | Média (UI descartável) | Alta | Alta | Alta | Baixa |
| Complexidade | Média | Alta | Média | Baixa | Baixa | Muito alta |
| Valor para o usuário | Alto se a11y ok | Alto se Qt for bem executado | Indireto | Médio | Adiado | Incerto |
| Valor para portfólio | Alto (Rust+Tauri+SQLite) | Alto (Rust+Qt) | Médio | Médio | Baixo | Alto se justificado |
| Evidência favorável | Wayland funciona; núcleo pronto; matriz 6,95 | Qt expõe texto/células; matriz 7,09 | F-02/F-03 mostram lacunas reais | P0 já é grande; D6 | Produto não validado | Nenhuma no momento |
| Evidência contrária | Texto estático não exposto; teste humano pendente | Custo de UI; híbrido Rust/Qt não testado | Pode adiar valor sem sinal de mercado | Pode remover o diferencial | Sem aprendizado | Complexidade desproporcional |
| Condições necessárias | Orca humano aprovado ou mitigação aceita | Orca humano reprovado + proprietário aprovar | Lista curta e priorizada | Aprovação do escopo | Autorização e recrutamento | Evidência de impossibilidade nas demais |

**Leitura:** A e B são os caminhos de produto; C e D são de execução; E é uma pausa de aprendizado; F não se justifica hoje. Nada nesta tabela decide.

## Parte II — Simulações por cenário

| Cenário | A | B | C | D | E |
|---|---|---|---|---|---|
| **Otimista** (Orca aprova, pesquisa positiva, nome/licença decididos) | Avança bem | Desnecessário | Curto | Menos necessário | Perde tempo |
| **Base** (pendências humanas, sem pesquisa) | Mantém-se provisório | Fica como fallback | Recomendado em paralelo | Razoável | Defensável |
| **Pessimista** (Orca reprova, demanda fraca, nome indefinido) | Retrabalho | Necessário se Qt for aprovado | Ainda mais necessário | Insuficiente | **Mais defensável** |
| **Falha da stack** (WebKitGTK inutilizável com AT) | Abandona Tauri | **Único caminho de produto** | Secundário | Secundário | Possível |
| **Baixa demanda** (pesquisa negativa) | Escopo deve reduzir | Não resolve demanda | Pode ser desperdício | Ameniza | **Correto** |
| **Crescimento de volume** (1M arquivos) | Exige streaming | Igual | Inclui streaming | Pode adiar | Não resolve |
| **Risco crítico de integridade** (perda de dados) | Para tudo | Para tudo | **Prioridade absoluta** | Não ajuda | Aceitável |
| **Necessidade de a11y superior** | Contorna com nomes | **Melhor caminho** | Secundário | Secundário | Talvez |
| **Recursos limitados** | Foco no Orca | Caro | Só o essencial | **Melhor custo-benefício** | Barato mas sem produto |

**Premissas:** uma máquina, um desenvolvedor principal, sem prazo comercial declarado, M1 restrito a leitura. Nenhuma probabilidade é atribuída a cenários.

## Parte III — Conselhos V1–V4 (cinco rodadas consolidadas)

### Rodada 1 — Leitura independente
Cada voz leu as evidências de FP-GOV-002 e desta reauditoria sem veredito prévio. Nenhuma decidiu antes da rodada 2.

### Rodada 2 — Pareceres individuais

#### V1 — Estratégia, utilidade e produto
- **Nota: 6,0/10 · Cobertura: mercado/produto (parcial) · Confiança: média · GO CONDICIONAL**
- Principais evidências: concorrentes mapeados e verificados; nenhuma demanda medida; posicionamento H-A plausível.
- Favoráveis: dor real documentada (downloads, conflitos, undo limitado); diferencial de confiança coerente; MVP escopado.
- Contrários: nenhum usuário falou com o time; entre-FS (dor de criadores) está fora; mercado barato.
- Riscos: construir o produto errado (R-34); sobrevivência do modelo (R-03).
- Condições: pesquisa real antes de M1 amplo; decidir público primário.

#### V2 — Design, experiência e acessibilidade
- **Nota: 5,5/10 · Cobertura: protótipos/a11y (parcial) · Confiança: média-baixa · GO CONDICIONAL (UI só após teste humano)**
- Evidências: axe 0 em 67 estados; AT-SPI e Orca nos dois toolkits; D2/D3 sem semântica tabular.
- Favoráveis: três direções realmente distintas; D2 excelente para iniciantes; D1 sólida.
- Contrários: nenhum teste humano; WebKitGTK não expõe texto estático; "axe limpo" gerou confiança excessiva.
- Riscos: R-10/R-29/R-30/R-33.
- Condições: teste Orca antes de qualquer UI de M1; alternativa tabular em D3.

#### V3 — Arquitetura, testes, integridade, segurança e desempenho
- **Nota: 7,5/10 · Cobertura: código/testes (alta), plataformas (baixa) · Confiança: alta no código · GO CONDICIONAL para M1 leitura**
- Evidências: 97 testes reproduzidos; AUD 01/02/03/05 verificados por reversão; TOCTOU demonstrado sem sobrescrita; 100k de journal medido; benchmarks dentro do ruído.
- Favoráveis: sem falha estrutural; `unsafe` isolado; recovery conservador; erros tipados.
- Contrários: WAL amplifica com leitor; estado pendurado em falha de rename; claim sem lease; sem cobertura.
- Riscos: R-13/R-23/R-35.
- Condições: lease/instância única, IDs opacos, streaming antes de 1M, cobertura em CI.
- **Discordo de V4 em um ponto:** M1 somente leitura não é o mesmo que executor de produção; os riscos de integridade pesam mais no M2.

#### V4 — Contraponto crítico
- **Nota: 4,5/10 · Cobertura: riscos/chão (alta) · Confiança: média-alta nos bloqueios · NO-GO para M1 agora**
- Evidências: nenhuma condição C1–C6 atendida; produto não validado; stack não homologada; plataformas não testadas.
- Favoráveis a si mesmo: a recommendation de 002 diz que qualquer condição não atendida ⇒ NO-GO.
- Contra os outros: "97 testes" não mede cobertura; "benchmarks reproduzidos" em tmpfs não generaliza; "Qt a11y melhor" é app mínimo; "mercado existe" não é demanda do produto.
- Riscos: transformar pesquisa interna em produto sem usuário.
- Condições: Orca humano, pesquisa mínima, nome/licença, plataforma real, cobertura.

### Rodada 3 — Contestação cruzada

| Conteste | Alegação | Resposta |
|---|---|---|
| V2 → V1 | "Posicionamento H-A é uma hipótese apresentada como estratégia" | V1 aceita: mantém H-A como hipótese, não conclusão. |
| V1 → V2 | "D2 como modo de revisão é lento e não tabular" | V2 aceita a crítica estrutural; mantém D2 para onboarding. |
| V3 → V4 | "NO-GO para M1 confunde leitura com execução" | V4 responde: M1 ainda constrói UI sobre stack não homologada e produto não validado; o bloqueio é de homologação, não de código. |
| V4 → V3 | "Nota 7,5 compensa riscos que o 33 declara bloqueantes" | V3 reduz a condição: GO só com C1–C6; a nota não é autorização. |
| V2 → V3 | "O achado F-02 (WAL) não é de UX; por que entra na sua conta?" | V3: é de operação; afeta retenção e previsibilidade do usuário final. |
| V1 → V4 | "Sem produto não há risco de integridade a discutir" | V4: por isso mesmo M1 deve esperar validação mínima. |

### Rodada 4 — Simulação e sensibilidade
Convergências robustas: se o peso de a11y for alto, B; se o peso de validação de produto for alto, E; com recursos limitados, D. Divergência não resolvida: V4 quer E/D antes de M1; V3 aceita M1 leitura condicionado; V1 e V2 adiam a decisão ao teste humano.

### Rodada 5 — Parecer definitivo da reauditoria

| Voz | Nota | Cobertura | Confiança | Parecer |
|---|---:|---|---|---|
| V1 | 6,0 | Mercado/produto (parcial) | Média | GO CONDICIONAL |
| V2 | 5,5 | Design/a11y (parcial) | Média-baixa | GO CONDICIONAL |
| V3 | 7,5 | Código/testes (alta) | Alta no código | GO CONDICIONAL |
| V4 | 4,5 | Riscos/bloqueios (alta) | Média-alta | NO-GO para M1 agora |

Média simples: **5,9/10**. As divergências permanecem visíveis. A nota de V3 não compensa os bloqueios de V2/V4; a de V4 não anula o fato de que o código suporta M1 leitura.

## Parte IV — Deliberação

Não há consenso forçado. O consenso mínimo é: **a stack e o produto não estão homologados; o código está pronto para M1 somente leitura sob condições**. A decisão final é do proprietário.
