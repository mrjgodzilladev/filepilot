# Relatório de reclamações e oportunidades

- **Data:** 2026-12-22
- **Base:** evidências HAZ/FJ/MOU/ORG/FCL/REN/AUT de `01-pesquisa-competitiva.md` (mesmos IDs).
- **Regra:** nenhuma reclamação isolada é tratada como bug confirmado; nenhuma issue fechada é tratada como corrigida sem verificação da versão.

> **Nota de integridade:** nenhum bug de concorrente foi reproduzido nesta fase. Issues públicas são tratadas como **relatos**, não como bugs confirmados, mesmo quando fechadas.

## Classificação usada

| Rótulo | Significado |
|---|---|
| **RELATO** | Um usuário descreveu o problema; não foi reproduzido nesta fase. |
| **BUG CONFIRMADO** | Issue pública com discussão/aceite do mantenedor; ainda assim, não reproduzido localmente. |
| **CORRIGIDO?** | Issue fechada; a correção na versão atual **não** foi verificada. |
| **LIMITAÇÃO DOC** | O próprio fornecedor documenta o limite. |
| **HIPÓTESE** | Dedução nossa, ainda sem validação com usuários. |

---

## Tema 1 — Destino existente, sobrescrita e perda de arquivo

- **BUG RELATADO (issue pública fechada; correção não verificada):** ORG-02 "(move) ERROR! destination already exists", ORG-03 "move action with overwrite fails".
- **LIMITAÇÃO DOC:** Hazel só desfaz um subconjunto de ações (HAZ-03).
- **RELATO:** HAZ-04, regra que "bagunçou tudo".
- **Oportunidade:** OPP-01/OPP-02. Regra de ouro: nunca sobrescrever silenciosamente; conflito é estado de primeira classe, resolvido antes da execução.
- **Como validar:** teste de usabilidade com 8–12 usuários; medir quantos entendem a diferença entre "substituir", "manter ambos" e "pular".

## Tema 2 — Downloads incompletos e arquivos em uso

- **BUG RELATADO:** MOU-02, MOU-03 (issues fechadas; não reproduzidas nesta fase).
- **Oportunidade:** OPP-04. Sinais: extensões temporárias (`.part`, `.crdownload`, `.download`, `.tmp`), tamanho estável, idade mínima, arquivo aberto por outro processo (`/proc/*/fd` no Linux), lock do SO.
- **Risco:** falso negativo (mover arquivo incompleto) é pior que falso positivo (esperar mais).
- **Como validar:** corpus de nomes e fluxos reais de navegadores; teste com download interrompido e retomado.

## Tema 3 — Desfazer parcial, não verificado ou perigoso

- **LIMITAÇÃO DOC:** HAZ-02/HAZ-03 (Revert cobre só algumas ações; automação pode reaplicar).
- **RELATO:** MOU-04 (pedido de revert), HAZ-04.
- **CORRIGIDO?:** MOU-04 fechada, sem verificação.
- **Oportunidade:** OPP-02/OPP-08. Regras propostas:
  1. Desfazer é uma **nova operação** journalada, não um rename cego.
  2. Antes de desfazer, reconferir conteúdo/identidade do destino e ausência da origem.
  3. Se algo mudou, **recusar** e mostrar o que mudou.
  4. Nunca prometer desfazer para operações não recuperáveis.
- **Como validar:** já exercitado no PoC (S02, S10, S11, X19); falta teste de usabilidade da mensagem de recusa.

## Tema 4 — Movimento entre sistemas de arquivos, NAS e removíveis

- **BUG RELATADO (aberto):** ORG-07 (NAS dispara erro), FCL-04 (nome longo no link).
- **LIMITAÇÃO DOC:** `rename(2)` retorna `EXDEV` entre montagens (man7 rename(2)).
- **Oportunidade:** OPP-03. Protocolo: copiar para temporário no destino → `fsync` → verificar tamanho/hash → publicar com `RENAME_NOREPLACE` → `fsync` do diretório → journal → só então remover a origem. Se a origem não puder ser removida, estado **AMBÍGUO** explícito, nunca "sucesso".
- **Limite honesto:** renomear **não** é atômico entre volumes diferentes.
- **Como validar:** PoC S12/X17/X19 executou em tmpfs↔tmpfs (dispositivos distintos). Falta teste com USB real desconectado, NFS/SMB e NTFS/exFAT.

## Tema 5 — Falta de explicação e erros silenciosos

- **BUG RELATADO (aberto):** ORG-06 (arquivos pulados/erro silencioso); ORG-01 mostra `sim`, mas não explicação por item.
- **Oportunidade:** OPP-01. Cada linha do plano deve responder: por que casou, qual regra venceu, qual ação, qual destino, qual o risco, o que será perdido.
- **Como validar:** protocolo "explique sem abrir a documentação"; meta: ≥ 90% dos participantes entendem 10 decisões sorteadas.

## Tema 6 — Symlinks, hardlinks e Unicode

- **BUG RELATADO/ABERTO:** ORG-05 (symlink não detectado), FCL-05 (Em Space perdido), FCL-08 (symlink relativo), FCL-07 (somente-leitura).
- **LIMITAÇÃO DOC:** FCL-09 (combinação perigosa de flags), man7 `openat2(2)` (RESOLVE_BENEATH/NO_SYMLINKS).
- **Oportunidade:** OPP-06. Modelar três identidades distintas: **nome**, **objeto** (dev+ino) e **conteúdo** (hash).
- **Como validar:** PoC S06/S07/S13/X11 passou em Linux; falta macOS/Windows (normalização e case-insensitive).

## Tema 7 — Falhas parciais, espaço e permissões

- **BUG RELATADO (aberto):** ORG-04 (0-byte em ENOSPC), FCL-06 (mtime futuro), FCL-07 (read-only).
- **Oportunidade:** OPP-03/OPP-08. Nunca apresentar falha parcial como sucesso integral; journal com estados reais.
- **Como validar:** PoC X01/X02/X05; falta teste com disco cheio real e quota.

## Tema 8 — Automação contínua, ciclos e concorrência

- **PEDIDO DE RECURSO com risco declarado:** MOU-05 (recursive watching e loops). **BUG RELATADO:** MOU-08 (instância única).
- **Oportunidade:** OPP-05. Regras com prioridade, detecção de ciclo, ordem topológica e trava por origem.
- **Como validar:** PoC X08/X10; falta teste de estresse multi-instância.

## Tema 9 — Configuração e persistência

- **BUG RELATADO:** MOU-07 (regras revertidas após reinício).
- **Oportunidade:** configuração versionada, migração de schema, backup antes de migrar, journal separado.
- **Como validar:** teste de migração e de recuperação após kill durante escrita.

## Tema 10 — Metadados e desempenho

- **BUG RELATADO (fechado):** ORG-09 (perda de mtime na v2).
- **Oportunidade:** preservar mtime/atime/permissões no movimento; documentar o que é preservado em cópia entre FS.
- **Como validar:** testes de metadados por tipo de operação e por FS.

---

## Priorização das oportunidades (evidência × impacto × esforço)

| Prioridade | Oportunidade | Justificativa |
|---|---|---|
| 1 | OPP-02 recuperação verificada | Maior diferencial de confiança e já provado no PoC. |
| 2 | OPP-01 explicação por decisão | Dor recorrente e barata em relação ao valor percebido. |
| 3 | OPP-03 movimento entre FS | Dor real, mas risco alto; planejar com cuidado. |
| 4 | OPP-04 downloads incompletos | Ganho rápido, evita dano percebido. |
| 5 | OPP-05 conflitos/ciclos | Necessário quando regras crescem. |
| 6 | OPP-06 identidade hardlink/Unicode | Diferencial técnico e de correção. |
| 7 | OPP-07 Wayland | Obrigatório na plataforma-alvo do proprietário. |
| 8 | OPP-09 duplicatas | Valoroso, mas pode ser fase posterior. |
| 9 | OPP-10 acessibilidade | Requisito de qualidade, precisa de teste real. |

## O que ainda é hipótese

- [HIP] Usuários pagariam por confiança/auditoria em vez de mais automação. **Não validado.**
- [HIP] A explicação por item reduz abandono de automação. **Não validado.**
- [HIP] O público Linux é grande o suficiente para sustentar o projeto. **Não validado.**
- [HIP] Desfazer verificado é preferível a "lixeira" como modelo mental. **Não validado.**
- [HIP] O nome escolhido não colide juridicamente. **Não pesquisado.**
