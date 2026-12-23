# FP-GOV-002B

Remediação direcionada da fundação e consolidação experimental de experiência (D4), após os achados da FP-GOV-002A.

- **Classificação:** REMEDIAÇÃO DIRECIONADA CONCLUÍDA COM RESSALVAS
- **M1:** bloqueado · **Executor de produção:** bloqueado · **G9:** humano
- **Restrições respeitadas:** sem Git, sem ZIP, sem publicação, sem sudo, sem automação, sem entre-FS, sem arquivos pessoais.

## Documentos

| Arquivo | Conteúdo |
|---|---|
| `00-EXECUTIVE-SUMMARY.md` | Resumo e números |
| `01-FINDINGS-MATRIX.md` | F-01–F-11 agrupados A–E, exposição real, antes/depois |
| `02-REMEDIATION.md` | Cada correção: reprodução, correção, teste, evidência, limitação |
| `03-TOCTOU.md` | Análise completa da janela residual e contenção |
| `04-JOURNAL-WAL-AND-BENCHMARKS.md` | WAL, checkpoint, 100k, alternativas, benchmarks com critério |
| `05-D4-UNIFIED-WORKSPACE.md` | Sistema D4, 18 estados, comparação D1–D4, preview |
| `06-COUNCILS-V1-V4.md` | Pareceres focalizados e contestação |
| `07-C1-C6-AND-HUMAN-PROCEDURES.md` | Naming, condições e roteiros humanos |
| `08-GATES-AND-FINAL-REPORT.md` | Gates B0–B9 e encerramento |

## Evidência

- `evidence/lab/` + `evidence/logs/` — laboratório e logs após correção (os logs “antes” estão preservados em `fp-gov-002a/evidence/logs/`).
- `evidence/preview/` — D4 (18 estados) e índice comparativo D1–D4.
- `evidence/screenshots/` — 18 PNGs de D4.
- `evidence/axe-d4-results.json` — axe por estado.
- `evidence/scripts/` — gerador de D4 e captura axe/screenshots.
- `evidence/manifest-fp-gov-002b.sha256` — hashes desta operação (exclui a si mesmo).

## Preview

```bash
python3 -m http.server 4174 --bind 127.0.0.1 --directory docs/governance
# http://127.0.0.1:4174/fp-gov-002b/evidence/preview/index.html
```
