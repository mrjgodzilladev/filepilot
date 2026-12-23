# 19 — Change inventory

- **Data:** 2026-12-22
- **Escopo:** tudo o que a operação FP-GOV-001 criou ou alterou no projeto e no ambiente.
- **Manifesto de integridade:** `evidence/manifest-final.sha256` (gerado ao final; exclui artefatos de build).

## 1. Resumo

| Tipo | Resultado |
|---|---|
| Projetos vizinhos ou arquivos pessoais alterados | **Nenhum** |
| Repositório Git criado / staging / commit / push / tag / release | **Nenhum** |
| Repositório remoto ou serviço externo criado | **Nenhum** |
| Domínio comprado, conta criada, marca registrada | **Nenhum** |
| Privilégios administrativos solicitados | **Nenhum** |
| Arquivos de `docs/governance/phase-zero/` alterados | **Nenhum** (37/37 conferem com a baseline) |
| Conteúdo de concorrente copiado | **Nenhum** |

## 2. Criado por área

### 2.1 Código de produto M0 (`crates/`)

| Crate | Conteúdo |
|---|---|
| `fp-domain` | Caminhos escopados (Unix bytes), identidade em camadas, máquina de estados, modelo de plano, regras declarativas, portabilidade Windows. |
| `fp-sys` | Única camada `unsafe`: `openat2`, `openat`, `fstatat`, `renameat2`, `unlinkat`, `fsync`, `mkdirat`, major/minor. |
| `fp-fs` | Raiz autorizada, resolução ancorada, identidade por fd, hash BLAKE3, rename sem sobrescrita, classificação de volumes, fsync de diretório. |
| `fp-journal` | Schema/migrações SQLite, WAL/FULL, CAS de estados, claim, eventos, recovery, backup, integridade. |
| `fp-core` | Scanner ancorado, planner puro, validação de payload IPC. |

### 2.2 Harness experimental (`tools/fp-poc-rs`)

Guard de fixtures, executor experimental restrito a `/tmp`/`/dev/shm`, undo, testes de integração (24) e benchmark `fp-bench`.

### 2.3 Spike desktop (`apps/desktop`)

Tauri v2 + Svelte 5 + Vite 8 + TS; UI acessível de demonstração; comandos `app_info` e `validate_rule`; capabilities mínimas; testes Playwright (10); testes Rust de validação IPC (6).

### 2.4 Governança (`docs/governance/fp-gov-001/`)

Relatórios 00–20, evidências (logs AT-SPI, resultados de benchmark, axe dos protótipos, scripts, manifestos) e protótipos A/B com screenshots.

### 2.5 Raiz

`Cargo.toml` (workspace), `Cargo.lock`, `apps/desktop/package.json`, `package-lock.json`.

## 3. Artefatos de build não inventariados

`target/`, `apps/desktop/node_modules/`, `apps/desktop/dist/`, `test-results/`, `playwright-report/`, `__pycache__/` são reproduzíveis pelos comandos de `17-REPRODUCIBILITY.md` e ficaram fora do manifesto para não inflar a evidência.

## 4. Alteração de estado de sessão (não arquivo)

Para permitir que o WebKitGTK expusesse a árvore de acessibilidade, a propriedade **transitória** `org.a11y.Status IsEnabled=true` foi habilitada na sessão AT-SPI durante os testes. É um estado de sessão do usuário, não uma configuração persistente do sistema; `org.gnome.desktop.interface toolkit-accessibility` já estava `true`. Registrado por transparência.

## 5. O que não foi tocado

- Arquivos fora do diretório do projeto.
- Outros projetos do proprietário.
- Partições, discos, mounts.
- Configurações de sistema persistentes.
- O conteúdo da Phase Zero.

## 6. Verificação

```bash
sha256sum -c docs/governance/fp-gov-001/evidence/baseline.sha256   # 37/37 SUCESSO
sha256sum -c docs/governance/fp-gov-001/evidence/manifest-final.sha256
git status   # fatal: não é um repositório git
```
