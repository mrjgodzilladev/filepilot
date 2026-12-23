# FP-GOV-002A

Reauditoria independente, validação adversarial e prontidão para decisão da operação FP-GOV-002 do FilePilot.

- **Classificação:** REAUDITORIA CONCLUÍDA COM RESSALVAS
- **M1:** bloqueado · **G9:** humano · **Publicação:** bloqueada
- **Natureza:** nenhuma implementação de M1; nenhum ZIP; nenhum commit.

## Documentos

| Arquivo | Conteúdo |
|---|---|
| `00-EXECUTIVE-SUMMARY.md` | Resumo executivo |
| `01-BASELINE-AND-METHOD.md` | Baseline verificada, ambiente, método |
| `02-AUD-REASSESSMENT.md` | AUD-01–05 com demonstração de reversão |
| `03-ADVERSARIAL-EXPERIMENTS.md` | Experimento L1–L10, revisão de `unsafe`, classificação de riscos |
| `04-JOURNAL-AND-PERFORMANCE.md` | Journal 100k, WAL, benchmarks normalizados, alternativas A–E |
| `05-STACK-AND-ACCESSIBILITY.md` | Stack contestada e seis respostas explícitas |
| `06-PRODUCT-AND-NAMING.md` | Concorrência, pilares, personas hipotéticas, naming |
| `07-VISUAL-COMPARISON.md` | 54 estados por DOM, amostragem visual, fluxos, preview |
| `08-STRATEGY-AND-COUNCILS.md` | Caminhos A–F, cenários, V1–V4, contestação |
| `09-C1-C6-AND-M1-READINESS.md` | Matriz C1–C6 e decomposição de M1 |
| `10-GATES-AND-RISKS.md` | Gates R0–R9 e riscos |
| `11-FINAL-REPORT.md` | Relatório final autossuficiente |

## Evidência

- `evidence/lab/` — código do laboratório (Rust) usado nos experimentos.
- `evidence/logs/` — saídas brutas de L1–L10, benchmark 10k/100k e estrutura DOM dos 54 estados.
- `evidence/manifest-fp-gov-002a.sha256` — hashes dos arquivos desta operação (exclui a si mesmo).

## Reprodução

```bash
# laboratório
cd /tmp/opencode/fp-gov-002a-lab   # ou reconstrua a partir de evidence/lab/
CARGO_NET_OFFLINE=true cargo build --release
./target/release/fpgov2a-lab l5-toctou-swap

# previews visuais
python3 -m http.server 4174 --bind 127.0.0.1 \
  --directory docs/governance/fp-gov-002/evidence/prototypes/preview
# http://127.0.0.1:4174/index.html
```

Preservados: FP-GOV-002, FP-GOV-001 e Phase Zero, todos inalterados.
