# 05 — Architecture review

- **Data:** 2026-12-22
- **Escopo:** visão transversal da fundação (além da auditoria por crate em `04-FOUNDATION-AUDIT.md`).

## 1. Grafo de dependências (verificado por `cargo metadata`/`cargo tree`)

```
fp-domain
   ▲
fp-fs ──────┐
   ▲        │
fp-core ────┘        fp-journal
   ▲                    ▲
   └── fp-poc-rs ───────┘
              ▲
        fp-desktop (Tauri: depende de fp-domain)
```

- **Sem ciclos.**
- `fp-sys` é folha (só `libc`).
- `fp-journal` depende apenas de `fp-domain`.
- `fp-core` depende de `fp-fs`/`fp-domain`; não de `fp-journal` (correto: planejamento é separado de persistência).
- `fp-desktop` não depende de `fp-core` no código de produção (só `fp-domain`), o que mantém o IPC mínimo.

## 2. Acoplamento

| Par | Avaliação |
|---|---|
| `fp-domain` → demais | Nenhuma dependência de volta; correto. |
| `fp-fs` → `fp-domain` | Aceitável (`RelPath`, `FileIdentity`), mas acopla ABI de domínio ao FS. |
| `fp-core` → `fp-fs` | Planner puro convive com scanner de I/O no mesmo crate. **Recomendação:** separar em M1 se o planner for reutilizado em contexto sem FS (ex.: WASM/UI). |
| `fp-journal` → `fp-domain` | Correto: estados e caminhos são do domínio. |
| `fp-poc-rs` → todos | Esperado em harness; não é produto. |

## 3. Abstrações prematuras ou acidentais

- `PathProbe`, `FsProbe`, `PathProbe::ProbeResult`: justificadas por testes puros; manter.
- `RootId`: existe no domínio, mas o journal M0 persiste **caminhos absolutos** das raízes, não IDs. **Inconsistência real** a resolver em M1 (tabela de raízes + IDs opacos).
- `windows_portability_issues`: ainda não usada pelo app; é helper puro e testado. Manter como preparação, sem alegar suporte Windows.
- `OperationState::Conflicted` só é alcançável pela recuperação no código atual; `Cancelled` não é produzido pelo executor Rust (só pelo PoC Python). A máquina é completa, mas nem toda transição tem produtor real. Documentar por estado.
- `fp_sys::linux` expõe constantes e wrappers que talvez não sejam todos necessários; é uma camada fina e justificável.

## 4. Complexidade acidental

- O harness `fp-poc-rs` acumula executor, fixtures, testes e benchmark; deve permanecer **não publicado**.
- O `fp-bench` tem muitos estágios e formatação manual; é tooling, não produto.
- O app Tauri replica um playground de a11y; é spike descartável, não design final.
- O journal tem 11 estados; a máquina é o núcleo do produto, não complexidade acidental. O que falta é **produtor e teste** para cada transição.

## 5. Tratamento de erros

- Erros tipados por crate; sem `anyhow` no código de produto.
- Falta contexto de operação nos erros (`FsError::Io` não diz qual item/raiz).
- `expect` aparece apenas em inicialização de app/bin e testes.
- **Recomendação:** envolver erros do executor com `operation_id` e caminho lógico (sem vazar caminho absoluto em logs de produção).

## 6. Recursos e descritores

- RAII com `OwnedFd`; nenhum vazamento observado nos testes.
- Conexões SQLite por worker.
- **Não testado:** `EMFILE`/limite de descritores; diretório profundo com muitos fds abertos (a varredura mantém um fd por nível da pilha).
- **Recomendação:** teste de limite com `RLIMIT_NOFILE` baixo em M2.

## 7. Concorrência

- Claim transacional correto (`BEGIN IMMEDIATE` + CAS).
- WAL permite leitores durante a escrita.
- Ausência de lease/heartbeat: claims órfãos não são liberados automaticamente (decisão conservadora).
- Executor Rust é sequencial; o Python tinha cancelamento.
- App Tauri não força instância única: duas janelas/processos poderiam editar configuração ao mesmo tempo. O journal protege itens, não configuração.
- **Recomendação:** single-instance, lease de claim e cancelamento em M1/M2.

## 8. Observabilidade

- Journal de eventos é forte para auditoria de operações.
- Não há logging estruturado unificado, exportação de diagnóstico nem redação implementada.
- **Recomendação:** camada `fp-observability` com eventos JSON, redação de caminhos e exportação opt-in.

## 9. Testabilidade

- Boas costuras: `PathProbe`, `FsProbe`, `Journal::open_with_fault`, `FP_CRASH_AT`, fixtures por guard.
- UI testável em Chromium; Tauri E2E não configurado.
- Cobertura percentual não medida.
- **Recomendação:** `cargo-llvm-cov` em CI (quando disponível) e teste de contrato IPC.

## 10. Manutenibilidade

- Código pequeno, nomes claros, crates coesos.
- Documentação de API pública incompleta (backlog de `missing_errors_doc`).
- Documentação de governança extensa, mas separada do rustdoc.
- Sem `rust-toolchain.toml`; reprodutibilidade depende do sistema.
- **Recomendação:** manter o gate Clippy `all`, triar `pedantic` aos poucos, adicionar rustdoc nos pontos públicos.

## 11. Pontos fortes

1. Direção de dependências limpa e sem ciclos.
2. `unsafe` isolado e documentado.
3. Domínio independente de UI.
4. Journal com CAS, eventos e recuperação conservadora.
5. Persistência de caminhos não-UTF8 pensada desde o início.
6. Separação experimento/produto explícita.
7. Testes de falha, não só de sucesso.

## 12. Pontos fracos

1. Janela TOCTOU residual.
2. Sem teste em plataformas reais (USB, rede, Windows/macOS, energia).
3. Claim sem lease e app sem instância única.
4. RootId não chega ao journal.
2. Caminhos não-UTF8 não atravessam o DTO JSON do IPC.
6. A11y do webview não homologada.
7. Sem cobertura medida.
8. Journal domina custo e cresce com eventos.

## 13. Mudanças recomendadas antes de M1 (não implementadas nesta operação)

| Prioridade | Mudança | Motivo |
|---|---|---|
| 1 | Teste humano Orca + decisão de stack | Gate G5 |
| 2 | DTOs de IPC por IDs opacos de plano, nunca por caminho | Evita path injection e perda não-UTF8 |
| 3 | Single-instance e lease de claim | Concorrência real |
| 4 | RootId no journal (tabela de raízes) | Consistência de domínio |
| 5 | Logging com redação e exportação | Observabilidade |
| 6 | Cobertura medida em CI | Qualidade verificável |
| 7 | Separação planner/scanner se houver reuso | Coesão |
| 8 | Testes de EMFILE e corrupção do WAL | Robustez |

## 14. Veredito técnico

A arquitetura é **coerente e sustentável** para M1, com dívidas conhecidas e nenhuma falha estrutural. As correções de auditoria desta operação (AUD-01 a AUD-05) melhoraram a fundação sem alterar seu desenho. As pendências (AUD-06 a AUD-15) estão registradas, não escondidas.
