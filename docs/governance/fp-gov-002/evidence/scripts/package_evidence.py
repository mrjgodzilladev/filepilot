#!/usr/bin/env python3
"""Empacota as evidências da FP-GOV-002 e calcula hashes/tamanhos."""
from __future__ import annotations

import hashlib
import zipfile
from pathlib import Path

BASE = Path(__file__).resolve().parents[5]
GOV = BASE / "docs" / "governance" / "fp-gov-002"
OUT = GOV
EXCLUDE = {"FP-GOV-002-EVIDENCE.zip", "FP-GOV-002-VISUAL-PREVIEWS.zip", "PACKAGE-HASHES.md"}

README = """FP-GOV-002 - EVIDENCE PACKAGE
Projeto: FilePilot (codinome interno) - Proprietario: MRJGodzilla
Data: 2026-12-22

Conteudo: relatorios 00-36, evidencias (logs, benchmarks, SBOM, screenshots,
prototipos HTML, scripts reproduziveis) e manifesto SHA-256.

Como avaliar:
1. Leia 00-EXECUTIVE-SUMMARY.md e 35-FINAL-REPORT.md.
2. Abra evidence/prototypes/preview/index.html em um navegador local.
3. Veja evidence/screenshots/previews/contact-sheet.png.
4. Rode o teste humano: 15-ORCA-HUMAN-PROTOCOL.md.
5. Decida: 33-M1-RECOMMENDATION.md e 34-HUMAN-HOMOLOGATION-PACKET.md.

O codigo-fonte do produto nao esta neste zip; ele esta no workspace do projeto,
coberto pelo manifesto. Nada aqui executa operacoes em arquivos reais.
Nenhum dado pessoal. Dados ficticios.
"""

VISUAL_README = """FP-GOV-002 - VISUAL PREVIEWS
Tres direcoes visuais (D1/D2/D3) x 18 estados = 54 paineis.
Abra preview/index.html; screenshots em screenshots/.
Dados ficticios. Nenhuma execucao real. Nao homologado.
"""


def digest(path: Path) -> str:
    return hashlib.sha256(path.read_bytes()).hexdigest()


def add_tree(zf: zipfile.ZipFile, root: Path, prefix: str) -> int:
    count = 0
    for path in sorted(root.rglob("*")):
        if not path.is_file() or path.name in EXCLUDE:
            continue
        zf.write(path, prefix + str(path.relative_to(root)))
        count += 1
    return count


def package(path: Path, readme: str, roots: list[tuple[Path, str]]) -> dict:
    with zipfile.ZipFile(path, "w", zipfile.ZIP_DEFLATED) as zf:
        zf.writestr("README.txt", readme)
        total = 1
        for root, prefix in roots:
            total += add_tree(zf, root, prefix)
    with zipfile.ZipFile(path) as zf:
        bad = zf.testzip()
        names = len(zf.namelist())
    return {
        "path": str(path),
        "files": names,
        "size_bytes": path.stat().st_size,
        "sha256": digest(path),
        "integrity": "OK" if bad is None else f"CORROMPIDO: {bad}",
    }


def main() -> None:
    results = []
    results.append(
        package(
            OUT / "FP-GOV-002-EVIDENCE.zip",
            README,
            [(GOV, "FP-GOV-002/")],
        )
    )
    results.append(
        package(
            OUT / "FP-GOV-002-VISUAL-PREVIEWS.zip",
            VISUAL_README,
            [
                (GOV / "evidence" / "prototypes" / "preview", "FP-GOV-002-VISUAL/preview/"),
                (GOV / "evidence" / "screenshots" / "previews", "FP-GOV-002-VISUAL/screenshots/"),
            ],
        )
    )
    lines = [
        "# Package hashes",
        "",
        "- **Data:** 2026-12-22",
        "- Hashes calculados **fora** dos pacotes para evitar referência circular.",
        "",
        "| Pacote | Arquivos | Tamanho | SHA-256 | Integridade |",
        "|---|---:|---:|---|---|",
    ]
    for r in results:
        lines.append(
            f"| `{Path(r['path']).name}` | {r['files']} | {r['size_bytes']} bytes | `{r['sha256']}` | {r['integrity']} |"
        )
    lines += [
        "",
        "Verificação:",
        "",
        "```bash",
        "sha256sum docs/governance/fp-gov-002/FP-GOV-002-EVIDENCE.zip",
        "python3 -m zipfile -t docs/governance/fp-gov-002/FP-GOV-002-EVIDENCE.zip",
        "```",
        "",
    ]
    (GOV / "PACKAGE-HASHES.md").write_text("\n".join(lines), encoding="utf-8")
    for r in results:
        print(r)


if __name__ == "__main__":
    main()
