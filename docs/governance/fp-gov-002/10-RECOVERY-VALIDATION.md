# 10 — Recovery validation

- **Data:** 2026-12-22
- **Implementação:** `fp-journal::recovery` + harness `fp-poc-rs`.

## 1. Propriedades testadas

| Propriedade | Teste | Resultado |
|---|---|---|
| Destino íntegro + origem ausente → `COMMITTED` | S12, X17, `crash_apos_mover_antes_de_confirmar_e_reconciliado` | PASS |
| Origem intacta + destino ausente → `FAILED` sem retry | X06, X17 | PASS |
| Duas cópias idênticas → `RECOVERY_REQUIRED`, nada apagado | S12, X17 | PASS |
| Destino divergente → `RECOVERY_REQUIRED` | Teste unitário de recovery | PASS |
| Ambos ausentes → `RECOVERY_REQUIRED` | Teste unitário | PASS |
| Erro de sonda → nunca `COMMITTED` | Teste unitário | PASS |
| Recovery repetido → idempotente | `crash_durante_recovery_e_idempotente` | PASS |
| Crash durante recovery → nova passada completa | Idem | PASS |
| Journal corrompido → falha limpa + backup | `journal_corrompido_falha_e_backup_restaura` | PASS |
| Undo após destino modificado → recusa | S10, `rollback_recusado...` | PASS |
| Undo após origem recriada → recusa | S11, idem | PASS |
| Duplo undo → recusa | `duplo_undo_e_recusado` | PASS |

## 2. O que a recuperação garante

1. Nenhum arquivo é apagado automaticamente.
2. Toda decisão é registrada com evidência observada (origem/destino).
3. Estados ambíguos permanecem ambíguos até decisão humana.
4. Estados terminais não são reabertos.
5. A segunda passada não altera o que já foi decidido.

## 3. O que ela não garante

- Reconstruir conteúdo perdido.
- Detectar adulteração externa do journal.
- Saber qual cópia o usuário prefere.
- Sobreviver a queda de energia com fsync não confiável.
- Resolver operações entre FS no MVP (bloqueadas).

## 4. Limitações

- Não testado com USB/NFS/SMB real.
- Não testado com journal corrompido de forma sutil (só cabeçalho inválido).
- A janela entre a sonda de recovery e a decisão humana não é atômica; a evidência é do momento da sonda.
- Bloqueio de novas sessões após ambiguidade ainda é requisito de M2.

## 5. Conclusão

O protocolo de recuperação é **conservador e auditável** nos cenários testados. Ele não é uma varinha mágica: é uma política explícita de "não sei" que prefere pedir ajuda a arriscar dados.
