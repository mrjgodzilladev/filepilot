# Matriz de funcionalidades

- **Data:** 2026-12-22
- **Legenda:** P0 = MVP mínimo; P1 = primeiro incremento; P2 = futuro; OUT = fora do escopo.
- **Regra:** P0 só entra se puder ser entregue com segurança verificável. "Muita gente quer" não basta.

## 1. Capacidades do briefing

| # | Capacidade | Classe | Por quê | Depende de | Risco principal | Concorrentes |
|---|---|---|---|---|---|---|
| 1 | Seleção explícita de pastas autorizadas | **P0** | Base de containment e consentimento. | — | Usuário autorizar raiz errada. | Hazel/File Juggler/Mouzi têm; organize por configuração. |
| 2 | Inventário local de arquivos | **P0** | Sem inventário não há prévia. | 1 | Volume e permissões. | Todos. |
| 3 | Scanner de metadados | **P0** | Tipo real, tamanho, datas, inode, link count. | 2 | Metadados mentirem / mudarem. | fclones faz parte. |
| 4 | Motor declarativo de regras | **P0** | Núcleo da proposta; regra como dado, não código. | 2,3 | Complexidade de DSL. | organize, Hazel, File Juggler. |
| 5 | Prioridade e conflitos entre regras | **P0** | Sem isso, regras contraditórias produzem surpresa. | 4 | Ciclos e ordem de execução. | Raro/parcial. |
| 6 | Pré-visualização sem efeitos colaterais | **P0** | Invariante nº 1. | 2,4 | Vazamento de escrita na prévia. | organize (`sim`), Hazel preview, fclones dry-run. |
| 7 | Explicação individual das decisões | **P0** | Diferencial de confiança. | 4,5,6 | Explicação genérica/opaca. | Parcial em logs. |
| 8 | Seleção de operações a executar | **P0** | Controle granular, reduz medo. | 6 | Seleção inconsistente. | Parcial em GUIs. |
| 9 | Movimento, cópia e renomeação controlados | **P0** | Ação real. | 7,8 | TOCTOU, colisões. | Todos. |
| 10 | Tratamento de destinos existentes | **P0** | Invariante nº 3. | 9 | Sobrescrita acidental. | Hazel/BRU/organize parcial. |
| 11 | Identificação de duplicatas exatas | **P0** | Alto valor e segurança (não mover o mesmo). | 3 | Hash lento; hardlink confundido. | fclones, Czkawka, organize. |
| 12 | Histórico persistente de operações | **P0** | Invariante nº 11. | 9 | Corrupção do journal. | Mouzi (SQLite), Hazel Revert. |
| 13 | Recuperação assistida de operações elegíveis | **P0** | Invariante nº 10. | 12 | Prometer demais. | Parcial. |
| 14 | Configurações, atalhos, idioma, acessibilidade | **P0** | Requisito de qualidade e inclusão. | — | A11y só com teste real. | Variável. |
| 15 | Detecção de download incompleto / arquivo em uso | **P0** | Evita o erro mais irritante. | 3 | Falso negativo. | Mouzi teve bugs; organize tem filtro. |
| 16 | Exclusões padrão (VCS/build/lixeira) | **P0** | Segurança e desempenho. | 2 | Excluir demais. | Sim. |
| 17 | Movimento entre sistemas de arquivos (staged) | **P1** | Necessário para HD externo, mas alto risco. | 9,12 | Ambiguidade após publicar. | mv/gerenciadores. |
| 18 | Criação explícita de diretórios de destino | **P1** | Conforto; registrar no journal. | 9 | Efeito colateral. | Sim. |
| 19 | Exportar plano/histórico (JSON/CSV) | **P1** | Auditoria e integração. | 6,12 | Privacidade dos caminhos. | Parcial. |
| 20 | Duplicatas integradas ao fluxo de organização | **P1** | Unifica detecção e ação. | 11 | UI complexa. | Não integrado. |
| 21 | Regras por conteúdo (PDF/DOCX) e EXIF | **P1** | Valor para documentos/fotos. | 4 | Arquivos maliciosos; parsers. | organize, File Juggler, Hazel. |
| 22 | Agendamento / automação supervisionada | **P1** | Produtividade, mas perigoso. | 12,13 | Aplicar regra errada repetidamente. | Hazel, File Juggler, Mouzi. |
| 23 | Múltiplos workspaces/perfis | **P1** | Empresa + pessoal. | 1,14 | Isolamento. | Parcial. |
| 24 | Deduplicação por reflink | **P2** | Economia de espaço, risco alto. | 11 | FCL-02. | fclones. |
| 25 | Regras compartilháveis assinadas | **P2** | Ecossistema. | 4,12 | Supply chain de regras. | Não. |
| 26 | Integração com gerenciador de arquivos | **P2** | Conforto. | 14 | Plataforma. | Hazel/Finder. |
| 27 | Windows/macOS suportados | **P2** | Mercado, mas custo alto. | Arquitetura | Semântica de FS diferente. | Hazel/File Juggler. |
| 28 | CLI/headless | **P2** | Servidores domésticos. | 4,9,12 | Superfície extra. | organize. |
| 29 | Exclusão permanente | **OUT** | Invariante nº 12. | — | Perda irreversível. | Hazel/DropIt. |
| 30 | Execução arbitrária de scripts/shell | **OUT** | Superfície de ataque e imprevisibilidade. | — | RCE. | Hazel/organize/DropIt. |
| 31 | Automação irrestrita de diretórios | **OUT** | Consentimento e containment. | — | Varredura do home inteiro. | Hazel. |
| 32 | Classificação em nuvem / IA remota | **OUT** | Privacidade. | — | Privacidade. | Não no domínio. |
| 33 | Sincronização externa / backup contínuo | **OUT** | Produto diferente. | — | Escopo. | rclone/sync. |
| 34 | Telemetria | **OUT** | Privacidade; pode ser opt-in futuro com consentimento. | — | Privacidade. | Comum. |
| 35 | Conta obrigatória | **OUT** | Local-first. | — | Adoção. | Não no domínio. |

## 2. Detalhe das capacidades P0 críticas

### 2.1 Motor de regras (P0)

- **Modelo:** condição = predicado tipado; ação = `move`, `copy`, `rename` (sem `delete` no MVP).
- **Determinismo:** mesma entrada + mesmas regras ⇒ mesmo plano.
- **Sem código:** nada de shell/Python no MVP. Template de caminho é limitado a placeholders documentados.
- **Explicação:** toda decisão carrega `matched_rules`, `winner`, `reason`, `destination`, `risk`.

### 2.2 Prioridade e conflitos (P0)

- Prioridade numérica explícita; empate com destinos diferentes = conflito que exige decisão humana.
- Detecção de ciclo e ordem topológica; cadeias são executadas em ordem segura.
- Duplicidade de origem/destino normalizada (Unicode NFC e caixa) é sinalizada.

### 2.3 Prévia (P0)

- Somente leitura; nenhum `mkdir`, `rename`, `truncate` na fase de plano.
- Filtros por status, tamanho, tipo, regra, pasta.
- Agregação: quantos OK, conflitos, inválidos, ciclos, duplicatas, bytes a mover.

### 2.4 Execução (P0)

- Revalidação por item imediatamente antes da ação.
- `renameat2(RENAME_NOREPLACE)` no mesmo FS.
- Journal antes de ações irreversíveis.
- Estados terminais obrigatórios: COMMITTED, FAILED, ABORTED, CANCELLED, AMBIGUOUS_*.

### 2.5 Recuperação (P0)

- Só oferece desfazer de operação COMMITTED.
- Revalida destino (conteúdo) e origem (ausência).
- Recusa com motivo legível.
- Desfazer é nova operação journalada.

## 3. Critérios de pronto por classe

| Classe | Critério de pronto |
|---|---|
| P0 | Requisito implementado, testes automatizados de unidade + integração, cenário PoC correspondente reproduzido na implementação real, UX revisada, documentação de usuário, acessibilidade básica verificada. |
| P1 | P0 estável; ADR de risco; testes de falha; opt-in explícito; documentação de limitações. |
| P2 | Só com demanda comprovada e ADR nova. |
| OUT | Reavaliação exige decisão humana explícita e revisão dos invariantes de segurança. |
