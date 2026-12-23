#!/usr/bin/env python3
"""Gera um SBOM CycloneDX 1.5 e uma revisão de licenças a partir dos metadados
reais do Cargo e do npm deste repositório.

Limitações (registradas no relatório):
- usa metadados declarados (license field), não faz leitura jurídica;
- não inspeciona arquivos LICENSE de cada pacote;
- inclui dependências de desenvolvimento npm com scope=excluded;
- "compatibilidade" aqui é triagem técnica, não parecer jurídico.
"""
from __future__ import annotations

import json
import subprocess
from collections import Counter
from pathlib import Path

ROOT = Path(__file__).resolve().parents[5]
OUT_DIR = ROOT / "docs/governance/fp-gov-003a/evidence"
SBOM_PATH = OUT_DIR / "sbom-fp-gov-003a.cdx.json"
REVIEW_PATH = OUT_DIR / "license-review.json"

SPDX_IDS = {
    "MIT", "Apache-2.0", "BSD-2-Clause", "BSD-3-Clause", "ISC", "Zlib", "Unlicense",
    "MPL-2.0", "GPL-2.0", "GPL-3.0", "LGPL-2.1", "LGPL-3.0", "AGPL-3.0", "CC0-1.0",
    "CC-BY-4.0", "CC-BY-SA-4.0", "Unicode-3.0", "0BSD", "BSL-1.0", "OpenSSL",
}
STRONG_COPYLEFT = ("GPL", "AGPL", "SSPL")
WEAK_COPYLEFT = ("LGPL", "MPL", "EPL", "CDDL")


def classify(license_raw: str) -> str:
    text = license_raw.upper()
    if any(token in text for token in STRONG_COPYLEFT) and "LGPL" not in text:
        return "strong-copyleft"
    if any(token in text for token in WEAK_COPYLEFT):
        return "weak-copyleft"
    if not license_raw or license_raw == "UNKNOWN":
        return "unknown"
    return "permissive-or-review-not-required"


def license_entry(raw: str) -> dict:
    if raw in SPDX_IDS:
        return {"license": {"id": raw}}
    if any(sep in f" {raw} " for sep in (" OR ", " AND ", " WITH ")):
        return {"expression": raw}
    return {"license": {"name": raw}}


def cargo_components() -> tuple[list[dict], list[dict]]:
    metadata = json.loads(
        subprocess.run(
            ["cargo", "metadata", "--format-version", "1"],
            cwd=ROOT,
            check=True,
            capture_output=True,
            text=True,
        ).stdout
    )
    components, review = [], []
    for package in sorted(metadata["packages"], key=lambda p: (p["name"], p["version"])):
        if package.get("source") is None:
            continue  # membro do workspace: coberto pelo LICENSE raiz
        raw = package.get("license") or "UNKNOWN"
        component = {
            "type": "library",
            "bom-ref": f"pkg:cargo/{package['name']}@{package['version']}",
            "name": package["name"],
            "version": package["version"],
            "purl": f"pkg:cargo/{package['name']}@{package['version']}",
            "licenses": [license_entry(raw)],
            "properties": [
                {"name": "fp:ecosystem", "value": "cargo"},
                {"name": "fp:license-raw", "value": raw},
            ],
        }
        components.append(component)
        kind = classify(raw)
        if kind != "permissive-or-review-not-required":
            review.append(
                {
                    "ecosystem": "cargo",
                    "name": package["name"],
                    "version": package["version"],
                    "license": raw,
                    "class": kind,
                }
            )
    return components, review


def npm_components() -> tuple[list[dict], list[dict]]:
    lock = json.loads((ROOT / "apps/desktop/package-lock.json").read_text())
    components, review = [], []
    for key, entry in sorted(lock.get("packages", {}).items()):
        if not key:
            continue  # pacote raiz
        name = entry.get("name") or key.split("node_modules/")[-1]
        version = entry.get("version", "0.0.0")
        raw = entry.get("license") or "UNKNOWN"
        dev = bool(entry.get("dev"))
        purl = f"pkg:npm/{name}@{version}"
        components.append(
            {
                "type": "library",
                "bom-ref": purl,
                "name": name,
                "version": version,
                "purl": purl,
                "scope": "excluded" if dev else "required",
                "licenses": [license_entry(raw)],
                "properties": [
                    {"name": "fp:ecosystem", "value": "npm"},
                    {"name": "fp:license-raw", "value": raw},
                    {"name": "fp:dev-dependency", "value": "true" if dev else "false"},
                ],
            }
        )
        kind = classify(raw)
        if kind != "permissive-or-review-not-required":
            review.append(
                {
                    "ecosystem": "npm",
                    "name": name,
                    "version": version,
                    "license": raw,
                    "class": kind,
                    "dev": dev,
                }
            )
    return components, review


def main() -> int:
    cargo, cargo_review = cargo_components()
    npm, npm_review = npm_components()
    components = cargo + npm
    sbom = {
        "bomFormat": "CycloneDX",
        "specVersion": "1.5",
        "version": 1,
        "metadata": {
            "component": {
                "type": "application",
                "bom-ref": "pkg:cargo/fp-desktop@0.0.0",
                "name": "FilePilot",
                "version": "0.0.0",
                "licenses": [{"license": {"id": "Apache-2.0"}}],
                "description": "Workspace de arquivos somente leitura (codinome interno; nome público pendente)",
            },
            "tools": [{"name": "generate_sbom.py", "version": "1"}],
            "properties": [
                {"name": "fp:generated-from", "value": "cargo metadata + package-lock.json"},
                {"name": "fp:not-a-legal-review", "value": "true"},
            ],
        },
        "components": components,
    }
    review = {
        "note": "triagem técnica por metadados; não é parecer jurídico",
        "components_total": len(components),
        "by_ecosystem": {"cargo": len(cargo), "npm": len(npm)},
        "license_raw_counts": dict(
            Counter(
                prop["value"]
                for component in components
                for prop in component["properties"]
                if prop["name"] == "fp:license-raw"
            ).most_common()
        ),
        "flagged": cargo_review + npm_review,
        "flagged_total": len(cargo_review) + len(npm_review),
    }
    OUT_DIR.mkdir(parents=True, exist_ok=True)
    SBOM_PATH.write_text(json.dumps(sbom, indent=2, ensure_ascii=False) + "\n")
    REVIEW_PATH.write_text(json.dumps(review, indent=2, ensure_ascii=False) + "\n")
    print(
        json.dumps(
            {
                "components": len(components),
                "cargo": len(cargo),
                "npm": len(npm),
                "flagged": review["flagged_total"],
            }
        )
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
