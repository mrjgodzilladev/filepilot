# 15 — Orca human protocol

- **Data:** 2026-12-22
- **Objetivo:** homologar, por um humano, a acessibilidade do spike Tauri/WebKitGTK em Wayland/KDE com o leitor de tela Orca.
- **Status:** **NÃO EXECUTADO**. Nenhum participante humano realizou este protocolo. Nada aqui é resultado.

## 1. Pré-requisitos

- Sessão Wayland/KDE na máquina do proprietário.
- Orca 51.2 (ou superior) e AT-SPI 2.62+.
- Teclado físico e áudio (ou Braille) para o participante.
- App Tauri compilado; Vite em execução se for build de debug (`devUrl`).
- Ambiente de fixtures fictícias; nenhum arquivo pessoal necessário.
- Consentimento do participante; gravação somente com opt-in.

## 2. Preparação do ambiente

```bash
# 1. Habilitar a ponte de acessibilidade na sessão (estado transitório)
gdbus call --session --dest org.a11y.Bus --object-path /org/a11y/bus \
  --method org.freedesktop.DBus.Properties.Set org.a11y.Status IsEnabled '<true>'

# 2. Iniciar o Orca
orca --replace --debug-file /tmp/orca-fp-gov-002.log &

# 3. Iniciar o frontend (debug) em um terminal
cd apps/desktop && npm run dev

# 4. Em outro terminal, iniciar o app
./target/debug/fp-desktop

# 5. Ao final
# fechar o app; encerrar o Orca; parar o Vite
```

## 3. Perfil do participante

- Pessoa que usa leitor de tela no dia a dia (de preferência Orca) ou pessoa com baixa visão que use ampliação.
- Sem relação com o desenvolvimento.
- Consentimento informado; pode encerrar a qualquer momento.
- Não é necessário ser especialista em acessibilidade.

## 4. Fluxos e tarefas

| ID | Tarefa | Resultado esperado |
|---|---|---|
| F1 | Abrir o app e descrever o que vê. | Janela, título e conteúdo principal anunciados. |
| F2 | Navegar até a tabela e ler 3 linhas (nome, tamanho, situação, regra). | Cabeçalhos e conteúdo das células anunciados; nenhuma célula muda. |
| F3 | Ir até a árvore de pastas e expandir/colapsar uma pasta. | Itens e estado expandido/grupo anunciados. |
| F4 | Na lista longa, descer 5 itens e ler. | Item atual anunciado; posição (por exemplo, "item X de 5.000") quando disponível. |
| F5 | Abrir "Resolver conflito" pelo teclado. | Diálogo anunciado com título e descrição; foco entra no diálogo. |
| F6 | Selecionar um rádio e fechar com Escape. | Rádio selecionado anunciado; diálogo fecha; foco volta ao botão que o abriu. |
| F7 | Aumentar o texto para 200% e navegar. | Nenhum conteúdo cortado; foco visível. |
| F8 | Ativar alto contraste. | Texto legível; nenhum estado depende só de cor. |
| F9 | Redimensionar a janela para largura estreita. | Layout reorganiza; nada inacessível. |
| F10 | Tentar usar atalhos (Tab, setas, Espaço, Enter). | Nenhum atalho preso ou conflitante; foco nunca desaparece. |

## 5. Critérios de aprovação

Considerar **APTO COM RESSALVAS** se:

1. Todas as tarefas F1–F6 forem concluídas sem ajuda; e
2. Nenhum bloqueio crítico: perder foco sem recuperação, não conseguir abrir/fechar o diálogo, não ouvir o conteúdo essencial da tabela.
3. F7–F10 podem ter ressalvas registradas.

Considerar **REPROVADO** se:

- O conteúdo principal não for anunciado; ou
- O diálogo não for anunciado ou prender o foco; ou
- A tabela for inutilizável por leitor de tela mesmo com navegação por teclado; ou
- O app não responder a teclado.

**Nunca** aprovar apenas porque o Orca emitiu algo: avaliar a compreensão do participante.

## 6. Formulário de observação

```
Participante: P__ (anonimizado)
Data/hora:
Orca / AT-SPI / WebKitGTK / kernel:
Tarefa: F__
Concluiu: ( ) sim  ( ) sim com ajuda  ( ) não
Tempo:
Falas relevantes:
Dificuldades:
Severidade: ( ) crítica ( ) alta ( ) média ( ) baixa
Evidência (log/trecho):
```

## 7. Procedimento de reprodução de falhas

1. Anotar a tarefa e o passo exato.
2. Repetir com o mesmo ambiente.
3. Capturar a árvore AT-SPI:
   ```bash
   python3 docs/governance/fp-gov-001/evidence/scripts/atspi_dump.py fp-desktop 500 12
   ```
4. Capturar a fala do Orca com `--debug-file` e filtrar `SPEECH OUTPUT`.
5. Se possível, capturar vídeo/áudio **somente com consentimento**.
6. Abrir um registro no `31-RISK-REGISTER.md` ou issue interna com:
   passos, esperado, observado, severidade, ambiente, evidência.

## 8. O que este protocolo não prova

- Conformidade WCAG integral.
- Funcionamento com NVDA/JAWS/VoiceOver.
- Funcionamento em outras distros ou em X11.
- Que o produto é acessível para todas as deficiências.

## 9. Resultado

**PENDENTE DE HOMOLOGAÇÃO HUMANA.** O campo abaixo só pode ser preenchido por uma pessoa após a sessão:

```
Resultado: ( ) APTO  ( ) APTO COM RESSALVAS  ( ) REPROVADO
Participante:
Data:
Observações:
```
