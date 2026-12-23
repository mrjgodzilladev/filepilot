# 08 — Threat model (M0)

- **Data:** 2026-12-22
- **Escopo:** fundação M0 (domínio, FS ancorado, journal, IPC mínimo, spike de UI). O modelo completo do produto continua em `docs/governance/phase-zero/10-threat-model.md`.
- **Método:** STRIDE + análise específica de filesystem. Nenhuma ameaça abaixo foi "resolvida" sem teste ou decisão de design documentada.

## 1. Ativos

| Ativo | Propriedade |
|---|---|
| Arquivos do usuário | Integridade, disponibilidade, confidencialidade |
| Journal | Integridade, disponibilidade |
| Raízes autorizadas | Integridade |
| Regras/configuração | Integridade |
| WebView / processo do app | Integridade do processo e do IPC |
| Cadeia de build e dependências | Integridade |
| Privacidade de caminhos e conteúdo | Confidencialidade |

## 2. Fronteiras de confiança

```
[ WebView (não confiável) ] --IPC: app_info/validate_rule--> [ fp-desktop (Rust) ]
                                                                  │
                                                     [ fp-core (validação pura) ]
                                                                  │
[ Filesystem hostil ] ◀── fp-fs/fp-sys ── fp-journal ── fp-core ─┘
                                                                  │
                                                       [ journal SQLite local ]
```

- O executor **não** está exposto ao IPC em M0.
- O frontend não recebe caminho absoluto nem acesso a arquivo.
- O journal e o FS são fontes independentes que precisam ser reconciliadas.

## 3. Ameaças M0

| ID | STRIDE | Ameaça | Impacto | Mitigação implementada | Status |
|---|---|---|---|---|---|
| TM0-01 | Elevation | XSS na WebView chama comando privilegiado. | Alto | Apenas `app_info` e `validate_rule`; capabilities `core:default`; CSP; sem fs/shell/dialog; validação no Rust. | Mitigado no design; teste de contrato pendente |
| TM0-02 | Tampering | Payload IPC com caminho absoluto/`..`/NUL/gigante. | Alto | `validate_preview_request`: JSON, limite de 4 MiB, 10k itens, `RelPath`, raiz ≠ 0. | Testado (fp-core 9 testes) |
| TM0-03 | Tampering | Symlink escape na resolução de caminhos. | Alto | `openat2(RESOLVE_BENEATH|NO_SYMLINKS)` + fallback `O_NOFOLLOW`; sem follow do componente final. | Testado (S06/S08 no Python; Rust `symlink_introduzido...`) |
| TM0-04 | Tampering | Sobrescrita de destino por `rename`. | Alto | `renameat2(RENAME_NOREPLACE)`; nunca `rename` puro; falha fechada se FS não suportar. | Testado (S03/S04 no Python; Rust `destino_existente_e_recusado`) |
| TM0-05 | Tampering | TOCTOU entre validação e rename. | Alto | Revalidação por fd, hash, pós-verificação; divergência → `RECOVERY_REQUIRED`. | Parcial: janela residual documentada |
| TM0-06 | Repudiation | Journal não reflete o que aconteceu. | Alto | Eventos append-only, CAS, recovery com evidência, testes de falha injetada. | Testado (19 testes de journal) |
| TM0-07 | Information disclosure | Conteúdo de arquivos sai da máquina. | Alto | Nenhuma chamada de rede no runtime; sem telemetria; sem serviços externos. | Design; auditoria de dependências |
| TM0-08 | Denial of service | Scan/plano gigante consome memória. | Médio | Limites de entradas/profundidade, payload limitado, benchmark 100k (185 MB). | Parcial (limite de 1M entradas; streaming é M1) |
| TM0-09 | Tampering | Journal em pasta sincronizada/rede corrompe. | Alto | Política: journal sempre local; WAL documentado; teste de ambiente pendente. | Documentado, não testado em rede |
| TM0-10 | Tampering | Journal adulterado pelo mesmo UID. | Médio | Fora da fronteira de segurança: mesmo UID já pode tudo. Backup + integridade. | Aceito e documentado |
| TM0-11 | Elevation | Execução com privilégios administrativos. | Alto | Nenhum `sudo`; testes rodam como uid 1000; app desktop comum. | Respeitado |
| TM0-12 | Tampering | Supply chain (crate/npm/update). | Alto | `Cargo.lock` e `package-lock.json`, `cargo audit` (0 vulnerabilidades em 401 crates), `npm audit` (0), versões resolvidas; releases assinadas são M1. | Parcial |
| TM0-13 | Spoofing | Volume removível trocado/desconectado. | Alto | `fp-fs::volume` classifica por mountinfo + sysfs; política conservadora; entre-FS bloqueado. | Parcial (sem USB real) |
| TM0-14 | Tampering | Regra maliciosa importada. | Médio | Regras são dados; `RuleSet::validate`; sem código; raízes no backend. | Testado (fp-domain/fp-desktop) |
| TM0-15 | Elevation | Dependência `unsafe` fora do fp-sys. | Médio | `#![deny(unsafe_code)]` em todos os crates exceto `fp-sys`, que documenta cada bloco. | Verificado por compilação |
| TM0-16 | Information disclosure | Logs/exportação com caminhos sensíveis. | Médio | Redigir por padrão; nenhuma exportação em M0. | Requisito para M1 |
| TM0-17 | Tampering | Escrita fora das fixtures nos testes. | Alto | `assert_fixture_path` (somente `/tmp/opencode` ou `/dev/shm/fp-m0-rs-*`); executor separado do produto. | Testado |
| TM0-18 | Availability | A11y do webview insuficiente exclui usuários. | Médio | Mitigação com nomes acessíveis; teste humano pendente; fallback Qt. | **Aberto** |

## 4. Mitigações por camada

| Camada | Controles |
|---|---|
| IPC | 2 comandos puros, capabilities mínimas, CSP, validação de schema, limites, sem renderização de HTML do usuário (`{@html}` ausente). |
| Núcleo | Tipos fortes, estados explícitos, erros tipados, sem panics atravessando IPC, `deny(unsafe_code)`. |
| FS | Resolução ancorada, `O_NOFOLLOW`, `RENAME_NOREPLACE`, revalidação, volume conservador, entre-FS bloqueado. |
| Journal | WAL/FULL, CAS, eventos append-only, recovery com evidência, backup, versão de schema. |
| Processo | Sem root, fixtures isoladas, sem rede em runtime, sem segredos. |
| Build | Lockfiles, audit, licença, dependências mínimas. |

## 5. Riscos residuais

1. Janela TOCTOU entre revalidação e `renameat2` (detectável, não eliminável por nome no Linux).
2. Vulnerabilidade no WebKitGTK ou no Tauri core que fuja do IPC mínimo.
3. Ataque com o mesmo UID do usuário.
4. Queda de energia com `fsync` não confiável.
5. Semântica de rede/USB não validada.
6. Acessibilidade do webview não homologada.

## 6. Fora do escopo

Root/kernel comprometido, acesso físico, malware com o mesmo UID, servidor multiusuário, Windows/macOS ainda não implementados.

## 7. Evidências e documentos relacionados

- `05-FILESYSTEM-SAFETY.md`, `07-RECOVERY-PROTOCOL.md`, `09-IPC-SECURITY.md`.
- Testes Rust: 83 de fundação + 10 Playwright.
- PoC Python: 35 cenários / 224 verificações.
