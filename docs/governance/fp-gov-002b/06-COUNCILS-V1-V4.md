# 06 — Conselhos V1–V4 (avaliação focalizada das mudanças)

> Perspectivas analíticas **simuladas**. Não são pessoas nem pareceres independentes de terceiros. As notas de 002A são a referência; cada delta tem justificativa explícita.

## V1 — Produto e escopo

- **Nota: 6,0** (002A: 6,0 · Δ 0) · **Cobertura:** mercado/produto parcial · **Confiança:** média · **GO CONDICIONAL**
- **O que mudou:** a correção de F-06 permite um contrato de IPC baseado em IDs opacos sem perda de nomes; D4 mostra uma experiência mais coerente.
- **O que não mudou:** nenhuma evidência de demanda, nenhum usuário, nenhuma pesquisa autorizada. A dor específica de confiança/auditoria continua inferida.
- **Por que a nota não subiu:** segurança técnica não é validação de produto. Uma correção de serialização não move a percepção do usuário.
- **Condições:** pesquisa mínima com 8–12 pessoas; decidir público primário; não prometer entre-FS no MVP.
- **Risco principal:** construir o produto certo tecnicamente e errado mercadologicamente (R-34).

## V2 — Design e acessibilidade

- **Nota: 6,0** (002A: 5,5 · **Δ +0,5**) · **Cobertura:** protótipos/a11y parcial · **Confiança:** média-baixa · **GO CONDICIONAL**
- **O que mudou:** D4 corrige objetivamente o que a 002A apontou: texto maior, tabela semântica em 13 estados, nomes em caixa original, sem pills redundantes, trilha contextual, resultado explícito no conflito. axe 0 em 18 estados.
- **Por que só +0,5:** axe continua não sendo WCAG; não houve teste com leitor de tela nem humano; D1–D3 permanecem como estavam (por desenho).
- **Condições:** teste Orca humano antes de qualquer UI de M1; alternativa tabular obrigatória em qualquer direção visual.
- **Risco principal:** falsa confiança gerada por axe limpo (R-43).

## V3 — Engenharia, testes, integridade e desempenho

- **Nota: 7,5** (002A: 7,5 · Δ 0) · **Cobertura:** código/testes alta; plataformas baixa · **Confiança:** alta no código · **GO CONDICIONAL para M1 leitura**
- **O que mudou:** 97 → **114 testes**; F-01/F-03/F-04/F-06/F-07 corrigidos e verificados; F-08/F-09 parcialmente; revalidação antes do rename; checkpoint honesto; journal 100k medido.
- **Por que a nota não subiu:** os riscos arquiteturais que pesam na nota (lease, retenção/archive, streaming, cobertura percentual) continuam abertos. Corrigir achados pontuais melhora a qualidade, não remove os limites.
- **Condições:** lease/instância única, IDs opacos, streaming antes de 1M, cobertura em CI.
- **Risco principal:** WAL em disco com leitor longo (R-40).

## V4 — Contraponto crítico

- **Nota: 5,0** (002A: 4,5 · **Δ +0,5**) · **Cobertura:** riscos/bloqueios alta · **Confiança:** média-alta · **NO-GO para M1 agora**
- **O que mudou:** as correções são reais e demonstráveis; reconheço seis achados de fato corrigidos.
- **Por que +0,5:** havia alegação de correção que não resistia (AUD-04) e agora há honestidade sobre a parcialidade; F-06/F-07 eliminam perdas silenciosas reais.
- **Por que continua NO-GO:** TOCTOU não foi corrigido; F-08 não tem lease; o WAL pode inflar 66×; a stack não tem teste humano; o produto não tem usuário; C1–C6 seguem não atendidas.
- **Condições:** Orca humano, pesquisa mínima, nome/licença, plataforma real, cobertura.
- **O que me faria mudar:** perda de dados em teste, a11y reprovada, ou evidência de que ninguém usa o diferencial.

## Contestação cruzada

| De → Para | Alegação | Resposta |
|---|---|---|
| V4 → V3 | “114 testes não medem cobertura” | V3 aceita: a cobertura percentual continua não medida; a nota não é prova de cobertura. |
| V3 → V4 | “NO-GO confunde M1 leitura com executor” | V4 mantém: a UI de M1 ainda depende de stack não homologada e de produto não validado. |
| V2 → V1 | “D4 não é validação de produto” | V1 concorda; D4 é evidência de design, não de demanda. |
| V1 → V2 | “axe 0 em D4 pode repetir a falsa confiança” | V2 concorda e mantém o teste humano como condição. |
| V4 → V2 | “D4 não foi testado no WebKitGTK” | V2 aceita como limitação declarada. |

## Convergências

- Nenhuma stack homologada.
- Nenhuma validação de produto.
- As correções são reais, mas não removem os bloqueios de M1.
- O caminho mais defensável hoje é não iniciar M1; se o proprietário decidir iniciar, que seja somente leitura e com as condições explícitas.

Média das quatro vozes: **6,1** (002A: 5,9). Os deltas são explicados acima; a média não decide nada.
