# Threat model

- **Data:** 2026-12-22
- **Versão:** 0.1 (fase zero)
- **Escopo:** aplicação desktop local-first que lê e move arquivos do usuário em raízes autorizadas.

---

## 1. Ativos

| Ativo | Propriedade ameaçada |
|---|---|
| Arquivos do usuário | Integridade, disponibilidade, confidencialidade |
| Journal de operações | Integridade, autenticidade, disponibilidade |
| Lista de raízes autorizadas | Integridade |
| Regras e configurações | Integridade |
| Privacidade (nomes/caminhos/conteúdo) | Confidencialidade |
| Integridade do sistema do usuário | Não escalar privilégio, não escrever fora do escopo |
| Processo de build/update | Integridade e autenticidade |

## 2. Atores e confiança

| Ator | Confiança | Capacidade |
|---|---|---|
| Usuário proprietário | Autenticado no desktop | Pode autorizar raízes e aprovar planos |
| UI webview | **Não confiável** para efeitos | Pode ser comprometida por XSS/conteúdo renderizado |
| Núcleo Rust | Confiável | Executa operações validadas |
| Regras/config | Semi-confiáveis | Dados do usuário; não devem virar código |
| Filesystem | **Não confiável** | Muda concorrentemente; symlinks, hardlinks, nomes hostis |
| Outro processo do mesmo usuário | Parcialmente hostil | Pode modificar arquivos, journal, env |
| Volume removível/rede | Não confiável | Pode desaparecer, trocar, mentir sobre identidade |
| Dependência de terceiros | Não confiável por padrão | Supply chain |
| Atacante remoto sem acesso local | Não alcança o app | Fora do escopo |

**Fora do escopo:** atacante com root/kernel, acesso físico, malware com o mesmo UID que pode ler todos os arquivos do usuário, servidor multiusuário.

## 3. Fronteiras de confiança

```
[ UI webview ] --IPC capabilities--> [ Núcleo Rust ]
                                        |
                         [ Regras/config (dados) ]
                                        |
                              [ File Executor ]
                                        |
                     +------------------+------------------+
                     |                                     |
             [ Filesystem local ]                 [ Volume removível/rede ]
                     |
              [ Journal SQLite ]
```

1. **UI → núcleo:** comandos mínimos, validados no lado Rust; nada de caminho arbitrário vindo da UI sem passar pela política.
2. **Regras → motor:** dados validados por schema; nenhum eval.
3. **Executor → filesystem:** descritores ancorados, revalidação, sem sobrescrita.
4. **Journal ↔ filesystem:** o journal não é prova do FS nem o FS é prova do journal; a reconciliação compara os dois.
5. **Volume externo:** identidade por `dev` + montagem; pode sumir.

## 4. Ameaças

| ID | Ameaça | Impacto | Prob. | Mitigação | Residual |
|---|---|---|---|---|---|
| T-01 | **Symlink escape:** link dentro da raiz aponta para fora e é seguido. | Alto (leitura/escrita fora do escopo) | Média | `openat2(RESOLVE_BENEATH/NO_SYMLINKS)` ou walk `O_NOFOLLOW`; rejeitar symlink; teste S06/S07. | Baixo se openat2 disponível; médio no fallback. |
| T-02 | **Path traversal:** `..`, absoluto, separador alternativo, NUL. | Alto | Média | Normalização estrita, rejeição de `..`, ancoragem por fd, testes S08. | Baixo. |
| T-03 | **TOCTOU:** arquivo muda entre prévia e execução. | Alto (mover objeto errado) | Alta | Revalidação por descritor imediatamente antes; comparar identidade + hash; pós-checagem; S05/S08/X03/X08. | Médio (janela mínima entre validação e rename; detectável, não eliminável por completo com rename por nome). |
| T-04 | **Sobrescrita de destino:** destino criado após a prévia. | Alto (perda) | Alta | `RENAME_NOREPLACE`; nunca `rename` puro; S03/S04/S07. | Baixo. |
| T-05 | **Origem trocada:** inode diferente no mesmo nome. | Alto | Média | Comparar `(dev, ino, size, mtime, ctime)` e hash; X03/X05. | Médio (mesma janela de T-03). |
| T-06 | **Confusão de hardlink:** mesmo conteúdo em dois nomes tratado como duas cópias. | Médio (falsa duplicata, remoção errada) | Média | Identidade em camadas; agrupar por inode; S13/S14. | Baixo. |
| T-07 | **Unicode:** normalização NFC/NFD, invisíveis, RTL, casefold. | Médio (colisão/erro de exibição) | Média | Detectar colisão normalizada e por caixa; preservar bytes; X11. | Médio (macOS/Windows não testados). |
| T-08 | **Caminho longo:** truncamento ou erro. | Médio | Média | Resolução componente a componente; X20; testar > PATH_MAX em produção. | Médio. |
| T-09 | **Permissões:** rodar com privilégio demais; destino sem escrita. | Alto se root | Baixa | Nunca pedir admin; operar como usuário; falhar claro; X01. | Baixo. |
| T-10 | **Arquivo especial:** FIFO/device/socket bloqueia ou causa efeito. | Médio | Média | `lstat` e rejeitar não-regular; abrir com `O_NONBLOCK` quando necessário; X21. | Baixo. |
| T-11 | **Volume removível:** desconecta, troca de identidade, monta em outro ponto. | Alto (perda) | Média | Registrar `dev` + ponto de montagem; detectar sumiço; AMBIGUOUS; MVP bloqueia entre FS; X04. | Médio. |
| T-12 | **Concorrência:** duas instâncias/workers na mesma origem. | Alto (dupla operação) | Média | Claim transacional por item; revalidação; instância única de UI; X08. | Baixo. |
| T-13 | **Crash/power loss:** no meio da operação. | Alto | Média | Journal `FULL` antes/depois; reconciliação; X05/X06/X17. | Médio (queda de energia não testada; fsync do hardware é premissa). |
| T-14 | **Journal adulterado/corrompido:** rollback, edição maliciosa. | Alto (histórico mente) | Baixa | Permissões 0600, diretório do usuário, checksums de eventos, backup; detectar estados impossíveis. | Médio (mesmo UID pode editar; não é proteção contra o próprio usuário). |
| T-15 | **Disco cheio:** durante cópia ou journal. | Médio | Média | Pré-checar espaço; temp + limpeza; falha registrada; X02. | Baixo/médio. |
| T-16 | **Regra maliciosa:** config importada com caminhos perigosos. | Médio | Baixa | Validar raízes e destinos no engine; nenhum código na regra; confirmar raízes. | Baixo. |
| T-17 | **Comprometimento da UI:** XSS na webview chama IPC privilegiado. | Alto | Baixa/média | Capabilities mínimas; sem comando de shell; validação no Rust; CSP estrita; não renderizar HTML de arquivos do usuário. | Médio. |
| T-18 | **Supply chain de update/dependência:** pacote malicioso. | Alto | Baixa | Lockfile, checksums, releases assinadas, dependências mínimas e auditadas. | Médio. |
| T-19 | **Arquivo malicioso no parser** (PDF/DOCX/EXIF, P1). | Alto | Média | Adiar para P1; parser em processo isolado; limites de tamanho; sandbox; nunca no executor. | Alto no P1 se mal feito. |
| T-20 | **Vazamento de privacidade:** logs/exportações com caminhos. | Médio | Média | Redigir por padrão; opt-in; nunca subir conteúdo. | Baixo. |
| T-21 | **DoS:** árvore enorme, nomes patológicos, muitos eventos. | Médio | Média | Limites, cancelamento, progresso, streaming; X15. | Baixo. |
| T-22 | **Falso positivo da regra:** arquivo errado movido. | Alto | Média | Prévia obrigatória, explicação, seleção por item, undo verificado, regras testáveis em pasta fictícia. | Médio (decisão humana pode errar). |
| T-23 | **Undo perigoso:** destino mudou, origem recriada. | Alto | Média | Revalidar e recusar; S10/S11. | Baixo. |
| T-24 | **Exclusão fora do escopo:** ação destrutiva esquecida. | Crítico | Baixa | Não implementar delete no MVP; enumeração fechada de ações; testes. | Baixo. |

## 5. Casos específicos estudados

### TOCTOU
- Mitigação: abrir a origem com `O_NOFOLLOW`, validar pelo `fstat` do descritor, hashear o descritor, e só então `renameat2` pelo nome; após o rename, verificar que o destino corresponde ao descritor aberto. Se não corresponder, marcar `AMBIGUOUS` e não remover nada. A janela residual entre validação e rename existe; a detecção pós-fato é obrigatória.
- Não prometemos eliminação matemática da corrida; prometemos detecção e ausência de ação destrutiva cega.

### Path traversal
- Componentes `..` rejeitados; caminho absoluto rejeitado; NUL rejeitado; separadores normalizados; ancoragem por descritor. Windows: rejeitar letras de unidade, UNC, ADS (`:`), nomes reservados (`CON`, `NUL`, `COM1`...) e barras invertidas.

### Unicode e normalização de nomes
- Preservar os bytes originais; comparar destinos por NFC e casefold para sinalizar colisões; nunca renomear automaticamente para "corrigir".
- Não assumir que o FS é case-sensitive ou normalization-insensitive.

### Links simbólicos
- Rejeitados na origem e no destino no MVP. Symlink quebrado no destino conta como nome ocupado.

### Hard links
- Mesmo `(dev, ino)` = uma réplica. Mover um nome não afeta os outros. `nlink` registrado no journal.

### Arquivos especiais, dispositivos, FIFOs
- Rejeitados por padrão; nunca abertos para leitura de dados sem `O_NONBLOCK` e verificação de tipo.

### Volumes removíveis
- Identidade por `dev` + mount point; se desaparecer, `FAILED`/`AMBIGUOUS`, origem intacta; nunca apagar.

### Alterações concorrentes
- Claim por item, revalidação, comparação de identidade, journal WAL; duas operações na mesma origem → uma vence, a outra falha explicada.

## 6. O que o produto NÃO promete

- Resistir a um atacante com o mesmo UID que já pode ler/escrever todos os arquivos do usuário.
- Sobreviver a queda de energia com garantia absoluta (depende de hardware, FS e fsync).
- Garantir atomicidade entre volumes diferentes (é impossível com rename).
- Recuperar qualquer arquivo removido por outro programa.
- Ser um antivírus ou sandbox de arquivos maliciosos.

## 7. Rastreabilidade das ameaças no PoC

Testadas explicitamente: T-01 (S06/S07), T-02 (S08), T-03 (S05/X03/X08), T-04 (S03/S04), T-06 (S13/S14), T-07 (X11), T-09 (X01), T-10 (X21), T-11 (X04, simulado), T-12 (X08), T-13 (X05/X06/X17), T-15 (X02, injetado), T-21 (X13–X15), T-22 (X09/X10), T-23 (S10/S11).

Pendentes de teste real: T-08 (> PATH_MAX), T-11 com USB físico, T-13 com queda de energia, T-14 adulteração do journal, T-17 teste de IPC, T-18 cadeia de suprimentos, T-19 parsers (P1).
