# 05 — SBOM

- **Data:** 2026-12-23
- **Formato:** CycloneDX 1.5 JSON
- **Arquivo:** `evidence/sbom-fp-gov-003a.cdx.json`
- **Gerador:** `evidence/scripts/generate_sbom.py` (próprio, sobre `cargo
  metadata` + `package-lock.json`)

## 1. Conteúdo

| Campo | Valor |
|---|---|
| `bomFormat` / `specVersion` | CycloneDX / 1.5 |
| Componente raiz | FilePilot 0.0.0 (`pkg:cargo/fp-desktop@0.0.0`), Apache-2.0 |
| Componentes | **497** (394 Cargo + 103 npm) |
| Identificadores | `purl` (`pkg:cargo/...`, `pkg:npm/...`) |
| Licenças | ID SPDX quando exato; expressão quando aplicável; nome cru quando não normalizável |
| Propriedades | `fp:ecosystem`, `fp:license-raw`, `fp:dev-dependency` |
| Escopo npm dev | `scope: "excluded"` (não vai no bundle de produção) |

## 2. Por que um gerador próprio

`cargo-cyclonedx`/`cyclonedx-npm` não estavam disponíveis e não foram instalados
por script remoto. O gerador usa apenas metadados locais e é reproduzível:

```bash
python3 docs/governance/fp-gov-003a/evidence/scripts/generate_sbom.py
```

Validado por parse JSON e campos obrigatórios (`bomFormat`, `specVersion`,
`metadata.component`, `components[]`).

## 3. Limitações

- Metadados declarados, sem hashing de artefatos nem análise de arquivos de
  licença.
- Não assinado e sem atestação de proveniência.
- Inclui dependências de build/dev do npm (marcadas como excluídas do runtime).
- Não substitui o parecer jurídico nem o `cargo-deny`.

## 4. Uso

- Anexar ao release somente depois de C3 e da revisão de atribuições.
- Atualizar sempre que `Cargo.lock`/`package-lock.json` mudarem.
