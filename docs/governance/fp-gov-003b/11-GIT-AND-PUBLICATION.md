# 11 — Git, CI e gate de publicação (FP-GOV-003B)

- **Data:** 2026-12-23
- **Remoto:** nenhum · **Push:** nenhum · **Visibilidade:** inalterada

## 1. Histórico preservado

Os cinco commits de abertura (todos em `main`, identidade real do proprietário):

| SHA | Mensagem |
|---|---|
| `bfd9953` | docs(governance): correct final Git state and reseal FP-GOV-003A manifests |
| `619b0d0` | docs(governance): seal FP-GOV-003A manifests and final reports |
| `1d0cd08` | ci: add type check, Python PoC and SBOM reproducibility checks |
| `4063e69` | docs(governance): add FP-GOV-003A evidence, SBOM and publication plan |
| `7ac5ccd` | chore: import FilePilot read-only workspace and evidence |

Nenhum foi reescrito, emendado ou reordenado. A 003B adiciona commits
incrementais (ver `13-MASTER-REPORT` §16). Nenhum `force push` foi executado.

## 2. Baseline privada

- Original em `/tmp/opencode` mantido.
- Cópia durável verificada em armazenamento físico, permissões `0700/0600`,
  SHA-256 idêntico (detalhes sem caminho privado em `00-BASELINE` §2).

## 3. CI

| Item | Estado |
|---|---|
| Workflow | `.github/workflows/ci.yml` |
| Jobs | Rust (fmt, clippy, test, audit, segredos, Python, SBOM reproduzível) e Frontend (npm ci, build, tsc, Playwright, cobertura JS) |
| Permissões | `contents: read` apenas |
| Segredos | Nenhum |
| Runner privilegiado | Não |
| Execução remota | **Não realizada**: nenhum remoto autorizado |
| Reprodução local | Todos os jobs viáveis foram executados e passaram |

Não há resultado remoto de CI nesta operação; nenhum foi inventado.

## 4. Gate de publicação: decisões separadas

| Decisão | Veredito | Base | Não depende de |
|---|---|---|---|
| **A. Exposição do código** | **CONDICIONAL** | Nenhum segredo; 1 caminho local e e-mail pessoal no histórico → snapshot sanitizado recomendado | E, F |
| **B. Licenciamento e atribuições** | **CONDICIONAL** | Apache-2.0 declarada, 0 copyleft forte, avisos gerados; C3 e textos por pacote pendentes | E, F |
| **C. Prontidão funcional somente leitura** | **GO COM RESSALVAS** | 192 testes, 14 Playwright, E2E real de 10 passos, cobertura medida | E, F |
| **D. CI** | **NÃO VERIFICADO REMOTAMENTE** | Workflow preparado e reproduzido localmente | E, F |
| **E. M1 formal** | **NO-GO** | C1–C6 não atendidas | — |
| **F. Executor de produção** | **NO-GO / BLOQUEADO** | TOCTOU, lease, WAL, energia | — |

A não está condicionada a E ou F: publicar o núcleo somente leitura é possível
com M1 e executor bloqueados, se A e B forem aceitos pelo proprietário.

## 5. Pacote de publicação preparado (não executado)

| Campo | Valor |
|---|---|
| Nome recomendado | Manter **FilePilot** como nome de trabalho; pacote npm, se houver, **scoped** (`@mrjgodzilladev/...`) |
| Licença recomendada | **Apache-2.0** (a já declarada), condicionada a C3 |
| SHA candidato | HEAD final da 003B (registrado no encerramento); o snapshot público terá SHA próprio após a identidade escolhida |
| Quantidade de arquivos | Registrada no encerramento (árvore rastreada final) |
| Exclusões | Originais com caminho local, 6 bytecodes, 100 PNG, 2 ZIP, `target/`, `node_modules/`, `dist/`, `test-results/`, baseline privada |
| Pendências | C2, C3, revisão de PNG/ZIP, CI remota, textos de licença por pacote, identidade do snapshot |

## 6. Comandos exatos (somente após autorização)

### 6.1 Criar remoto privado a partir do snapshot sanitizado (recomendado)

```bash
# 1) entrar no diretório do snapshot sanitizado (fora deste repositório)
cd /caminho/do/snapshot

# 2) conferir o que será rastreado (nunca 'git add .')
git init -b main
git add README.md README.en.md LICENSE NOTICE THIRD_PARTY_NOTICES.md \
  CONTRIBUTING.md SECURITY.md CHANGELOG.md ROADMAP.md BUILDING.md \
  Cargo.toml Cargo.lock crates tools apps docs .github .gitignore

# 3) commit com a identidade que o PROPRIETÁRIO escolher (noreply ou real)
git -c user.name="<nome>" -c user.email="<email>" \
  commit -m "chore: initial public snapshot (pre-alpha, read-only)"

# 4) criar remoto privado e enviar
gh repo create mrjgodzilladev/filepilot --private --source=. --remote=origin --push
```

### 6.2 Alternativa: publicar o histórico atual (NÃO recomendado sem aceitar H-1/H-2)

```bash
git remote add origin https://github.com/mrjgodzilladev/filepilot.git
git push -u origin main
```

O histórico atual contém o caminho local e o e-mail pessoal de autoria
(`02-EXPOSURE-AUDIT`). Só use esta opção com aceitação formal do proprietário.

### 6.3 Tornar público (somente após CI verde e autorização)

```bash
gh repo edit mrjgodzilladev/filepilot \
  --visibility public --accept-visibility-change-consequences
```

**Não execute sem autorização explícita.** Nenhum desses comandos foi rodado.
