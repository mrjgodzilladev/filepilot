# 13 — Relatório mestre (FP-GOV-003B)

- **Operação:** FP-GOV-003B — Final Publication Gate, Read-Only Product
  Consolidation & Maximum Validated Progress
- **Projeto:** FilePilot (codinome interno) · **Proprietário:** MRJGodzilla
- **Data:** 2026-12-23
- **Raiz:** `~/Documentos/Github/filepilot`
- **Remoto candidato:** `mrjgodzilladev/filepilot` (livre; **não criado**)

## 1. Classificação final

> **PUBLICAÇÃO PRÉ-ALFA PREPARADA COM RESSALVAS · NÚCLEO SOMENTE LEITURA
> CONSOLIDADO · INTEGRAÇÃO DESKTOP REAL VALIDADA EM LINUX · EXECUTOR DE
> PRODUÇÃO BLOQUEADO · M1 FORMAL NO-GO · NADA PUBLICADO.**

## 2. Baseline inicial e final

| Métrica | Inicial | Final |
|---|---:|---:|
| Commits | 5 | 5 + incrementais da 003B |
| Arquivos rastreados | 358 | contagem do encerramento |
| Rust | 176 | **192** |
| Python | 35 | **35** |
| Playwright | 13 | **14** |
| Cobertura Rust (linhas) | 82,12% | **78,28%** (árvore maior; não comparável) |
| Cobertura frontend | não medida | **93,91%** de bytes JS |
| Dataset físico máximo | não medido | **100.000** (btrfs) |
| Dataset tmpfs máximo | 200.000 | 200.000 (preservado) |
| Erros IPC | `String` | **`IpcError` tipado** |
| Capabilities Tauri | `core:default` | **`[]`** |
| Case folding | heurístico | **tabela Unicode 16 (297 dobras)** |
| Executor | bloqueado | **bloqueado** |
| Remoto | nenhum | **nenhum** |

## 3. Funcionalidades implementadas

- Case folding Unicode com tabela gerada e testes.
- Erros IPC tipados (9 códigos) e UI que os exibe.
- Capabilities reduzidas a zero, validadas pelo E2E real.
- Testes assíncronos adicionais (limite, isolamento, repetição, poda, erros
  parciais, mutação durante leitura).
- Benchmark em armazenamento físico (1k–100k) e leitor dedicado.
- Cobertura de frontend por CDP.
- Varredura de segredos reutilizável.
- `THIRD_PARTY_NOTICES.md`, ícone original, README em inglês, FP-EXEC-001.

## 4. Testes executados

`cargo test --workspace`: **192 passed / 0 failed**. Python: **35 PASS / 0 FAIL**.
Playwright: **14 passed**. Clippy, fmt, `tsc`, audits e segredos: limpos.
E2E real de 10 passos: concluído.

## 5. Cobertura Rust e frontend

- **Rust:** 78,28% de linhas (4.984/6.367), 76,39% de funções. Denominador maior
  que o da 003A (binários de bench + tabela de folding): não comparar com 82,12%.
- **Frontend:** 93,91% de bytes JS executados (176.556/188.006), via CDP do
  Chromium, IPC mockado, sem source maps. Não é cobertura de linhas.

## 6. Integração desktop real

Executada em Tauri/WebKitGTK real, via `tauri-driver` + `WebKitWebDriver`, com
`permissions: []`: raiz, scan assíncrono, progresso, pesquisa, inventário,
duplicatas, prévia, cancelamento (`cancelled: true` → estado `cancelled`),
erro tipado real (`OPERATION_NOT_FOUND` como objeto) e encerramento
(`app encerrado: True`). Log em `evidence/logs/tauri-e2e-003b.log`.

## 7. Benchmarks físicos e tmpfs

Físico (btrfs): 100k → scan 167,1 ms, hash 1.065,9 ms, RSS 17,4 MB. tmpfs
(003A): 200k → scan 294,2 ms, RSS 374,8 MB. Cache **não** foi limpo; “1ª
execução” não é cache frio. Sem extrapolação para SSD/HDD não testados.

## 8. Auditoria IPC

Capabilities `[]`; nenhum plugin de FS/shell/diálogo/HTTP; erros tipados sem
caminho absoluto; nenhum comando de escrita; limites do backend explícitos.
Riscos remanescentes: comandos síncronos, sem timeout, sem `join`, WebView
externa. Veredito: **PASS para leitura**.

## 9. Estado C1–C6

C1 parcial · C2 pendente · C3 pendente · C4 pendente · C5 não atendida · C6
pendente. Nenhum critério foi reinterpretado. **M1 formal NO-GO.**

## 10. Estado do executor

**BLOQUEADO.** Nenhum comando de escrita, nenhuma variante de `OperationKind`,
`Delete` ausente, harness separado do IPC. Reabertura exige FP-EXEC-001.

## 11. Estado FP-EXEC-001

**Charter criada, pesquisa não iniciada.** Bloqueios E-1..E-8 documentados. O
roadmap somente leitura é independente.

## 12. Backup privado durável

Cópia verificada por SHA-256 em armazenamento físico, permissões `0700/0600`,
fora do repositório público; original em `/tmp/opencode` mantido; nenhum
serviço externo. Caminho privado não é publicado.

## 13. Licenciamento e atribuições

Apache-2.0 declarada (C3 pendente); SBOM 497 componentes; 0 sem licença; 0
copyleft forte; 21 sinalizados (MPL-2.0 e opção LGPL do `r-efi`, escolhida
MIT/Apache); `THIRD_PARTY_NOTICES.md` gerado. Textos por pacote ainda não
coletados (necessário só para binário).

## 14. Decisão sobre o ícone

Ícone anterior sem origem comprovável foi preservado privadamente (SHA-256
registrado) e substituído por SVG+PNG originais do projeto (Apache-2.0), sem
redesign de UI.

## 15. Auditoria de exposição

Nenhum segredo. Um log rastreado com caminho local foi removido do índice
(preservado em disco, cópia sanitizada rastreada), mas permanece nos commits
`619b0d0`/`bfd9953`. E-mail pessoal em todos os 5 commits de abertura. Hostname
em um results.json selado (cópia sanitizada preparada). 6 bytecodes não
rastreados. 100 PNG + 2 ZIP fora do candidato. **Snapshot sanitizado recomendado
para o repositório público.**

## 16. Commits e SHAs

Abertura: `7ac5ccd`, `4063e69`, `1d0cd08`, `619b0d0`, `bfd9953` (preservados).
A 003B adiciona commits incrementais de código, ferramentas, evidências e
documentação; os SHAs finais aparecem no encerramento e em `git log`. Nenhum
histórico foi reescrito.

## 17. Estado remoto e CI

Nenhum remoto criado ou configurado; nenhum push; visibilidade inalterada.
Workflow de CI ampliado (segredos, Python, SBOM, cobertura JS) e reproduzido
localmente; **nunca executado no remoto**.

## 18. Percentual integral e ponderado

Matriz 003B: **33 requisitos** → A = 25, A/P = 8, P = 0.

```
Integral   = 25 / 33 = 75,76%
Ponderado  = (25 + 8×0,5) / 33 = 29 / 33 = 87,88%
```

Critério: A = 1; A/P = 0,5; P = 0,5; B = 0. **Não comparar** com os 66,67% /
83,33% da 003A: denominadores e escopos diferentes. O executor segue **0%**.

## 19. Pareceres V1–V4

Simulados em `12-COUNCILS-V1-V4`: V1 GO CONDICIONAL; V2 GO CONDICIONAL; V3 GO
para leitura/NO-GO escrita; V4 GO COM RESSALVAS para leitura/NO-GO escrita.
Publicação condicional; nenhum conselho propôs habilitar o executor.

## 20. Gate final de publicação

- **A. Exposição:** CONDICIONAL (snapshot sanitizado).
- **B. Licenciamento:** CONDICIONAL (C3, textos por pacote).
- **C. Leitura:** GO COM RESSALVAS.
- **D. CI:** NÃO VERIFICADO REMOTAMENTE.
- **E. M1:** NO-GO.
- **F. Executor:** NO-GO.

A não depende de E/F. Publicação pré-alpha é possível se o proprietário aceitar
A e B; não é automática.

## 21. Comandos de publicação

Ver `11-GIT-AND-PUBLICATION` §6. Resumo: `git init` no snapshot sanitizado →
commit com identidade escolhida pelo proprietário → `gh repo create … --private
--source=. --remote=origin --push` → CI verde → `gh repo edit … --visibility
public` **somente com autorização**. Nenhum foi executado.

## 22. Decisões que exigem autorização humana

1. Aceitar o snapshot sanitizado ou o histórico atual.
2. Identidade pública dos commits (e-mail real × noreply).
3. C2: nome público (ou codinome autorizado).
4. C3: licença.
5. C4: escopo P0.
6. C5: pesquisa com usuários.
7. C6/G9.
8. Revisar/aceitar/excluir os 100 PNG e 2 ZIP.
9. Autorizar a criação do remoto privado e o push.
10. Autorizar a mudança de visibilidade.
11. Definir meta de cobertura.
12. Iniciar (ou não) FP-EXEC-001.
