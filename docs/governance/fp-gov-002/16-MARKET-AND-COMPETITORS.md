# 16 — Market and competitors

- **Data de consulta:** 2026-12-22 (fontes públicas; nenhum produto foi baixado ou executado nesta operação).
- **Regra:** capacidades registradas apenas quando documentadas. Ausência de documentação não é prova de ausência.

## 1. Panorama

O mercado se divide em quatro famílias:

1. **Automação de arquivos por regras** (Hazel, File Juggler, Mouzi, organize, DropIt).
2. **Renomeação em massa** (Advanced Renamer, Bulk Rename Utility, FileBot, F2).
3. **Duplicatas/limpeza** (fclones, Czkawka, dupeGuru).
4. **Gerenciadores de arquivos** (Dolphin, Windows Explorer, File Pilot).

O FilePilot não substitui as quatro: ele se posiciona na interseção entre **organizar**, **revisar** e **provar o que aconteceu**.

## 2. Concorrentes e alternativas

| Ferramenta | Proposta de valor | Plataforma | Modelo | Recursos relevantes | Limitações | Preview | Undo/recovery | Transparência de regras |
|---|---|---|---|---|---|---|---|---|
| **Hazel** (Noodlesoft) | Organização automática no macOS | macOS | Pago | Regras por pasta, ações amplas, tags, conteúdo, integração Finder | Só macOS; Revert cobre só parte das ações; automação pode reaplicar a regra | Preview de regra | Revert limitado | Média (regra editável) |
| **File Juggler** | Automação por regras no Windows | Windows | Pago (trial 30 dias) | Mover/copiar/renomear/excluir, conteúdo de PDF/DOCX | Só Windows; sem journal/prévia persistente documentados | Não documentado nesta pesquisa | Não documentado | Média |
| **Mouzi** | Organizador de Downloads open source | Windows, Linux (macOS experimental) | MIT | Regras por extensão/regex, placeholders, ignore, histórico+undo SQLite, tray | Foco em Downloads; conflitos/duplicatas/ciclos limitados; issues de Wayland e downloads incompletos | Revisão de destino (0.2.0) | Undo por item | Média |
| **organize** (tfeldmann) | Automação declarativa por YAML | Win/mac/Linux | MIT | Filtros ricos, EXIF/conteúdo, templates, Python/shell inline, `sim` | CLI; sem GUI/journal/undo documentados | `organize sim` | Não documentado | Alta (config explícita) |
| **DropIt** | Assistente de arquivos por associações | Windows | GPL | 21 ações, perfis, monitoramento, filtros | Última versão 2018; sem preview documentado | Não | Não | Média |
| **Advanced Renamer** | Renomeação em massa | Win/mac/Linux | Comercial (ver site) | 13 métodos, EXIF/ID3, modos rename/copy/move, preview em tempo real, undo de lote, CLI | Só renomeação/movimentação simples; sem journal por item | Sim | Undo de lote | Alta para renomeação |
| **Bulk Rename Utility** | Renomeação poderosa no Windows | Windows | Gratuito pessoal / comercial pago | Regex/JS, EXIF/ID3, preview, undo batch file, 100k entradas | Só Windows; só renomeação | Sim | Undo em arquivo de lote | Alta |
| **FileBot** | Renomeador de mídia com metadados online | Win/mac/Linux/FreeBSD/NAS/Docker | Pago (avaliação) | TMDB/TVDB/AniDB, scheme customizável, histórico/undo, legendas, checksums | Depende de rede/metadados online; foco em mídia; sem prévia de conflito de FS documentada | Nomes lado a lado | Revert do histórico | Alta para mídia |
| **F2** | Renomeação em lote por CLI | Win/mac/Linux | Open source (Go) | Dry-run por padrão, detecção de conflito, variáveis EXIF/ID3, undo | CLI; só renomeação; sem journal persistente por item documentado | Dry-run | Undo da última operação | Alta |
| **fclones** | Duplicatas em alta performance | Linux/macOS/Windows | MIT | Hash, cache, JSON, dry-run, hardlink/symlink, dedupe reflink | Sem organização por regras nem GUI (há GUI separada) | `--dry-run` | Não | Alta (CLI) |
| **Czkawka/Krokiet** | Limpeza e duplicatas | Multi | MIT/GPL | Duplicatas, imagens similares, links inválidos, etc. | Foco em limpeza, não em organização | Lista | Não documentado | Média |
| **Dolphin** | Gerenciador de arquivos KDE | Linux | GPL | Navegação, batch rename, undo, busca, lixeira | Sem motor de regras/journal de lote | Batch rename | Undo do gerenciador | Média |
| **File Pilot** | Gerenciador rápido Windows | Windows | Beta gratuito / licença | Painéis, busca, inspetor, batch rename, command palette | Não é organizador por regras; nome já ocupado | Batch rename | Não documentado | Média |
| **Scripts/CLI próprios** | Máxima flexibilidade | Qualquer | — | `find`, `mv`, `rsync`, Python | Sem prévia, journal, undo, tratamento de conflitos | Nenhum | Nenhum | Depende do script |

## 3. Matriz de diferenciais

| Capacidade | Hazel | FJ | Mouzi | organize | BRU/AR | FileBot | F2 | fclones | FilePilot (proposto) |
|---|---|---|---|---|---|---|---|---|---|
| Regras declarativas | ✔ | ✔ | ✔ | ✔ | – | ◐ | – | – | ✔ |
| GUI desktop | ✔ | ✔ | ✔ | – | ✔ | ✔ | – | – | ✔ (M1) |
| Prévia explicada por item | – | ? | ◐ | ◐ | ◐ | ◐ | ◐ | – | **✔ (foco)** |
| Journal persistente | ◐ | – | ✔ | – | ◐ | ◐ | – | – | **✔ (foco)** |
| Undo verificado | ◐ | – | ◐ | – | ◐ | ◐ | ◐ | – | **✔ (foco)** |
| Duplicatas integradas | – | – | – | ✔ | – | – | – | ✔ | ✔ (P0) |
| Entre-FS com ambiguidade honesta | ✔ | ✔ | ? | ◐ | ✔ | ✔ | ✔ | – | **P1 (bloqueado no MVP)** |
| Linux desktop | – | – | ✔ | ✔ | ◐ | ✔ | ✔ | ✔ | ✔ (primeiro alvo) |
| Open source | – | – | ✔ | ✔ | – | – | ✔ | ✔ | ✔ (licença pendente) |
| Sem nuvem/conta | ✔ | ✔ | ✔ | ✔ | ✔ | ◐ | ✔ | ✔ | ✔ |

## 4. O que não é inovação exclusiva

- Regras, preview, undo, histórico, duplicatas, Linux: todos existem em algum concorrente.
- O diferencial proposto é a **combinação** e o nível de rigor: prévia explicada + journal durável + recuperação verificada + conflitos explícitos + identidade por conteúdo/inode, sem nuvem.

## 5. Leitura de mercado

- Automação é commodity em desktop; confiança e auditoria são menos atendidas.
- Renomeadores têm preview/undo de lote, mas não journal por item nem recuperação verificada.
- Ferramentas de duplicatas são separadas da organização.
- O público Linux existe, mas é menor e mais técnico.
- Disposição de pagar é **desconhecida**; não foi pesquisada com usuários.

## 6. Oportunidades

1. Camada de confiança sobre organização (prévia, journal, undo verificado).
2. Linux desktop com experiência completa (não só CLI).
3. Duplicatas + organização no mesmo fluxo.
4. Explicação por decisão para iniciantes.
5. Recuperação após erro de regra.

## 7. Riscos competitivos

- Hazel/File Juggler podem adicionar journal/undo.
- Ferramentas gratuitas (Mouzi, organize) reduzem disposição de pagar.
- Gerenciadores de arquivos podem absorver recursos.
- O nicho pode ser pequeno demais.

## 8. Lacunas desta pesquisa

- F2 e FileBot foram investigados só por documentação pública.
- Não houve teste de uso de nenhum concorrente.
- Preços não foram comparados em profundidade.
- Nenhum dado de mercado quantitativo (TAM, receita) foi levantado.
