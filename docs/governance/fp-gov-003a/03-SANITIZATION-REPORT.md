# 03 — Relatório de sanitização

- **Data:** 2026-12-23
- **Ferramenta:** `evidence/scripts/sanitize_exposure.py`
- **Saída:** `sanitized/<mesmo caminho relativo>` + `sanitized/INDEX.json`

## 1. Regras aplicadas

| Original | Placeholder na cópia |
|---|---|
| Caminho absoluto do projeto | `<REPO>` |
| Restante do caminho pessoal | `/home/<usuario>` |

- Os **originais não foram alterados**: são evidência selada e permanecem no
  armazenamento privado local.
- As cópias são **derivadas**: não substituem os originais em manifestos
  históricos.
- Nenhum binário foi copiado.
- O índice registra `source`, `sanitized`, número de substituições e SHA-256 de
  origem e cópia, sem reproduzir o valor privado.

## 2. Resultado

- **22 arquivos** de texto sanitizados (21 herdados + LCOV de cobertura).
- **0** ocorrências do valor privado restantes nas cópias (verificado por
  varredura após a geração).
- Nenhuma informação privada é impressa no índice ou neste relatório.

## 3. Limitações

1. **Binários** (PNG/ZIP) não foram sanitizados: exigem OCR/metadata e decisão
   humana. Estão classificados como REVIEW REQUIRED.
2. **ZIPs** empacotam originais; devem ser regenerados a partir das cópias
   públicas, não editados.
3. Os `Cargo.toml` de laboratório sanitizados usam `<REPO>`: **não compilam
   como estão**; são evidência, não código executável.
4. Logs sanitizados preservam a mensagem, mas o caminho exato se perde.
5. A sanitização não avalia se o documento deveria ser público por outro motivo
   (estratégia, riscos, dados internos).

## 4. Onde ficam os originais

Fora de qualquer Git público: na árvore privada local e no arquivo de baseline
desta operação (ver `12-GIT-REPORT.md`). `.gitignore` **não** é considerado
suficiente para arquivos já rastreados; por isso os originais são mantidos fora
do índice do Git local por `.git/info/exclude` (política local, não publicada).

## 5. Reprovação explícita

Um arquivo não pode ser publicado só porque “o .gitignore cobre”: se já estiver
rastreado ou empacotado num ZIP, a exclusão no Git não o remove. A regra do
projeto é: cópia sanitizada ou fora do repositório.
