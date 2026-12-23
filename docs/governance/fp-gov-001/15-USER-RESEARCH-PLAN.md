# 15 — Plano de pesquisa com usuários

- **Data:** 2026-12-22
- **Status:** **plano apenas**. Nenhum participante foi contatado, nenhuma entrevista foi feita, nenhum resultado foi inventado.
- **Autorização:** D7 permite preparar; contato real exige autorização específica do proprietário.

## 1. Objetivos

Validar ou refutar as hipóteses que sustentam o produto antes de investir em M1:

| ID | Hipótese | Como será testada |
|---|---|---|
| H1 | O usuário entende o que a prévia fará e por quê. | Tarefas de compreensão com os protótipos A/B. |
| H2 | Explicação por item aumenta a confiança em relação a "caixa-preta". | Comparação com uma versão mínima sem explicação (controle). |
| H3 | O esforço de revisão é aceitável para lotes reais. | Tempo e taxa de conclusão em cenário de 50–300 itens. |
| H4 | O usuário valoriza undo verificado e journal. | Pergunta de valor + observação de uso de "desfazer". |
| H5 | Há disposição real de usar (e talvez pagar) no dia a dia. | Intenção declarada + pedido de instalar/testar. |
| H6 | O medo de automação é reduzido por "nada foi alterado antes de você revisar". | Teste de primeira impressão e SUS. |

## 2. Perguntas de pesquisa

1. Que informações o usuário precisa ver antes de permitir que um arquivo seja movido?
2. O que faz ele confiar ou desconfiar de uma sugestão automática?
3. Ele entende a diferença entre "mesmo arquivo (link)" e "cópia idêntica"?
4. Como ele lida com conflito de destino? Prefere pular, manter ambos ou decidir caso a caso?
5. O histórico e o desfazer são usados? Em que momento?
6. Qual direção (A mesa, B fila) reduz mais o esforço para o público inicial?
7. Que estados (bloqueado, recovery, inválido) são compreensíveis?
8. Que sinais de confiança são "decoração" e quais são funcionais?

## 3. Método

- 8–12 sessões moderadas, 45–60 min, remotas (com compartilhamento de tela) ou presenciais.
- Estrutura: entrevista curta (15 min) → teste de usabilidade com protótipo (25 min) → SUS/SEQ e perguntas abertas (10 min) → fechamento.
- Protótipos: `direcao-a.html` e `modo-b.html` com dados fictícios (ou protótipo de produção quando existir).
- Think-aloud moderado; o moderador não ensina durante a tarefa.
- Sem acesso a arquivos reais do participante.

## 4. Participantes (perfil)

| Segmento | Quantos | Critérios |
|---|---|---|
| Desenvolvedor / power user | 3–4 | Usa Downloads intensamente, Linux ou Mac/Windows, já tentou organizar. |
| Designer / criador | 2–3 | Muitos PSD/PNG/fontes, pastas de projeto. |
| Iniciante cauteloso | 3–4 | Raramente usa automação; precisa de explicação. |
| Pequena empresa | 1–2 | Documentos fiscais/contratos (P5, secundário). |
| Acessibilidade | ≥ 2 | Pessoa com deficiência visual/baixa visão, com adaptações e consentimento. |

Critérios de exclusão: trabalha no desenvolvimento do produto, tem relação comercial com o proprietário (sem declarar), não consente.

## 5. Ética e LGPD

- Consentimento informado por escrito (ou gravação verbal com testemunha), antes de qualquer dado.
- Gravação de áudio/vídeo **somente opt-in**; possibilidade de participar sem gravação.
- Nenhum arquivo pessoal é lido; os dados são fictícios.
- Dados armazenados localmente, anonimizados (códigos P01…), com prazo de retenção definido (ex.: 12 meses) e direito de retirada.
- Participantes podem interromper a qualquer momento.
- Compensação/incentivo: a decidir pelo proprietário; declarar antes.
- Classificação dos dados coletados: opinião e dados demográficos mínimos (não sensíveis por padrão).

## 6. Roteiro da sessão

1. **Boas-vindas e consentimento** (5 min): objetivo, gravação, voluntariedade, sem respostas certas.
2. **Contexto** (10 min): como organiza arquivos hoje; última vez que perdeu/encontrou algo; ferramentas; frustrações.
3. **Primeira impressão** (5 min): abrir o protótipo A; "o que você acha que isto faz?".
4. **Tarefas** (25 min): ver §7.
5. **Comparação A/B** (5 min): qual usaria para quê e por quê.
6. **Fechamento** (5 min): SUS, SEQ, pergunta de valor, disposição de continuar.
7. **Agradecimento e retirada de dados**.

## 7. Tarefas e medidas

| Tarefa | Sucesso | Medidas |
|---|---|---|
| T1 Autorizar uma pasta e começar a varredura | Concluir sem ajuda | sucesso, tempo, erros |
| T2 Ler o inventário e explicar o que foi encontrado | Explicar 3 números | compreensão |
| T3 Encontrar os 2 arquivos com conflito e explicar por que | Identificar e explicar | acertos |
| T4 Resolver um conflito mantendo ambos | Concluir | sucesso, decisão |
| T5 Identificar por que um arquivo foi sugerido | Citar ≥ 2 motivos | compreensão |
| T6 Explicar a diferença entre hardlink e cópia | Correta | acertos |
| T7 Revisar um lote de 50 itens e executar | Concluir | tempo, itens executados, erros |
| T8 Desfazer um item e explicar o que o undo garante | Concluir + explicar | acertos |
| T9 Interpretar o estado bloqueado | Explicar o motivo | compreensão |
| T10 Interpretar um recovery ambíguo | Explicar as duas cópias | compreensão |
| T11 Aumentar o texto para 200% e navegar | Concluir | sucesso |

Métricas: taxa de sucesso, tempo, erros, compreensão, SEQ (Single Ease Question), SUS, confiança percebida (1–5), intenção de uso (1–5), comentários qualitativos.

## 8. Análise

- Codificação temática de notas e transcrições.
- Severidade de problemas: crítica (impede ou induz a erro de dados), alta (bloqueia tarefa), média (fricção), baixa (estética).
- Com n = 8–12, **não** alegar significância estatística; resultados são qualitativos e indicativos.
- Comparar A e B dentro do mesmo participante (contrabalancear ordem).
- Relatório com evidências, citações anonimizadas, limitações.

## 9. Artefatos a preparar

- [ ] Termo de consentimento.
- [ ] Screener de recrutamento.
- [ ] Roteiro completo falado.
- [ ] Template de notas e códigos.
- [ ] Protocolo de anonimização e retenção.
- [ ] Relatório final.

## 10. Viés e limitações

- Amostra de conveniência da rede do proprietário.
- Produto novo, entusiasmo inicial.
- Participantes podem racionalizar em vez de relatar.
- Protótipo em Chromium pode diferir do WebKitGTK real.
- Uma única sessão não mede uso real; só um estudo longitudinal mede retenção.

## 11. O que falsificaria a hipótese

- Maioria não entende a prévia mesmo com explicação.
- Esforço de revisão percebido como pior que a bagunça.
- Ninguém confia em movimentação automática mesmo após undo verificado.
- Público inicial não vê problema real (só nós vemos).
- Acessibilidade inutilizável no webview mesmo com nomes explícitos.

## 12. Próximo passo

Proprietário autoriza contato → recrutar → agendar → executar → registrar. Nada disso ocorreu.
