# 11 — Estado C1–C6

- **Data:** 2026-12-23
- **Fonte das condições:** `fp-gov-002a/09-C1-C6-AND-M1-READINESS.md`, literal da
  recomendação 002 §2. Nenhuma condição foi reescrita.
- **M1:** continua **bloqueado** enquanto qualquer condição não estiver atendida.

| ID | Condição | Estado 003A | O que mudou | O que falta |
|---|---|---|---|---|
| **C1** | Teste humano com Orca aprovado (ou stack trocada) | **PARCIAL** | Nenhum teste humano; a automação Playwright/axe continua passando | Pessoa + participante + sessão Orca/AT-SPI |
| **C2** | Nome público decidido ou codinome autorizado | **PENDENTE** | Consulta: repositório GitHub livre na conta, porém o nome "FilePilot" é concorrido no GitHub e o pacote npm `filepilot` já existe (1.0.5); sem avaliação jurídica | Decisão do proprietário / busca de marca |
| **C3** | Licença confirmada | **PENDENTE** | Inventário de licenças e SBOM produzidos; Apache-2.0 coerente e sem copyleft forte | Confirmação do proprietário (não substituir unilateralmente) |
| **C4** | Escopo P0 aprovado | **PENDENTE** | Escopo de leitura consolidado e documentado | Aprovação humana |
| **C5** | Pesquisa com usuários autorizada/adiada | **NÃO ATENDIDA** | Sem participantes | Autorização, adiamento justificado ou cancelamento |
| **C6** | G9 assinado | **PENDENTE** | Depende de C1–C5 | Termo assinado |

## Evidências úteis

- **C1:** 13 testes Playwright + axe 0; execução real WebDriver no app Tauri;
  nada disso é avaliação humana.
- **C2:** `gh repo view mrjgodzilladev/filepilot` → repositório inexistente
  hoje. Nenhuma criação foi feita.
- **C3:** `04-LICENSE-INVENTORY` e `05-SBOM`: 497 componentes, 0 sem licença,
  0 copyleft forte, 21 para revisão (MPL-2.0 / LGPL opcional).
- **C4:** escopo read-only descrito em `README`, `05-OPERATIONS-MATRIX` da 003 e
  `ROADMAP`.
- **C5:** nenhuma pesquisa executada nesta operação.
- **C6:** nenhum termo assinado.

## Consequência

A recomendação continua **NO-GO para M1 formal**. O trabalho somente leitura
avançou, mas nenhuma condição humana foi falsamente marcada como atendida.
