# 02 — Reauditoria de AUD-01–05

- **Data:** 2026-12-22
- **Regra:** parecer independente; nenhum achado foi aceito por constar no relatório anterior.
- **Demonstração:** cópia isolada em `/tmp/opencode/fp-gov-002a-repro`; a correção foi revertida, o teste executado e o código restaurado. A baseline em si nunca foi alterada.

## 1. AUD-01

| Campo | Conteúdo |
|---|---|
| **Problema original** | As chaves de normalização/caixa do planner usavam a representação lossy de caminhos, fazendo nomes não-UTF8 distintos colidirem como falso conflito. |
| **Causa raiz** | `display_lossy()` substitui bytes inválidos por U+FFFD antes de NFC/`to_lowercase`. |
| **Severidade** | Alta (decisão de conflito errada em bibliotecas com nomes não-UTF8). |
| **Correção implementada** | `normalized_key`/`case_key` usam os bytes originais quando o caminho não é UTF-8 válido; NFC só para UTF-8 válido. |
| **Arquivos afetados** | `crates/fp-core/src/planner.rs`. |
| **Invariantes preservados** | I-01, I-06, I-10; colisão NFC e por caixa continuam detectadas para UTF-8. |
| **Teste de regressão** | `planner::tests::nomes_nao_utf8_distintos_nao_colidem_por_lossy`. |
| **Limitações** | Casefold continua incompleto (AUD-09). O teste cobre destino; a origem usa bytes crus por desenho. |
| **Efeitos colaterais** | Nenhum observado (22 testes de fp-core passam). |
| **Parecer independente** | **Corrigido e verificado.** Reversão produziu a falha esperada: `destinos colidem após normalização NFC` (CollisionNormalized ≠ Ok). Código restaurado → teste passa. |

## 2. AUD-02

| Campo | Conteúdo |
|---|---|
| **Problema original** | `Journal::open` ativava WAL antes de checar `user_version`, podendo modificar um banco de schema futuro. |
| **Causa raiz** | Ordem das PRAGMAs: `journal_mode=WAL` persiste no arquivo antes da validação de versão. |
| **Severidade** | Média (corrompe/migra banco de versão futura). |
| **Correção implementada** | `user_version` é lido e validado antes de qualquer PRAGMA que escreva. |
| **Arquivos afetados** | `crates/fp-journal/src/journal.rs`. |
| **Invariantes preservados** | I-19. |
| **Teste de regressão** | `journal::tests::abrir_schema_futuro_nao_altera_o_arquivo` (compara bytes antes/depois e confirma `journal_mode=delete`). |
| **Limitações** | Não cobre um arquivo que já esteja em WAL; nesse caso a reabertura futura não muda o modo. |
| **Efeitos colaterais** | Nenhum; abertura normal continua em WAL/FULL. |
| **Parecer independente** | **Corrigido e verificado.** Com a ordem antiga, o teste falhou; restaurado, passou. |

## 3. AUD-03

| Campo | Conteúdo |
|---|---|
| **Problema original** | O truncamento por profundidade máxima da varredura não era sinalizado no relatório. |
| **Causa raiz** | O scanner parava de descer em `depth >= max_depth` sem marcar `truncated`. |
| **Severidade** | Média (relatório incompleto → decisão sobre dados incompletos). |
| **Correção implementada** | Marca `report.truncated = true` quando existe diretório no limite. |
| **Arquivos afetados** | `crates/fp-core/src/scanner.rs`. |
| **Invariantes preservados** | I-24, I-25. |
| **Teste de regressão** | `m0_matrix::profundidade_maxima_sinaliza_truncamento` (também confirma que nada além do limite é listado). |
| **Limitações** | Sinaliza se qualquer diretório atingiu o limite, mesmo vazio (falso positivo conservador, preferível a falso negativo). O limite por `max_entries` já era sinalizado. |
| **Efeitos colaterais** | Nenhum. |
| **Parecer independente** | **Corrigido e verificado.** Reversão → teste falha; restauração → passa. |

## 4. AUD-04

| Campo | Conteúdo |
|---|---|
| **Problema original** | O limite de nome media a codificação persistida (UTF-16LE+BOM no Windows), não o nome real. |
| **Causa raiz** | Uso de `to_db_bytes()` como proxy do limite do filesystem. |
| **Severidade** | Média (falso `NameTooLong`/falso aceite no Windows). |
| **Correção implementada** | `name_too_long` mede bytes por componente no Unix e unidades UTF-16 no Windows via `encode_wide`. |
| **Arquivos afetados** | `crates/fp-core/src/planner.rs`. |
| **Invariantes preservados** | I-25 (limites explícitos), I-06 (sem truncar nomes). |
| **Teste de regressão** | **Nenhum discriminante.** `nome_longo_sinalizado` usa 300 caracteres ASCII e falharia igual antes e depois. |
| **Limitações** | No Linux as duas implementações são equivalentes (bytes = bytes); a diferença só aparece no código Windows, que não roda neste ambiente. |
| **Efeitos colaterais** | Nenhum no Linux. |
| **Parecer independente** | **Parcialmente corrigido.** A correção é plausível por inspeção, mas não há evidência executável de que o comportamento antigo foi eliminado. Proposta: extrair uma função pura `name_len_units(name, Encoding)` e testar as duas codificações no Linux com um enum de teste, sem alegar suporte Windows. |

## 5. AUD-05

| Campo | Conteúdo |
|---|---|
| **Problema original** | Não havia API para agrupar transições pós-efeito sem enfraquecer a intenção durável (`PREPARED`). |
| **Causa raiz** | Ausência de método transacional no journal. |
| **Severidade** | Média (custo de durabilidade por estado). |
| **Correção implementada** | `transition_many`, uma transação com validação sequencial e CAS por estado. |
| **Arquivos afetados** | `crates/fp-journal/src/journal.rs`. |
| **Invariantes preservados** | I-17, I-20, I-23 (falha injetada aborta o lote inteiro). |
| **Teste de regressão** | `transicao_em_lote_valida_tudo_ou_nada`, `transicao_em_lote_respeita_falha_injetada`. |
| **Limitações** | É uma adição, não a correção de um comportamento existente; não há "antes" para falhar. Não foi adotada como padrão do executor; o ganho medido (J2) é modesto e reduz granularidade de eventos. |
| **Efeitos colaterais** | Se adotada, um crash entre efeito e commit deixa menos eventos intermediários (o `PREPARED` continua durável). |
| **Parecer independente** | **Corrigido e verificado como API nova.** Os dois testes passam; a durabilidade da intenção permanece. Não recomendo promovê-la a padrão sem teste de crash dedicado. |

## 6. Lacuna de atribuição

O manifesto herdado mostra que `crates/fp-sys/src/linux.rs` e `tools/fp-poc-rs/src/bin/fp-bench.rs` foram alterados, mas nenhum documento da FP-GOV-002 descreve individualmente essas mudanças. O `fp-bench.rs` provavelmente mudou para os estágios J2/medição; `fp-sys/linux.rs` não tem achado correspondente (AUD-01–05 afetam planner, journal e scanner). Isso não indica defeito no código atual — a auditoria independente de fp-sys não encontrou problema de memória ou de ABI (ver `03-ADVERSARIAL-EXPERIMENTS.md` §2) — mas indica que a rastreabilidade "achado → arquivo → teste" está incompleta para 2 dos 6 arquivos.

## 7. Placar

| Achado | Estado | Base da conclusão |
|---|---|---|
| AUD-01 | **Corrigido e verificado** | Teste falha revertido, passa restaurado |
| AUD-02 | **Corrigido e verificado** | Idem |
| AUD-03 | **Corrigido e verificado** | Idem |
| AUD-04 | **Parcialmente corrigido** | Só inspeção; sem teste discriminante no Linux |
| AUD-05 | **Corrigido e verificado (adição)** | Dois testes novos passam |

Nenhuma regressão foi identificada. Nenhum achado foi classificado como não corrigido.
