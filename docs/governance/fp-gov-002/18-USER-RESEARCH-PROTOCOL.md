# 18 — User research protocol

- **Data:** 2026-12-22
- **Status:** pacote pronto; **nenhum participante contatado**, nenhuma sessão realizada, nenhum resultado.
- **Amostra-alvo:** 8–12 participantes reais, pesquisa qualitativa exploratória (não é validação estatística de mercado).
- **Autorização:** contato real exige autorização específica do proprietário.

## 1. Objetivos

1. Entender como as pessoas organizam arquivos hoje e o que as faz perder tempo/perder arquivos.
2. Testar se a prévia explicada e o journal aumentam confiança e compreensão.
3. Comparar as direções D1/D2/D3 em tarefas reais de revisão.
4. Identificar linguagem e estados que confundem.
5. Medir esforço percebido de revisão e disposição de uso (sem induzir resposta).

## 2. Perguntas de pesquisa

- Que operações os usuários consideram perigosas e por quê?
- O que eles precisam ver para confiar em uma sugestão?
- Como interpretam "pronto", "conflito", "inválido", "ambíguo", "recuperado"?
- O que esperam que "desfazer" garanta?
- O que preferem: tabela densa ou fila guiada? Em que contexto?
- Quando o histórico é útil?
- Que informação é ruído?
- O que fariam se o destino já existisse?

## 3. Critérios de recrutamento

**Incluir** (equilibrar):
- 3–4 desenvolvedores/power users (Linux, Windows ou macOS).
- 2–3 designers/criadores.
- 3–4 iniciantes cautelosos.
- 1–2 pequena empresa (P1).
- ≥ 2 pessoas com deficiência visual/baixa visão que usem leitor de tela ou ampliação.

**Critérios gerais:** 18+, usa computador para arquivos pessoais/profissionais, pode dar consentimento.

**Excluir:** envolvidos no desenvolvimento, relação comercial não declarada com o proprietário, quem não consente.

**Screener (perguntas):** sistema operacional; frequência de organização de Downloads; já perdeu arquivo ao mover; ferramentas que usa; leitor de tela/ampliação; disponibilidade; consentimento.

## 4. Perfil dos participantes (a preencher)

| Código | Perfil | SO | AT/acomodação | Data | Duração |
|---|---|---|---|---|---|
| P01 | — | — | — | — | — |

Nenhuma linha acima pode ser preenchida sem sessão real.

## 5. Consentimento (minuta)

```
Termo de consentimento — pesquisa FilePilot (FP-GOV-002)

Você está sendo convidado(a) a participar de uma sessão de pesquisa sobre
organização de arquivos. O objetivo é entender como você organiza arquivos e
como avalia protótipos de uma ferramenta.

- Duração: cerca de 45–60 minutos.
- Você usará apenas dados fictícios; nenhum arquivo pessoal seu será lido.
- A sessão pode ser gravada em áudio/vídeo SOMENTE se você marcar a opção
  abaixo. Você pode participar sem gravação.
- As notas serão anonimizadas (P01, P02...). O material fica armazenado
  localmente por até 12 meses e depois é apagado.
- Você pode fazer perguntas, recusar qualquer tarefa ou sair a qualquer
  momento, sem qualquer prejuízo.
- Não há resposta certa ou errada; queremos sua opinião honesta.
- Compensação: [a definir pelo proprietário].

( ) Consinto com gravação de áudio/vídeo.
( ) Consinto com o uso anônimo de citações.

Nome: ____________________  Data: __________
```

## 6. Roteiro de entrevista (60 min)

1. **(5 min) Boas-vindas e consentimento.**
2. **(10 min) Contexto:** "Como você organiza seus arquivos hoje?", "Qual foi a última vez que perdeu ou não achou algo?", "Que ferramenta usa?", "O que já tentou que não funcionou?".
3. **(5 min) Primeira impressão:** abrir D1; "o que você acha que isto faz?", "o que você faria primeiro?".
4. **(25 min) Tarefas** (§7) com think-aloud; alternar a ordem das direções entre participantes (contrabalancear).
5. **(5 min) Comparação:** "qual usaria para quê?", "o que te deixou desconfortável?", "o que sobrou/sumiu?".
6. **(5 min) Questionário** (§8).
7. **(5 min) Fechamento:** disposição de usar, perguntas, agradecimento.

**Regras do moderador:** não ensinar durante a tarefa; perguntas abertas; tolerância a silêncio; registrar dificuldade sem culpar; nunca induzir ("você gostou, certo?").

## 7. Tarefas de usabilidade

| ID | Tarefa | Sucesso |
|---|---|---|
| T1 | Autorizar uma pasta e entender o que será lido. | Concluir e explicar "só leitura". |
| T2 | Encontrar 2 arquivos com conflito. | Localizar e explicar o conflito. |
| T3 | Decidir manter ambos em um conflito. | Concluir sem sobrescrever. |
| T4 | Identificar por que um arquivo foi sugerido. | Citar ≥ 2 motivos. |
| T5 | Distinguir hardlink de cópia idêntica. | Explicar corretamente. |
| T6 | Revisar lote de 50 itens e executar. | Concluir com contagem correta. |
| T7 | Desfazer um item e explicar o que o undo garante. | Concluir + explicar limites. |
| T8 | Interpretar estado bloqueado. | Explicar o motivo. |
| T9 | Interpretar recovery com duas cópias. | Explicar sem apagar. |
| T10 | Aumentar texto para 200% e navegar. | Concluir. |
| T11 | Usar só teclado em um fluxo. | Concluir. |

Cada tarefa: sucesso (sim/parcial/não), tempo, erros, ajuda dada, dificuldades, citação.

## 8. Questionário

**SEQ (após cada tarefa):** "Quão difícil foi esta tarefa?" 1 (muito difícil) – 7 (muito fácil).

**SUS (10 itens):** escala 1–5 de discordo a concordo, com itens padrão alternados.

**Perguntas próprias (1–5 + aberto):**
1. Eu entenderia o que a ferramenta faria antes de executar.
2. Eu confiaria nela para mover arquivos meus.
3. O histórico me ajudaria a recuperar um erro.
4. A tela me pareceu rápida.
5. Usaria no meu dia a dia.
6. O que mais te incomodou?
7. O que faltou?

**Não perguntar "você pagaria?" antes do fim**; se abordado, registrar disposição espontânea, nunca induzida.

## 9. Critérios de observação

- Compreensão (explica certo/errado/sem ajuda).
- Erros de seleção, de conflito, de confirmação.
- Recuperação: percebe o erro? tenta desfazer?
- Confiança declarada e comportamental (hesita, confirma, volta).
- Barreiras de a11y (foco, anúncio, ordem).
- Carga cognitiva (pausas, releitura, pedidos de ajuda).

## 10. Análise

1. Transcrever/anotar com timestamps.
2. Codificar por tema (aberto) + códigos esperados (compreensão, confiança, conflito, undo, a11y).
3. Agrupar em achados com severidade: crítica (leva a erro de dados), alta (bloqueia), média (fricção), baixa (estética).
4. Comparar direções por participante (contrabalanceado).
5. Reportar frequência e citações anonimizadas; **não** inferir significância estatística com n=8–12.
6. Separar o que os participantes **fizeram** do que **disseram**.

## 11. Template de registro anonimizado

```
Participante: P__
Perfil: __ | SO: __ | AT: __
Direção testada (ordem): D_ 
Tarefa: T__
Resultado: ( ) sucesso ( ) parcial ( ) falha
Tempo: __
Erros:
Ajuda necessária:
Citação:
Observação (a11y, foco, confusão):
Severidade:
```

## 12. Consolidação

- Tabela de tarefas × participantes.
- Lista de achados por severidade com evidência.
- Recomendações por direção.
- Seção de limitações.
- Conclusão: manter, ajustar ou descartar cada hipótese (H1–H6 de `17-PRODUCT-DISCOVERY`).

## 13. Ética

Consentimento informado; gravação opt-in; anonimização; retenção de 12 meses; direito de retirada; nenhum arquivo pessoal; compensação declarada; dados sensíveis evitados. LGPD aplicável.

## 14. O que este estudo não faz

- Não valida mercado nem preço.
- Não prove acessibilidade com uma pessoa apenas.
- Não substitui teste longitudinal de uso real.
- Não contata ninguém por conta própria.
