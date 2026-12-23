# 00 — Baseline audit

- **Operação:** FP-GOV-001 / M0
- **Data:** 2026-12-22
- **Execução:** agente SubQ Savant 1.4 (OpenCode), ambiente CachyOS/KDE/Wayland
- **Proprietário:** MRJGodzilla

## 1. Estado inicial do diretório

| Item | Observação |
|---|---|
| Diretório de trabalho | `<REPO>` |
| Repositório Git | **Não** existia (e não foi criado nesta operação). |
| Conteúdo preexistente | Somente `docs/governance/phase-zero/` com **37 arquivos** (documentos 00–19, README, 7 ADRs, evidências do PoC). |
| Manifesto SHA-256 da baseline | `91f9b0ebf937605fee8da300fb8e3b178ad51ecac489a6eabee353db526f78e9` (sha do arquivo de manifesto com 37 hashes). |
| Verificação de preservação | `sha256sum -c evidence/baseline.sha256` → **37/37 SUCESSO** ao final da operação. |
| Arquivos pessoais | Nenhum acessado, movido ou alterado. |

O manifesto completo está em `evidence/baseline.sha256`.

## 2. Ambiente observado (não presumido)

| Item | Valor |
|---|---|
| SO | CachyOS Linux (Arch-like, rolling) |
| Kernel | 7.3.7-2-cachyos, x86_64 |
| Sessão | Wayland (`XDG_SESSION_TYPE=wayland`, KDE) |
| Rust / Cargo | 1.100.1 |
| Node / npm | 26.13.1 / 12.2.3 |
| Python | 3.14.10 |
| SQLite CLI | 3.54.1 |
| WebKitGTK | 2.54.4 (`webkit2gtk-4.1`) |
| GTK3 / GTK4 | 3.24.52 / 4.24.2 |
| libsoup | 3.8.1 |
| AT-SPI | 2.62.2 (bus ativo, Orca 51.2) |
| Chromium / Firefox | presentes em `/usr/bin` |
| Disco | `/home` btrfs (173 GB livres), `/tmp` e `/dev/shm` tmpfs |

## 3. Classificação do que existe agora no projeto

| Classe | Onde | Natureza |
|---|---|---|
| **Documentação** | `docs/governance/phase-zero/`, `docs/governance/fp-gov-001/` | Propostas, análises e decisões não homologadas. |
| **Simulação** | V1–V4 em `15-avaliacao-v1-v4.md` e `18-COUNCIL-REVIEW.md`; personas; desconexão de volume; ENOSPC injetado | Papéis analíticos e falhas injetadas, **não** deliberações de pessoas reais nem hardware real. |
| **Experimento** | `docs/governance/phase-zero/evidencias-poc/` (Python) e `tools/fp-poc-rs/` (Rust) | Código descartável de prova, fora da arquitetura definitiva. |
| **Código definitivo M0** | `crates/fp-domain`, `fp-sys`, `fp-fs`, `fp-journal`, `fp-core`; `apps/desktop` | Fundação autorizada, não um executor utilizável sobre arquivos reais. |

## 4. Dependências de plataforma verificadas

`pkg-config` confirmou webkit2gtk-4.1, javascriptcoregtk-4.1, gtk+-3.0, gtk4, libsoup-3.0 e ayatana-appindicator3.0.1. Sem elas o spike Tauri seria bloqueado; como estão presentes, o spike pôde ser construído e executado.

## 5. Gate

**G0: PASSA.** Baseline recuperada, registrada por hash e preservada.
