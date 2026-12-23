# 04 — Segurança e contrato do IPC (FP-GOV-003B)

- **Data:** 2026-12-23
- **Contrato:** `apps/desktop/src-tauri/src/{lib,ipc,workspace}.rs`,
  `capabilities/default.json`, `tauri.conf.json`.

## 1. Capabilities

| Antes (003A) | Depois (003B) | Evidência |
|---|---|---|
| `permissions: ["core:default"]` | **`permissions: []`** | Fluxo real completo de 10 passos funcionou sem nenhuma permissão de plugin core |

- Nenhum plugin de filesystem, shell, diálogo, HTTP ou processo.
- Comandos próprios do app não são permissões de plugin: continuam disponíveis
  apenas os registrados em `generate_handler!`.
- CSP mantida: `default-src 'self'`, sem origem de rede, `connect-src ipc:
  http://ipc.localhost`, `style-src 'unsafe-inline'` (necessário ao Svelte).
- Regressão testada: o E2E real após a redução executou todos os comandos.
- **Não** foi alcançado: permissões granulares por janela além do vazio; a
  superfície agora é mínima por construção.

## 2. Erros IPC tipados

`ipc.rs` define `IpcError { code, message }` serializável.

| Código | Quando |
|---|---|
| `INVALID_ARGUMENT` | Payload malformado, campo desconhecido, faixa inválida, `min > max`, nome > 1 KiB, extensões/tipos demais |
| `ROOT_NOT_AUTHORIZED` | ID de raiz fora do registro. “Inexistente” e “não autorizada” **não são distinguidos** de propósito (sem oráculo de existência) |
| `OPERATION_NOT_FOUND` | ID de operação desconhecido ou podado |
| `CONCURRENCY_LIMIT` | Mais de 2 varreduras simultâneas |
| `RESOURCE_LIMIT` | Teto de itens/nomes/bytes do backend |
| `READ_FAILED` | Falha de leitura/scan no filesystem autorizado |
| `INTERNAL` | Mutex envenenado, thread não iniciada, erro interno |

- Mensagens não contêm caminho absoluto nem raiz do operador.
- `validate_rule` também devolve `IpcError` (`INVALID_ARGUMENT`).
- Evidência no runtime real (WebDriver):
  `{"code":"OPERATION_NOT_FOUND","message":"operação 9999 não encontrada …"}`,
  recebido como **objeto** JS.
- Payload com travessia (`../fora`) é rejeitado na desserialização do Tauri,
  antes do comando: `invalid args request for command preview_plan: travessia…`.
  Isso é um erro de contrato, não um `IpcError`.
- Testes Rust: 2 unitários em `ipc.rs` + `erros_do_ipc_tem_codigos_estaveis`.
- Teste Playwright: erro tipado exibido como `READ_FAILED: leitura falhou`.

Sinônimos de domínio: “raiz inexistente” → `ROOT_NOT_AUTHORIZED`;
“limite de recursos” → `RESOURCE_LIMIT`; “falha interna” → `INTERNAL`.

## 3. Nenhum comando de escrita

`OperationKind` permanece `Move | Copy | Rename | Undo`; não há `Delete` nem
comando IPC que escreva. O E2E confirma que a única operação de plano é a
**prévia**.

## 4. Scanner assíncrono

Preservados `start_scan`, `scan_status`, `cancel_scan`.

| Requisito | Implementação | Teste |
|---|---|---|
| Progresso | Contadores atômicos consultados por polling | `varredura_assincrona_conclui…` |
| Cancelamento isolado | `AtomicBool` por operação | `cancelamento_e_isolado_por_operacao` |
| Cancelamento repetido | Idempotente | `cancelamento_repetido_e_apos_conclusao` |
| Cancelamento após conclusão | `false` | idem |
| Limite de concorrência | 2 operações | `terceira_varredura_acima_do_limite_e_recusada` |
| Poda | Máximo 32 finalizadas | `poda_mantem_as_operacoes_finalizadas_mais_recentes` |
| Erros parciais | Snapshot `done` com erros contados | `varredura_assincrona_com_erros_parciais_conclui` |
| Raiz inválida | `ROOT_NOT_AUTHORIZED` | `erros_do_ipc_tem_codigos_estaveis` |
| Diretório removido durante leitura | Sem pânico | `diretorio_removido_durante_varredura_nao_panica` |
| Eventos atrasados | Não há eventos: `scan_status` devolve o estado atual; ID podado → erro | desenho + teste de poda |
| Memória | Teto de 200k entradas | teste do scanner (`limite_de_entradas_trunca`) |
| Encerramento | Sem `join` explícito; a sessão WebDriver encerrou o app | E2E `10-app-encerrado: True` |

**O que não é garantido:** consistência atômica do snapshot do filesystem. A
varredura é uma sequência de observações; arquivos podem mudar. Consumidores
revalidam antes de qualquer efeito (e o executor está bloqueado).

## 5. Riscos remanescentes

| ID | Risco | Estado |
|---|---|---|
| IPC-02 | `search`, `duplicates` e `preview` continuam síncronos e podem segurar um worker | Aberto |
| IPC-03 | Timeout por comando ausente | Aberto |
| IPC-04 | Encerramento sem `join` das threads | Aceito (nenhuma escrita no FS) |
| IPC-05 | Duas varreduras da mesma raiz: a última vence no cache | Aceito (snapshots read-only) |
| IPC-06 | WebView/WebKitGTK é superfície externa | Aberto |
| IPC-07 | `core:default` removido: qualquer uso futuro de API core exigirá permissão explícita | Controlado |

## 6. Veredito

**PASS para leitura.** A superfície de permissões foi reduzida ao mínimo
verificado (`[]`), os erros têm código estável e nenhuma capacidade de escrita
foi adicionada. O executor continua bloqueado.
