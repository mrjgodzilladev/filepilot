#!/usr/bin/env python3
"""Gera cópias sanitizadas de arquivos que contêm um caminho/segredo local.

Uso:
    python3 sanitize_exposure.py --needle '/home/usuario' \
        --prefix-needle '/home/usuario/projeto' --out docs/governance/fp-gov-003a/sanitized

Regras:
- nunca altera o original (evidência selada);
- nunca copia binários (detecta NUL);
- imprime apenas caminhos relativos e contagens, nunca o valor privado;
- grava um índice JSON com placeholder, contagem e sha256 do original e da cópia.
"""
from __future__ import annotations

import argparse
import hashlib
import json
from pathlib import Path

SKIP_DIRS = {
    "target",
    "node_modules",
    "dist",
    "test-results",
    "playwright-report",
    ".git",
    "sanitized",
}


def sha256(path: Path) -> str:
    digest = hashlib.sha256()
    with path.open("rb") as handle:
        for chunk in iter(lambda: handle.read(1024 * 1024), b""):
            digest.update(chunk)
    return digest.hexdigest()


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("--needle", required=True)
    parser.add_argument("--prefix-needle", required=True)
    parser.add_argument("--out", required=True)
    parser.add_argument("--classification", required=True)
    parser.add_argument("--repo", default=".")
    args = parser.parse_args()

    repo = Path(args.repo).resolve()
    out_root = (repo / args.out).resolve()
    if not str(out_root).startswith(str(repo)):
        raise SystemExit("saída precisa ficar dentro do repositório")

    index = []
    for path in sorted(repo.rglob("*")):
        if not path.is_file():
            continue
        rel = path.relative_to(repo)
        if any(part in SKIP_DIRS for part in rel.parts):
            continue
        if path.resolve().is_relative_to(out_root):
            continue
        raw = path.read_bytes()
        if b"\x00" in raw:
            continue
        if args.needle.encode() not in raw:
            continue
        text = raw.decode("utf-8", errors="surrogateescape")
        replacements = text.count(args.needle)
        sanitized = text.replace(args.prefix_needle, "<REPO>").replace(
            args.needle, "/home/<usuario>"
        )
        target = out_root / rel
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_bytes(sanitized.encode("utf-8", errors="surrogateescape"))
        index.append(
            {
                "source": str(rel),
                "sanitized": str(target.relative_to(repo)),
                "replacements": replacements,
                "placeholder": "<REPO>" if args.prefix_needle in text else "/home/<usuario>",
                "source_sha256": sha256(path),
                "sanitized_sha256": sha256(target),
            }
        )

    out_root.mkdir(parents=True, exist_ok=True)
    (out_root / "INDEX.json").write_text(
        json.dumps(
            {
                "note": "cópias derivadas; os originais selados não foram alterados",
                "files": index,
                "total": len(index),
            },
            indent=2,
            ensure_ascii=False,
        )
        + "\n",
        encoding="utf-8",
    )

    # Classificação de todos os arquivos candidatos (somente caminhos relativos).
    classified = []
    for path in sorted(repo.rglob("*")):
        if not path.is_file():
            continue
        rel = path.relative_to(repo)
        if any(part in SKIP_DIRS for part in rel.parts):
            continue
        raw = path.read_bytes()
        if path.suffix == ".png":
            kind = "REVIEW REQUIRED"
            reason = "binário visual: metadados/OCR não auditados"
        elif path.suffix == ".zip":
            kind = "REVIEW REQUIRED"
            reason = "pacote pode conter cópias não sanitizadas"
        elif args.needle.encode() in raw and b"\x00" in raw:
            kind = "PRIVATE ONLY"
            reason = "binário com caminho local"
        elif args.needle.encode() in raw:
            kind = "PUBLIC AFTER SANITIZATION"
            reason = "texto com caminho local; cópia sanitizada gerada"
        else:
            kind = "PUBLIC SAFE"
            reason = "nenhum caminho local detectado"
        classified.append({"path": str(rel), "class": kind, "reason": reason})
    counts = {}
    for item in classified:
        counts[item["class"]] = counts.get(item["class"], 0) + 1
    Path(args.classification).write_text(
        json.dumps(
            {
                "note": "auditoria automática por padrão de caminho; não substitui revisão visual de binários",
                "total": len(classified),
                "counts": counts,
                "files": classified,
            },
            indent=2,
            ensure_ascii=False,
        )
        + "\n",
        encoding="utf-8",
    )
    print(json.dumps({"sanitized_files": len(index), "classification": counts}, ensure_ascii=False))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
