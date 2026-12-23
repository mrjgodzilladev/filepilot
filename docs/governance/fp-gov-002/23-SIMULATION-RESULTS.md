# 23 — Simulation results

- **Data:** 2026-12-22
- **Regra:** distinguir **EXPERIMENTO** (executado em software, com evidência) de **ANÁLISE** (cenário conceitual, sem execução). Nenhuma simulação conceitual é apresentada como teste de software.

## 1. Tabela dos 16 cenários

| # | Cenário | Tipo | Premissas | Objetivo | Caminho esperado | Falhas possíveis | Resultado | Evidência | Limitações | Recomendação |
|---|---|---|---|---|---|---|---|---|---|---|
| 1 | Dev organizando repositórios/downloads | ANÁLISE + EXPERIMENTO parcial | Exclusões padrão; raízes autorizadas | Ver se escala e se não entra em `.git`/`node_modules` | Scan exclui dirs de VCS/build; plano move só alvos | Mover artefato de build; lentidão | Scan de 100k em 143 ms; exclusões implementadas | `11-PERFORMANCE-BENCHMARKS`, `scanner.rs` | Sem teste com repo real do usuário | Manter exclusões e preview |
| 2 | Fotógrafo com biblioteca extensa | ANÁLISE + EXPERIMENTO parcial | Milhares de arquivos; duplicatas; disco externo | Avaliar escala e riscos | Hash + grupos + preview | Entre-FS bloqueado; memória cresce | 250k: scan 365 ms, hash 2,46 s, plano 782 ms, RSS 451 MB | Bench 250k | Sem EXIF, sem USB | Streaming antes de 1M; P1 entre-FS |
| 3 | Designer organizando assets | ANÁLISE | PSD/PNG/fontes; versões | Clareza de conflito | Manter ambos; inspetor | Sobrescrever versão | Protótipos D1/D3; regra de conflito no core | `20`, `21` | Sem teste humano | Testar com designers |
| 4 | Estudante organizando documentos | ANÁLISE | Poucos arquivos | Simplicidade | D2 guiado | Excesso de passos | Protótipo D2 | `20` | Sem teste humano | Modo B para iniciantes |
| 5 | Iniciante criando a primeira regra | ANÁLISE + EXPERIMENTO de UI | Medo de automação | Ver se entende | D2 passo a passo | Não entender "conflito" | Protótipo D2; Orca leu diálogo | `13`, `20` | Sem participante | Pesquisa humana |
| 6 | Usuário avançado com milhares de arquivos | EXPERIMENTO | tmpfs; arquivos pequenos | Medir escala | Tabela virtualizada | UI travar; memória | 10k completo; 100k/250k scan/hash/plano | Bench | Sem UI real | Virtualizar e paginar |
| 7 | Usuário com leitor de tela | EXPERIMENTO parcial (AT-SPI/Orca) | Orca 51.2; Wayland | Ver se o conteúdo chega ao AT | Tabela e diálogo anunciados | Texto estático ausente; linha não falada | 280 nós; diálogo anunciado; texto puro ausente | `13`, logs Orca | Sem humano e sem teclado | Teste humano obrigatório |
| 8 | Usuário interrompe o processo | EXPERIMENTO | Processo filho | Ver estado após crash | Journal reconcilia | Estado mentir | X17 e testes Rust de crash | `10`, `11` | Sem queda de energia | Manter recovery conservador |
| 9 | Regras conflitantes | EXPERIMENTO | Duas regras de mesma prioridade | Ver se o conflito aparece | CONFLICT e decisão humana | Escolher silenciosamente | X09; testes de planejador | `04`, PoC | Sem UI de resolução completa | Manter conflito explícito |
| 10 | Alteração externa durante planejamento | EXPERIMENTO | Origem modificada | Invalidar | FAILED, nada move | Mover objeto errado | `origem_substituida...`, `conteudo_alterado...` | `10` | Janela TOCTOU residual | Documentar e detectar |
| 11 | Arquivos protegidos | EXPERIMENTO | Dir 0500 | Falhar limpo | FAILED, origem intacta | Escalar privilégio | `permissao_negada_no_destino_falha_limpo` | `10` | Sem ACL/root | Nunca pedir admin |
| 12 | Journal corrompido | EXPERIMENTO | Cabeçalho inválido | Falhar sem panic e restaurar backup | Erro + backup | Abrir e mentir | `journal_corrompido_falha_e_backup_restaura` | `10` | Corrupção sutil não testada | Integrity check em M2 |
| 13 | Disco sem espaço | EXPERIMENTO simulado (Python) | ENOSPC injetado | Limpar e preservar origem | FAILED, temp removido | Arquivo de 0 byte | X02 | PoC Python | Não é disco cheio real | Testar com quota real |
| 14 | Volume desconectado | EXPERIMENTO simulado | Diretório destino renomeado | Falhar sem perder origem | FAILED | Escrita parcial | X04 | PoC Python | Não é USB real | Teste com USB em P1 |
| 15 | Operação entre FS bloqueada | EXPERIMENTO | /tmp ↔ /dev/shm | Recusar no MVP | CROSS_FILESYSTEM_BLOCKED | Fallback silencioso | `movimento_entre_fs_e_bloqueado_no_mvp` | `10` | Sem USB real | Manter bloqueado |
| 16 | Processo interrompido em transição | EXPERIMENTO | Crash em pontos definidos | Recovery idempotente | ABORTED/COMMITTED/RECOVERY | Estado não terminal | X17; `crash_durante_recovery_e_idempotente` | `10`, `11` | Sem energia | Manter testes de falha |

## 2. Observações

- Os cenários 1–5 são majoritariamente **análise de produto/UX**, não testes de software.
- Os cenários 6–16 têm evidência executada, mas frequentemente em ambiente simulado (tmpfs, falha injetada), não em hardware real.
- Nenhum cenário foi executado com arquivos pessoais.

## 3. Caminhos alternativos que importam

- **Entre FS:** o caminho alternativo seguro é copiar sem remover a origem ou escolher destino no mesmo volume.
- **Conflito:** o caminho alternativo é manter ambos; substituir não existe no MVP.
- **Recovery ambíguo:** o caminho alternativo é manter as duas cópias e revisar.
- **Journal bloqueado:** somente leitura + restaurar backup.

## 4. Recomendações transversais

1. Testar com pessoas reais antes de M1.
2. Manter o bloqueio entre FS até haver protocolo validado em USB real.
3. Implementar streaming para bibliotecas grandes.
4. Repetir o AT-SPI com Orca humano.
5. Não transformar simulação em promessa de produto.
