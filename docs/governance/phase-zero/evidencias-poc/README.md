# Evidências do PoC (G4)

Este diretório contém o PoC descartável da fase zero **arquivado como evidência**. Não é código de produto, não é a arquitetura definitiva e não deve ser reutilizado na implementação.

## Resultado canônico (2026-12-22)

- **35 cenários / 224 verificações / 35 PASS / 0 FAIL**
- Ambiente: CachyOS Linux, kernel 7.3.7-2, Python 3.14.10, SQLite 3.54.1, x86_64.
- Dois mounts distintos foram usados para testar `EXDEV` de verdade: `/tmp` (tmpfs, `st_dev=57`) e `/dev/shm` (tmpfs, `st_dev=28`).
- Escala: 10.000 arquivos em 4,45 s (plano 1,62 s + execução 2,35 s), RSS 57,2 MB.

## Arquivos

| Arquivo | Conteúdo |
|---|---|
| `fp_fs.py` | Resolução ancorada (`openat2`/fallback), identidade, `renameat2(NOREPLACE)`. |
| `fp_journal.py` | Journal SQLite WAL/FULL, claim transacional, eventos. |
| `fp_engine.py` | Planner, executor, recovery, undo, mini rule engine. |
| `fp_harness.py` | Workspaces isolados, manifesto de conteúdo, registro de cenários. |
| `fp_scenarios_core.py` | S01–S14. |
| `fp_scenarios_ext.py` | X01–X21. |
| `fp_run.py` | CLI (`run` / `worker`). |
| `results.json` | Resultado completo por cenário e verificação. |
| `run.log` | Saída da execução canônica. |

## Reprodução

```bash
mkdir -p /tmp/opencode/repro
cp -r docs/governance/phase-zero/evidencias-poc/* /tmp/opencode/repro/
cd /tmp/opencode/repro
python3 fp_run.py run
```

Requisitos: Linux x86_64, Python 3.14+ (somente stdlib), `openat2` e `renameat2` (há fallbacks), `/dev/shm` gravável. Duração ~7 s. A reprodução foi executada a partir deste arquivo em 2026-12-22 e retornou 35 PASS / 0 FAIL.

## Limitações

Ver `../12-relatorio-poc.md` §10. Em resumo: crash de processo ≠ queda de energia; ENOSPC e desconexão de volume foram injetados/simulados; não cobre UI, Windows/macOS, USB real, NFS/SMB, > PATH_MAX nem 100k+ arquivos.
