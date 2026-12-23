# 02 — Correções implementadas

- **Data:** 2026-12-22
- **Regra:** cada correção precisa de reprodução anterior, teste novo e limitação declarada. Nenhuma foi aplicada fora dos achados comprovados pela FP-GOV-002A.
- **Arquivos alterados em relação ao manifesto FP-GOV-002:** 12 (11 fontes/config + `Cargo.lock`), listados em `08-GATES-AND-FINAL-REPORT.md` §2.

## F-06 — Nomes não-UTF8 no DTO JSON

- **Reprodução anterior:** L2: `caf\xe9-\xff.txt` → `"caf�-�.txt"` → round-trip `caf\xef\xbf\xbd…` (perda silenciosa).
- **Correção:** `impl Serialize/Deserialize for RelPath` manual em `crates/fp-domain/src/path.rs`:
  - UTF-8 válido → string simples `"a/b.txt"` (compatível com o formato anterior);
  - não-UTF8 → objeto `{"$fp-bytes-hex":"636166e9…"}`;
  - desserialização aceita os dois formatos; hex inválido/ímpar/chaves extras são erro explícito.
- **Contrato:** nenhum caminho é convertido para U+FFFD pelo produtor. Uma string que já contenha U+FFFD é um nome válido e não pode ser distinguida de um nome real com esse caractere — isso é uma propriedade do nome, não uma corrupção.
- **Testes novos:** `json_utf8_permanece_string_simples`, `json_nao_utf8_faz_roundtrip_exato`, `json_nao_utf8_distintos_nao_colidem`, `json_hex_invalido_e_rejeitado`, `json_string_com_substituto_e_nome_valido_nao_corrupcao`.
- **Resultado atual:** L2 mostra round-trip byte a byte idêntico; perda silenciosa = false.
- **Evidência:** `evidence/logs/l2-nonutf8-json-after.log`.
- **Limitação:** o formato muda o JSON; consumidores antigos que esperavam sempre string precisam aceitar o objeto. Nenhum consumidor externo existe hoje.
- **Risco residual:** um cliente malicioso pode enviar U+FFFD; isso será um nome diferente, não a corrupção de outro. Mitigação definitiva: IDs opacos no IPC (M1).

## F-07 — Backup em caminho não-UTF8

- **Reprodução anterior:** L3: pedido `backup-\xff.db`, criado `backup-\uFFFD.db`.
- **Correção:** `Journal::backup_to` usa `Connection::backup(MAIN_DB, destination, NO_PROGRESS)` do `rusqlite` (feature `backup`), que recebe `AsRef<Path>`.
- **Teste novo:** `backup_preserva_caminho_nao_utf8` (cria, reabre e conta operações).
- **Resultado atual:** L3: caminho exato existe; nome lossy não existe.
- **Evidência:** `l3-backup-nonutf8-after.log`.
- **Limitação:** backup exige espaço livre; não testado com disco cheio.
- **Risco residual:** baixo.

## F-01 — storage_bytes

- **Reprodução anterior:** L1: banco `journal` sem extensão → WAL reportado 0, real 86.552 B.
- **Correção:** caminho do WAL derivado de `OsString` do caminho completo + `"-wal"` (sem `with_extension`).
- **Teste novo:** `storage_bytes_encontra_wal_sem_extensao`.
- **Resultado atual:** L1 reporta 86.552 B = real.
- **Evidência:** `l1-storage-bytes-after.log`.
- **Limitação:** não contabiliza `-shm` (não é retenção de dados).
- **Risco residual:** baixo; ferramentas de retenção agora veem o WAL.

## F-04 — Checkpoint honesto

- **Reprodução anterior:** L10: `checkpoint_truncate()` retornava sucesso com WAL de 256,6 MiB intacto.
- **Correção:** `CheckpointResult { busy, log, checkpointed }` retornado do PRAGMA; `#[must_use]`; `fp-bench` verifica `!busy`; chamadas de teste conferem o estado.
- **Teste novo:** `checkpoint_reporta_busy_com_leitor_e_trunca_depois`.
- **Resultado atual:** com leitor: `busy=true`, `log=65313`, `checkpointed=267`, WAL inalterado; após o leitor: `busy=false`, WAL 0.
- **Evidência:** `l10-reader-blocked-checkpoint-after.log`.
- **Limitação:** o `busy_timeout` de 15 s faz o checkpoint esperar o leitor antes de retornar `busy`; a UI deve chamá-lo fora da thread principal.
- **Risco residual:** o WAL continua retido (F-02); agora é visível.

## F-03 — Estado após falha de rename

- **Reprodução anterior:** L9: destino criado durante o hash → `execute_session` retorna failed=1, mas a operação fica em `EXECUTING` e `error=None`.
- **Correção:** em `tools/fp-poc-rs/src/executor.rs`, `mark_rename_failure` grava `RENAME_FAILED: …` e transita para `FAILED` (rename é atômico e não deixou efeito). `lstat` pós-rename falho → `RECOVERY_REQUIRED`.
- **Teste novo:** `falha_de_rename_registra_erro_e_estado_final`.
- **Resultado atual:** estado `FAILED`, erro persistido; recovery deixa de ser necessário nesse caso.
- **Evidência:** `l9-dst-race-state-after.log`.
- **Limitação:** o teste injeta `FsError::EEXIST` na função de registro; a corrida real foi reproduzida no laboratório, não na suíte.
- **Risco residual:** falha de journal durante o registro pode deixar estado intermediário; recovery continua sendo a rede.

## F-08 — Claims órfãos

- **Reprodução anterior:** L4: claim de worker morto permaneceu em `PLANNED`; novo claim `None`; recovery 0 ações.
- **Correção:**
  - `Journal::orphan_claims()` lista operações `PLANNED` com worker;
  - `Journal::release_claim(op_id, worker)` faz CAS de `worker` e estado, grava evento `CLAIM_RELEASED` e só age em `PLANNED` (nenhum efeito iniciado);
  - `recover` continua **sem** liberar nada; o CLI `recover` lista os órfãos e indica o comando;
  - CLI `release-claim --db --op --worker --confirm` exige confirmação e identidade.
- **Testes novos:** `claim_orfao_e_listado_e_liberado_so_com_identidade_correta`, `release_claim_recusa_operacao_com_efeito_iniciado`, `recovery_nao_libera_claim_orfao_sozinho`.
- **Resultado atual:** L4: órfão listado, liberação explícita funciona, item reivindicado por outro worker.
- **Evidência:** `l4-orphan-claim-after.log`.
- **Limitação:** **não há lease/heartbeat**; um worker vivo e lento não é distinguido de um morto sem intervenção humana. A detecção automática segura exige identidade de processo/sessão e coordenação de instância única.
- **Alternativas comparadas:**

| Opção | Garantia | Risco | Veredito |
|---|---|---|---|
| Identificação de sessão (instância única + session id) | impede duas instâncias do app | não resolve processo que morreu | Necessária em M1/M2, insuficiente sozinha |
| Lease com heartbeat e expiração | libera automaticamente | **timeout pode roubar item de worker vivo** se o relógio/agendamento atrasar; exige identidade de processo e carimbo de início | Só em M2, com teste de crash e prova de que o dono está morto ou expirado com CAS |
| **Coordenação explícita (adotada)** | nenhum abandono declarado por tempo | exige ação humana/CLI | **Adequada ao M1 experimental** |

- **Risco residual:** R-39/R-23 continuam abertos (arquitetura/decisão).

## F-09 — Casefold

- **Reprodução anterior:** L6: `ß` × `SS` → ambos `Ok`.
- **Correção:** `fold_case(text) = NFC → to_uppercase → to_lowercase` para detecção de colisão de caixa.
- **Testes novos:** `colisao_de_caixa_para_eszett`, `colisao_de_caixa_para_sigma_final`.
- **Resultado atual:** ambos `CollisionCase`.
- **Evidência:** `l6-casefold-gap-after.log`.
- **Limitação:** **não é** o case folding completo do Unicode (`CaseFolding.txt`); pode haver falsos positivos/negativos exóticos (turco, ligaduras contextuais). A detecção é aviso de portabilidade, não regra universal de FS.
- **Risco residual:** baixo; documentado.

## F-11 / AUD-04 — Limite de nome

- **Reprodução anterior:** nenhum teste discriminava a implementação antiga no Linux.
- **Correção:** seam `name_len_units(name, NameEncoding::{UnixBytes, WindowsUtf16})`, usada pela checagem de produção conforme a plataforma; teste `limite_de_nome_mede_unidades_reais_por_plataforma`.
- **Resultado atual:** ambas as codificações medidas; a codificação persistida antiga (BOM + 2 B/unidade) daria 262 para um nome válido de 130 caracteres.
- **Limitação:** no Linux o comportamento antigo real era idêntico ao novo (bytes), então o teste **não** falha no código antigo desta plataforma. A cobertura permanece parcial.
- **Risco residual:** baixo.

## T-01 — Rastreabilidade de fp-sys/fp-bench

- **Investigação:** sem Git, sem conteúdo antigo preservado, sem registro documental da mudança. O manifesto herdado prova que os arquivos mudaram; não prova por quê.
- **Validação técnica:** `fp-sys/linux.rs` foi revisado (FFI, lifetimes, ownership, erros, OpenHow, major/minor) sem achado; `fp-bench.rs` foi lido e seus números são consistentes com os relatórios.
- **Parecer:** **INCONCLUSIVO** quanto à origem. Não atribuo autoria.

## Interações

Teste `correcoes_002b_interagem_em_uma_sessao` (m0_matrix): nome não-UTF8 executado → `storage_bytes` → checkpoint → backup não-UTF8 reaberto → claim órfão liberado. Passa.
