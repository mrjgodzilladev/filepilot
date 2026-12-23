# PRD — Product Requirements Document (fase zero)

- **Produto:** codinome provisório **FilePilot** (nome público pendente; ver `03-naming.md`)
- **Versão:** 0.1 (pré-desenvolvimento)
- **Data:** 2026-12-22
- **Status:** proposta para revisão humana (G2/G7)

---

## 1. Problema

Pessoas acumulam arquivos em Downloads, Desktop, pastas de projeto e dispositivos externos. Ferramentas atuais automatizam bem a classificação, mas falham em três momentos críticos:

1. **Antes:** o usuário não sabe exatamente o que será alterado nem por quê.
2. **Durante:** conflitos, arquivos ainda em download, links, permissões e volumes removíveis produzem resultados parciais e silenciosos.
3. **Depois:** desfazer é limitado, não auditável ou pode ser reaplicado pela própria automação.

## 2. Visão

Uma aplicação desktop **local-first** de organização de arquivos em que a proposta central é **confiança**: conhecer antecipadamente o que muda, por que muda, para onde vai e qual a recuperação possível — com evidência verificável, não promessa.

## 3. Princípios de produto

1. **Nada acontece sem prévia compreensível.** A prévia nunca modifica os arquivos.
2. **Nunca sobrescrever silenciosamente.** Conflito é estado explícito.
3. **O journal é a verdade.** Sucesso, falha, cancelamento e ambiguidade são registrados como são.
4. **Desfazer só quando verificável.** Sem promessa que não possa ser cumprida.
5. **Autorização explícita de raízes.** O app não varre o home inteiro por conta própria.
6. **Local por padrão.** Sem conta, nuvem ou telemetria.
7. **Explicar, não impressionar.** Cada decisão tem uma razão legível.
8. **Sem execução arbitrária no MVP.** Regras são dados, não scripts.

## 4. Público-alvo

- **Prioritário no MVP:** desenvolvedor, designer, usuário power de Downloads, pequena empresa organizando documentos, iniciante cauteloso.
- **Fora do escopo inicial:** administração corporativa multi-usuário, servidores/NAS como alvo de automação, mobile, sincronização em nuvem, edição colaborativa.

Detalhamento em `05-personas-e-jornadas.md`.

## 5. Jobs to be done

1. "Quando meu Downloads vira um depósito, quero separar o que importa sem medo de perder nada."
2. "Quando tenho um projeto com PSD, PNG, fontes e exports, quero que tudo vá para o lugar certo sem quebrar referências."
3. "Quando milhares de fotos estão espalhadas, quero agrupar e mover com segurança, sem duplicar espaço."
4. "Quando uma regra errar, quero ver o que aconteceu e voltar ao estado anterior de forma comprovada."
5. "Quando eu não entendo de automação, quero entender o que a ferramenta vai fazer antes de clicar em executar."

## 6. Fluxos principais

### F1 — Primeiro uso
Bem-vindo → escolher raízes autorizadas → varredura somente-leitura → resumo do que existe → criar regra a partir de exemplos → prévia → selecionar itens → executar → histórico.

### F2 — Prévia
Regra(s) ativa(s) → plano com itens → cada linha mostra origem, destino, regra vencedora, motivo, risco, status (`OK`, `CONFLITO`, `INVÁLIDO`, `CICLO`, `DUPLICATA`) → filtros → seleção → confirmação final com resumo (quantos, quanto espaço, quantos ambíguos).

### F3 — Conflito
Destino existe → comparar origem/destino (nome, tamanho, data, hash quando disponível) → escolher: pular, manter ambos com sufixo, escolher outro destino → decisão registrada por item.

### F4 — Execução
Fila por item → estado em tempo real → falha parcial destacada → nunca mostrar "tudo certo" se algum item falhou → resumo com contagens reais.

### F5 — Histórico e desfazer
Sessão → itens → estado real → selecionar operação elegível → revalidar → desfazer journalado → se algo mudou, recusar e mostrar a diferença.

### F6 — Recuperação
Ao abrir, se houver operações não terminais → assistente de reconciliação → mostrar evidências → usuário decide (não apagar automaticamente quando ambíguo).

## 7. Requisitos funcionais

### P0 (MVP mínimo)

| ID | Requisito | Critério de aceitação |
|---|---|---|
| REQ-F-01 | Selecionar explicitamente raízes autorizadas. | Nenhum caminho fora das raízes pode ser lido ou alterado; tentativa gera erro auditável. |
| REQ-F-02 | Inventariar arquivos com metadados (caminho, tipo, tamanho, mtime, ctime, dev, ino, nlink, symlink). | Varredura somente-leitura; prévia não altera mtime/conteúdo. |
| REQ-F-03 | Motor declarativo de regras (nome/glob/regex, extensão, tamanho, idade, tipo, hash, download incompleto, duplicata). | Mesma entrada ⇒ mesmo plano; regra é dado serializável, nunca código. |
| REQ-F-04 | Prioridade entre regras, detecção de conflito, ciclo e ordem topológica. | Conflitos e ciclos aparecem no plano; cadeia executa na ordem correta. |
| REQ-F-05 | Pré-visualizar sem efeitos colaterais. | Snapshot do diretório idêntico antes/depois da prévia. |
| REQ-F-06 | Explicar cada decisão (regras que casaram, vencedora, destino, risco). | Toda linha tem explicação legível; campo nunca vazio. |
| REQ-F-07 | Selecionar subconjunto de operações para executar. | Itens desmarcados permanecem intocados e fora do journal de execução. |
| REQ-F-08 | Executar movimento/cópia/renomeação controlados, ancorados por descritor e sem sobrescrita. | `renameat2(RENAME_NOREPLACE)` ou protocolo equivalente; nunca substitui destino. |
| REQ-F-09 | Tratar destino existente. | Opções: pular ou manter ambos; substituir fica fora do MVP. |
| REQ-F-10 | Detectar duplicatas exatas por tamanho + hash, diferenciando hardlinks. | Grupo por conteúdo; mesmo inode conta como uma réplica. |
| REQ-F-11 | Journal persistente de operações e eventos. | Toda operação tem estados append-only com timestamps; falhas e ambiguidades incluídas. |
| REQ-F-12 | Recuperação assistida de operações elegíveis. | Desfazer só com destino íntegro e origem ausente; caso contrário, recusa explicada. |
| REQ-F-13 | Configurações, atalhos, idioma (pt-BR/en) e acessibilidade. | Preferências persistem; foco de teclado visível; zoom de texto. |
| REQ-F-14 | Guarda de download incompleto e arquivo em uso. | `.part`, `.crdownload`, `.download`, `.tmp` e arquivo aberto são sinalizados e pulados por padrão. |
| REQ-F-15 | Ignorar por padrão diretórios de sistema/VCS (`node_modules`, `.git`, lixeira). | Lista configurável; nada é movido sem decisão. |

### P1 (primeiro incremento depois do MVP)

| ID | Requisito | Observação |
|---|---|---|
| REQ-F-16 | Movimento entre sistemas de arquivos com protocolo staged. | Copiar → fsync → verificar → publicar sem sobrescrita → journal → remover origem; ambiguidade explícita. |
| REQ-F-17 | Criação explícita de diretórios de destino como passo do plano. | Registrada no journal; nunca implícita. |
| REQ-F-18 | Exportar plano (JSON/CSV) e histórico. | Para auditoria e integração.
| REQ-F-19 | Detecção de duplicatas integrada ao fluxo de organização (grupos, candidatos a manter). | Depende de índice de hash.
| REQ-F-20 | Regras com conteúdo (texto de PDF/DOCX) e EXIF. | Requer parsers; analisar risco de arquivos maliciosos.
| REQ-F-21 | Agendamento e execução supervisionada. | Só depois de journal/undo estáveis.
| REQ-F-22 | Suporte a múltiplos workspaces/perfis.

### P2 (futuro)

- Deduplicação por reflink (somente após análise de risco).
- Regras compartilháveis/importáveis com assinatura.
- Integração com gerenciadores de arquivos (abrir no Dolphin/Explorer).
- Windows e macOS como alvos suportados.
- Tradução para mais idiomas.
- CLI/headless para servidores domésticos.

### Fora do escopo (explícito)

- Exclusão permanente e "limpeza automática destrutiva".
- Execução arbitrária de scripts/shell/Python.
- Automação irrestrita de diretórios inteiros sem autorização.
- Classificação por IA em nuvem, sincronização externa, conta obrigatória.
- Substituir o gerenciador de arquivos do sistema.
- Backup/sincronização contínua (pode haver integração futura, não é o produto).

## 8. Requisitos não funcionais

| ID | Requisito | Meta / critério |
|---|---|---|
| REQ-NF-01 | Local-first e privacidade. | Nenhuma chamada de rede em runtime normal; sem telemetria; dados em diretório do usuário. |
| REQ-NF-02 | Não destrutivo. | Nenhuma exclusão permanente no MVP; lixeira do sistema só com confirmação explícita, se houver. |
| REQ-NF-03 | Consistência após falha. | `kill -9` em qualquer ponto ⇒ journal reconciliável, nenhum conteúdo perdido, nenhum estado ambíguo escondido. |
| REQ-NF-04 | Desempenho. | 10.000 arquivos: planejar+executar em < 10 s em SSD; RSS < 300 MB (alvo de produto; PoC Python mediu 4,45 s/57 MB para arquivos minúsculos). |
| REQ-NF-05 | Responsividade da UI. | Nenhuma operação de I/O longa no thread de UI; progresso cancelável. |
| REQ-NF-06 | Acessibilidade. | WCAG 2.2 AA na webview; navegação por teclado; leitor de tela testado; contraste; zoom 200%. |
| REQ-NF-07 | Plataforma. | Linux/Wayland (KDE) primeiro; arquitetura portável para Windows/macOS.
| REQ-NF-08 | Segurança de IPC. | Capabilities mínimas; comandos um a um; sem shell; validação no lado Rust.
| REQ-NF-09 | Journal durável. | SQLite local (nunca em pasta sincronizada/rede), `synchronous=FULL`, WAL; corrupção detectada.
| REQ-NF-10 | Recuperabilidade. | Toda operação elegível tem inverso journalado; as não elegíveis são marcadas como tal antes da execução.
| REQ-NF-11 | Observabilidade. | Log estruturado; exportar diagnóstico com caminhos redigidos.
| REQ-NF-12 | Internacionalização. | Textos externos ao código; pt-BR e en no MVP.
| REQ-NF-13 | Acessibilidade de mídia. | `prefers-reduced-motion` respeitado; animações opcionais.

## 9. Invariantes de segurança (do briefing) e onde são cobertos

| # | Invariante | Requisito | Evidência no PoC |
|---|---|---|---|
| 1 | Prévia não modifica. | REQ-F-05 | S01 |
| 2 | Nenhuma operação escapa das raízes. | REQ-F-01 | S06, S08 |
| 3 | Nenhuma sobrescrita silenciosa. | REQ-F-08/09 | S03, S04, S07 |
| 4 | Plano revalidado imediatamente antes da execução. | REQ-F-08 | S05, S08, X03, X08 |
| 5 | Mudanças após prévia invalidam. | REQ-F-08 | S05, S10, S11 |
| 6 | Identidade por conteúdo ≠ identidade por nome. | REQ-F-10 | S13 |
| 7 | Hard links explícitos. | REQ-F-10 | S13, S14 |
| 8 | Symlinks não autorizados rejeitados. | REQ-F-01 | S06, S07 |
| 9 | Falha parcial ≠ sucesso integral. | REQ-F-11/12 | X02, X05, S12 |
| 10 | Nenhuma promessa de desfazer sem prova. | REQ-F-12 | S10, S11 |
| 11 | Histórico representa estados reais. | REQ-F-11 | X05, X06, X17 |
| 12 | Operações destrutivas ausentes ou bloqueadas. | REQ-NF-02 | Escopo |

## 10. Métricas de sucesso (a validar)

**Segurança (não negociáveis):**
- 0 casos de perda silenciosa de conteúdo em beta.
- 100% das operações executadas com estado final terminal no journal.
- 100% dos desfazer oferecidos previamente revalidados.

**Adoção (hipóteses a medir):**
- Tempo até a primeira prévia útil < 10 min.
- % de planos pré-visualizados que são executados (sinal de confiança, não de fricção).
- % de usuários que voltam na semana seguinte.
- Nº de itens organizados por semana.
- Taxa de conflitos resolvidos sem abandono.

Nenhuma dessas métricas foi medida; são metas de produto, não resultados.

## 11. Questões abertas para o proprietário

1. Público inicial: power users/devs ou pequenas empresas?
2. Movimento entre FS entra no MVP ou no primeiro incremento? (Recomendação: primeiro incremento.)
3. Automação agendada entra no MVP? (Recomendação: não.)
4. Regras por conteúdo (PDF/EXIF) no MVP? (Recomendação: P1.)
5. Modelo de sustentação: doações, patrocínio, edição paga opcional?
6. Nome público (ver `03-naming.md`).
7. Licença (ver ADR-0006).
8. Stack (ver ADR-0001).
