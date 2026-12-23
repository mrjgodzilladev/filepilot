# ADR-0006 — Licença

- **Status:** proposta
- **Data:** 2026-12-22

## Contexto

O projeto é open-source autoral. O proprietário já tem outro projeto (Draftmuse) com licença própria; **não presumir que a licença do Draftmuse se aplica aqui**. A escolha afeta adoção, contribuições, proteção patentária e distribuição de dependências.

## Alternativas

### A. MIT

- **Prós:** máxima simplicidade e adoção; compatível com quase tudo; comum em apps desktop e no ecossistema Rust/JS.
- **Contras:** sem concessão explícita de patentes; sem cláusula de marca; não exige compartilhar modificações.

### B. Apache-2.0

- **Prós:** concessão explícita de patentes, cláusula de retaliação, proteção de marca (não concede uso de nome/logo), NOTICE para atribuições; também muito adotada.
- **Contras:** mais burocrática (NOTICE, indicação de mudanças); incompatível com alguns projetos GPL-2.0-only.

### C. MPL-2.0

- **Prós:** arquivos modificados permanecem abertos; bom equilíbrio.
- **Contras:** menos familiar para apps desktop; obrigações por arquivo.

### D. GPL-3.0 / AGPL-3.0

- **Prós:** garante abertura de derivados.
- **Contras:** reduz adoção em desktop e integração comercial; AGPL é especialmente impopular em apps locais.

### E. Proprietária

**Rejeitada** pelo caráter autoral open-source declarado.

## Decisão proposta

**Apache-2.0** para o código do FilePilot, com arquivo `NOTICE` mínimo e política de contribuição (DCO ou CLA leve a decidir).

Alternativa imediata: **MIT**, se a prioridade for máxima simplicidade e adoção.

## Justificativa

Para um produto que manipula arquivos do usuário e pode receber contribuições de terceiros, a concessão explícita de patentes e a cláusula de marca do Apache-2.0 têm valor real. MIT é perfeitamente defensável se o proprietário preferir simplicidade.

## Dependências e implicações

- **Tauri/Rust/JS:** ecossistema predominantemente MIT/Apache-2.0; compatível.
- **WebKitGTK (Linux):** LGPL-2.1+; distribuição dinâmica via sistema é o caso normal, mas é preciso cumprir obrigações e testar o pacote.
- **Qt/PySide6 (se escolhido):** LGPLv3/GPL/comercial; exige atenção a relink, avisos e não-estaticidade sem obrigações.
- **SQLite:** domínio público.
- **Fontes e ícones:** precisam ser próprios ou licenciados; não usar ativos de concorrentes.

## Consequências

- Apache: adicionar `LICENSE`, `NOTICE`, cabeçalhos opcionais, e checar compatibilidade de dependências.
- MIT: arquivo único; menor atrito.
- Em qualquer caso: registrar a decisão, verificar a licença de cada dependência antes de adicionar, e nunca copiar código de concorrente.

## Condições para revisar

1. Proprietário decidir por MIT.
2. Necessidade de compatibilidade com projeto GPL-2.0-only.
3. Modelo de negócio futuro (patrocínio, edição comercial) exigir outra análise.

## Evidências

- Apache License 2.0: https://www.apache.org/licenses/LICENSE-2.0
- MIT: https://opensource.org/license/mit
- Obrigações LGPL do Qt: https://www.qt.io/licensing/open-source-lgpl-obligations
- Licença do Draftmuse: **não consultada e não presumida** nesta fase.
