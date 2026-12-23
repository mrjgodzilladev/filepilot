# 03 — Threat model (FP-GOV-003)

- **Método:** ativos → atores → fronteiras → ameaças (STRIDE adaptado) →
  controles → riscos residuais.
- **Escopo:** o produto somente leitura (Tauri + `fp-core`/`fp-fs`), o harness
  experimental e a fundação pública. O executor de produção não existe.

## 1. Ativos

| ID | Ativo | Impacto se comprometido |
|---|---|---|
| A1 | Conteúdo dos arquivos do usuário | Perda/corrupção irreversível |
| A2 | Integridade do journal | Recuperação errada, efeito duplicado |
| A3 | Integridade da decisão de plano | Mover/sobrescrever errado |
| A4 | Confinamento da raiz | Ler/escrever fora do autorizado |
| A5 | Disponibilidade do app | Negação de serviço local |
| A6 | Privacidade de caminhos | Vazamento de nomes para a WebView ou logs |
| A7 | Cadeia de suprimentos | Código malicioso em dependência/build |

## 2. Atores e capacidades

| Ator | Capacidade |
|---|---|
| Usuário/operador | Autoriza raízes; pode errar; confia no app |
| WebView/frontend comprometido | Executa JS arbitrário no contexto da página, chama IPC |
| Processo local concorrente (mesmo UID) | Pode renomear/criar/apagar dentro dos diretórios do usuário |
| Dependência maliciosa | Código no build/runtime |
| Observador do repositório público | Lê docs e código (sem segredos expostos) |

Fora de escopo: kernel/firmware, atacante físico, outro UID/root, engenharia
social do operador.

## 3. Fronteiras de confiança

```
[WebView não confiável] --IPC(DTO validado)--> [Backend Rust confiável]
                                                   | RootHandle/RelPath
                                                   v
                                        [Filesystem hostil/concorrente]
[Repositório público] <-- auditoria -- [Evidências e docs]
```

## 4. Ameaças e controles

| ID | Ameaça (STRIDE) | Vetor | Controle | Teste/evidência | Estado |
|---|---|---|---|---|---|
| T-01 | Tampering/EoP | `../` ou caminho absoluto no IPC | `RelPath::new`; DTO `deny_unknown_fields` | `payload_com_traversal_nao_desserializa`; fp-domain | Mitigado |
| T-02 | EoP | Symlink apontando para fora da raiz | `openat2 RESOLVE_BENEATH/NO_SYMLINKS`; scan não segue | `symlink_para_fora…`, `symlink_introduzido…` | Mitigado |
| T-03 | EoP | Symlink circular / árvore infinita | `O_NOFOLLOW`; profundidade máxima; sem seguir link | `symlink_nao_e_seguido…` | Mitigado |
| T-04 | Tampering | Troca de arquivo entre validar e renomear | Revalidação + identidade por fd + `RENAME_NOREPLACE` + detecção pós | `origem_substituida…`, `03-TOCTOU` (002B) | **Parcial** |
| T-05 | Tampering | Destino criado/hardlinkado após plano | Revalidação de destino; recusa de overwrite | `destino_existente_e_recusado`, `destino_vira_hardlink…` | Mitigado no harness |
| T-06 | Spoofing | Troca de inode por reuso após remoção | Identidade inclui tamanho/mtime/ctime | fp-domain tests | Parcial (ctime granularidade) |
| T-07 | Tampering | Hardlink confundido com cópia | `nlink`, colapso por (dev,ino) | `hardlink_nao_e_duplicata…` | Mitigado |
| T-08 | Tampering | Colisão NFC/NFD | Chave normalizada; status próprio | `colisao_nfc`, `nfc_e_nfd_coexistem…` | Mitigado no planejador |
| T-09 | Tampering | Colisão de caixa em FS case-insensitive | Chave de caixa aproximada; status | `colisao_por_caixa`, `caixa_distinta…` | **Parcial** (não é CaseFolding completo) |
| T-10 | Tampering | Nome não-UTF8 convertido para U+FFFD | Serialização lossless `$fp-bytes-hex` | `nao_utf8_preservado_no_dto` | Mitigado |
| T-11 | DoS | Árvore gigante / arquivo gigante / muitos erros | Tetos de entradas, resultados, hash, bytes, erros; truncamento reportado | Testes de limite; `09-BENCHMARKS` | Mitigado parcialmente |
| T-12 | DoS | Chamada IPC longa segura o mutex | Serialização intencional + tetos | `02-ARCHITECTURE` §5 | Aceito |
| T-13 | Tampering | Payload IPC malformado/gigante | `deny_unknown_fields`, validação de tamanho, 1 MiB no `validate_rule` | `filtros_invalidos…`, `json_malformado…` | Mitigado |
| T-14 | Tampering | Journal corrompido/parcial | Transações, schema versionado, detecção de corrupção, backup | `arquivo_corrompido…`, `backup_restauravel…` | Mitigado no harness |
| T-15 | Repudiation | Operação sem trilha | Journal de estados + eventos de recovery | fp-journal tests | Mitigado no harness |
| T-16 | Info disclosure | Caminhos absolutos vazam para a WebView | `RootInfo` sem caminho; erros sem caminho absoluto | `id_de_raiz…`, auditoria `10-IPC-AUDIT` | Mitigado |
| T-17 | Info disclosure | Segredos nos docs/fixtures públicas | Auditoria de exposição | `12-PUBLICATION-AUDIT` | Revisão pendente do proprietário |
| T-18 | Tampering | Dependência/build malicioso | `cargo audit`, npm audit; nenhuma instalação remota | Logs em `evidence/logs` | Parcial (sem cargo-deny/SBOM novo) |
| T-19 | EoP | Escape de sandbox de biblioteca de capacidade | Não usar `cap-std`; se adotar, pin corrigido | `01-RESEARCH` §5 | Informativo |
| T-20 | Tampering | Crash no meio de uma escrita | Estados duráveis, recovery, testes de crash | `crash_apos_mover…`, `crash_durante_recovery…` | Mitigado no harness |

## 5. Árvore de ataque resumida: escape de raiz

```
Objetivo: ler/escrever fora da raiz autorizada
├── Enviar caminho absoluto/.. pelo IPC ......... bloqueado por RelPath
├── Inserir symlink no caminho ................. bloqueado por RESOLVE_NO_SYMLINKS/O_NOFOLLOW
├── Trocar diretório-pai após validação ........ ancorado por fd; troca detectada
├── Trocar nome final após validação ........... TOCTOU residual (parcial)
└── Comprometer a WebView ...................... só alcança comandos read-only
```

## 6. Árvore de ataque: perda de dados

```
Objetivo: perder/alterar arquivo do usuário
├── Excluir via IPC ........................... impossível: não existe comando
├── Sobrescrever destino ...................... RENAME_NOREPLACE / checagem de destino
├── Mover impostor ............................ revalidação (janela residual)
├── Duplicata apagada automaticamente ......... impossível: relatório apenas
└── Recuperação errada ....................... decisões auditadas; recovery não declara abandono
```

## 7. Garantias não oferecidas

- Eliminação de TOCTOU.
- Defesa contra processo do mesmo UID.
- Paridade Windows/macOS.
- Acessibilidade humana comprovada.
- Criptografia em repouso.
- Exclusão segura (não existe exclusão).

## 8. Conclusão

O modelo de ameaça sustenta o modo somente leitura com risco residual
concentrado em TOCTOU e disponibilidade. Ele **não** sustenta habilitar o
executor de produção: T-04 permanece parcial e as condições de claim/WAL não
foram resolvidas. Ver `11-RESIDUAL-RISKS.md`.
