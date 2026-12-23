# 07 — Security findings

- **Data:** 2026-12-22
- **Regra:** auditoria automatizada não prova segurança. Cada achado tem severidade, explorabilidade, impacto, evidência e recomendação.
- **Escala de severidade:** Crítica (perda/escape imediato), Alta (risco relevante ou garantia falsa), Média (condição adversa plausível), Baixa (higiene), Info (limitação declarada).

## 1. Achados

| ID | Sev. | Achado | Explorabilidade | Impacto | Evidência | Recomendação |
|---|---|---|---|---|---|---|
| SEC-01 | **Alta** | Janela TOCTOU residual: a origem é validada pelo descritor, mas `renameat2` opera pelo nome; um processo concorrente pode trocar o objeto entre os dois passos. | Média (exige corrida ou processo do mesmo usuário) | Alto (objeto errado movido para o destino) | `executor.rs`; `05-FILESYSTEM-SAFETY.md` §16; pós-checagem compara destino com o descritor aberto | Manter pós-checagem + `RECOVERY_REQUIRED`; nunca remover origem sem confirmação; documentar como limite do kernel |
| SEC-02 | Média | Claim sem lease/heartbeat: processo morto deixa `PLANNED` com worker; liberação automática poderia roubar item de worker vivo. | Baixa | Médio | `release_stale_claims` não chamado por `recover` | Implementar lease com expiração em M2 ou liberar só com instância única confirmada |
| SEC-03 | Média | Sem instância única: duas instâncias podem disputar configuração e UI ao mesmo tempo. | Média | Médio | Nenhum plugin single-instance no app | Adicionar em M1 |
| SEC-04 | Média | Classificação de volume pode errar em bind mounts/FS exóticos; `st_dev` sozinho não basta. | Baixa | Alto (operar em rede/FUSE) | `volume.rs`; política conservadora Unknown→bloqueado | Testar USB/NFS; preferir bloquear quando `fs_type` desconhecido |
| SEC-05 | Média | Journal não é tamper-evident contra o mesmo UID; eventos podem ser editados fora do app. | Média (mesmo UID) | Médio | `06-JOURNAL-STATE-MACHINE.md` §7 | Aceitar como limite; backup e integridade; eventual hash chain/HMAC opt-in |
| SEC-06 | Média | Caminhos não-UTF8 não atravessam o DTO JSON (`RelPath` serializa como String lossy). | Baixa no MVP (execução não é exposta) | Alto se o DTO for usado para executar | `fp-domain::RelPath` impl `TryFrom<String>` | Executar por IDs opacos de itens de plano, nunca por caminho enviado de volta pela UI |
| SEC-07 | Baixa | `backup_to` não suporta caminho de backup não-UTF8. | Baixa | Baixo | `journal.rs::backup_to` | Documentar ou migrar para a backup API do rusqlite |
| SEC-08 | Baixa | Sem rate limit de IPC. | Baixa | Baixo | `09-IPC-SECURITY.md` | M1 |
| SEC-09 | Baixa | CSP permite `style-src 'unsafe-inline'` e `img-src data:`. | Baixa | Baixo | `tauri.conf.json` | Endurecer após inspecionar o bundle |
| SEC-10 | Baixa | Comandos Tauri customizados são permitidos por padrão; futuros comandos precisam de revisão. | Baixa | Médio se um comando perigoso for adicionado | `capabilities/default.json` | Checagem de CI do `invoke_handler` |
| SEC-11 | Baixa | Sem `PRAGMA integrity_check` automático na abertura/recovery. | Baixa | Médio | `Journal::open` | M2 |
| SEC-12 | Baixa | Casefold incompleto pode não detectar colisão Unicode exótica. | Baixa | Médio | `case_key` | Usar case folding completo em M1 |
| SEC-13 | Info | Semântica de queda de energia não testada; `fsync` é premissa. | — | Alto | Documentos | Teste em hardware/laboratório |
| SEC-14 | Info | Windows/macOS não implementados; nenhuma promessa de paridade. | — | Médio | `04-ARCHITECTURE.md` | Implementar adapters com ADR própria |
| SEC-15 | Info | Releases não são assinadas ainda. | — | Médio | `16-DEPENDENCY-AUDIT.md` | Assinatura e SBOM em M1 |

## 2. O que foi verificado nesta operação

- 97 testes Rust; 35 cenários Python; 10 Playwright.
- `cargo audit`: 0 vulnerabilidades em 401 crates.
- `npm audit`: 0 vulnerabilidades.
- Nenhum comando de filesystem, shell ou rede exposto pelo IPC.
- `unsafe` somente em `fp-sys`, com comentários de segurança.
- Nenhuma sobrescrita observada nos testes de destino ocupado.
- Nenhum escape de raiz observado nos testes de symlink/traversal.

## 3. O que não foi verificado

- Queda de energia; USB/rede; Windows/macOS; limite de descritores; journal adulterado por fora; XSS real; rate limit; parser de documentos (P1).
- Acessibilidade com humano (não é achado de segurança de dados, mas é risco de produto).

## 4. Conclusão

Nenhum achado **crítico** de perda ou escape foi demonstrado. SEC-01 é o risco residual mais sério e deve permanecer visível na UI e na documentação. Nenhuma declaração de "seguro" é feita.
