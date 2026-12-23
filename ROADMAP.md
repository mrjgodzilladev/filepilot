# Roadmap

Este roadmap é uma intenção, não uma promessa de data. O que bloqueia cada fase
está explícito. Nenhuma fase destrutiva começa sem as invariantes da anterior.

## M0 — Fundação (concluída, com ressalvas)

Arquitetura, domínio, scanner, planejador, journal, recuperação, UI acessível de
spike e harness experimental. Evidências: `docs/governance/fp-gov-001` e
`fp-gov-002`.

## M1 — Workspace somente leitura (em progresso; formalmente bloqueado)

Objetivo: navegar, pesquisar, inventariar, detectar duplicatas e pré-visualizar
planos sem nenhuma escrita.

Feito nesta linha de trabalho: scanner com limites/cancelamento, consultas,
inventário, duplicatas, prévia, IPC somente leitura, painel na UI.

Ainda bloqueado por condições humanas (C1–C6):
- C1: teste humano com leitor de tela (Orca) aprovado;
- C2: nome público decidido ou codinome autorizado;
- C3: licença confirmada;
- C4: escopo P0 aprovado;
- C5: pesquisa com usuários autorizada/adiada;
- C6: termo G9 assinado.

Além disso: teste no WebKitGTK real, cobertura medida e homologação do
proprietário.

## M2 — Executor de produção (bloqueado)

Pré-requisitos não demonstrados: eliminação/mitigação aceitável de TOCTOU,
lease de claims, política de WAL/arquivo, recuperação comprovada sob falhas
injetadas, aprovação de governança. **Nenhum atalho.**

## M3 — Produto utilizável

Undo verificado, automação por regras, i18n, instalador assinado, atualização,
testes reais em múltiplos sistemas de arquivos e plataformas.

## Fora de escopo atual

- Exclusão definitiva (se um dia existir, deverá passar pela lixeira
  Freedesktop, não por `unlink` direto).
- Sincronização em nuvem.
- Telemetria.
- Windows/macOS sem adaptador próprio e testes reais.

## Critérios para considerar algo "pronto"

1. Teste que falha no comportamento antigo e passa no novo.
2. Nenhuma garantia de segurança reduzida sem registro e aprovação.
3. Evidência reproduzível em `docs/governance/`.
4. Limitações declaradas no README.
