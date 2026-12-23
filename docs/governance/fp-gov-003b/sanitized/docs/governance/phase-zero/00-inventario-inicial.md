# G0 — Inventário inicial e preservação do ambiente

- **Data da inspeção:** 2026-12-22T12:22:15-03:00
- **Diretório de trabalho:** `<REPO>`
- **Operador:** agente SubQ Savant 1.4 (OpenCode), sob autoridade do proprietário (MRJGodzilla)

## 1. Estado do diretório

| Verificação | Resultado observado |
|---|---|
| Conteúdo preexistente | Nenhum. `ls -la` mostra apenas `.` e `..`; `find . -mindepth 1` retorna 0 entradas. |
| Repositório Git | Não. `git status` → “não é um repositório git”. Nenhum `.git` criado nesta fase. |
| Arquivos pessoais | Nenhum arquivo do proprietário foi acessado, movido, alterado ou excluído. |
| Preservação | O diretório vazio foi mantido; toda a produção desta fase é escrita em `docs/governance/phase-zero/`. |

## 2. Ambiente observado

| Item | Valor observado |
|---|---|
| Sistema | CachyOS Linux (Arch-like, rolling) |
| Kernel | `7.3.7-2-cachyos` x86_64 |
| Sessão gráfica | Wayland (`XDG_SESSION_TYPE=wayland`, `WAYLAND_DISPLAY=wayland-1`) |
| Shell do proprietário | Fish (declarado no briefing; os comandos desta fase são executados via bash do harness) |
| CPU / RAM | 16 vCPUs / 30 GiB |
| `/home` | btrfs, 444 GB (176 GB livres) |
| `/tmp` | tmpfs, 16 GB |
| `/dev/shm` | tmpfs, 16 GB |
| Usuário | uid 1000, não-root (grupo `wheel` existe, mas **nenhum** comando privilegiado foi usado) |

## 3. Toolchains disponíveis (verificadas, não presumidas)

| Ferramenta | Versão observada |
|---|---|
| Python | 3.14.10 |
| Rust / Cargo | 1.100.1 |
| Go | 1.27.4 |
| Node.js / npm | 26.13.1 / 12.2.3 |
| SQLite (CLI) | 3.54.1 |

> Versões registradas apenas como inventário do ambiente. Nenhuma versão de dependência de produto foi fixada nesta fase.

## 4. Consequências para a fase zero

1. Há **dois sistemas de arquivos reais** disponíveis para experimentos isolados: btrfs (`/home`, incluindo o diretório do projeto) e tmpfs (`/tmp`, `/dev/shm`). Isso permite testar movimento entre sistemas de arquivos sem privilégios administrativos.
2. Wayland é o alvo real de validação de UI; qualquer stack escolhida deve comprovar funcionamento sob Wayland.
3. Não há conteúdo preexistente a preservar além do próprio diretório, portanto não há risco de sobrescrita de trabalho do proprietário nesta fase.
4. Nenhuma permissão administrativa é necessária para os experimentos planejados.

## 5. Veredito do gate

**G0: PASSA.** Ambiente inventariado, diretório vazio preservado, nenhum privilégio administrativo usado, nenhum dado pessoal tocado. A documentação passa a ser produzida exclusivamente sob `docs/governance/phase-zero/`.
