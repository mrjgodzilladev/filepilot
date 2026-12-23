# 02 — Platform spike

- **Data:** 2026-12-22
- **Objetivo:** validar, com evidência real, se a stack preferencial (Rust + Tauri v2 + Svelte/TS) funciona em CachyOS/KDE/Wayland e se a acessibilidade é aceitável.
- **Natureza:** spike descartável, sem operações em arquivos pessoais.

## 1. Ambiente

| Item | Valor |
|---|---|
| Wayland/KDE | `XDG_SESSION_TYPE=wayland`, KWin |
| WebKitGTK | 2.54.4 |
| Tauri | CLI 2.13.1, crate 2.x |
| Svelte / Vite | 5.63.0 / 8.4.5 |
| Rust | 1.100.1 |
| AT-SPI | 2.62.2, Orca 51.2 |
| Chromium | `/usr/bin/chromium` |

## 2. O que foi realmente construído e executado

### Tauri + Svelte (testado)

- App em `apps/desktop` com:
  - frontend Svelte 5 acessível: tabela de arquivos com seleção múltipla, árvore de pastas com teclado, lista virtualizada de 5.000 itens, diálogo modal nativo, temas claro/escuro/alto contraste, escala de texto 100/150/200%, movimento reduzido;
  - backend Tauri mínimo com **dois comandos puros**: `app_info` e `validate_rule` (valida JSON de regras; não acessa filesystem);
  - capabilities restritas a `core:default`; CSP restritiva; sem plugins de fs, shell, diálogo ou rede.
- **Build:** `cargo build -p fp-desktop` → sucesso.
- **Execução:** janela aberta e mantida sob Wayland/KDE; nenhum crash observado.
- **AT-SPI:** com `org.a11y.Status IsEnabled=true`, a árvore do conteúdo web é exposta (280 nós observados).

### GTK4 nativo (tentado, inconclusivo)

- App mínimo GTK4 em Python com label, botão, checkbox e entry.
- O processo rodou até o timeout, mas **não apareceu no barramento AT-SPI** dentro de 5 s. Nenhuma conclusão sobre GTK4 pode ser tirada deste teste; registrado como inconclusivo, não como falha do GTK4.

### PySide6 (spike isolado, executado)

- PySide6 6.12.1 instalado em venv isolado em `/tmp/opencode/pyside-venv` (fora do projeto).
- App Qt 6 mínimo executado em Wayland com `QT_LINUX_ACCESSIBILITY_ALWAYS_ON=1`.
- AT-SPI expôs label estático com texto, botão, checkbox, campo de texto e tabela com células nomeadas (17 nós). Detalhe em `03-ACCESSIBILITY-REPORT.md` §5.

### Wails (não testado)

- Não foi construído: usaria o mesmo WebKitGTK no Linux e o mesmo tipo de risco de acessibilidade já medido no Tauri. Construí-lo não mudaria a decisão nesta fase; fica registrado como não validado.

## 3. Resultado por dimensão

| Dimensão | Tauri/WebKitGTK | Evidência |
|---|---|---|
| Wayland/KDE | **Funciona** para abrir e renderizar a janela | execução real; screenshot não obtido |
| Build/distribuição | **Funciona** no ambiente (webview e libs presentes) | `cargo build -p fp-desktop` |
| Segurança de IPC | Boa superfície mínima | capabilities `core:default`, 2 comandos puros |
| Acessibilidade | **Parcial e condicionada** | ver `03-ACCESSIBILITY-REPORT.md` |
| Teclado real | **Não automatizável** neste ambiente (sem ferramenta de teclado virtual Wayland) | `wtype`/`ydotool`/`dotool` ausentes; `xdotool` não opera em Wayland |
| Screenshot | **Não obtido** de forma privada | captura da janela ativa retornou outra janela do desktop e foi descartada |

## 5. Veredito de stack

- **Tauri é viável tecnicamente** no ambiente do proprietário (build + Wayland + IPC mínimo).
- **A acessibilidade do webview não está homologada.** O AT-SPI expõe estrutura e controles, mas texto estático não chega como texto acessível sem nomes explícitos, e a interação real com Orca por teclado não foi validada.
- **Não declarar a stack aprovada.** Manter Tauri como preferência condicional; executar teste humano com Orca antes de M1; manter PySide6 como alternativa se o teste falhar.

## 6. Gate G2

**PARCIAL / NÃO HOMOLOGADO.** O critério "Wayland" foi atendido; o critério "acessibilidade validada" não foi.
