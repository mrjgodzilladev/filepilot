# G1 — Pesquisa competitiva e de necessidades

- **Data de acesso às fontes:** 2026-12-22
- **Método:** consulta a sites oficiais, documentação, READMEs e trackers de issues públicos via GitHub API; nenhum produto concorrente foi baixado ou executado.
- **Regra de evidência:** cada afirmação é classificada como **[DOC]** (documentada pela fonte oficial), **[ISSUE]** (issue pública), **[RELATO]** (relato de usuário não reproduzido) ou **[HIP]** (hipótese ainda não validada). Nenhuma interface ou código de concorrente foi copiado.

---

## 1. Evidências coletadas

### 1.1 Hazel (Noodlesoft, macOS)

| ID | Fonte | Contexto / problema | Classificação | Relevância |
|---|---|---|---|---|
| HAZ-01 | https://www.noodlesoft.com/hazel/ | Organizador macOS pago que observa pastas e executa ações (mover, renomear, arquivar, tags, upload, lixo). Foco em automação, não em revisão. | [DOC] | Mostra que automação por regra é madura no mercado, mas o diferencial de confiança não é o foco. |
| HAZ-02 | https://noodlesoft.com/whats-new-in-hazel-6 | Hazel 6 adicionou "Revert Files": desfazer posição/nome/tags/comentários; a própria documentação avisa "corrija suas regras para que não arquive os arquivos de novo". | [DOC] | Desfazer existe, mas é limitado e pode ser desfeito pela própria automação. FilePilot deve provar o estado antes/depois do desfazer. |
| HAZ-03 | https://noodlesoft.com/manual/hazel/work-with-folders-rules/manage-rules/revert-a-file | Revert cobre Move, Rename, Sort into subfolder, tags, comentário, cor, extensão, lock, archive/unarchive; **não** cobre Copy, Sync, Upload, alias, importações ou scripts. | [DOC] | "Desfazer" parcial é comum; a promessa precisa ser explícita por tipo de operação. |
| HAZ-04 | https://www.noodlesoft.com/forums/ (título indexado: "Need to UNDO-My rule has messed up everything - PLEASE help!") | Relato de usuário no fórum sobre regra que bagunçou arquivos. Não foi lida a thread completa nem reproduzido o caso. | [RELATO] | Indica medo real de automação destrutiva; não é bug confirmado. |
| HAZ-05 | https://toolgpa.com/tools/hazel.md | Review secundário de 2026 menciona falhas de movimentação e renomeações desfeitas em versões recentes. Não verificado na fonte primária. | [RELATO] | Sinal de fragilidade a investigar, não fato homologado. |

### 1.2 File Juggler (Bitvaerk, Windows)

| ID | Fonte | Contexto / problema | Classificação | Relevância |
|---|---|---|---|---|
| FJ-01 | https://www.filejuggler.com/features/ | Monitora pastas e move, copia, renomeia e exclui; lê conteúdo de documentos (PDF, Word) para decidir; download é `.exe` (Windows); teste de 30 dias. | [DOC] | Concorrente direto de automação por conteúdo, mas sem Linux e sem journal/prévia persistente documentados. |
| FJ-02 | https://www.filejuggler.com/ | Produto pago, autor único (Bitvaerk/Dinamarca), copyright 2012–2026. | [DOC] | Mostra que há mercado pago para organização, mas também dependência de mantenedor único. |

### 1.3 Mouzi (open source, Windows/Linux)

| ID | Fonte | Contexto / problema | Classificação | Relevância |
|---|---|---|---|---|
| MOU-01 | https://github.com/hsr88/mouzi | Organizador de Downloads em bandeja, MIT, Tauri 2 + Rust + React, regras por extensão/regex, placeholders, `.mouziignore`, modos silencioso/manual/pausado, histórico e undo em SQLite, sem telemetria. | [DOC] | Concorrente open-source mais próximo em stack e proposta local-first. |
| MOU-02 | https://github.com/hsr88/mouzi/issues/18 (criada 2026-05-20, fechada) | "Temporary Files Prematurely Moved Before Downloads Complete" — arquivo ainda em download foi movido. | [ISSUE] | Confirma a necessidade de detectar downloads incompletos; se está corrigido na versão atual não foi verificado. |
| MOU-03 | https://github.com/hsr88/mouzi/issues/13 (2026-05-16, fechada) | "download not completed error". | [ISSUE] | Mesmo tema, evidência adicional. |
| MOU-04 | https://github.com/hsr88/mouzi/issues/31 (2026-06-11, fechada) | Pedido de "Revert Functionality". | [ISSUE] | Usuários pedem desfazer; a existência do pedido não prova a qualidade da solução. |
| MOU-05 | https://github.com/hsr88/mouzi/issues/52 (2026-07-30, aberta) | Recursive folder watching com preocupação explícita de "skip destination folders to prevent files from moving in loops". | [ISSUE] | Ciclos de movimentação são um risco reconhecido no domínio. |
| MOU-06 | https://github.com/hsr88/mouzi/issues/42 (2026-06-23, fechada) | "Fails to run on Wayland system". | [ISSUE] | Wayland é um risco real para apps Tauri/webview no Linux; precisa de validação própria. |
| MOU-07 | https://github.com/hsr88/mouzi/issues/14 (2026-05-18, fechada) | Regras revertidas após reinício. | [ISSUE] | Persistência de configuração é um ponto de falha subestimado. |
| MOU-08 | https://github.com/hsr88/mouzi/issues/17 (2026-05-20, fechada) | Falta de guarda de instância única. | [ISSUE] | Concorrência entre instâncias precisa ser tratada no design. |
| MOU-09 | https://github.com/hsr88/mouzi/issues/5 (2026-05-11, fechada) | Arquivos ocultos do SO sendo organizados. | [ISSUE] | Filtros conservadores por padrão são requisito de segurança. |
| MOU-10 | https://mouzi.cc/faq | FAQ oficial: Windows/Linux (AppImage, DEB, RPM), macOS experimental; processamento local, sem conta/nuvem/telemetria. | [DOC] | Valida que Linux é mercado atendido, mas ainda secundário no ecossistema. |

### 1.4 organize (tfeldmann, CLI em Python)

| ID | Fonte | Contexto / problema | Classificação | Relevância |
|---|---|---|---|---|
| ORG-01 | https://github.com/tfeldmann/organize | CLI declarativo em YAML, MIT, 3,3 mil estrelas. Recursos: movimentação segura com opções de conflito, detecção de duplicatas, EXIF, conteúdo de PDF/DOCX, templates, Python/shell inline, `organize sim` (simulação), macOS/Windows/Linux. | [DOC] | Referência forte de motor declarativo + simulação; não tem GUI, journal persistente ou recuperação verificada documentados. |
| ORG-02 | https://github.com/tfeldmann/organize/issues/193 (2022-02-18, fechada) | "(move) ERROR! destination already exists". | [ISSUE] | Conflito de destino é um problema recorrente no domínio. |
| ORG-03 | https://github.com/tfeldmann/organize/issues/201 (2022-04-02, fechada) | "move action with overwrite fails". | [ISSUE] | Sobrescrita é uma área de risco mesmo em ferramenta madura. |
| ORG-04 | https://github.com/tfeldmann/organize/issues/342 (2024-01-20, aberta) | Evitar arquivos de 0 byte quando "No space left on device". | [ISSUE] | Falta de espaço pode deixar artefatos parciais; nosso protocolo precisa de temp + verificação + limpeza. |
| ORG-05 | https://github.com/tfeldmann/organize/issues/178 (2022-02-09, aberta) | Symlinks não detectados por filtro de nome. | [ISSUE] | Semântica de symlink é sutil até em ferramentas estabelecidas. |
| ORG-06 | https://github.com/tfeldmann/organize/issues/375 (2024-03-25, aberta) | Arquivos pulados / erro silencioso / falta de modo verboso. | [ISSUE] | Reforça a exigência de explicação por decisão e histórico honesto. |
| ORG-07 | https://github.com/tfeldmann/organize/issues/373 (2024-03-23, aberta) | Mover para NAS dispara erro. | [ISSUE] | Movimento entre FS/remoto é um caso real e problemático. |
| ORG-08 | https://github.com/tfeldmann/organize/issues/18 (2018-10-12, aberta) | Pedido de "watch folder". | [ISSUE] | Automação em tempo real não é nativa; o produto é orientado a execução. |
| ORG-09 | https://github.com/tfeldmann/organize/issues/203 (2022-04-06, fechada) | Lentidão na v2 e perda de data de modificação. | [ISSUE] | Metadados e desempenho precisam de testes próprios. |

### 1.5 fclones (Rust, duplicatas)

| ID | Fonte | Contexto / problema | Classificação | Relevância |
|---|---|---|---|---|
| FCL-01 | https://github.com/pkolaczk/fclones | Localizador de duplicatas em Rust, MIT, com `--dry-run`, saída JSON, cache de hashes, tratamento explícito de hardlinks/symlinks, dedupe por reflink, benchmarks públicos. | [DOC] | Estado da arte para identificação de duplicatas; pode inspirar algoritmo, não interface. |
| FCL-02 | https://github.com/pkolaczk/fclones/issues/293 (2025-03-20, aberta) | FICLONE pode causar erro de deduplicação; FIDEDUPERANGE seria 100% seguro em CoW. | [ISSUE] | Deduplicação por reflink tem risco de dados; FilePilot deve preferir identificação a modificação no MVP. |
| FCL-03 | https://github.com/pkolaczk/fclones/issues/351 (2026-06-25, aberta) | "possibly dangerous behaviour of -I". | [ISSUE] | Flags de conveniência podem ser perigosas; princípio do mínimo poder. |
| FCL-04 | https://github.com/pkolaczk/fclones/issues/353 (2026-07-30, aberta) | `fclones link` falha em rename com nome longo. | [ISSUE] | Nomes longos continuam quebrando ferramentas maduras. |
| FCL-05 | https://github.com/pkolaczk/fclones/issues/275 (2024-09-21, aberta) | Caractere invisível Em Space (U+2003) descartado na fase de agrupamento. | [ISSUE] | Unicode invisível é um caso extremo real. |
| FCL-06 | https://github.com/pkolaczk/fclones/issues/265 (2024-05-09, aberta) | `remove` não funciona com mtime no futuro. | [ISSUE] | Metadados anormais não podem quebrar o motor. |
| FCL-07 | https://github.com/pkolaczk/fclones/issues/113 (2022-04-14, aberta) | Arquivos somente-leitura. | [ISSUE] | Permissões precisam de tratamento explícito. |
| FCL-08 | https://github.com/pkolaczk/fclones/issues/146 (2022-08-13, aberta) | Suporte a symlinks relativos. | [ISSUE] | Symlink é caso de primeira classe, não detalhe. |
| FCL-09 | README do fclones, seção "Symbolic links" | Aviso: usar `--match-links` com `--symbolic-links` é "very dangerous"; é fácil apagar o único arquivo regular e ficar com symlinks órfãos. | [DOC] | Confirma que identidade por conteúdo, por inode e por link precisa ser modelada separadamente. |

### 1.6 Gerenciadores de arquivos

| ID | Fonte | Contexto / problema | Classificação | Relevância |
|---|---|---|---|---|
| FM-01 | https://docs.kde.org/stable_kf6/en/dolphin/dolphin/ | Dolphin (KDE): painéis Places/Information/Folders/Terminal, renomeação em lote, desfazer ações, busca, lixeira. | [DOC] | Padrão de UX Linux para navegação; não é motor de regras nem journal de operações em massa. |
| FM-02 | https://support.microsoft.com/en-us/windows/experience/fileexplorer/file-explorer-in-windows | Windows File Explorer: navegação, pastas conhecidas, lixeira, integração com o shell. | [DOC] | Base de comparação no Windows; a proposta do FilePilot é diferente (organização auditável, não substituir o explorer). |
| FM-03 | https://filepilot.tech/ | File Pilot: gerenciador de arquivos Windows rápido, painéis/abas, busca fuzzy, inspetor, renomeação em lote, paleta de comandos; beta 0.8.5, marca "File Pilot ™". | [DOC] | Concorrente de nome e de espaço de "gerenciador", não de organização por regras. |

### 1.7 Ferramentas de renomeação em massa

| ID | Fonte | Contexto / problema | Classificação | Relevância |
|---|---|---|---|---|
| REN-01 | https://www.bulkrenameutility.co.uk/ | Windows, gratuito para uso pessoal (comercial exige licença), prévia detalhada antes de renomear, regex/JS, EXIF/ID3, gera "Undo batch file", lida com 100 mil entradas. | [DOC] | Prévia + desfazer são expectativa básica em renomeação; para movimentação a barra é maior. |
| REN-02 | https://www.advancedrenamer.com/ | Windows/macOS/Linux, 13 métodos, prévia em tempo real, desfazer lote anterior, modos rename/copy/move, CLI. | [DOC] | Mostra que desfazer por lote é padrão de mercado; nosso journal precisa ser por item e persistente. |

### 1.8 Automação declarativa adicional

| ID | Fonte | Contexto / problema | Classificação | Relevância |
|---|---|---|---|---|
| AUT-01 | http://www.dropitproject.com/ | DropIt (Windows, GPL): monitoramento de pastas, 21 ações, filtros por conteúdo/regex, perfis; última versão 8.5.1 de 2018. | [DOC] | Exemplo de produto poderoso mas estagnado; manutenção é risco competitivo. |
| AUT-02 | https://organize.readthedocs.io/en/latest/ | Configuração declarativa em YAML, com `sim` e `run` separados. | [DOC] | Modelo de separação prévia/execução a adotar. |

---

## 2. Matriz competitiva de capacidades

Legenda: **✔** documentado; **◐** parcial/limitado; **–** não documentado ou ausente; **?** não verificado. Fontes: seções acima.

| Capacidade | Hazel | File Juggler | Mouzi | organize | fclones | Dolphin | File Pilot | BRU / Adv. Renamer | DropIt |
|---|---|---|---|---|---|---|---|---|---|
| Monitoramento de pastas | ✔ | ✔ | ✔ | – | – | – | – | – | ✔ |
| Regras declarativas/configuráveis | ✔ | ✔ | ✔ | ✔ | – | – | – | ◐ | ✔ |
| GUI desktop | ✔ | ✔ | ✔ | – | – | ✔ | ✔ | ✔ | ✔ |
| Prévia/simulação antes de executar | ✔ (preview de regra) | ? | ◐ (review de destino na 0.2.0) | ✔ (`sim`) | ✔ (`--dry-run`) | ◐ (renomeação) | ◐ (renomeação) | ✔ | ? |
| Explicação por decisão individual | – | – | – | ◐ (log) | – | – | – | – | – |
| Resolução de conflito de destino | ✔ | ? | ? | ✔ | – | ✔ | ? | ✔ | ? |
| Journal persistente de operações | ◐ (Revert) | – | ✔ (SQLite) | – | – | – | – | ◐ (undo de lote) | – |
| Desfazer verificado (estado conferido) | ◐ | – | ◐ | – | – | ◐ | – | ◐ | – |
| Identificação de duplicatas | – | – | – | ✔ | ✔ | – | – | – | – |
| Consciência de hardlink/symlink | ? | ? | ? | ◐ | ✔ | ✔ | ? | ? | ? |
| Movimento entre sistemas de arquivos | ✔ (macOS) | ✔ (Windows) | ? | ◐ | – | ✔ | ✔ | ✔ | ✔ |
| Agendamento/automação contínua | ✔ | ✔ | ✔ | – | – | – | – | – | ✔ |
| Local-first, sem conta/nuvem | ✔ | ✔ | ✔ | ✔ | ✔ | ✔ | ✔ | ✔ | ✔ |
| Linux desktop | – | – | ✔ | ✔ | ✔ | ✔ | – | ✔ | – |
| Open source | – | – | ✔ (MIT) | ✔ (MIT) | ✔ (MIT) | ✔ (GPL) | – | – | ✔ (GPL) |
| Acessibilidade documentada | ? | ? | ? | n/a (CLI) | n/a (CLI) | ✔ (Qt) | ? | ? | ? |

> A matriz mede o que foi **encontrado documentado**, não o que o produto necessariamente faz. Ausência de documentação não é prova de ausência de recurso.

---

## 3. O que já existe (e não é inovação exclusiva)

- Organização automática por regras: Hazel, File Juggler, Mouzi, organize, DropIt.
- Prévia/simulação: organize (`sim`), fclones (`--dry-run`), Hazel (preview de regra), BRU (prévia de renomeação).
- Desfazer: Hazel Revert, Mouzi undo, Advanced Renamer undo de lote, Dolphin undo.
- Duplicatas: fclones, Czkawka, dupeGuru, organize.
- Histórico local em SQLite: Mouzi.
- Stack Tauri/Rust/React em organizador: Mouzi.

**A combinação proposta** é o diferencial: prévia explicada por item + journal durável + recuperação verificada + conflitos resolvidos antes da execução + identidade por conteúdo/inode, tudo local-first e com foco em não perder dados. A originalidade está na **combinação e no nível de exigência de confiança**, não em cada peça isolada.

---

## 4. Lacunas e oportunidades identificadas

| ID | Oportunidade | Evidência | Força |
|---|---|---|---|
| OPP-01 | Explicar *por que* cada arquivo foi classificado e *para onde* irá, por item, antes de executar. | ORG-06, HAZ-04 | Forte (reclamação recorrente + ausência de solução dedicada). |
| OPP-02 | Desfazer confiável: validar estado do destino e da origem, recusar quando algo mudou, jamais prometer o que não pode cumprir. | HAZ-02/03, MOU-04 | Forte. |
| OPP-03 | Movimentação entre sistemas de arquivos com estado explícito e ambiguidade honesta. | ORG-07, FCL-04, S12 | Forte (PoC demonstrou o problema e o protocolo). |
| OPP-04 | Detecção de download incompleto e arquivos em uso por padrão. | MOU-02/03 | Média-forte. |
| OPP-05 | Conflitos de regra com prioridade e explicação, incluindo ciclos. | MOU-05, X09/X10 | Média. |
| OPP-06 | Identidade que distingue hardlink de cópia e nome de conteúdo. | FCL-09, FCL-02 | Média. |
| OPP-07 | Linux Wayland como alvo de primeira classe. | MOU-06 | Média (mercado menor, dor real). |
| OPP-08 | Journal local auditável com estados reais (inclusive falhas e ambíguos). | MOU-01, HAZ-02 | Média. |
| OPP-09 | Duplicatas integradas ao fluxo de organização, não como ferramenta separada. | FCL-01, ORG-01 | Média. |
| OPP-10 | Acessibilidade real em app desktop webview (foco, teclado, leitor de tela). | Tauri a11y issue #207 | Média (precisa de validação, não só promessa). |

---

## 5. Conclusões do G1

1. O mercado já tem automação poderosa e barata; **confiança é o espaço em aberto**.
2. Desfazer existe, mas quase sempre é parcial, de curto prazo ou não verificado. Há espaço para recuperação auditável.
3. Movimento entre sistemas de arquivos e downloads incompletos são dores concretas e documentadas.
4. Qualquer proposta de "novo" precisa ser honesta: o valor está na integração e no rigor, não na invenção de cada peça.
5. O nome FilePilot está comprometido no mercado (ver `03-naming.md`), o que reforça a necessidade de identidade própria.
