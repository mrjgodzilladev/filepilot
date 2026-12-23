# 27 — Council V3 (engineering and employability)

> Perspectiva analítica simulada. Não é uma pessoa real nem um parecer independente de terceiro.

## Parecer inicial

**Nota: 7,5/10 · Confiança: alta no código, média na plataforma · Recomendação: GO CONDICIONAL**

## Fundamentação

1. **Arquitetura:** separação de crates em uma direção, domínio independente de UI, `unsafe` isolado em `fp-sys` com contratos documentados. Não há dependências circulares.
2. **Qualidade:** 97 testes Rust (após correções), Clippy `-D warnings` no conjunto padrão, `fmt` limpo. As correções de auditoria (AUD-01–05) foram reais, não cosméticas.
3. **Segurança:** `openat2` com `RESOLVE_BENEATH|NO_SYMLINKS`, `renameat2(NOREPLACE)`, journal com CAS e recovery conservador. A janela TOCTOU residual está documentada.
4. **Desempenho:** 100k scan 143 ms, hash 976 ms, plano 286 ms; 250k medido. O journal domina a execução (~2,06 s de 2,73 s em 10k).
5. **Concorrência:** claim transacional correto; falta lease/heartbeat e instância única.
6. **Persistência:** WAL/FULL, backup, corrupção detectada, schema versionado. Crescimento (~1 KB/op) e retenção pendentes.
7. **Testabilidade:** boas costuras (probes), fail injection, fixtures guardadas. Cobertura percentual não medida.
8. **Portabilidade:** Linux-first; Windows/macOS não implementados.
9. **Empregabilidade:** stack Rust/Tauri/SQLite/filesystem é valorizada em portfólio.

## Evidências usadas

- `04-FOUNDATION-AUDIT.md`, `05-ARCHITECTURE-REVIEW.md`, `09-JOURNAL-INVESTIGATION.md`, `11-PERFORMANCE-BENCHMARKS.md`, `12-MEMORY-AND-STREAMING.md`.
- `cargo test --workspace` (97 passed), `cargo clippy -D warnings`, `cargo audit` (0 vulnerabilidades).

## Condições

1. M1 restrito a scan/regras/prévia (sem executor de produção).
2. Implementar lease de claim e instância única antes de execução real.
3. DTOs de IPC por IDs opacos de plano, nunca por caminho.
4. Streaming antes de 1M.
5. Resolver a inconsistência RootId × caminho no journal.
6. Cobertura medida em CI.

## Bloqueios

- **Nenhum bloqueio técnico estrutural** para M1 somente leitura.
- **Bloqueio para executor de produção:** TOCTOU residual, sem teste em plataforma real, recovery sem bloqueio de sessão.

## O que mudaria minha nota

- Para cima: teste em USB/NFS, queda de energia em laboratório, streaming medido, cobertura.
- Para baixo: qualquer perda de dados em teste, regressão de journal, falha de a11y estrutural.
