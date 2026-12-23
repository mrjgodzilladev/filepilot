#!/usr/bin/env python3
"""Gera THIRD_PARTY_NOTICES.md a partir do SBOM CycloneDX da FP-GOV-003A.

Limitação registrada no próprio arquivo: metadados não substituem os textos de
licença de cada pacote; distribuir binário exige coletar os arquivos LICENSE e
as linhas de copyright de cada componente.
"""
from __future__ import annotations

import json
from collections import Counter
from pathlib import Path

REPO = Path(__file__).resolve().parents[5]
SBOM = REPO / "docs/governance/fp-gov-003a/evidence/sbom-fp-gov-003a.cdx.json"
OUT = REPO / "THIRD_PARTY_NOTICES.md"


def license_of(component: dict) -> str:
    for entry in component.get("licenses", []):
        if "expression" in entry:
            return entry["expression"]
        license_obj = entry.get("license", {})
        return license_obj.get("id") or license_obj.get("name") or "UNKNOWN"
    return "UNKNOWN"


def main() -> int:
    sbom = json.loads(SBOM.read_text())
    components = sbom["components"]
    rows = []
    for component in components:
        ecosystem = next(
            (
                prop["value"]
                for prop in component.get("properties", [])
                if prop["name"] == "fp:ecosystem"
            ),
            "?",
        )
        rows.append(
            (
                ecosystem,
                component["name"].lower(),
                component["name"],
                component["version"],
                license_of(component),
            )
        )
    rows.sort()
    counts = Counter(row[4] for row in rows)
    out = [
        "# Third-party notices",
        "",
        "FilePilot (codinome interno) é distribuído sob Apache-2.0 (ver `LICENSE`).",
        "Este arquivo lista as dependências de software declaradas no SBOM",
        "`docs/governance/fp-gov-003a/evidence/sbom-fp-gov-003a.cdx.json`.",
        "",
        "- Gerado por metadados (`Cargo.lock` + `package-lock.json`), em 2026-12-23.",
        "- **Não substitui** os textos de licença originais de cada pacote.",
        "- Antes de distribuir um binário, colete os arquivos LICENSE de cada",
        "  dependência efetivamente distribuída e preserve as linhas de copyright.",
        "",
        f"Componentes: **{len(rows)}**.",
        "",
        "## Obrigações específicas",
        "",
        "- **MPL-2.0** (copyleft fraco por arquivo): disponibilizar o texto da",
        "  licença e a fonte dos arquivos MPL usados. As dependências MPL não foram",
        "  modificadas neste projeto. Se forem, a fonte modificada deve ser publicada.",
        "- **Unicode-3.0**: incluir o aviso de licença Unicode nos dados derivados",
        "  (normalização e tabela de case folding).",
        "- **Zlib**: não remover o aviso de origem dos arquivos do componente.",
        "- **r-efi** declara `MIT OR Apache-2.0 OR LGPL-2.1-or-later`: o projeto",
        "  escolhe MIT/Apache-2.0 e não exerce a opção LGPL.",
        "- **Apache-2.0**: o `NOTICE` cobre apenas o trabalho próprio; avisos de",
        "  terceiros devem ser preservados.",
        "",
        "## Resumo por licença declarada",
        "",
        "| Licença declarada | Componentes |",
        "|---|---:|",
    ]
    for license_name, count in counts.most_common():
        out.append(f"| {license_name} | {count} |")
    out += [
        "",
        "## Componentes",
        "",
        "| Ecossistema | Componente | Versão | Licença declarada |",
        "|---|---|---|---|",
    ]
    for ecosystem, _, name, version, license_name in rows:
        out.append(f"| {ecosystem} | {name} | {version} | {license_name} |")
    out += [
        "",
        "## Limitações conhecidas",
        "",
        "1. Licenças são as declaradas nos metadados, não conferidas arquivo a arquivo.",
        "2. Não há coleta automática de copyright por pacote.",
        "3. O SBOM inclui dependências de desenvolvimento npm marcadas como excluídas do runtime.",
        "4. Este arquivo não é parecer jurídico.",
        "",
    ]
    OUT.write_text("\n".join(out), encoding="utf-8")
    print(f"THIRD_PARTY_NOTICES.md: {len(rows)} componentes, {len(counts)} licenças distintas")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
