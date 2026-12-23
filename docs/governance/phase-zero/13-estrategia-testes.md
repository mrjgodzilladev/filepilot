# Estratégia de testes

- **Data:** 2026-12-22
- **Princípio:** testar as **invariantes** e os modos de falha, não apenas o caminho feliz. Um teste que usa arquivos reais do usuário é proibido.

---

## 1. Camadas

| Camada | Objetivo | Exemplos |
|---|---|---|
| Unidade de domínio | Regras, identidade, planejamento, normalização, máquina de estados | `cargo test` no crate de domínio |
| Propriedades | Invariantes para entradas aleatórias | proptest/quickcheck: nenhum conteúdo perdido, nenhuma sobrescrita, journal terminal |
| Integração de FS | Journal + executor em diretórios temporários isolados | pytest/cargo test com `tempfile` e fixtures |
| Injeção de falhas | Crash em pontos, ENOSPC, EACCES, falha de journal, concorrência | harness como o do PoC (`evidencias-poc/`) |
| Contrato de IPC | Comandos expostos, schema, capabilities | testes do lado Rust + mocks do frontend |
| E2E de UI | Fluxos F1–F6 com dados fictícios | Playwright/WebDriver sobre app empacotado |
| Acessibilidade | Teclado, foco, contraste, leitor de tela | axe automatizado + teste manual com Orca/NVDA |
| Desempenho | 10k/100k, memória, cancelamento | benchmark reproduzível com fixtures geradas |
| Plataforma | Wayland/X11, Windows, macOS, FS diferentes | matriz manual + CI onde possível |
| Segurança | Path traversal, symlink, IPC, dependências | testes dedicados + auditoria de dependências |
| Fuzz | Parser de regras, nomes, JSON de plano | cargo-fuzz/libFuzzer com corpus próprio |

## 2. Política de dados de teste

1. Fixtures **geradas** por código (conteúdo sintético, nomes sintéticos).
2. Nada de arquivos pessoais, nem "só para testar".
3. Corpus de nomes Unicode construído a partir de listas públicas e casos próprios, com atribuição.
4. Se algum dia houver corpus real, só com consentimento explícito, anonimização e armazenamento separado.
5. Nenhum teste faz rede.

## 3. Invariantes que cada teste de execução deve verificar

| ID | Invariante |
|---|---|
| INV-T01 | Nenhum conteúdo pré-existente desaparece (oráculo de hashes). |
| INV-T02 | Nenhum nome de destino é sobrescrito. |
| INV-T03 | Toda operação termina em estado terminal após recuperação. |
| INV-T04 | `COMMITTED` ⇒ destino existe e confere com o conteúdo planejado. |
| INV-T05 | `AMBIGUOUS_*` nunca é resolvido por exclusão automática. |
| INV-T06 | Nenhuma operação fora das raízes autorizadas. |
| INV-T07 | Prévia não altera a árvore (path, tamanho, mtime, hash). |
| INV-T08 | Mesmo plano ⇒ mesmo resultado (determinismo). |
| INV-T09 | Undo só após revalidação; recusa é registrada. |
| INV-T10 | Executar duas vezes não duplica efeito. |

## 4. Catálogo de injeção de falhas

- **Crash:** após `PREPARED`, após `rename`, após `TEMP_READY`, após publicar, após remover origem.
- **Journal:** falha antes/depois de cada transição crítica; DB somente-leitura; disco cheio.
- **FS:** `EACCES`, `ENOSPC`, `ENOENT`, `EXDEV`, `EEXIST`, `EROFS`, `EDQUOT`, `EMFILE`.
- **Mudanças concorrentes:** modificar/remover/recriar origem e destino entre prévia e execução, e antes do undo.
- **Ambiente:** volume destino renomeado/desmontado; dois workers; cancelamento; reinício.
- **Nomes:** Unicode, invisíveis, newline, longos, caixa, normalização.

## 5. Metas de cobertura

- Domínio, planner e executor: **≥ 90% de branches** e 100% das transições da máquina de estados.
- Journal: 100% dos estados e transições de recuperação.
- UI: fluxos críticos com E2E; não perseguir percentual global de linhas.
- Nenhum merge com teste de perda de dados falhando.

## 6. Matriz de ambientes

| Ambiente | Prioridade | O que valida |
|---|---|---|
| CachyOS/KDE/Wayland | **Obrigatório no MVP** | UI, foco, Wayland, btrfs, tmpfs |
| Linux X11 | Secundário | Compatibilidade |
| ext4 | Secundário | Semântica de FS |
| exFAT / NTFS (USB) | P1 | Entre FS, nomes, permissões |
| NFS/SMB | P1 | Advertência de semântica |
| Windows 11 | P2 | Nomes, case-insensitive, ADS, reservados |
| macOS | P2 | Normalização, case-insensitive, APFS |

## 7. Acessibilidade

- Automatizado: axe-core nos fluxos principais; verificação de foco e ordem de tabulação.
- Manual: percorrer F1–F5 só com teclado; testar com Orca (Linux) e NVDA (Windows) em pelo menos um fluxo completo.
- Critérios: WCAG 2.2 AA, foco visível, alvos ≥ 24×24 px, contraste ≥ 4.5:1, zoom 200%, respeitar `prefers-reduced-motion`.
- Acessibilidade não é "teste final": cada componente novo tem checagem.

## 8. Desempenho

- Fixtures: 100 / 1k / 10k / 100k arquivos minúsculos; 1k arquivos de 1 MiB; 1 arquivo de 1 GiB.
- Medir: tempo de scan, plano, execução, pico de RSS, tempo de resposta da UI.
- Metas do MVP: 10k em < 10 s e RSS < 300 MB; 100k com progresso e cancelamento.
- Resultado do PoC (Python) é referência, não alvo do produto.

## 9. CI/CD (proposto)

**Pull request:** fmt, lint, typecheck, unit, property (seed fixa + uma seed aleatória), integração de FS, auditoria de dependências, build.

**Nightly:** property com mais rodadas, fault injection completo, fuzz curto, benchmark.

**Release:** E2E, a11y manual, matriz mínima de FS, revisão de journal, verificação de assinatura do pacote, revisão humana.

## 10. Política de flaky

- Nenhum retry para esconder teste instável.
- Teste instável é isolado com issue e prazo; se for de concorrência, investigar de verdade.
- Testes de concorrência usam seeds registradas e repetição controlada.

## 11. Rastreabilidade

Cada requisito (`REQ-F-*`, `REQ-NF-*`) deve apontar para pelo menos: um teste automatizado, um cenário PoC (quando existir) e um item de aceitação. Ver `18-rastreabilidade.md`.

## 12. Testes que não serão automatizados no MVP

- Queda de energia real (exige laboratório/hardware).
- Desconexão física de USB.
- Leitor de tela em todas as combinações.
- Semântica de NFS/SMB.

Esses casos ficam documentados como limitações ou testes manuais de release.
