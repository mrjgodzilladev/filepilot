# 07 — Recovery protocol

- **Data:** 2026-12-22
- **Implementação:** `fp-journal::recovery` (`recover`, `recover_with_limit`, `recover_decision`) e `fp-poc-rs::plan_undo`.

## 1. Definições

| Termo | Significado |
|---|---|
| **Recuperação** | Reconciliação entre o journal e o filesystem após interrupção. **Nunca cria efeitos no FS.** |
| **Reconciliação** | Comparar evidência observada (origem/destino) com a intenção registrada e decidir um estado terminal ou `RECOVERY_REQUIRED`. |
| **Desfazer (undo)** | Nova operação planejada e journalada que inverte uma operação `COMMITTED`, somente após revalidação. |
| **Retry** | Nova sessão a partir de um novo plano; não é replay cego. |
| **Ambíguo** | Estado em que o journal e o FS não permitem concluir com segurança. Exige humano. |

## 2. Quando a recuperação roda

1. Na abertura do app, antes de permitir novas execuções.
2. Após crash de worker (novo processo).
3. Antes de criar uma nova sessão de execução sobre o mesmo journal (política a implementar em M2).
4. Manualmente, pela UI de recuperação.

Em M0, o harness a executa explicitamente (`fp-poc-rs recover`).

## 3. Pré-condições e propriedade

- **Um único recuperador por journal** (lock de processo/arquivo; em M0, o teste garante execução serializada).
- `PRAGMA integrity_check` antes de confiar no banco.
- Backup do journal antes de qualquer decisão em lote (recomendado; implementado por `backup_to`).
- A recuperação **não** move, copia, sobrescreve nem apaga arquivos do usuário.
- Claims órfãos em `PLANNED` são liberados (`release_stale_claims`), pois nada aconteceu.

## 4. Algoritmo

```
recover(journal, probe, max_decisions):
    actions = []
    for op in journal.nonterminal():
        if op.state == PLANNED: continue          # nada aconteceu
        src = probe.observe(op.src_root, op.src_rel)
        dst = probe.observe(op.dst_root, op.dst_rel)
        (decision, rationale) = reconcile(op.expected.src, src, dst)
        journal.recover_decision(op.id, decision, rationale, src.evidence, dst.evidence)
        actions.append(...)
        if len(actions) >= max_decisions: break
    return actions
```

`safe`-mente, qualquer erro de sonda resulta em `RECOVERY_REQUIRED`, nunca em `COMMITTED`.

## 5. Matriz de decisão

| Origem | Destino | Decisão | Justificativa |
|---|---|---|---|
| presente, identidade confere | ausente | `FAILED` | Nada foi aplicado; origem intacta. Sem retry automático. |
| presente, mudou | ausente | `FAILED` | Nada aplicado, mas a origem mudou; requer revisão. |
| ausente | presente, hash confere | `COMMITTED` | Operação concluída; destino verificado. |
| presente, identidade confere | presente, hash confere | `RECOVERY_REQUIRED` | As duas cópias existem; nenhuma remoção automática. |
| presente, outro conteúdo | presente, hash confere | `RECOVERY_REQUIRED` | Destino publicado, mas a origem foi ocupada por outro arquivo. |
| qualquer | presente, hash **não** confere | `RECOVERY_REQUIRED` | Destino divergente. |
| ausente | ausente | `RECOVERY_REQUIRED` | Perda potencial; investigação obrigatória. |
| erro de observação | qualquer | `RECOVERY_REQUIRED` | Sem evidência não se decide. |

Implementação e testes: `fp-journal::recovery::tests` (6 casos) + integração `crash_durante_recovery_e_idempotente`.

## 6. Evidência registrada

Para cada decisão, `recovery_records` guarda:

- `observed_src` e `observed_dst`: existência, `dev`, `ino`, tamanho, hash (prefixo) ou erro;
- `decision`: estado escolhido;
- `rationale`: texto legível;
- timestamp e `operation_id`.

O evento `RECOVERY_DECISION` é anexado ao histórico da operação. A decisão é auditável depois.

## 7. Ambiguidade

- `RECOVERY_REQUIRED` **bloqueia** novas gravações pertinentes àquela operação (a implementação de bloqueio de sessão é M2; em M0 o estado é visível e não é apagado).
- A UI deve mostrar as duas pontas com tamanho/hash e oferecer apenas escolhas explícitas.
- Nenhuma escolha padrão remove arquivo. O default é "manter as duas e investigar".

## 8. Idempotência e crash durante a recuperação

- Cada decisão é CAS + transação; estados terminais são ignorados na próxima passada.
- Crash no meio da recuperação deixa decisões já gravadas e outras pendentes; a próxima passada continua.
- Teste executado: `recover --max-decisions 1 --exit-after` (processo sai com código 42), nova passada completa o restante, terceira passada não faz nada.

## 9. Undo (protocolo separado)

Elegibilidade de uma operação `COMMITTED`:

1. O destino atual existe e o hash confere com o conteúdo original.
2. O caminho de origem original **não** existe.
3. O plano inverso é válido (sem conflito, ciclo, colisão).
4. O undo é uma **nova sessão** (`kind=undo`) com identidade esperada recalculada.

Recusas registradas no journal (`UNDO_REFUSED`): `DEST_MISSING`, `DEST_MODIFIED`, `SOURCE_RECREATED`, `NOT_COMMITTED`, plano inválido.

Testes: S10, S11, X19 (entre FS real), `duplo_undo_e_recusado`, `rollback_recusado_se_destino_mudou_ou_origem_foi_recriada`.

## 10. Requisitos de UI (proposta)

- Banner persistente quando há operação não terminal.
- Lista com estado real, não ícone genérico de "erro".
- Comparação lado a lado origem/destino com tamanho e hash abreviado.
- Botões explícitos: "Manter as duas", "Manter destino e remover origem" (com confirmação), "Manter origem e remover destino" (com confirmação), "Investigar".
- Nunca um botão "consertar tudo" que apague arquivos.
- Acessibilidade: cada opção com nome acessível; não depender de texto estático (ver A11Y-01).

## 11. O que nunca é feito

1. Apagar uma das pontas automaticamente.
2. Declarar sucesso sem verificar o destino.
3. Reexecutar a operação original como se nada tivesse acontecido.
4. Sobrescrever para "fechar" o estado.
5. Esconder `RECOVERY_REQUIRED` atrás de um toast que desaparece.

## 12. Limitações

- Queda de energia real não testada (só crash de processo).
- USB/NFS/SMB não testados.
- Journal corrompido exige backup; a recuperação não reconstrói dados perdidos.
- A janela TOCTOU entre a sonda de recuperação e a decisão humana existe; a decisão é registrada com a evidência do momento.
- O bloqueio de sessão após ambiguidade é requisito de M2.
