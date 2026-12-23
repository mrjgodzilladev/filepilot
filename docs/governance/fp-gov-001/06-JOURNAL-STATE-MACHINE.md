# 06 — Journal e máquina de estados

- **Data:** 2026-12-22
- **Implementação:** `crates/fp-journal` (SQLite via `rusqlite 0.44`, SQLite embarcado **3.55.0**), estados em `fp-domain::state`.
- **Natureza:** proposta M0; nomes de estados são candidatos, não contrato homologado.

## 1. Propósito e não-propósito

O journal é um **log durável de intenção e evidência**. Ele permite responder, após um crash: *o que foi planejado, o que foi tentado, o que o filesystem mostra agora e o que é seguro concluir?*

Ele **não** é:

- uma transação atômica distribuída entre SQLite e filesystem;
- um backup dos arquivos;
- uma prova criptográfica de que ninguém adulterou o banco;
- um substituto para revalidar o filesystem.

## 2. Estados

| Estado | Significado | Terminal? |
|---|---|---|
| `PLANNED` | Item no plano; nada reivindicado. | Não |
| `VALIDATED` | Reivindicado e revalidado (origem confere, destino ausente, raiz permitida). | Não |
| `PREPARED` | Intenção durável registrada; nenhum efeito irreversível iniciado. | Não |
| `EXECUTING` | Efeito em andamento (janela entre decisão e resultado). | Não |
| `APPLIED` | Efeito no filesystem ocorreu; ainda não verificado. | Não |
| `VERIFIED` | Pós-condição conferida (destino íntegro; origem no estado esperado). | Não |
| `COMMITTED` | Sucesso registrado de forma durável. | **Sim** |
| `FAILED` | Falha terminal com motivo; pode haver efeito parcial, sempre registrado. | **Sim** |
| `RECOVERY_REQUIRED` | Estado não terminal que exige reconciliação. | Não |
| `CONFLICTED` | Conflito de destino; nenhum efeito aplicado nesta tentativa. | **Sim** |
| `CANCELLED` | Cancelado antes de qualquer efeito (estado extra proposto). | **Sim** |

## 3. Transições permitidas (execução normal)

```
PLANNED ──▶ VALIDATED ──▶ PREPARED ──▶ EXECUTING ──▶ APPLIED ──▶ VERIFIED ──▶ COMMITTED
   │             │             │              │
   ├──▶ CONFLICTED             ├──▶ FAILED    ├──▶ FAILED
   ├──▶ FAILED                 └──▶ RECOVERY ◀─┘
   └──▶ CANCELLED
VALIDATED ──▶ CANCELLED
RECOVERY_REQUIRED ──▶ COMMITTED | FAILED | CONFLICTED   (decisão humana/registrada, nunca cega)
```

Regras:

- Não pular etapas (`PLANNED → COMMITTED` é rejeitado).
- Estado terminal não transiciona.
- `RECOVERY_REQUIRED` só é resolvido por `recover_decision`, que grava evidência; não reaproveita a transição normal.
- Toda transição usa **compare-and-swap** (`UPDATE ... WHERE id=? AND state=?`) e grava um evento append-only.

Testes: `fp-domain::state::tests` (caminho feliz, não-pular-etapas, terminal, recovery), `fp-journal::journal::tests::caminho_feliz_persistido`, `transicao_invalida_rejeitada`.

## 4. Ordenação do protocolo

Para cada item:

1. **Reivindicar** (`PLANNED` com worker único, transação `IMMEDIATE`).
2. **Revalidar** origem e destino por descritor → `VALIDATED`.
3. **Persistir a intenção** → `PREPARED` (durável, `synchronous=FULL`).
4. **Executar** → `EXECUTING`; no mesmo FS, `renameat2(RENAME_NOREPLACE)`; entre FS, copiar temp + `fsync` + verificar + publicar.
5. **Registrar o resultado observável** → `APPLIED`.
6. **Verificar** (destino corresponde ao descritor/conteúdo; origem no estado esperado) → `VERIFIED`.
7. **Confirmar** → `COMMITTED`.
8. `fsync` dos diretórios envolvidos quando aplicável.

A ordem 3-antes-de-4 é obrigatória. A ordem 5-antes-de-6 existe para que um crash entre elas seja detectável.

## 5. Janelas de crash

| Crash depois de… | Estado no journal | Observação no FS | Decisão de recuperação |
|---|---|---|---|
| claim | `PLANNED` + worker | nada mudou | liberar claim; sem decisão |
| `VALIDATED` | `VALIDATED` | origem intacta, destino ausente | `FAILED` (nada aplicado, sem retry automático) |
| `PREPARED` | `PREPARED` | origem intacta, destino ausente | `FAILED` |
| `EXECUTING` antes do rename | `EXECUTING` | origem intacta, destino ausente | `FAILED` |
| rename, antes de `APPLIED` | `EXECUTING` | origem ausente, destino presente | `COMMITTED` (verificado por conteúdo) |
| `APPLIED` | `APPLIED` | destino presente | `COMMITTED` |
| publicar entre FS, antes de remover origem | `PUBLISHED`/`TEMP_READY` | **as duas pontas existem** | `RECOVERY_REQUIRED` (nunca apagar) |
| remover origem, antes de `COMMITTED` | `EXECUTING`/`APPLIED` | origem ausente, destino presente | `COMMITTED` |

Teste real dessas fronteiras: `crash_apos_mover_antes_de_confirmar_e_reconciliado`, `crash_durante_recovery_e_idempotente`, `X17` no PoC Python.

## 6. Idempotência

- Uma decisão de recuperação leva a um estado terminal (ou `RECOVERY_REQUIRED` explícito).
- Reexecutar a recuperação ignora estados terminais.
- Uma segunda passada não altera nada (`recover` retorna vazio), verificado no teste `crash_durante_recovery_e_idempotente`.
- Retry de uma operação `FAILED` é uma **nova** sessão/plano, nunca um replay cego.

## 7. Persistência (SQLite)

Configuração observada no código: `journal_mode=WAL`, `synchronous=FULL`, `foreign_keys=ON`, `busy_timeout=15s`.

### Esquema M0

- `sessions(id, mode, note, created_at)`
- `operations(id, session_id, seq, kind, src_root BLOB, src_rel BLOB, dst_root BLOB, dst_rel BLOB, expected JSON, state, worker, result, error, created_at, updated_at)`
- `events(id, operation_id, state, at, detail)` (append-only)
- `recovery_records(id, operation_id, observed_src, observed_dst, decision, rationale, at)`
- `PRAGMA user_version` para migração.

Detalhes deliberados:

- **Caminhos em BLOB**, preservando nomes não UTF-8.
- `expected` contém a impressão digital da origem (identidade + hash) no momento do plano.
- `result` contém a identidade pós-operação e, entre FS, o nome do temporário.
- O journal é suficiente para interpretar **a operação** (origem, destino, identidade esperada) sem a configuração atual. Ele não guarda a explicação da regra; isso é requisito de um snapshot de plano em M1.

### Análise de falhas

| Cenário | Comportamento | Evidência |
|---|---|---|
| Migração | `user_version`; versão futura é rejeitada. | `schema_futuro_e_rejeitado` |
| Locking | `BEGIN IMMEDIATE` + `busy_timeout`; um escritor por vez. | X08, `dois_workers_nunca_reivindicam_o_mesmo_item` |
| Checkpoint/WAL | autocheckpoint padrão; checkpoint ao encerrar. | A medir em M1 |
| Journal corrompido | Erro na abertura; não tenta adivinhar. | `arquivo_corrompido_falha_sem_panic` |
| Journal adulterado | SQLite detecta corrupção estrutural; **não** há proteção contra o mesmo UID**.** | Limitação declarada |
| Falha de armazenamento | Erro propagado; operação não é marcada como sucesso. | `falha_injetada_nao_grava_estado` |
| Exclusão acidental | Backup (`VACUUM INTO`) e restauração testados. | `backup_restauravel_e_consistente` |
| Disco cheio | SQLite retorna erro; estado anterior permanece; recuperação reconcilia. | PoC Python X02 (ENOSPC no arquivo), journal cheio **PENDENTE** |
| Falha durante commit | Rollback da transação; nenhum estado parcial. | Por construção + falha injetada |
| Múltiplos processos | WAL + IMMEDIATE + busy_timeout. | X08 com 2 subprocessos |
| Crescimento do WAL | Monitorar; checkpoint. | Não medido |
| Versões incompatíveis | `user_version` maior ⇒ erro explícito. | Teste |
| Config e journal separados | **Nenhuma atomicidade entre eles é presumida.** | Design |
| WAL em pasta sincronizada/rede | **Proibido**: WAL exige memória compartilhada no mesmo host. | Doc SQLite; documento de segurança |

### Versão do SQLite

O SQLite embarcado é **3.55.0** (via `libsqlite3-sys 0.41.0`), acima da correção do "WAL-reset bug" (3.51.3). O CLI do sistema é 3.54.1. A versão embarcada é a que importa para o app.

## 8. O que o journal garante

1. Toda operação registrada tem uma sequência de eventos auditável.
2. Nenhuma operação é marcada `COMMITTED` sem verificação do destino.
3. Nenhuma remoção de origem ocorre antes de `PREPARED` durável.
4. Ambiguidade é registrada como ambiguidade.
5. Falha de journal nunca é convertida em sucesso.

## 9. O que ele não garante

1. Atomicidade global entre o banco e o filesystem.
2. Detecção de adulteração por alguém com o mesmo UID.
3. Sobrevivência a queda de energia com fsync mentiroso.
4. Que uma operação `FAILED` não tenha deixado efeito parcial: o estado e a evidência dizem o que se sabe.
5. Backup automático dos arquivos do usuário.
