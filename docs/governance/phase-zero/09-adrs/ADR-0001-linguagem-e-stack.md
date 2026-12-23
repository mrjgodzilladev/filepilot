# ADR-0001 — Linguagem e stack da aplicação desktop

- **Status:** proposta
- **Data:** 2026-12-22
- **Decisores:** proprietário (pendente), arquitetura (proposta)

## Contexto

Precisamos de uma aplicação desktop local-first, segura ao operar o filesystem, com UI rica o suficiente para tabela de arquivos, inspetor, prévia e resolução de conflitos, e que funcione bem em Linux/KDE/Wayland (máquina do proprietário), com portabilidade futura para Windows/macOS.

Critérios: segurança de acesso ao filesystem, distribuição, compatibilidade com Wayland, desempenho, consumo de recursos, manutenção, testes, acessibilidade, portabilidade e curva de aprendizado.

## Alternativas consideradas

### A. Rust + Tauri v2 + Svelte 5/TypeScript

- **FS:** alta segurança de memória e tipagem forte; o núcleo pode usar `rustix`/`openat2`/`renameat2` sem GC.
- **Distribuição:** média; AppImage/DEB/RPM via bundler do Tauri, dependência de WebKitGTK no Linux.
- **Wayland:** depende do GTK/WebKitGTK; precisa de spike real (há issues de acessibilidade e comportamento em webview).
- **Desempenho/recursos:** alto desempenho; memória do webview é o custo principal.
- **Manutenção/testes:** Rust excelente para testes de núcleo; UI exige Playwright/WebDriver.
- **Acessibilidade:** depende de HTML semântico + WebKitGTK; risco médio.
- **Portabilidade:** alta (Windows WebView2, macOS WKWebView, Linux WebKitGTK).
- **Curva:** alta (duas linguagens + IPC).

### B. Python + PySide6 (Qt 6)

- **FS:** média; ótimo para prototipar, mas as primitivas de segurança exigem `ctypes`/`os.openat` e disciplina; GIL não é problema para I/O, mas throughput é menor.
- **Distribuição:** média/baixa; PyInstaller/Nuitka produz pacotes grandes; Qt LGPL exige cumprimento de obrigações (link dinâmico, oferta de relink).
- **Wayland:** alta; Qt 6 é suportado nativamente no Wayland.
- **Desempenho/recursos:** médio; aceitável para 10k, não ideal para milhões.
- **Manutenção/testes:** alta velocidade de desenvolvimento; pytest/pytest-qt maduros.
- **Acessibilidade:** alta no Qt nativo.
- **Portabilidade:** alta.
- **Curva:** baixa/média.

### C. Go + Wails v3

- **FS:** média/alta; stdlib boa, mas sem borrow checker; chamadas POSIX via `golang.org/x/sys/unix`.
- **Distribuição:** alta; binário estático + webview do sistema (Wails v3 é stable para desktop em 2026).
- **Wayland:** depende do WebKitGTK no Linux, mesmo risco da opção A.
- **Desempenho/recursos:** alto/baixo.
- **Manutenção/testes:** boa; Go test simples; UI com o mesmo problema de E2E.
- **Acessibilidade:** média (webview).
- **Portabilidade:** alta.
- **Curva:** média.

### D. Rust + GTK4 (gtk-rs)

- **FS:** alta. **Wayland:** alta. **A11y:** alta. **Distribuição:** média. **Portabilidade:** média (GTK em Windows/macOS é sofrível). **Curva:** alta. **UI:** produtividade menor para tabelas densas e estados complexos.

### E. Rust + Slint

- **FS:** alta. **Desempenho:** alto. **Wayland:** bom. **Portabilidade:** boa. **A11y:** ainda imatura em comparação com Qt/GTK. **Ecossistema:** menor.

### F. Electron

Rejeitada: consumo de recursos, tamanho e superfície de ataque incompatíveis com o posicionamento de confiança e leveza.

## Matriz qualitativa

| Critério | Rust+Tauri | Python+PySide6 | Go+Wails |
|---|---|---|---|
| Segurança FS | Alta | Média | Média/Alta |
| Distribuição | Média | Média/Baixa | Alta |
| Wayland | Média (a validar) | Alta | Média (a validar) |
| Desempenho | Alto | Médio | Alto |
| Consumo de recursos | Baixo/Médio | Médio/Alto | Baixo |
| Manutenção | Média | Alta | Média/Alta |
| Testes | Alta (core) | Alta | Alta (core) |
| Acessibilidade | Média (a validar) | Alta | Média (a validar) |
| Portabilidade | Alta | Alta | Alta |
| Curva de aprendizado | Alta | Baixa/Média | Média |

## Decisão proposta

**Rust + Tauri v2 + Svelte 5 + TypeScript**, com o núcleo de domínio em um crate Rust independente (sem dependência de Tauri), `rusqlite` para persistência e IPC tipado com capabilities mínimas.

Justificativa:
1. Segurança de filesystem é o coração do produto; Rust oferece o melhor controle sobre descritores, erros e invariantes.
2. Tauri tem modelo de capabilities documentado, permite uma fronteira IPC real e binários leves.
3. Svelte/TS dá produtividade para uma UI de tabela/inspetor sem carregar um runtime pesado.
4. É possível testar o núcleo Rust extensivamente e a UI separadamente.

## Consequências

- **Positivas:** segurança de memória, binário leve, boa performance, portabilidade.
- **Negativas:** duas linguagens, complexidade de build, webview no Linux, acessibilidade a validar.
- **Mitigação:** spike de acessibilidade e Wayland antes do compromisso final; se falhar, reavaliar PySide6 (a11y nativa) ou GTK4.

## Condições que justificariam revisar

1. Spike de acessibilidade/leitor de tela em WebKitGTK reprovar.
2. Wayland/KDE apresentar falhas bloqueantes não contornáveis.
3. Tempo de desenvolvimento em Rust inviabilizar a entrega do MVP.
4. Necessidade de UI nativa muito densa que o webview não consiga atender.

## Evidências

- Tauri capabilities: https://v2.tauri.app/security/capabilities/
- Tauri pré-requisitos Linux: https://v2.tauri.app/start/prerequisites/
- Wails v3: https://wails.io/
- Qt/Wayland: https://doc.qt.io/qt-6/wayland-and-qt.html
- Qt for Python: https://doc.qt.io/qtforpython-6/
- Acessibilidade Tauri (issue de acompanhamento): https://github.com/tauri-apps/tauri/issues/207
