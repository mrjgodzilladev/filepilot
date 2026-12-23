# 11 — Relatório final FP-GOV-002A

- **Projeto:** FilePilot (codinome interno)
- **Proprietário:** MRJGodzilla
- **Data:** 2026-12-22
- **Classificação:** **REAUDITORIA CONCLUÍDA COM RESSALVAS**
- **M1:** **BLOQUEADO** · **G9:** humano · **Publicação:** bloqueada

**Legenda:** EXECUTADO = rodou nesta máquina · VERIFICADO = conferido com evidência · SIMULADO = cenário analítico, não real · HIPÓTESE = não validado · NÃO EXECUTADO = declarado e não feito · PENDENTE DE HOMOLOGAÇÃO HUMANA = só uma pessoa resolve.

## 1. Estado da baseline

- Manifesto FP-GOV-002: **297/297** (VERIFICADO).
- Phase Zero: **37/37** (VERIFICADO).
- Manifesto herdado: **152/158**; 6 divergências = arquivos alterados pela FP-GOV-002, das quais 2 sem atribuição documental (VERIFICADO).
- Pacotes: hashes e integridade conferidos (VERIFICADO).
- Sem Git, sem commits, sem remotos (VERIFICADO).
- Suítes: **97 Rust**, **35 Python**, **10 Playwright**, Clippy e fmt limpos (EXECUTADO).

## 2. AUD-01–05

| Achado | Resultado | Base |
|---|---|---|
| AUD-01 | **Corrigido e verificado** | Teste falha no código revertido (`CollisionNormalized`), passa no atual |
| AUD-02 | **Corrigido e verificado** | Teste de bytes do schema futuro falha revertido |
| AUD-03 | **Corrigido e verificado** | Teste de truncamento falha revertido |
| AUD-04 | **Parcialmente corrigido** | Só inspeção; sem teste discriminante no Linux |
| AUD-05 | **Corrigido e verificado (adição)** | `transition_many` + 2 testes |

Nenhuma regressão identificada.

## 3. Experimentos novos (resumo)

| Exp. | Resultado |
|---|---|
| L1 | `storage_bytes` reporta WAL=0 para banco sem extensão (real 86.552 B) — **F-01** |
| L2 | JSON DTO converte bytes não-UTF8 em U+FFFD silenciosamente — **F-06** |
| L3 | `backup_to` grava em nome lossy quando destino não é UTF-8 — **F-07** |
| L4 | Claim órfão fica preso em `PLANNED` com worker; recovery não libera — **F-08** |
| L5 | TOCTOU determinístico: sem sobrescrita, original preservado, impostor movido, detecção posterior — **F-05** |
| L6 | `ß` × `SS` não detectado como colisão de caixa — **F-09** |
| L7 | 100k journal: 20,829 s, 4.801 ops/s, 80,9 MiB, 848 B/op, integrity ok, recovery 18,1 ms — **F-10** |
| L8 | Scanner sob `RLIMIT_NOFILE=64/128/256`: sem panic, sem erro |
| L9 | Falha de rename deixa `EXECUTING` sem erro; recovery → `RECOVERY_REQUIRED` — **F-03** |
| L10 | WAL 256,6 MiB com leitor aberto vs 3,9 MiB no controle (≈66×); checkpoint “sucede” sem truncar — **F-02/F-04** |

## 4. Desempenho

Benchmarks de 10k/100k reproduzidos dentro de ±6% do histórico, sob carga concorrente de outro projeto. Nenhuma regressão material. O journal continua sendo a maior parcela isolada do custo; memória linear ~1,8 KB/arquivo.

## 5. Stack

- Tauri: viável, produtivo, portátil; **a11y não homologada** (texto estático não exposto no WebKitGTK).
- Qt: melhor a11y observada em estruturas equivalentes, mas app mínimo em Python; integração Rust mais cara.
- GTK4: **NÃO AVALIADO**.
- Matriz sensível ao peso de a11y: Tauri lidera com peso baixo; Qt com peso alto.
- **Recomendação:** manter Tauri provisoriamente, Qt como fallback, decisão após teste humano.
- Core Rust é 100% preservável em uma troca de apresentação (fp-desktop depende só de fp-domain).

## 6. Visual

- D1 Precision Workspace: densa, técnica, única com tabela semântica real.
- D2 Guided Organization: clara e calma, porém sem semântica tabular/listas no conteúdo.
- D3 Visual File Studio: mais autoral, a mais difícil em a11y, "tabela" em tiles.
- Combinação revista: D1 base; D2 onboarding/recovery; D3 histórico/duplicatas.
- **Não homologado.** Preview: `python3 -m http.server 4174 --bind 127.0.0.1 --directory docs/governance/fp-gov-002/evidence/prototypes/preview` → `http://127.0.0.1:4174/index.html`.

## 7. Naming

Ranking desta reauditoria: **1. Sortanchor** (0 colisões, registries livres), **2. Folderledger** (idem, mas longo e burocrático), **3. Quaystone** (.com ativo, pronúncia PT incerta). FilePilot está ocupado (npm, PyPI, 158 repos). Nenhum homologado; sem busca de marca.

## 8. Produto

- Fatos competitivos conferidos: Hazel (macOS, US$ 42), DropIt (Windows, 2018), Advanced Renamer (Win/mac/Linux v4.30).
- Afirmações sem fonte: números de issue, "revert limitado", preços.
- Os quatro pilares são hoje **qualidades técnicas**, não diferenciais percebidos; nenhum foi testado com pessoas.
- Personas sintéticas são hipótese, não pesquisa.
- Hipóteses priorizadas H1–H6 com critérios de validação em `06-PRODUCT-AND-NAMING.md`.

## 9. Conselhos

| Voz | Nota | Parecer |
|---|---:|---|
| V1 estratégia/produto | 6,0 | GO CONDICIONAL |
| V2 design/a11y | 5,5 | GO CONDICIONAL |
| V3 engenharia | 7,5 | GO CONDICIONAL |
| V4 contraponto | 4,5 | NO-GO para M1 agora |

Média 5,9. Divergências mantidas: V3 acredita que o código sustenta M1 leitura; V4 acredita que homologação e produto devem vir antes; V1/V2 condicionam ao teste humano.

## 10. C1–C6

C1 parcialmente atendida; C2, C3, C4 e C6 pendentes de decisão humana; C5 não atendida. **Nenhuma condição plenamente atendida ⇒ M1 bloqueado pela regra herdada.**

## 11. Gates R0–R9

R0 PASS · R1 PASS COM RESSALVAS · R2 PASS COM RESSALVAS · R3 PASS COM RESSALVAS · R4 PARTIAL · R5 PARTIAL · R6 PARTIAL · R7 PASS (SIMULADO) · R8 PASS · R9 PASS.

## 12. Decisões necessárias do proprietário

1. Nome público (Sortanchor / Folderledger / Quaystone) ou autorizar codinome no M1 interno.
2. Licença (Apache-2.0 recomendada; MIT/MPL-2.0 alternativas).
3. Stack: manter Tauri, migrar para Qt, ou adiar até o teste Orca.
4. Aprovar o escopo P0.
5. Autorizar, adiar com justificativa ou cancelar a pesquisa com usuários.
6. Modelo de sustentação.
7. Executar/agendar o teste humano com Orca.
8. Autorizar ou negar G9 e o início de M1.

## 13. Recomendação formal sobre M1

**NO-GO neste momento**, pela regra das condições C1–C6. Torna-se **GO CONDICIONAL** para M1 somente leitura se o proprietário: (a) aprovar o teste humano com Orca e ele passar; (b) decidir nome ou codinome, licença e escopo; (c) autorizar a pesquisa ou registrá-la como adiada com justificativa; (d) assinar G9.

**M1 não foi iniciado.** Nenhum executor de produção foi promovido. Nada foi publicado ou empacotado.
