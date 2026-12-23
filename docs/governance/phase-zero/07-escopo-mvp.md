# Escopo e exclusões do MVP

- **Data:** 2026-12-22
- **Versão-alvo:** MVP v0.1 (primeira release pública utilizável)
- **Estratégia recomendada:** **B — sugestões e revisão primeiro, automação supervisionada depois** (comparação completa em `15-avaliacao-v1-v4.md`).

## 1. Definição do MVP

O MVP é uma aplicação desktop local-first que:

1. recebe raízes autorizadas;
2. inventaria e classifica arquivos por metadados;
3. aplica regras declarativas com prioridade e detecção de conflito;
4. mostra uma prévia explicada, item por item, sem tocar nos arquivos;
5. executa um subconjunto escolhido de movimentos/cópias/renomeações no mesmo sistema de arquivos, sem sobrescrever;
6. registra tudo em journal durável;
7. oferece desfazer **somente quando verificado**.

**Não** é: um substituto do gerenciador de arquivos, um limpador de disco, um sincronizador, um backup ou um executor de scripts.

## 2. Dentro do MVP (P0)

- Seleção explícita de raízes e exclusões.
- Varredura local somente-leitura com metadados e classificação por tipo real.
- Regras declarativas: nome, extensão, tamanho, idade, tipo, hash de duplicata, download incompleto.
- Prioridade, conflito, ciclo e ordem topológica.
- Prévia sem efeitos colaterais com explicação por item.
- Filtros e seleção de itens.
- Execução no mesmo FS com `RENAME_NOREPLACE`, revalidação e journal.
- Conflito de destino: pular ou manter ambos.
- Duplicatas exatas por tamanho + hash, com hardlink tratado como uma réplica.
- Histórico de sessões/itens/eventos.
- Desfazer verificado, com recusa explicada.
- Configurações, atalhos, pt-BR/en, acessibilidade de teclado, foco, contraste e zoom.
- Sem rede, sem telemetria, sem conta, sem exclusão permanente.

## 3. Fora do MVP

| Item | Motivo | Condição para reconsiderar |
|---|---|---|
| Movimento entre FS | Risco de ambiguidade; requer protocolo staged maduro. | Journal/undo estáveis + testes com USB real + ADR-0005 revisada. |
| Agendamento/automação em tempo real | Pode repetir erro sem supervisão. | Estratégia B validada e limite de execução por sessão. |
| Regras por conteúdo (PDF/DOCX) e EXIF | Parsers aumentam superfície de ataque. | Análise de risco de arquivos maliciosos + sandbox de parsing. |
| Exclusão permanente | Invariante nº 12. | Não no MVP; talvez nunca. |
| Scripts/shell/Python inline | RCE e imprevisibilidade. | Provavelmente nunca; se houver, sandbox e consentimento explícito. |
| Deduplicação por reflink | Risco de corrupção. | Evidência de segurança e opt-in avançado. |
| Sincronização em nuvem | Produto diferente e privacidade. | Não. |
| Windows/macOS suportados | Custo de semântica de FS. | Após Linux estável. |
| Múltiplos usuários/perfis | Complexidade de isolamento. | Depois de P1. |
| CLI/headless | Superfície extra. | P2. |

## 4. Definition of Ready (para começar a implementar)

- [ ] Nome público aprovado (ou decisão explícita de manter codinome interno).
- [ ] Licença aprovada (ADR-0006).
- [ ] Stack aprovada (ADR-0001).
- [ ] Escopo P0 aprovado (este documento).
- [ ] Invariantes de segurança aceitos como critérios de aceitação.
- [ ] Ambiente de desenvolvimento reprodutível (versões fixadas só depois de verificação).
- [ ] Política de dados de teste (fixtures fictícias) acordada.

## 5. Definition of Done / critério de release do MVP

1. Todos os REQ-F P0 implementados e rastreados (matriz de rastreabilidade).
2. Testes: unidade + integração + fault injection + propriedades para o executor; E2E de UI para os fluxos F1–F5.
3. Nenhum cenário de perda de dados reprovado. Qualquer falha de journal é bug bloqueante.
4. Wayland/KDE validado na máquina do proprietário.
5. Acessibilidade: navegação completa por teclado, foco visível, contraste AA, leitor de tela testado em pelo menos um ambiente.
6. Documentação: manual do usuário (pt-BR/en), página de limitações e modelo de segurança.
7. Instalador/pacote reproduzível e assinado quando aplicável.
8. Revisão humana V1–V4 e G7 autorizada.

## 6. Fatias verticais propostas

| Fatia | Conteúdo | Saída verificável |
|---|---|---|
| M0 Fundação | Domínio, journal SQLite, primitivas ancoradas, fixtures, CI. | Testes de journal e de containment verdes. |
| M1 Só leitura | Scanner, metadados, classificadores, regras, prévia explicada. | 10k arquivos previstos sem escrita; S01, S09. |
| M2 Execução segura | Executor mesmo FS, conflitos, journal, histórico. | S02–S08, S13, S14, X01, X03, X05. |
| M3 Recuperação | Desfazer verificado, reconciliação, UI de ambiguidade. | S10–S12, X06, X17. |
| M4 Desempenho e concorrência | Lotes, cancelamento, escala. | X08, X13–X16, X18. |
| M5 Duplicatas e polimento | Grupos de duplicatas, acessibilidade, i18n, pacote. | Fluxos F1–F5 completos. |
| M6 (P1) Entre FS e automação | Protocolo staged, agendamento supervisionado. | S12/X19 na implementação real + novos testes. |

## 7. Suposições

- Usuário único por máquina (sem multiusuário concorrente nas mesmas pastas).
- Sistema de arquivos local POSIX no MVP (Linux). Windows/macOS exigem novo estudo de semântica.
- O usuário entende o que é uma pasta e aceita revisar antes de executar.
- Arquivos são majoritariamente regulares; tipos especiais são rejeitados por padrão.
- O journal fica em diretório local gravável do usuário.

## 8. Condições para expandir o escopo

- Evidência real de usuários (não apenas hipótese) de que o recurso é bloqueante.
- ADR nova com análise de risco.
- PoC ou teste de falha demonstrando segurança.
- Revisão V4 sem risco impeditivo.
