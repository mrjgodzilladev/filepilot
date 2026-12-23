# 26 — Council V2 (design and experience)

> Perspectiva analítica simulada. Não é uma pessoa real nem um parecer independente de terceiro.

## Parecer inicial

**Nota: 6,0/10 · Confiança: média-baixa · Recomendação: GO CONDICIONAL**

## Fundamentação

1. **Identidade:** as três direções são genuinamente distintas (D1 técnico denso, D2 guiado claro, D3 estúdio visual). Não são variações superficiais.
2. **Usabilidade:** D1 é eficiente para power users; D2 é melhor para iniciantes; D3 é mais exploratório. A combinação D1+D2+D3 como explorador é a mais defensável.
3. **Acessibilidade:** **não homologada**. O WebKitGTK não expõe texto estático como texto acessível; a mitigação com `aria-label` funciona parcialmente; o Qt expõe texto e células melhor; o teste humano com Orca não foi feito.
4. **Interação:** os protótipos são estáticos; fluxos completos de teclado não foram testados no app real.
5. **Consistência:** a linguagem "nada foi alterado" e os estados nomeados são bons. Falta testar compreensão.
6. **Clareza operacional:** a matriz de confiança (`22-TRUST-AND-SAFETY-UX.md`) está bem definida, mas não implementada.
7. **Confiança do usuário:** o conceito é forte; a execução depende de não mentir em nenhum estado.

## Evidências usadas

- `13-ACCESSIBILITY-AUDIT.md`, `14-STACK-COMPARISON.md`, `20-DESIGN-DIRECTIONS.md`, `21-PROTOTYPE-EVALUATION.md`, `22-TRUST-AND-SAFETY-UX.md`.
- Logs de fala do Orca.

## Condições

1. Teste humano Orca antes de homologar a stack de UI.
2. Teste com usuários dos protótipos D1/D2/D3.
3. Implementar os estados de confiança na UI real (não só documentar).
4. Garantir nomes acessíveis em todo texto informativo.
5. Não declarar WCAG com base em axe.

## Bloqueios

- **Bloqueio de homologação:** acessibilidade não validada por humano.
- Nenhum bloqueio para continuar prototipando.

## O que mudaria minha nota

- Para cima: Orca humano aprovando D1/D2 com nomes explícitos; teste de compreensão com iniciantes.
- Para baixo: webview inutilizável com leitor de tela; usuários não entenderem os estados.
