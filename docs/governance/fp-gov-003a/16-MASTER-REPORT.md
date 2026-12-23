# 16 — Relatório mestre (FP-GOV-003A)

- **Operação:** FP-GOV-003A — Maximum Validated Progress Extraction, Desktop
  Integration & GitHub Foundation
- **Projeto:** FilePilot (codinome interno) · **Proprietário:** MRJGodzilla
- **Data:** 2026-12-23
- **Raiz:** `~/Documentos/Github/filepilot`
- **Remoto candidato:** `mrjgodzilladev/filepilot` (livre na conta; **não criado**)

## 1. Classificação final

> **FABRICAÇÃO SOMENTE LEITURA AMPLIADA E VERIFICADA COM RESSALVAS · INTEGRAÇÃO
> DESKTOP REAL VALIDADA EM LINUX · PUBLICAÇÃO PREPARADA, NÃO EXECUTADA ·
> EXECUTOR DE PRODUÇÃO BLOQUEADO.**

## 2. Baseline inicial e final

| Métrica | Inicial | Final |
|---|---:|---:|
| Testes Rust | 172 | **176** |
| Cenários Python | 35 | **35** |
| Testes Playwright | 10 | **13** |
| Cobertura Rust de linhas | não medida | **82,12%** |
| Maior dataset medido | 100.000 | **200.000** |
| Execução Tauri real | não demonstrada | **fluxo completo via WebDriver** |
| SBOM | ausente | **CycloneDX 1.5 (497 componentes)** |
| Git local | inexistente | **2 commits em `main`** |
| Remoto/publicação | nenhum | **nenhum** |
| Executor de produção | bloqueado | **bloqueado** |
| M1 formal | bloqueado | **bloqueado (C1–C6)** |

## 3. Funcionalidades implementadas

- IPC assíncrono de varredura: `start_scan`, `scan_status`, `cancel_scan`, com
  progresso, cancelamento cooperativo isolado por operação, limite de duas
  varreduras simultâneas, poda de operações e painel na UI com botão de
  cancelamento.
- Chave de pesquisa Unicode em NFC sem tocar no caminho efetivo.
- Benchmark de formas de árvore (larga, profunda, duplicatas reais, hardlinks,
  mista, permissões restritas) com latência de cancelamento.
- Testes de IPC mockado no frontend.
- SBOM, inventário de licenças, cobertura, auditoria de exposição, cópias
  sanitizadas.
- Repositório Git local com política de exclusão de arquivos privados.

## 4. Funcionalidades verificadas

- **Sim, com evidência:** scan assíncrono, progresso, cancelamento (semântica e
  scanner), pesquisa, inventário, duplicatas sem exclusão, prévia de plano,
  isolamento de raiz, limites, não-UTF8, hardlinks, NFC/NFD, colisões de caixa.
- **Sim, em Linux real:** todo o fluxo acima no app Tauri/WebKitGTK via
  `tauri-driver`/`WebKitWebDriver` (transcrição em `evidence/`).
- **Parcial:** cancelamento na corrida de fronteira; a11y (automação, sem
  humano); exposição (texto sanitizado, binários em revisão).
- **Não verificado:** Windows/macOS, disco/rede reais, falha de energia,
  leitor de tela humano, cobertura do frontend.

## 5. Testes executados

`cargo test --workspace`: **176 passed / 0 failed**. PoC Python: **35 PASS / 0
FAIL**. Playwright: **13 passed**. `cargo clippy -D warnings`: limpo.
`cargo fmt --check`: limpo. `cargo audit`: **0** vulnerabilidades conhecidas.
`npm audit`: **0**. `tsc --noEmit`: limpo. E2E real: 1 fluxo completo.

## 6. Cobertura medida

**82,12% de linhas** (4.762/5.799), 80,41% de funções, 80,31% de regiões, via
`llvm-cov` 23.1.5 (mesma LLVM do rustc). Destaques: duplicatas 100%, relatório
97,6%, planner 93,5%, query 92,9%, journal 92,8%, workspace IPC 89,2%, scanner
89,9%. Branch coverage não existe para Rust nesta ferramenta; o frontend não
foi medido. Código de `#[cfg(test)]` infla o número.

## 7. Benchmarks reais

Fixtures sintéticas em tmpfs, Ryzen 7 5700G/16 threads, 30 GiB:

| Arquivos | Scan | Pesquisa | Inventário | Dup. conf. | Plano | RSS |
|---:|---:|---:|---:|---:|---:|---:|
| 50.000 | 76,0 ms | 16,4 ms | 3,9 ms | 55,0 ms | 140,6 ms | 97,5 MB |
| 200.000 | 294,2 ms | 65,2 ms | 15,8 ms | 303,2 ms | 608,1 ms | **374,8 MB** |

Formas de 10k: cancelamento mediano **0,1–0,4 ms**; permissões restritas
produziram 100 erros sem interromper o scan; árvore profunda (200 níveis) custou
2× o scan raso. tmpfs não representa SSD/HDD; sem extrapolação acima de 200k.

## 8. Comparação com FP-GOV-003

| Item | FP-GOV-003 | FP-GOV-003A |
|---|---|---|
| Testes Rust | 172 | 176 (+4) |
| Playwright | 10 | 13 (+3 mockados) |
| Cobertura | não medida | 82,12% |
| 200k | projetado ~380 MB | **374,8 MB medido** |
| RSS 100k | 190 MB | preservado (não repetido) |
| App real | não executado | **executado via WebDriver** |
| Git | inexistente | 2 commits locais |
| SBOM | ausente | 497 componentes |
| Sanitização | apenas auditoria | 22 cópias sanitizadas |
| Exposição de caminhos | aberta | classificada; decisão humana pendente |

A projeção de memória da 003 foi confirmada; nenhuma capacidade destrutiva mudou.

## 9. Bloqueios resolvidos

- Integração desktop real não demonstrada → **demonstrada em Linux**.
- Cobertura não medida → **medida**.
- Teto de 200k não medido → **medido**.
- Ausência de SBOM/inventário de licenças → **produzidos**.
- Testes de UI sem IPC mockado → **adicionados**.
- IPC síncrono sem progresso/cancelamento → **assíncrono implementado**.
- Ausência de Git → **repositório local inicializado**.

## 10. Bloqueios restantes

- TOCTOU residual; claims sem lease; WAL sem archive/prune.
- Case folding incompleto.
- Teste humano com Orca/AT-SPI.
- C2 (nome), C3 (licença), C4 (P0), C5 (pesquisa), C6 (G9).
- Revisão de 100 PNG e regeneração de 2 ZIP.
- CI remota nunca executada.
- Cobertura do frontend; origem do ícone; conflito do nome npm.
- Testes em outras plataformas e em falha real de energia.

## 11. Estado do executor

**BLOQUEADO.** Nenhum comando de escrita foi adicionado; `Delete` não existe;
nenhuma variante nova de `OperationKind`. O harness experimental continua
separado do produto. Reabertura exige P0-1..P0-3 + teste de energia +
aprovação de governança.

## 12. Estado C1–C6

C1 **parcial** (automação sim, humano não) · C2 **pendente** · C3 **pendente**
· C4 **pendente** · C5 **não atendida** · C6 **pendente**. M1 formal continua
**NO-GO** (`11-C1-C6-STATE`).

## 13. Arquivos sanitizados

**22 arquivos de texto** copiados para `sanitized/` com `<REPO>`/`/home/<usuario>`;
originais preservados fora do Git. **102 binários** (100 PNG + 2 ZIP) em
REVIEW REQUIRED; **6 bytecodes** em PRIVATE ONLY. Nenhuma informação privada é
reproduzida nos relatórios.

## 14. Licenças e SBOM

Projeto **Apache-2.0** declarado, com `LICENSE` canônico e `NOTICE`. SBOM
CycloneDX 1.5 com **497 componentes** (394 Cargo + 103 npm). Nenhum componente
sem licença; nenhum copyleft forte; **21** para revisão (MPL-2.0, 14 deles dev
npm; `r-efi` com opção LGPL). Análise por metadados, **não** parecer jurídico.
C3 continua pendente.

## 15. Estado Git local

`main`, 2 commits, 343 arquivos rastreados, árvore limpa, sem remoto. Nenhum
arquivo não público rastreado; nenhum binário; identidade real do proprietário
(sem identidade fictícia). Baseline recuperável privada antes do `init`.

## 16. Commits e SHAs

| SHA | Mensagem |
|---|---|
| `7ac5ccd` | `chore: import FilePilot read-only workspace and evidence` |
| `4063e69` | `docs(governance): add FP-GOV-003A evidence, SBOM and publication plan` |

Documentos remanescentes desta operação são adicionados em commit posterior de
evidência. Nenhuma data de autoria foi alterada.

## 17. Estado remoto

Nenhum remoto configurado ou criado. `mrjgodzilladev/filepilot` não existe. Nenhum
push. Visibilidade inalterada. Criação/publicação dependem de aprovação final.

## 18. Prontidão de publicação

**BLOQUEADA**, com preparação técnica avançada. Faltam decisões humanas:
aprovação de exposição, C2/C3, tratamento dos PNG/ZIP, CI remota, atribuições e
origem do ícone (`13-PUBLICATION-PLAN` §5). Nada será publicado antes disso.

## 19. Percentual integral e ponderado

Matriz 003A: **54 requisitos** → A=36, A/P=17, P=1.

- **Integral (só A):** 36/54 = **66,67%**.
- **Ponderado (A=1, A/P=0,5, P=0,5):** 45/54 = **83,33%**.

Comparação: a matriz da 003 tinha 39 linhas (integral 74,4%, ponderado 84,6%).
As matrizes têm escopos diferentes; o número não é maturidade do produto. O
executor permanece **0% habilitado** e M1 segue bloqueado.

## 20. Próxima operação recomendada

**FP-GOV-004 — Exposure Decision & M1 Read-Only Completion** (proposta):

1. decisão do proprietário sobre caminhos, PNG/ZIP, C2 e C3;
2. teste humano Orca + AT-SPI;
3. case folding completo, erros IPC tipados, redução de `core:default`;
4. cobertura do frontend e meta mínima;
5. CI remota verde em repositório privado;
6. só então discutir visibilidade pública e releases.

O executor deve ter sua própria linha de pesquisa (**FP-EXEC-001**), separada
da publicação, com TOCTOU, lease/fencing, WAL e teste de energia.
