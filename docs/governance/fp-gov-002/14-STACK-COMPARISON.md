# 14 — Stack comparison

- **Data:** 2026-12-22
- **Método:** pesos explícitos, notas 0–10 baseadas em evidência, itens não medidos marcados como NÃO AVALIADOS, análise de sensibilidade.
- **Regra:** nenhuma stack é homologada por esta matriz. Ela serve para expor o que a decisão depende.

## 1. Opções

| ID | Stack |
|---|---|
| O1 | Rust + Tauri v2 + Svelte/TS (atual) |
| O2 | Qt 6 / PySide6 para apresentação (com núcleo Rust preservado como opção híbrida) |
| O3 | GTK4 + Rust (gtk-rs) |

## 2. Pesos e notas

| Critério | Peso | O1 Tauri | O2 Qt | O3 GTK4 | Evidência |
|---|---:|---:|---:|---:|---|
| Acessibilidade | 22 | 5 | 9 | **N/A** | AT-SPI: Qt expõe texto/células; WebKitGTK não expõe texto estático; GTK4 inconclusivo. Teste humano pendente. |
| Integração Linux | 8 | 7 | 9 | 10 | Wayland funciona nas três (GTK4 não confirmado no AT-SPI, mas GTK é nativo). |
| Portabilidade | 8 | 9 | 8 | 5 | Tauri: WebView2/WKWebView/WebKitGTK. GTK4 em Windows/macOS é fraco. |
| Consumo de recursos | 6 | 7 | 5 | 7 | Webview leve; Qt/Python mais memória; GTK nativo. |
| Segurança | 10 | 8 | 6 | 8 | Rust no núcleo; em O2 o núcleo pode continuar Rust, mas a apresentação Python amplia superfície. |
| Distribuição | 8 | 6 | 5 | 6 | WebKitGTK é dependência; PyInstaller/Nuitka é pesado; GTK também depende de libs. |
| Manutenção | 7 | 6 | 7 | 6 | Tauri: 2 ecossistemas; Qt: maduro; GTK: gtk-rs. |
| Licenciamento | 5 | 8 | 6 | 8 | Tauri MIT/Apache; Qt LGPL; GTK LGPL. |
| Ecossistema | 6 | 9 | 8 | 6 | npm/Tauri vs Qt vs GTK. |
| Qualidade visual | 5 | 8 | 7 | 6 | Flexibilidade web vs widgets nativos. |
| Produtividade | 6 | 7 | 8 | 5 | Svelte vs Qt Designer/CSS vs GTK. |
| Integração com Rust | 5 | 9 | 3 | 8 | O2 híbrido adiciona FFI/IPC; O1 e O3 são Rust-first. |
| Complexidade de longo prazo | 4 | 6 | 5 | 5 | Duas linguagens vs híbrido Python/Rust vs gtk-rs. |

**Cobertura:** O1 100% (a11y parcial), O2 100% (a11y parcial), O3 78% (a11y NÃO AVALIADO).

## 3. Resultado ponderado

| Stack | Pontuação | Cobertura |
|---|---:|---|
| O1 Tauri | **6,95** | 100% |
| O2 Qt | **7,09** | 100% |
| O3 GTK4 | **6,77** | 78% (normalizado só pelo avaliado) |

A diferença O1–O2 é de 0,14 ponto: **não é uma vitória robusta**.

## 4. Análise de sensibilidade (peso de acessibilidade)

Mantendo os demais critérios proporcionais e variando apenas o peso da acessibilidade:

| Peso a11y | O1 Tauri | O2 Qt | O3 GTK4 |
|---:|---:|---:|---:|
| 12 | **7,20** | 6,85 | 6,77 |
| 22 (base) | 6,95 | **7,09** | 6,77 |
| 32 | 6,70 | **7,34** | 6,77 |

**Leitura:** o vencedor muda conforme o peso da acessibilidade. Com peso baixo, Tauri lidera por portabilidade, ecossistema e integração com Rust; com peso alto, Qt lidera. GTK4 permanece constante porque sua acessibilidade não foi avaliada (normalização sobre o avaliado).

Isso confirma que **a acessibilidade é o critério decisivo** e que a matriz não autoriza homologar nenhuma stack.

## 5. Julgamento qualitativo (além dos números)

- **Tauri** é a única opção com núcleo Rust + UI web produtiva + portabilidade ampla. A a11y é o seu ponto fraco comprovado.
- **Qt** tem a melhor acessibilidade observada e maturidade de desktop, mas pior integração com o núcleo Rust (a menos que se aceite um híbrido) e distribuição mais pesada.
- **GTK4** é nativo e Linux-first, mas portabilidade fraca e acessibilidade não verificada.

## 6. Recomendação

1. **Não homologar a stack.**
2. Manter O1 provisoriamente por já estar implementada e pelo custo de troca, **desde que** o teste humano com Orca seja satisfatório.
3. Se o teste humano reprovar estruturalmente, preferir O2 (Qt) para a apresentação, mantendo o núcleo Rust.
4. O3 só se houver justificativa Linux-only e a11y comprovada.

## 7. Limitações

- Notas são julgamento qualitativo documentado, não medições físicas.
- O2 foi testado como app Python completo, não como híbrido Rust+Qt.
- O3 não foi validado em acessibilidade.
- Não houve teste de usuários reais.
- Pesos podem ser contestados; a tabela de sensibilidade mostra o efeito.
