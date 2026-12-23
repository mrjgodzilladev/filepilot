# FP-EXEC-001 — Safe Filesystem Execution Research (charter)

- **Data:** 2026-12-23
- **Estado:** **BLOQUEADO / NÃO INICIADO**
- **Relação com o produto:** linha de pesquisa independente. O roadmap
  somente leitura (`M1`) não depende desta linha, e esta linha não habilita nada
  no IPC.

## 1. Objetivo

Pesquisar, sem promover a produção, se é possível executar movimentos/renomeações
com garantias demonstráveis de integridade em Linux, e sob quais condições.

## 2. Não objetivos

- Não criar executor de produção.
- Não adicionar comandos de escrita ao IPC.
- Não adicionar `Delete` ou variantes destrutivas.
- Não conectar o harness experimental ao app desktop.
- Não declarar garantias universais a partir de resultados de laboratório.

## 3. Bloqueios herdados (com evidência)

| ID | Bloqueio | Evidência | Critério de saída |
|---|---|---|---|
| E-1 | TOCTOU residual entre revalidação e syscall por nome | `fp-gov-002b/03-TOCTOU.md`; RR-01 | Mitigação aceita por governança ou operação 100% por descritor |
| E-2 | Claims sem lease/heartbeat | RR-02 | Lease com fencing token e testes de worker morto |
| E-3 | WAL sem archive/prune | RR-03 | Política de retenção + métrica + teste de leitor longo |
| E-4 | Crash consistency sob falha de energia não testada | RR-18 | Teste controlado de energia/crash em VM |
| E-5 | Recuperação idempotente sob falha no meio do recovery | `crash_durante_recovery…` parcial | Cenários exaustivos de crash em cada estado |
| E-6 | Garantias por plataforma | Linux only | Adaptador + teste real por plataforma |
| E-7 | Case folding incompleto | RR-04 | Tabela completa (feito na 003B) ou FS restrito |
| E-8 | Executor experimental separado do produto | `05-OPERATIONS-MATRIX` | Auditoria de fronteira a cada mudança |

## 4. Fases propostas

1. **Pesquisa:** levantar técnicas (renameat2, O_TMPFILE, RENAME_EXCHANGE,
   operações relativas a descritor, journaling com intenção durável).
2. **Experimentos:** somente em `/tmp/opencode`/`/dev/shm`, com fixtures
   descartáveis e logs reproduzíveis.
3. **Invariantes:** cada garantia precisa de teste que falhe sem a mitigação.
4. **Revisão:** V3/V4 + revisão humana. Nenhuma habilitação sem G9.
5. **Decisão:** manter bloqueado, restringir plataforma ou aceitar risco
   formalmente.

## 5. Regras de segurança

- Nenhum dado real, nenhum `sudo`, nenhum dispositivo de bloco.
- Falha de energia só pode ser simulada em ambiente controlado (VM), nunca no
  host.
- Resultados de laboratório não são garantia universal.
- Qualquer progresso parcial fica registrado sem promover o executor.

## 6. Roadmap somente leitura (independente)

O núcleo de leitura segue em `M1` com seus próprios itens: teste humano de
leitor de tela, CI remota, decisão de exposição, cobertura de frontend,
atribuições. Ele **não** espera a FP-EXEC-001.
