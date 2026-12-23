# 14 — Protocolo curto de acessibilidade humana

- **Data:** 2026-12-23
- **Natureza:** roteiro para uma pessoa futura. **Não foi executado.** Nenhum
  resultado humano é declarado por automação ou por IA.

## 1. Pré-requisitos

- Sessão Wayland/KDE do proprietário, Orca 51.2+, AT-SPI 2.62+, teclado e áudio
  (e Braille, se disponível).
- Participante consentido, idealmente familiarizado com leitor de tela.
- App iniciado com uma raiz sintética (nunca dados pessoais):
  `FP_WORKSPACE_ROOTS=/tmp/opencode/fp-a11y cargo run -p fp-desktop`
- Vite rodando em modo dev, ou bundle de release.

## 2. Ponte de acessibilidade

```bash
gdbus call --session --dest org.a11y.Bus --object-path /org/a11y/bus \
  --method org.freedesktop.DBus.Properties.Set org.a11y.Status IsEnabled '<true>'
orca --replace --debug-file /tmp/orca-fp-003b.log &
```

## 3. Tarefas (F1–F8)

| # | Tarefa | Critério de sucesso |
|---|---|---|
| F1 | Navegar até o painel “Workspace real” só com teclado | Foco visível e nome do painel anunciado |
| F2 | Selecionar a raiz autorizada | Nome curto e ID anunciados; nenhum caminho absoluto |
| F3 | Iniciar varredura | Estado “iniciada” anunciado uma vez, sem spam |
| F4 | Observar progresso | Leitura não interrompe a navegação; valores compreensíveis |
| F5 | Cancelar varredura | Resultado (cancelada/concluída) anunciado corretamente |
| F6 | Pesquisar por nome e extensão | Resultados e contagem anunciados |
| F7 | Ler a tabela de resultados | Cabeçalhos com escopo, célula a célula |
| F8 | Gerar prévia do plano | Texto legível, com “nenhuma alteração” compreendida |

Aprovação: F1–F6 sem ajuda, sem bloqueio crítico. F7–F8 avaliadas como
“compreensível” ou registradas como falha.

## 4. O que registrar

- Versão do Orca, do WebKitGTK e do app (commit).
- Por tarefa: conseguiu / conseguiu com ajuda / falhou; anúncio ouvido; tempo.
- Falhas de nome acessível, foco, ordem, spam de anúncio ou contraste.
- Termo assinado pela pessoa. Nenhum resultado vale se preenchido por IA.

## 5. Estado atual

Automação: axe 0 violações sérias/críticas nos estados avaliados; teclado
coberto por Playwright; app real exercitado por WebDriver. **Isso não é
avaliação humana.** C1 continua parcial.
