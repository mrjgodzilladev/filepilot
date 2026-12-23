# 11 — Fault injection

- **Data:** 2026-12-22
- **Onde:** harness experimental `tools/fp-poc-rs` (Rust) e PoC arquivado em Python. Nunca no produto.
- **Regra:** uma falha injetada é declarada como tal. Não é evidência de comportamento sob hardware real.

## 1. Mecanismos

| Mecanismo | Como | Onde |
|---|---|---|
| Crash de processo em ponto nomeado | `FP_CRASH_AT=PREPARED|AFTER_RENAME|TEMP_READY|AFTER_PUBLISH|SRC_REMOVED` → `std::process::exit(42)` | Rust (executor) e Python |
| Falha de journal em transição | `Journal::open_with_fault(state)` / `FP_FAULT_JOURNAL` → erro antes do UPDATE | Rust e Python |
| Falta de espaço | `FP_FAULT_ENOSPC=1` → `ENOSPC` após N bytes na cópia | Python (Rust: pendente) |
| Permissão negada | `chmod 0500` no diretório de destino | Rust e Python |
| Diretório-pai removido/renomeado | `std::fs::rename` do pai após o plano | Rust e Python |
| Symlink tardio | criar symlink no destino após o plano | Rust |
| Origem removida externamente | `std::fs::remove_file` após o plano | Rust e Python |
| Concorrência | dois processos/threads no mesmo journal | Rust e Python |
| Cancelamento | `AtomicBool`/`Event` cooperativo | Python |
| Corrupção de journal | sobrescrever bytes do arquivo SQLite | Rust |
| Journal indisponível | falha injetada na abertura/transição | Rust e Python |

## 2. Resultados observados

| Injeção | Onde | Esperado | Observado | Invariante verificada |
|---|---|---|---|---|
| Crash `AFTER_RENAME` | Rust | Journal não terminal; destino íntegro; recovery conclui | `EXECUTING` → recovery `COMMITTED` | Nenhum conteúdo perdido; sem sobrescrita |
| Crash `PREPARED` | Python X06/X17 | Recovery aborta com origem intacta | `ABORTED` | Origem intacta |
| Crash `TEMP_READY` (entre FS) | Python X06/X17 | Temporário limpo; aborta | `ABORTED`, temp removido | Nenhum lixo; origem intacta |
| Crash `AFTER_PUBLISH` (entre FS) | Python S12/X17 | Duas cópias; ambiguidade | `RECOVERY_REQUIRED` (ambas existem) | Nada apagado |
| Crash `SRC_REMOVED` | Python X17 | Concluído | `COMMITTED` | Destino íntegro |
| Falha de journal em `PREPARED` | Rust/Python | Nada muda | Estado anterior preservado; recovery `FAILED` | Sem efeito parcial |
| Falha de journal em `PUBLISHED` | Python X05 | Rename feito, journal atrás | Recovery `COMMITTED` | Conteúdo íntegro |
| Falha de journal em `TEMP_READY` | Python X05 | Temp limpo, aborta | `ABORTED` | Origem intacta |
| ENOSPC na cópia | Python X02 | Temp limpo; sem destino final | `FAILED`; temp ausente | Origem intacta |
| Permissão negada | Rust/Python | Falha limpa | `FAILED`; origem intacta | Nenhum destino criado |
| Pai do destino removido | Rust/Python | Falha limpa | `FAILED` | Origem intacta |
| Symlink tardio no destino | Rust | Recusa, não segue | `FAILED`; symlink preservado; alvo intacto | Sem escape |
| Origem removida externamente | Rust/Python | Falha | `FAILED` | Sem destino |
| Dois executores | Rust/Python | Cada item uma vez | 40/40 `COMMITTED`; 1 `CLAIMED` por item | Sem duplicação |
| Duas sessões na mesma origem | Rust | Uma vence | Uma `COMMITTED`, outra `FAILED` | Um único destino; conteúdo preservado |
| Cancelamento | Python X16 | Parcial consistente | 10 ≤ concluídos < 100; restante `CANCELLED` | Sem estado pendente |
| Journal corrompido | Rust | Erro, sem panic | Abertura falha; backup restaura | Integridade |
| Duplo undo | Rust | Segunda recusa | `UNDO_REFUSED`; destino ausente | Sem operação cega |
| Destino ocupado no rollback | Rust | Recusa | `DEST_MODIFIED`/`SOURCE_RECREATED` | Ambos preservados |

## 3. Invariantes checadas nas injeções

1. Nenhum conteúdo pré-existente desaparece (oráculo de hash).
2. Nenhum destino é sobrescrito.
3. Após recuperação, nenhuma operação não terminal (exceto `RECOVERY_REQUIRED` explícito).
4. `COMMITTED` ⇒ destino existe e confere.
5. `AMBIGUOUS_*` nunca é apagado automaticamente.

## 4. Limitações

- Crash de processo ≠ queda de energia: o kernel e o page cache continuam vivos; `fsync` não é posto à prova.
- ENOSPC é injetado no código, não é disco cheio real.
- USB/NFS/SMB/FUSE não foram usados.
- A janela entre a injeção e a observação é determinística no PoC, mas não reproduz todas as ordens possíveis do kernel.
- Não houve injeção no meio de um `renameat2` (impossível de fazer de forma controlada sem kernel instrumentado).

## 5. Conclusão

As injeções demonstram que o protocolo **detecta e representa** falhas nas fronteiras testadas e que a recuperação é conservadora. Elas **não** provam resistência a queda de energia, hardware removível ou FS de rede.
