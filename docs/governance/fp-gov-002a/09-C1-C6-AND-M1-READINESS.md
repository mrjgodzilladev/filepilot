# 09 — Matriz C1–C6 e prontidão de M1

- **Data:** 2026-12-22
- **Fonte literal:** `docs/governance/fp-gov-002/33-M1-RECOMMENDATION.md` §2. Nenhuma condição foi reformulada para facilitar aprovação.
- **Regra herdada:** "Se qualquer condição não for atendida, a recomendação é NO-GO."
- **M1 não foi iniciado e esta proposta não o inicia.**

## 1. Matriz C1–C6

| ID | Requisito original (literal) | Justificativa | Evidências disponíveis | Status | Bloqueios | Dependência humana | Próxima ação |
|---|---|---|---|---|---|---|---|
| **C1** | "Teste humano com Orca aprovado (ou stack de apresentação trocada)." | Automatizado ≠ AT-SPI ≠ humano. | AT-SPI, fala real do Orca, axe, teste Qt; **nenhum teste humano**. Protocolo pronto. | **PARCIALMENTE ATENDIDA** (parte automatizada feita; requisito humano não) | A11y do WebKitGTK; sem teclado real injetável | **Sim** (proprietário + participante) | Executar `15-ORCA-HUMAN-PROTOCOL` (comandos em §3) e preencher o termo |
| **C2** | "Nome público decidido (ou autorização explícita para manter codinome em M1 interno)." | Identidade pública e material. | Sortanchor/Quaystone/Folderledger avaliados e reverificados; nenhum homologado. | **PENDENTE DE DECISÃO HUMANA** | Escolha estética/estratégica; busca de marca não feita | **Sim** | Proprietário escolher ou autorizar codinome interno |
| **C3** | "Licença confirmada (Apache-2.0 ou outra)." | Distribuição e contribuição. | SBOM gerado; nenhuma incompatibilidade conhecida; sem revisão jurídica. | **PENDENTE DE DECISÃO HUMANA** | Nenhum bloqueio técnico; falta aprovação | **Sim** | Confirmar Apache-2.0 ou alternativa |
| **C4** | "Escopo P0 aprovado." | Evitar crescimento de escopo. | P0 em `phase-zero/07-escopo-mvp.md`; M1 delimitado a scan/regras/prévia/UI leitura. | **PENDENTE DE DECISÃO HUMANA** | Nenhum | **Sim** | Aprovar ou ajustar o P0 |
| **C5** | "Pesquisa com usuários autorizada; executada ou explicitamente adiada com justificativa." | Validar demanda/dor. | Protocolo pronto; **nenhum participante**; sem autorização. | **NÃO ATENDIDA** | Falta autorização; recrutamento | **Sim** | Autorizar, adiar com justificativa ou cancelar |
| **C6** | "G9 assinado." | Decisão final do proprietário. | Termo em `34-HUMAN-HOMOLOGATION-PACKET` §6. | **PENDENTE DE DECISÃO HUMANA** | Depende de C1–C5 | **Sim** | Assinar somente após C1–C5 |

**Consequência formal:** nenhuma condição está plenamente atendida; **M1 permanece bloqueado** pela própria regra de `33`. Isso não é uma opinião dos conselhos: é a aplicação da regra herdada.

## 2. Condições que merecem revisão formal (proposta, não alteração)

| ID | Problema | Proposta ao proprietário |
|---|---|---|
| C1 | É binária, mas mistura automatizado e humano. | Dividir em C1a (evidência automatizada AT-SPI/Orca registrada) e C1b (teste humano aprovado). C1a já estaria atendida. |
| C5 | Exige execução **ou** adiamento justificado, mas nem a autorização existe. | Reformular para "autorizada e agendada, ou explicitamente adiada com justificativa registrada". |
| C2/C3 | Podem ser contornadas por decisão explícita (codinome, licença provisória). | Manter, deixando claro que a decisão do proprietário é suficiente. |

Nenhuma alteração foi aplicada.

## 3. Roteiro curto do teste humano (Orca)

Pré-requisitos: sessão Wayland/KDE do proprietário, Orca 51.2+, AT-SPI 2.62+, teclado e áudio/Braille, participante consentido.

```bash
# 1) Ponte de acessibilidade na sessão
gdbus call --session --dest org.a11y.Bus --object-path /org/a11y/bus \
  --method org.freedesktop.DBus.Properties.Set org.a11y.Status IsEnabled '<true>'

# 2) Orca com log
orca --replace --debug-file /tmp/orca-fp-gov-002a.log &

# 3) Frontend (terminal 1)
cd apps/desktop && npm run dev

# 4) App (terminal 2) — binário debug já existente
./target/debug/fp-desktop
```

Tarefas F1–F10 de `15-ORCA-HUMAN-PROTOCOL`; aprovação exige F1–F6 sem ajuda e sem bloqueio crítico. Ao final: fechar app, `kill %1` (Orca) e Ctrl+C no Vite. Resultado só vale se preenchido por uma pessoa.

## 4. Proposta de decomposição de M1 (somente leitura)

Escopo fixado: scan, regras, prévia explicada, UI somente leitura, estados/erros. **Sem executor de produção, sem automação, sem delete, sem entre-FS.**

| Etapa | Objetivo | Dependências | Critérios de aceitação | Testes | Riscos | Evidência esperada | Condição de interrupção |
|---|---|---|---|---|---|---|---|
| M1.1 | Scanner pronto para fluxo: exclusions, limites, erros tipados, truncamento | M0 | 100k em ≤1 s; nenhum fd vazando sob limite 64; erros por entrada | m0_matrix + novo teste de limite | R-18 | bench + log | perda de entrada silenciosa |
| M1.2 | Planner ligado a sonda real e a todos os `PlanStatus` | M1.1 | cada status tem fixture e explicação | matriz de status | R-15 | tabela status→teste | status sem produtor ou sem teste |
| M1.3 | Integração do motor de regras com decisões explicadas | M1.2 | conflito, prioridade e empate determinísticos | property-based | R-01 | relatório de regras | decisão depende de ordem de hash |
| M1.4 | Serviço de prévia (IDs opacos, sem caminhos no IPC) | M1.2 | payload inválido rejeitado; não-UTF8 preservado por ID | contrato IPC + validação | R-21/R-37 | contrato por comando | qualquer caminho absoluto aceito |
| M1.5 | Shell de UI somente leitura (D1 base, D2 onboarding) | M1.4 | estados 1–12, 16, 17; zero comando de escrita | Playwright + axe | R-10/R-29 | screenshots + axe | qualquer comando de FS no IPC |
| M1.6 | Tabela e árvore virtualizadas com nomes acessíveis | M1.5 | 100k linhas; teclado completo; célula nomeada | Playwright + AT-SPI | R-10/R-33 | árvore AT-SPI | linha não anunciável sem mitigação |
| M1.7 | Estados de erro/limite: permissão, caminho longo, não-UTF8, truncado | M1.5 | cada erro tem mensagem e próximo passo | testes de UI | R-25 | catálogo de erros | erro engolido |
| M1.8 | Evidência e gates: cobertura, `cargo-deny`, SBOM, docs, revisão do proprietário | todas | cobertura medida; nenhum gate crítico aberto | CI | R-20/R-31 | relatório de gates | C1–C6 não atendidas |

Cada etapa é pequena o bastante para uma revisão. A ordem pode ser paralelizada em M1.1/M1.4 (backend) e M1.5 (UI sobre dados fictícios), mas M1.6 depende de M1.5 e M1.2.

## 5. Definição de pronto de M1

- Nenhuma escrita em arquivos; IPC sem caminho absoluto, sem shell, sem rede.
- Todos os estados de erro conhecidos representados e explicados.
- Acessibilidade por teclado verificada e teste humano registrado (ou pendência explícita aceita pelo proprietário).
- Cobertura medida e documentada.
- C1–C6 atendidas ou decisão formal do proprietário em contrário.

## 6. O que M1 não é

Não é o MVP completo: não executa movimentos, não faz undo real, não inclui duplicatas, i18n completa, instalador nem empacotamento.
