# 01 — Operation charter (FP-GOV-002)

- **Projeto:** FilePilot (codinome interno)
- **Autoridade final:** MRJGodzilla
- **Milestone:** M0 (M1 **bloqueado**)
- **Natureza:** engenharia, investigação, experimentação, validação e governança
- **Data:** 2026-12-22

## 1. Missão

Determinar, com evidência reproduzível, se a fundação existente sustenta M1, sem tratar a operação como implementação convencional de funcionalidades. O objetivo é qualidade de decisão e redução de risco, não volume de código.

## 2. Escopo autorizado

- Auditoria independente da fundação FP-GOV-001.
- Segurança e integridade do filesystem engine em fixtures isoladas.
- Journal, persistência e recovery.
- Benchmarks e escalabilidade.
- Acessibilidade e comparação de stack (prioritário).
- Product discovery, concorrentes e preparação de pesquisa humana.
- Naming e identidade (nova rodada).
- Três direções visuais e protótipos com dados fictícios.
- Simulações e governança V1–V4.
- Licenciamento, SBOM e pacote de evidências.

## 3. Não autorizado / proibido

1. Iniciar M1.
2. Executor de produção.
3. Operações destrutivas em arquivos pessoais.
4. Habilitar movimento entre FS no produto.
5. Automação de filesystem no MVP.
6. Commits, tags, releases, push ou repositório remoto.
7. Publicação do projeto.
8. Alterar decisões anteriores silenciosamente.
9. Remover testes para obter resultados favoráveis.
10. Reduzir durabilidade para melhorar benchmark.
11. Fixtures com dados pessoais.
12. Enviar código/dados privados a serviços externos.
13. Instalação global ou mudança de configuração do sistema sem autorização.
14. `sudo` sem autorização explícita.
15. Inventar entrevistas/participantes/validação humana.
16. Apresentar conselhos simulados como pessoas reais.
17. Declarar WCAG só com axe.
18. Declarar segurança absoluta.
19. Ocultar falhas ou resultados negativos.
20. Operações irreversíveis sem autorização.

## 4. Diretrizes do proprietário

Stack provisória (Tauri/Svelte/Rust); investigação de alternativas autorizada; pesquisa de produto/concorrentes autorizada; preparação de pesquisa humana autorizada; FilePilot permanece codinome; nova rodada de naming; Apache-2.0 candidata; escopo P0 de referência; entre-FS bloqueado; automação fora do MVP; preparação para G9 autorizada; **M1 não autorizado**.

## 5. Gates

G0 Baseline · G1 Auditoria · G2 Segurança · G3 Journal/Recovery · G4 Desempenho · G5 A11y/Stack · G6 Produto/Pesquisa · G7 Naming/Design · G8 Conselhos · G9 Homologação humana (do proprietário) · G10 Evidência/Encerramento.

## 6. Critérios de sucesso

- Testes herdados reproduzidos e explicados.
- Achados classificados por severidade e evidência, não por opinião.
- Journal e recovery experimentalmente comparados.
- Benchmarks com ambiente, método e limitações.
- A11y comparada com honestidade e protocolo humano pronto.
- Produto e concorrentes investigados sem inventar validação.
- Naming com 24+ propostas reduzido a 3 recomendações.
- Três direções visuais substancialmente distintas, com protótipos e screenshots.
- Quatro pareceres, contrapontos e divergências registrados.
- Pacote de evidências sanitizado, com manifesto verificado.
- Nenhuma operação proibida executada.

## 7. Classificação final possível

PRONTO PARA HOMOLOGAÇÃO HUMANA · PRONTO COM RESSALVAS · PARCIALMENTE CONCLUÍDO · BLOQUEADO · REPROVADO.

A classificação será dada pelo estado real, não pelo esforço.

## 8. Encerramento

A operação termina com relatório dedicado, pacote de evidências e parada para decisão humana. G9 não é aprovado autonomamente.
