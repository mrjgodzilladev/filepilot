# 03 — Decision register

- **Data:** 2026-12-22
- **Regra:** decisões do proprietário não são reinterpretadas; decisões do agente são reversíveis, justificadas e registradas.

## 1. Decisões herdadas da FP-GOV-001 (D1–D10)

| ID | Diretriz | Efeito em FP-GOV-002 |
|---|---|---|
| D1 | FilePilot é codinome; nova rodada de naming | Mantido; ver `19-NAMING-EXPLORATION.md` |
| D2 | Apache-2.0 pretendida, condicionada | Mantida; ver `24-LICENSE-AND-SBOM.md` |
| D3 | Rust + Tauri v2 + Svelte/TS preferencial, condicionada ao spike | Mantida como provisória; comparação em `14-STACK-COMPARISON.md` |
| D4 | Entre-FS bloqueado no MVP | Reafirmado; testado |
| D5 | Sem automação agendada/scripts/irrestrita/delete | Reafirmado |
| D6 | Priorizar devs, power users e iniciantes cautelosos; empresas em P1 | Mantido |
| D7 | Preparar pesquisa humana; não inventar resultados | `18-USER-RESEARCH-PROTOCOL.md`; nenhum participante contatado |
| D8 | Protótipos locais A e modo B autorizados | Ampliado nesta operação para três direções |
| D9 | Sustentação indefinida | Mantido; nenhum modelo comercial decidido |
| D10 | M0 condicional; não estende a M1 | Respeitado |

## 2. Diretrizes da FP-GOV-002

| ID | Diretriz | Status |
|---|---|---|
| E1 | Tauri/Svelte/Rust permanecem provisórios | Aplicado |
| E2 | Investigar alternativas tecnológicas | `14-STACK-COMPARISON.md` |
| E3 | Pesquisa de produto e concorrentes autorizada | `16`, `17` |
| E4 | Preparar pesquisa com usuários reais | `18`; execução pendente |
| E5 | Nova rodada de naming | `19` |
| E6 | Apache-2.0 candidata, condicionada a revisão | `24` |
| E7 | Escopo P0 de referência | Mantido |
| E8 | Entre-FS bloqueado | Reafirmado |
| E9 | Automação fora do MVP | Reafirmado |
| E10 | Preparação para G9 autorizada | `34-HUMAN-HOMOLOGATION-PACKET.md` |
| E11 | M1 não autorizado | Nenhum código de M1 criado |

## 3. Decisões tomadas pelo agente nesta operação

Todas reversíveis, dentro do escopo, com justificativa técnica:

| ID | Decisão | Justificativa | Reversível? |
|---|---|---|---|
| A-01 | Corrigir a chave de normalização Unicode do planner para nomes não-UTF8 (bytes originais em vez de `display_lossy`). | Nomes distintos podiam colidir por substituição lossy; teste novo cobre. | Sim (código) |
| A-02 | Checar `user_version` antes de ativar WAL. | Abrir journal de schema futuro não deve modificá-lo; teste novo cobre. | Sim |
| A-03 | Adicionar `transition_many` para batching dos estados pós-efeito. | Experimentos J2; não substitui a baseline sem evidência. | Sim |
| A-04 | Sinalizar truncamento de varredura por profundidade máxima. | Evitar relatório silenciosamente incompleto. | Sim |
| A-05 | Limitar benchmarks a 250 mil arquivos. | 500k/1M exigiriam ~900 MB/1,8 GB de RSS por um ganho de informação marginal; medido até 250k e extrapolação declarada. | Sim |
| A-06 | Usar venv local para o spike Qt em `/tmp/opencode`. | Evita instalação global; ambiente descartável. | Sim |
| A-07 | Protótipos e screenshots dentro de `evidence/`, não como código de produto. | Separação entre experimento e produto. | Sim |
| A-08 | Não criar `rust-toolchain.toml` fixando versão. | O toolchain do sistema (1.100.1) foi verificado; fixar poderia forçar download não solicitado. | Sim |

## 4. Decisões abertas do proprietário

| ID | Questão | Opções | Recomendação |
|---|---|---|---|
| O-01 | Nome público | 3 finalistas | Decidir após revisão |
| O-02 | Homologar stack Tauri? | Sim / não / testar Orca antes | Testar Orca antes |
| O-03 | Licença final | Apache-2.0 / MIT / MPL-2.0 | Apache-2.0 |
| O-04 | Executar pesquisa humana? | Sim / adiar | Sim, antes de M1 |
| O-05 | Escopo P0 | Aprovar / ajustar | Aprovar com exclusões atuais |
| O-06 | Direção visual | D1 / D2 / D3 / combinar | Testar com usuários |
| O-07 | Autorizar G9 e M1? | Sim / não | Depende de O-01..O-06 |
| O-08 | Sustentação econômica | Doações / patrocínio / comercial / indefinido | Indefinido aceitável agora |

## 5. Regra de mudança

Qualquer decisão herdada só muda com registro explícito do proprietário. O agente não alterou nenhuma.
