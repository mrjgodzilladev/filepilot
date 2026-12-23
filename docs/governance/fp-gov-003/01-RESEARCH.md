# 01 — Pesquisa e engenharia reversa conceitual

- **Data:** 2026-12-23
- **Método:** inspeção local do código e dos manifests (`Cargo.lock`,
  `package-lock.json`) + consulta pública pontual para fatos de segurança que
  não devem ser escritos de memória.
- **Regra:** nenhum código de terceiros foi copiado. Projetos GPL/MPL foram
  lidos apenas como conceito de produto.

## 1. Fatos locais verificados

| Componente | Versão | Licença (cargo metadata) |
|---|---|---|
| rustix | 1.1.7 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT |
| tauri | 2.13.1 | Apache-2.0 OR MIT |
| libc | 0.2.192 | MIT OR Apache-2.0 |
| blake3 | 1.8.9 | CC0-1.0 OR Apache-2.0 OR Apache-2.0 WITH LLVM-exception |
| rusqlite | 0.44.0 | MIT |
| serde | 1.0.230 | MIT OR Apache-2.0 |
| unicode-normalization | 0.1.26 | (MIT OR Apache-2.0) AND Unicode-3.0 |

Svelte 5.63.0, Vite 8.4.5, TypeScript 7.1.2, Playwright 1.66.1 e
`@axe-core/playwright` 4.14.1 estão no `package-lock.json`. `cap-std` **não**
está na árvore de dependências.

## 2. Projetos investigados

| Projeto | Papel / ideia observada | Licença | O que foi adotado | O que foi rejeitado | Fonte |
|---|---|---|---|---|---|
| GNOME Files (Nautilus) | Navegação imediata, lista/grade, pesquisa integrada | GPL (verificar versão no upstream) | Affordances claras, estados vazios e de erro | Stack GTK pesada para o MVP | Conhecimento de produto; não reverificado |
| Double Commander | Dois painéis, fila de operações em lote | GPL (verificar) | Operação em lote com conflito explícito | Modelo orientado a execução imediata | Não reverificado |
| Dolphin (KDE) | Painel de locais, dois painéis, integração com lixeira | GPL (verificar) | UX de conflito de destino | Dependência de KIO/KDE | Não reverificado |
| Thunar (XFCE) | Renomeação em lote, operações por item | GPL (verificar) | Erros por item em lote | Execução sem journal | Não reverificado |
| **Czkawka** | Duplicatas em estágios: tamanho → prehash (primeiros/últimos 4 KiB) → hash completo; hashes perceptuais com BK-tree; pastas de referência | Não reverificada nesta operação | Estratégia de estreitamento por estágios e revisão humana antes de excluir | Similaridade perceptual (fora de escopo) | [Instruction_Core.md](https://github.com/qarmin/czkawka/blob/master/instructions/Instruction_Core.md) |
| **dupeGuru** | Matching fuzzy de nomes + hash de conteúdo; modos música/imagem; remoção para lixeira com referência protegida | GPL-3.0 (declarada no SourceForge) | Conceito de “referência nunca removida” e revisão por grupo | Matching fuzzy como duplicata exata (falsos positivos) | [dupeguru.com](https://dupeguru.com/how-does-dupeguru-find-duplicate-files), [SourceForge](https://sourceforge.net/projects/dupeguru.mirror) |
| FreeFileSync | Comparação em categorias (esquerda/direita/conflito) e sincronização em duas fases | GPL (verificar) | Categorização explícita e dry-run | Semântica de sincronização | Não reverificado |
| Syncthing | Versionamento e “conflict copies” em vez de sobrescrever | MPL-2.0 (conhecida; não reverificada) | Nunca resolver conflito em silêncio | Rede/sincronização | Não reverificado |
| ripgrep | Travessia paralela, regras de ignore, limites de memória | MIT/Unlicense (conhecida) | Filtros explícitos e limites de recursos | Paralelismo ainda não (medido e adiado) | Não reverificado |
| fd | Walker simples e rápido com filtros amigáveis | MIT/Apache-2.0 (conhecida) | Ergonomia de filtros | — | Não reverificado |
| Rust `std::fs` | API portátil, mas orientada a caminho | Rust/std | Base de leitura de diretórios via `/proc/self/fd` | Confiar em `canonicalize` para segurança de TOCTOU | Documentação local do toolchain |
| **rustix** | Wrappers de syscall com tipos próprios, sem `libc` no API | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT | Avaliado como substituto futuro de chamadas `libc` | Troca agora (churn sem ganho funcional; `fp-sys` já isola o `unsafe`) | `Cargo.lock` / cargo metadata |
| **cap-std** | `Dir` como capacidade; paths resolvidos dentro do descritor | Apache-2.0 WITH LLVM-exception (upstream) | Conceito de autoridade explícita já usado na arquitetura | Adoção: ver §5 (advisory recente de escape de sandbox) | [blog.sunfishcode](https://blog.sunfishcode.online/introducing-cap-std), [GitHub](https://github.com/sunfishcode/cap-std) |
| Tauri v2 | Sistema de capabilities/permissões e IPC | Apache-2.0 OR MIT | Permissões mínimas (`core:default`), CSP restritiva, DTOs validados | Plugins de FS/shell/diálogo | `Cargo.lock`; `capabilities/default.json` |
| **Freedesktop Trash Spec** | `$XDG_DATA_HOME/Trash` + `files/` e `info/*.trashinfo`; `Path` percent-encoded e `DeletionDate`; lixeira por volume | Especificação (documento) | Desenho futuro de exclusão reversível | Exclusão direta | [freedesktop.org](https://www.freedesktop.org/wiki/Specifications/trash-spec), [trashspec 1.0](https://specifications.freedesktop.org/trash-spec/trashspec-1.0.html) |

## 3. Análise temática e decisões

| Tema | Observação na pesquisa | Decisão do FilePilot |
|---|---|---|
| Navegação | File managers priorizam resposta imediata e affordances | Painel único somente leitura; árvore de pastas e tabela semântica |
| Indexação | GNOME/KDE indexam em background (Tracker/Baloo) | **Sem índice persistente**: varredura sob demanda, snapshot datado e limitado; evita indexar dados pessoais sem consentimento |
| Pesquisa | Ferramentas rápidas separam caminhada e filtro | `fp-core::query` puro sobre o snapshot; filtros combináveis e determinísticos |
| Duplicatas | Czkawka estreita por estágios; dupeGuru aceita fuzzy | Tamanho → hash BLAKE3 exato; **sem fuzzy**; confiança explícita; nunca apaga |
| Hashing | Muitas ferramentas fazem prehash barato | Só hash completo hoje; prehash primeiros/últimos blocos está no backlog |
| Preview | WebView limita renderização de conteúdo arbitrário | Prévia de **metadados e plano**, não de conteúdo binário |
| Operações em lote | Duas fases, journal antes do efeito | `PlanItem` + ordem topológica + journal experimental |
| Permissões | Um erro não deve abortar a árvore | Erro por entrada, amostras, limite de erros e truncamento explícito |
| Symlinks | Seguir link é a origem clássica de escape | **Nunca seguir por padrão**; origem symlink é rejeitada no plano |
| Hardlinks | Mesmo objeto com vários nomes | Colapsados no inventário e na detecção de duplicatas (`nlink`, dev/ino) |
| Unicode | NFC/NFD e case folding variam por FS | Bytes lossless + chave NFC + chave de caixa aproximada; colisões reportadas |
| Recuperação/journaling | SQLite WAL + máquina de estados + recovery auditada | Mantido no laboratório; executor de produção bloqueado |
| Acessibilidade | Testes automatizados não substituem leitor de tela | Tabelas semânticas, teclado, axe 0; teste humano com Orca **pendente** |
| Multiplataforma | `cap-std`/`rustix` são portáveis; syscalls não | Linux apenas; portas exigem adaptador e testes reais |
| Memória | 100k entradas em memória pesam | Medido 190 MB em 100k; teto de IPC 200k; sem índice persistente |
| Assíncrono | IPC síncrono bloqueia uma thread | Aceitável com tetos; eventos de progresso são backlog |

## 4. O que foi lido × o que foi usado

- Lido como conceito: Czkawka (estágios), dupeGuru (referência protegida),
  trash spec (exclusão reversível), cap-std (capacidade explícita).
- Usado no código: apenas APIs locais do workspace e crates já presentes
  (std, serde, blake3 via `fp-fs`, unicode-normalization, Tauri, Svelte).
- Nenhuma linha de código de projeto GPL/MPL foi copiada. Nenhuma dependência
  nova de runtime foi adicionada nesta operação.

## 5. Nota de segurança sobre cap-std

Em novembro de 2026 foi publicado o advisory **RUSTSEC-2026-0482** (escape de
sandbox em `cap-primitives`, a camada sob `cap-std`, disparado por caminho com
barra final). O crate **não** está na árvore atual. Se for adotado no futuro,
é obrigatório fixar uma versão corrigida, registrar o advisory e adicionar
teste de não-escape. Fonte:
<https://solangle.com/cap-std-sandbox-escape-rustsec-2026-0482.html>.

Isso reforça a regra do projeto: nenhuma biblioteca de “sandbox” substitui
testes adversariais próprios.

## 6. Fontes e versões não verificadas

Onde a licença ou a versão de um projeto externo não foi confirmada nesta
operação, a tabela diz explicitamente. Uma decisão de adoção futura deve
reconferir o upstream. Fatos locais (Rust/Node/Tauri/Svelte e licenças de
crates) foram lidos dos manifests deste repositório.
