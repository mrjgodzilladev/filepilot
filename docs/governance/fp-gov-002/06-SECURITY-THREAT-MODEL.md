# 06 — Security threat model (FP-GOV-002)

- **Data:** 2026-12-22
- **Base:** `fp-gov-001/08-THREAT-MODEL.md` e `phase-zero/10-threat-model.md`.
- **Escopo:** fundação M0 atual (domínio, FS, journal, IPC, spike de UI). O produto completo ainda não existe.

## 1. Ativos

Arquivos do usuário · journal · raízes autorizadas · regras/configuração · integridade do processo · privacidade de caminhos/conteúdo · cadeia de build.

## 2. Fronteiras de confiança

```
[ WebView Svelte ] --IPC capabilities mínimas--> [ fp-desktop ]
                                                     │
                                        [ fp-domain/fp-core ]
                                                     │
[ Filesystem mutável/hostil ] ◀── fp-fs/fp-sys ── fp-journal
                                                     │
                                          [ journal SQLite local ]
```

Premissas mantidas: o frontend é não confiável; o filesystem muda durante a operação; o kernel é confiável no escopo (não se assume atacante com root); o mesmo UID não é fronteira de segurança.

## 3. Ameaças e controles no estado atual

| ID | Ameaça | Controle verificado | Status |
|---|---|---|---|
| S-01 | XSS chama comando privilegiado | 2 comandos puros; capabilities `core:default`; CSP; sem plugins de fs/shell/rede | Mitigado no design; sem teste de XSS real |
| S-02 | Payload IPC com caminho absoluto/`..`/NUL/gigante | `validate_preview_request`; `RelPath`; limites | Testado (9 testes) |
| S-03 | Symlink escape | `openat2(RESOLVE_BENEATH|NO_SYMLINKS|NO_MAGICLINKS)`; fallback `O_NOFOLLOW`; S06/S08 | Testado |
| S-04 | Sobrescrita de destino | `renameat2(RENAME_NOREPLACE)`; falha fechada se FS não suportar | Testado |
| S-05 | TOCTOU entre validação e rename | Revalidação por fd + hash + pós-checagem; divergência → recovery | **Residual** |
| S-06 | Journal não representa o que houve | CAS, eventos append-only, recovery com evidência | Testado (22 testes) |
| S-07 | Corrupção/queda no commit | WAL/FULL, transações, schema versionado, backup | Parcial (sem queda de energia) |
| S-08 | Volume removível/rede trocado | `volume.rs` classifica por mountinfo+sysfs; política conservadora; entre-FS bloqueado | Parcial (sem USB/rede real) |
| S-09 | Journal em pasta sincronizada | Regra de arquitetura: journal sempre local; WAL não suporta rede | Documentado, não testado em rede |
| S-10 | Claim órfão ou dupla execução | Claim transacional + CAS; `release_stale_claims` manual | Parcial (sem lease) |
| S-11 | Duas instâncias do app | Journal protege itens; configuração não tem instância única | **Aberto** |
| S-12 | Dependência comprometida | `Cargo.lock`/`package-lock.json`; `cargo audit` 0; `npm audit` 0 | Parcial (sem assinatura de release) |
| S-13 | Dados pessoais em fixtures | Guard de caminhos; fixtures em /tmp e /dev/shm | Testado no harness |
| S-14 | Parser de documento malicioso | Parsers não existem no P0 | Fora do P0 |
| S-15 | Journal adulterado pelo mesmo UID | Fora da fronteira; backup e integridade | Aceito |
| S-16 | Privilegios administrativos | Nenhum `sudo`; app roda como usuário | Respeitado |
| S-17 | Webview a11y exclui usuários | Mitigação com nomes; teste humano pendente | **Aberto (não é segurança de dados)** |

## 4. Garantias que o kernel fornece (e não o app)

- `openat2` com `RESOLVE_BENEATH`/`RESOLVE_NO_SYMLINKS` limita a resolução à árvore do descritor e rejeita symlinks.
- `renameat2(RENAME_NOREPLACE)` não substitui um destino existente.
- `rename(2)` é atômico dentro do mesmo FS; não entre montagens (`EXDEV`).
- `fstat`/`lstat` refletem o objeto no instante da chamada.

## 5. Garantias que dependem do código do app

- Revalidar imediatamente antes e depois de cada operação.
- Não remover a origem antes de publicação durável.
- Registrar a intenção antes do efeito.
- Reconciliar journal × FS sem apagar quando ambíguo.
- Recusar undo quando o destino/origem mudou.
- Validar payloads IPC no backend.
- Manter capabilities mínimas.

## 6. Garantias condicionais (não provadas)

- Queda de energia: depende de hardware/FS/fsync.
- USB/rede: semântica não testada.
- Windows/macOS: primitivas diferentes, não implementadas.
- Acesso concorrente do mesmo UID: fora do escopo.

## 7. Riscos residuais

1. Janela TOCTOU (detectável, não eliminável apenas com rename por nome).
2. Vulnerabilidade no WebKitGTK/Tauri core.
3. Adulteração do journal pelo mesmo UID.
4. Queda de energia.
5. Semântica de volumes removíveis/rede não validada.
6. Acessibilidade não homologada.
7. Cadeia de suprimentos sem release assinada.

## 8. Fora do escopo

Atacante com root/kernel, acesso físico, malware com o mesmo UID, servidor multiusuário, Windows/macOS ainda não implementados.

## 9. Relação com outros documentos

`07-SECURITY-FINDINGS.md` (achados e severidade), `08-FILESYSTEM-INVARIANTS.md` (invariantes), `05-FILESYSTEM-SAFETY.md` da FP-GOV-001 (modelo detalhado), `09-IPC-SECURITY.md` da FP-GOV-001.
