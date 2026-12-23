# 29 — Cross-deliberation

- **Data:** 2026-12-22
- **Natureza:** quatro rodadas de perspectivas analíticas simuladas. Não há pessoas reais deliberando.
- **Entradas:** pareceres iniciais `25`–`28`.

## 1. Rodada 1 — pareceres independentes

| Conselho | Nota | Recomendação | Bloqueio principal |
|---|---:|---|---|
| V1 Estratégia | 6,5 | GO CONDICIONAL | Demanda não validada |
| V2 Design | 6,0 | GO CONDICIONAL | A11y não homologada |
| V3 Engenharia | 7,5 | GO CONDICIONAL | Plataformas reais não testadas |
| V4 Contraponto | 5,0 | NO-GO para M1 agora | A11y humana + produto + plataforma |

Média simples: **6,25**.

## 2. Rodada 2 — contestação cruzada

| # | Quem contesta | Alvo | Alegação contestada | Argumento | Resposta | Resultado |
|---|---|---|---|---|---|---|
| C-01 | V1 | V4 | "NO-GO até validar mercado" | M1 é interno e somente leitura; esperar validação de mercado pode paralisar para sempre. | V4: a a11y afeta a UI do M1; e a pesquisa pode rodar em paralelo. Aceita dividir M1. | **Resolvido parcialmente**: núcleo pode avançar; UI não |
| C-02 | V4 | V3 | "A fundação está sólida" | Sólida para fundação, não para produto; 97 testes não medem cobertura. | V3: concorda; cobertura não foi medida e deve entrar em CI. | **Aceito** |
| C-03 | V2 | V3 | "Tauri é aceitável" | A a11y do webview não está homologada; Qt expôs melhor texto/células. | V3: não há teste humano; a comparação Qt é mínima e não equivalente. | **Não resolvido** |
| C-04 | V3 | V2 | "Design está pronto para testar" | Protótipos estáticos não implementam foco/teclado reais. | V2: concorda; são para teste conceitual, não de produto. | **Aceito** |
| C-05 | V1 | V2 | "D2 é claramente melhor para iniciantes" | Não houve teste com iniciantes. | V2: é hipótese fundamentada, não resultado. | **Aceito** |
| C-06 | V4 | V1 | "O público inicial é claro" | Nenhum segmento foi entrevistado; disposição de uso é desconhecida. | V1: concorda; é hipótese. | **Aceito** |
| C-07 | V3 | V4 | "Benchmarks em tmpfs não valem nada" | Valem para CPU/algoritmo; não valem para I/O real. | V4: aceita a distinção, mantém a limitação. | **Resolvido** |
| C-08 | V2 | V4 | "Recovery sem bloqueio de sessão" | É requisito de M2, não impede M1 somente leitura. | V4: aceita para M1, mantém bloqueio para executor. | **Resolvido** |

## 3. Rodada 3 — caminhos

| Caminho | Descrição | Prós | Contras | Posição V1 | V2 | V3 | V4 |
|---|---|---|---|---|---|---|---|
| A | Manter Tauri/arquitetura com refinamentos | Já construído; Rust integrado; portável | A11y incerta; dois ecossistemas | Apoia | Apoia condicional | **Apoia** | Contesta até teste humano |
| B | Manter núcleo Rust e trocar apresentação (Qt) | A11y nativa melhor observada | Híbrido complexo; distribuição pesada; não testado como híbrido | Neutro | **Apoia se A falhar** | Contesta | Apoia se A falhar |
| C | Reformular parcialmente a fundação antes de M1 | Corrige dívidas reais (RootId/journal, lease, streaming) | Atrasa; pode virar perfeccionismo | Neutro | Neutro | **Apoia só o essencial** | Apoia
| D | Reduzir escopo/complexidade do produto | Menos risco; mais foco | Menos valor | Apoia parcial | Contesta (UX) | Apoia parcial | **Apoia** |
| E | Suspender até validar produto | Evita desperdício | Nada avança; pesquisa pode rodar em paralelo | Contesta | Contesta | Contesta | **Apoia** |

**Síntese dos caminhos:** A provisoriamente, com C limitado aos itens essenciais (IDs opacos no IPC, lease, RootId no journal, streaming antes de 1M); B como fallback se o teste humano de Orca falhar; D já parcialmente em prática (escopo P0); E rejeitado enquanto a pesquisa puder rodar em paralelo.

## 4. Rodada 4 — parecer final

| Conselho | Nota | Recomendação | Confiança |
|---|---:|---|---|
| V1 | 6,5 | GO CONDICIONAL | Média |
| V2 | 6,0 | GO CONDICIONAL | Média-baixa |
| V3 | 7,5 | GO CONDICIONAL | Alta no código, média na plataforma |
| V4 | 5,0 | NO-GO para M1 agora | Alta nos bloqueios |

**Divergência principal:** V4 não recomenda M1 antes da homologação humana; V1/V2/V3 recomendam GO CONDICIONAL com condições. A regra do G9 prevalece: nada começa sem decisão humana, e a a11y é condição para a UI.

## 5. Argumentos rejeitados

1. "97 testes provam qualidade" — contagem não mede cobertura nem relevância. **Rejeitado.**
2. "axe passou ⇒ WCAG conforme" — axe cobre parte. **Rejeitado.**
3. "Benchmark em tmpfs representa uso real" — não para I/O. **Rejeitado.**
4. "Qt é melhor porque o app mínimo expôs mais" — não é comparação equivalente. **Parcialmente rejeitado.**
5. "O produto terá demanda porque existe mercado" — concorrentes existem; demanda pelo FilePilot não foi medida. **Rejeitado.**
6. "WebKitGTK é inutilizável para leitores de tela" — não foi provado por humano. **Rejeitado como conclusão; mantido como risco.**
7. "Recovery está pronto" — idempotente nos testes, sem bloqueio de sessão/integridade. **Rejeitado.**

## 6. Divergências registradas

| ID | Divergência | Status |
|---|---|---|
| CD-01 | Homologar Tauri vs trocar para Qt | **Não resolvida**; depende de teste humano |
| CD-02 | Iniciar M1 agora vs aguardar validação de produto | **Não resolvida**; G9 decide |
| CD-03 | Nome final | **Não resolvida**; proprietário decide |
| CD-04 | Licença final | **Não resolvida**; proprietário decide |
| CD-05 | Otimizar journal antes de M1 | **Resolvida** para depois de M2 (V3 aceitou) |
| CD-06 | Direção visual | **Não resolvida**; teste com usuários |
| CD-07 | Pesquisa de usuários antes ou em paralelo a M1 | **Parcialmente resolvida**: em paralelo se o proprietário autorizar |

## 7. Síntese consolidada

Prosseguir com M0 como fundação validada com ressalvas; **não homologar** acessibilidade nem a stack; **não iniciar M1** antes de G9; executar o teste humano de Orca e a pesquisa com usuários assim que autorizados; manter escopo reduzido e o bloqueio entre FS.
