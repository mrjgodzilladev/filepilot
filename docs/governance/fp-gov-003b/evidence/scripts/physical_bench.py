#!/usr/bin/env python3
"""Benchmark em armazenamento FÍSICO com fixtures descartáveis sob target/.

Orçamento fixado antes de criar qualquer arquivo:
- disco: <= 1 GiB no total (fixtures apagadas a cada tamanho);
- duração: <= 15 min;
- memória: <= 2 GiB (medida pelo próprio binário);
- dados: apenas sintéticos; nenhum arquivo pessoal.

Guarda: a raiz precisa estar sob <repo>/target/fp-bench-physical.
"""
from __future__ import annotations

import json
import shutil
import subprocess
import sys
import time
from pathlib import Path

REPO = Path(__file__).resolve().parents[5]
BASE = (REPO / "target" / "fp-bench-physical").resolve()
BINARY = REPO / "target/release/fp-bench-read"
OUT = REPO / "docs/governance/fp-gov-003b/evidence/bench-physical.json"
SIZES = [(1_000, 5), (10_000, 5), (50_000, 3), (100_000, 1)]
PAYLOAD_SIZES = [0, 32, 256, 1024, 8192]  # média ~1,9 KiB/arquivo


def guard() -> None:
    if not str(BASE).startswith(str((REPO / "target").resolve()) + "/"):
        raise SystemExit("recusado: fora de target/")
    if not BINARY.exists():
        raise SystemExit(f"binário ausente: {BINARY} (cargo build --release --bin fp-bench-read)")


def make_fixture(directory: Path, count: int) -> None:
    directory.mkdir(parents=True, exist_ok=True)
    for i in range(count):
        sub = directory / f"d{i % 100:03}"
        sub.mkdir(exist_ok=True)
        size = PAYLOAD_SIZES[i % len(PAYLOAD_SIZES)]
        data = (f"fp-{i:07}-".encode() * (size // 8 + 2))[:size]
        (sub / f"f{i:06}.bin").write_bytes(data)


def fs_info() -> dict:
    stat = BASE.parent.stat()
    probe = subprocess.run(
        ["stat", "-f", "-c", "%T", str(BASE.parent)], capture_output=True, text=True
    )
    return {
        "filesystem": probe.stdout.strip(),
        "device": stat.st_dev,
        "path_role": "diretório de fixtures descartáveis dentro do projeto",
    }


def main() -> int:
    guard()
    BASE.mkdir(parents=True, exist_ok=True)
    runs = []
    started = time.time()
    try:
        for count, reps in SIZES:
            directory = BASE / f"n{count}"
            shutil.rmtree(directory, ignore_errors=True)
            make_fixture(directory, count)
            disk_mb = sum(p.stat().st_size for p in directory.rglob("*") if p.is_file()) / 1_048_576
            out_json = BASE / f"n{count}.json"
            subprocess.run(
                [
                    str(BINARY),
                    "--dir", str(directory),
                    "--reps", str(reps),
                    "--label", f"physical-{count}",
                    "--out", str(out_json),
                ],
                check=True,
                capture_output=True,
                text=True,
            )
            row = json.loads(out_json.read_text())
            row["fixture_apparent_mb"] = round(disk_mb, 2)
            runs.append(row)
            print(
                f"{count:>7} arquivos: scan 1ª {row['scan_ms']['first']:.1f} ms / "
                f"quente {row['scan_ms']['warm_median']:.1f} ms · "
                f"pesquisa {row['search_ms']:.1f} · inventário {row['inventory_ms']:.1f} · "
                f"hash {row['hash_ms']:.1f} · cancel {row['cancel_ms']['median']:.2f} ms · "
                f"RSS {row['rss_mb']:.1f} MB"
            )
            shutil.rmtree(directory, ignore_errors=True)
    finally:
        shutil.rmtree(BASE, ignore_errors=True)
    OUT.parent.mkdir(parents=True, exist_ok=True)
    OUT.write_text(
        json.dumps(
            {
                "note": "armazenamento físico local; cache NÃO foi limpo (proibido)",
                "filesystem": fs_info(),
                "budget": {"disk_gib": 1, "minutes": 15, "rss_gib": 2},
                "payload_sizes_bytes": PAYLOAD_SIZES,
                "duration_s": round(time.time() - started, 1),
                "runs": runs,
            },
            indent=2,
        )
        + "\n"
    )
    print(f"JSON: {OUT}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
