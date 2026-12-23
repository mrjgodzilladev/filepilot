# 03 — TOCTOU: análise, contenção e limites

- **Data:** 2026-12-22
- **Achado:** F-05 / SEC-01 / AUD-07
- **Status:** **RISCO RESIDUAL DOCUMENTADO** — não corrigido, não declarado eliminado.
- **Experimento:** L5 do laboratório (`evidence/lab/`), log `l5-toctou-swap-after.log` e o log anterior da 002A (`l5-toctou-swap.log`).

## 1. O que foi reproduzido

Sequência determinística, sem privilégios:

1. `identify_at` e `open_verified_source` validam a origem **pelo descritor** (`O_NOFOLLOW`, identidade, hash).
2. Um processo concorrente com escrita no diretório troca o nome (`x.txt` → `subtraido.txt`) e cria outro `x.txt` com conteúdo diferente.
3. `renameat2(RENAME_NOREPLACE)` move **o nome**, não o descritor.
4. A pós-checagem compara o destino com o descritor aberto e detecta a divergência.

Resultado observado: destino recebeu o impostor; o original permaneceu em `subtraido.txt`; **nenhuma sobrescrita**; pós-checagem detectou = true.

## 2. Garantias reais das primitivas Linux

| Primitiva | Garante | Não garante |
|---|---|---|
| `openat2(RESOLVE_BENEATH\|NO_SYMLINKS\|NO_MAGICLINKS)` + `O_NOFOLLOW` | contenção de caminho, sem symlink mágico ou escape | que o nome continue o mesmo depois |
| `fstat` + hash no descritor | identidade e conteúdo **do objeto aberto** | que o nome ainda aponte para ele |
| `renameat2(RENAME_NOREPLACE)` | nunca substitui destino existente (falha `EEXIST`) | que a origem seja o objeto validado |
| `lstat` + comparação de identidade | detecta troca no instante da checagem | janela entre a checagem e a syscall |
| pós-checagem | detecta depois do efeito | reverte o efeito |

**O kernel não oferece, a processos sem privilégio, um `rename` de “este inode para aquele nome”.** `renameat2` opera sobre nomes. Por isso a corrida é estrutural, não um bug de uma linha.

## 3. Alternativas arquiteturais avaliadas

| Arquitetura | Garantia | Limite real | Veredito |
|---|---|---|---|
| **A. Rename por nome + validação prévia + pós-checagem + recovery** (atual) | sem sobrescrita; erro detectado e registrado | pode mover o objeto errado; detecção posterior | **Mantida**: é a única sem privilégios e sem cópia de dados |
| B. `linkat(AT_EMPTY_PATH)` do fd + `unlink` da origem | destino ligado ao inode validado | `AT_EMPTY_PATH` exige `CAP_DAC_READ_SEARCH`; `unlink` da origem continua por nome; não atômico | Rejeitada no MVP (exigiria privilégio; deixa duas cópias em caso de crash) |
| C. Copiar do fd para o destino, verificar, publicar, só então remover a origem | o conteúdo certo chega ao destino; pior caso mantém o original | copia dados (inviável para arquivos grandes), precisa de espaço, muda semântica de move | Rejeitada para o MVP; possível para arquivos pequenos |
| D. Troca atômica com `RENAME_EXCHANGE` contra nome privado | troca consistente entre dois nomes | continua baseada em nome; não amarra ao fd | Não resolve |
E. Locks/flock de diretório | nada | advisory: não impedem outros processos | Rejeitada |
| F. Monitorar com inotify/fanotify | detectar | não previne; fanotify de permissão exige privilégio | Rejeitada como prevenção |

## 4. Contenção implementada na 002B

- **Revalidação imediatamente antes do rename:** `lstat(src.name)` comparado à identidade do descritor; divergência aborta com `SOURCE_REVALIDATION_FAILED` e transita para `RECOVERY_REQUIRED`.
- **Pós-checagem existente:** destino comparado ao descritor; divergência → `RECOVERY_REQUIRED`.
- **Nunca apagar:** recovery não remove nenhuma cópia.
- **Fail-closed:** `RENAME_NOREPLACE` nunca degrada para `rename` puro.

Demonstração: a troca **antes** da revalidação é contida (nenhum rename acontece); a troca **depois** da revalidação ainda é movida e detectada só depois (`l5-toctou-swap-after.log`).

## 5. Janela residual precisa

| Campo | Descrição |
|---|---|
| **Início** | retorno de `revalidate_source` (último `lstat` comparado ao fd) |
| **Fim** | momento em que o kernel resolve o nome antigo dentro de `renameat2` |
| **Duração** | da ordem de microssegundos a poucos milissegundos (escalonamento); não medida com precisão |
| **Condições necessárias** | acesso de escrita ao diretório-pai da origem; mesmo UID ou permissão; ator pode repetir a troca em loop; sistema de arquivos local |
| **O que o ator ganha** | o destino recebe um objeto diferente do validado |
| **O que ele não ganha** | sobrescrever destino existente; ler conteúdo; escapar da raiz |
| **Impacto observado** | movimentação incorreta, detectada após o fato |
| **Contenção** | NOREPLACE, revalidação, pós-checagem, recovery conservador, sem remoção automática |
| **Limite de recuperação** | não se sabe qual cópia é a “original”; exige decisão humana; o destino pode estar ocupado pelo impostor |
| **Consequências para execução de produção** | executor de produção **permanece bloqueado** até haver instância única, lease, modo supervisionado e comunicação explícita do risco; nunca execução autônoma |

## 6. O que seria uma melhoria real (proposta, não implementada)

1. **Instância única + coordenação de processo:** elimina a corrida entre dois workers do próprio app (não a de um terceiro processo do mesmo usuário).
2. **Diretório privado de staging por operação:** mover primeiro para um nome privado (0700) e só então publicar; reduz alvos previsíveis.
3. **Registrar o descritor e o hash no journal antes do rename:** permite auditoria forense melhor depois.
4. **UI explícita:** “a operação será interrompida se o arquivo mudar; em caso de dúvida, nada é apagado”.
5. **Nunca prometer** eliminação da corrida em documentação ou marketing.

## 7. Parecer

F-05 **não foi corrigido**. A revalidação reduz a janela e melhora a contenção; a pós-verificação identifica o erro, mas a movimentação incorreta continua possível. O risco é aceitável apenas para o harness experimental, **não** para um executor de produção.
