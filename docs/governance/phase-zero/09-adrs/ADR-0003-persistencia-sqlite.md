# ADR-0003 — Persistência com SQLite para configuração, regras, histórico e journal

- **Status:** proposta
- **Data:** 2026-12-22

## Contexto

Precisamos guardar configurações, regras, planos, operações e eventos de forma durável, consultável, resistente a crash e local-first. O journal precisa sobreviver a interrupções no meio de uma operação e permitir reconciliação no próximo início.

## Alternativas

### A. JSON/YAML em arquivos

- **Prós:** simples, legível, fácil de versionar; bom para importar/exportar regras.
- **Contras:** escrita não atômica sem técnica extra (temp + fsync + rename), difícil consultar histórico, sem transações para concorrência, corrupção por escrita parcial.
- **Veredito:** adequado para **exportação** de regras/planos, inadequado como journal.

### B. SQLite

- **Prós:** transações ACID, WAL com leitores concorrentes, arquivo único, zero servidor, amplamente disponível, ferramentas de inspeção, maduro em desktop.
- **Contras:** WAL exige mesmo host e não funciona em FS de rede; necessidade de checkpoint; schema/migrações.
- **Veredito:** melhor custo/benefício para journal e configuração.

### C. Sled / redb / LMDB (KV embarcado)

- **Prós:** rápido, simples para append.
- **Contras:** menos ferramental de inspeção, sem SQL para histórico, ecossistema menor.
- **Veredito:** alternativa razoável só se SQLite for gargalo comprovado.

### D. PostgreSQL

- **Prós:** robusto, concorrência.
- **Contras:** servidor externo, fere local-first e simplicidade de distribuição.
- **Veredito:** rejeitado.

### E. Log append-only + índice em memória

- **Prós:** simples e durável.
- **Contras:** consultas complexas exigem índice; recuperação manual.
- **Veredito:** pode complementar (log de diagnóstico), não substituir o journal.

## Decisão

**SQLite**, com:

- `journal_mode=WAL`, `synchronous=FULL` para o journal, `foreign_keys=ON`, `busy_timeout` configurado.
- **Dois bancos separados:** `config.db` (workspace, regras, preferências) e `journal.db` (planos/operações/eventos/recuperação), para isolar corrupção e permitir backup independente.
- Migrações versionadas e backup automático antes de migrar.
- Journal sempre em diretório local do app, **nunca** dentro de pasta sincronizada ou unidade de rede.
- Conteúdo de arquivos nunca é armazenado no banco; apenas identidades, caminhos e estados.
- Exportação de regras/planos em JSON/YAML para interoperabilidade.

## Justificativa

SQLite oferece transações e recuperação após crash com um arquivo local, sem servidor, e é inspecionável com `sqlite3`. O custo de `synchronous=FULL` é aceitável para operações de arquivo (I/O de arquivo domina). WAL permite que a UI leia o progresso enquanto o executor escreve.

## Consequências

- **Positivas:** journal confiável, consultável, recuperável; sem serviço externo.
- **Negativas:** schema a manter; WAL não pode ficar em FS de rede; checkpoint periódico.
- **Mitigação:** `PRAGMA wal_autocheckpoint` padrão; checkpoint manual ao encerrar; teste de recuperação após kill -9.

## Condições para revisar

1. Taxa de escrita do journal virar gargalo mensurável em 100k+ operações.
2. Necessidade de múltiplos processos muito concorrentes (SQLite serializa escritores).
3. Requisito de anexar conteúdo/metadados volumosos (aí considerar um segundo armazenamento).

## Evidências

- WAL: https://www.sqlite.org/wal.html (vantagens, concorrência, limitação em FS de rede)
- Atomic commit: https://www.sqlite.org/atomiccommit.html
- Versão observada no ambiente: SQLite 3.54.1 (2026-12-22).
- PoC: journal SQLite em WAL/FULL sobreviveu a crashes injetados (X05, X06, X17) e concorrência entre dois workers (X08).
