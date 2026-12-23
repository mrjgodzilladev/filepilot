# Changelog

Formato inspirado em [Keep a Changelog](https://keepachangelog.com/pt-BR/1.1.0/).
Semantic Versioning só passa a valer quando existir release; hoje não existe
nenhuma versão publicada.

## [Unreleased]

### Adicionado na FP-GOV-003B

- Capabilities do Tauri reduzidas de `core:default` para **`[]`**, validadas
  pelo fluxo real completo no app Tauri/WebKitGTK.
- **Erros IPC tipados** (`IpcError` com código estável) e exibição com código na
  UI; testes Rust e Playwright cobrindo o contrato.
- **Case folding Unicode completo** por tabela gerada (Unicode 16, 297 dobras),
  aplicado a chaves de comparação sem alterar caminhos efetivos.
- Testes assíncronos adicionais: limite de concorrência, isolamento e repetição
  de cancelamento, poda de operações, erros parciais e diretório removido
  durante a leitura.
- **Benchmark em armazenamento físico** (btrfs) de 1k a 100k, com 1ª execução e
  cache aquecido separados, e leitor dedicado sem criação de fixtures.
- **Cobertura do frontend** por bytes JS executados (CDP/Chromium, IPC mockado).
- `THIRD_PARTY_NOTICES.md`, ícone original SVG+PNG e README em inglês.
- `tools/check-secrets.sh` e linha de pesquisa separada `FP-EXEC-001`.

### Segurança na FP-GOV-003B

- Nenhum comando de escrita novo; `OperationKind` inalterado; executor ausente.
- Backup privado durável da baseline, verificado por SHA-256.
- Um log rastreado com caminho local foi removido do índice (histórico não
  reescrito); snapshot sanitizado proposto para publicação.

### Adicionado

- Varredura assíncrona no IPC com ID de operação, progresso por contadores,
  cancelamento cooperativo isolado por operação, limite de duas varreduras
  simultâneas e poda de operações finalizadas (`start_scan`, `scan_status`,
  `cancel_scan`) com painel de progresso/cancelamento na UI.
- Testes de **IPC mockado** no frontend (3) e execução **real** do app
  Tauri/WebKitGTK via `tauri-driver` + `WebKitWebDriver` (fluxo completo de
  leitura: scan, pesquisa, inventário, duplicatas e prévia).
- Chave de pesquisa Unicode normalizada em NFC, sem alterar o caminho efetivo.
- Cobertura Rust medida com `llvm-cov`: 82,12% de linhas; relatório LCOV.
- SBOM CycloneDX 1.5 (497 componentes), inventário de licenças e revisão de
  copyleft.
- Benchmarks em 50.000 e 200.000 arquivos, formas de árvore (larga, profunda,
  duplicatas reais, hardlinks, mista, permissões restritas) e latência de
  cancelamento.
- Auditoria de exposição com 21 textos sanitizados e classificação completa.
- Repositório Git local inicializado em `main` (sem remoto nem publicação).

### Segurança

- Nenhum comando de escrita foi adicionado ao IPC; nenhuma variante de
  `OperationKind` foi criada; o executor de produção continua ausente.
- Revalidação pós-hash em duplicatas detecta arquivo alterado durante a leitura.

### Conhecido / não corrigido

- Janela TOCTOU residual entre revalidação e rename por nome.
- WAL pode crescer com leitor longo; não há archive/prune.
- Claims sem lease/heartbeat.
- Case folding é aproximação, não `CaseFolding.txt` completo.
- Sem teste humano de leitor de tela; sem testes em Windows/macOS.
- CI preparada, mas não executada em ambiente remoto.


## FP-GOV-003 (não lançado)

### Adicionado

- Consultas somente leitura sobre o inventário: filtros por nome, extensão,
  tamanho, data e tipo; ordenação determinística; agrupamento por extensão,
  tipo e faixa de tamanho (`fp-core::query`).
- Inventário de armazenamento com bytes aparentes, bytes únicos e economia por
  hardlink; identificação de arquivos grandes.
- Detecção conservadora de duplicatas em estágios (tamanho → hash de conteúdo),
  com confiança explícita, limites de leitura e **nenhuma exclusão**
  (`fp-core::duplicates`).
- Resumo e prévia Markdown de plano com estimativa de espaço adicional
  (`fp-core::report`).
- Varredura controlada com progresso e cancelamento cooperativo, limite de
  erros e truncamento explícito (`fp-core::scanner`).
- Serviço de workspace somente leitura no IPC do desktop: raízes opacas,
  caminhos relativos, snapshots limitados, pesquisa, inventário, duplicatas e
  prévia de plano. Nenhum comando de escrita (`fp-desktop::workspace`).
- Painel "Workspace real" na UI Svelte, com modo de demonstração explícito no
  navegador.
- Testes adversariais de arquivos vazios/grandes, mutação durante o scan,
  symlinks circulares e de escape, nomes não-UTF8, NFC/NFD, colisão de caixa e
  hardlinks.
- Benchmarks de scan/pesquisa/inventário/duplicatas/plano de 100 a 100.000
  arquivos sintéticos.
- Fundação pública: README, LICENSE Apache-2.0, NOTICE, CONTRIBUTING, SECURITY,
  BUILDING, ROADMAP, templates do GitHub e workflow de CI preparado.

### Segurança

- O executor de produção permanece **bloqueado**; `Delete` continua ausente do
  domínio.
- IPC sem caminho absoluto, sem shell, sem rede e sem diálogo; conjunto Tauri
  limitado a `core:default`.
- Dependências auditadas com `cargo audit` (RustSec) e `npm audit`: nenhuma
  vulnerabilidade conhecida no lockfile na data da validação.

## Histórico anterior

As fases M0 e as operações FP-GOV-001, 002, 002A e 002B estão documentadas em
`docs/governance/`, com relatórios e evidências próprios. Este changelog começa
na FP-GOV-003.
