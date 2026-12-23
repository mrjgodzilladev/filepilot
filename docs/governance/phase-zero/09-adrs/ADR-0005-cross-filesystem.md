# ADR-0005 — Política para movimentação entre sistemas de arquivos

- **Status:** proposta
- **Data:** 2026-12-22

## Contexto

`rename(2)` retorna `EXDEV` quando origem e destino estão em montagens diferentes (man7). Mover entre FS exige copiar e depois remover a origem. Essa é a operação mais perigosa do produto: uma queda entre a publicação no destino e a remoção da origem deixa duas cópias; uma remoção prematura perde dados; falta de espaço no meio deixa lixo.

O briefing pede explicitamente para comparar **bloquear no MVP** com **implementar o protocolo**.

## Alternativas

### A. Bloquear no MVP

- A UI explica que a operação cruza volumes e por isso não é executada no MVP.
- Oferece alternativas seguras: copiar (sem remover a origem), escolher destino no mesmo volume, ou aguardar a versão com suporte.
- **Prós:** nenhum risco de perda entre volumes no MVP; menor superfície; honesto.
- **Contras:** HD externo é um caso de uso real; atrito.

### B. Implementar no MVP

- Protocolo: copiar para temporário no destino com `O_EXCL` → `fsync` do arquivo → verificar tamanho/hash → `renameat2(NOREPLACE)` → `fsync` do diretório → journal `PUBLISHED` → remover origem → journal `COMMITTED`.
- **Prós:** resolve o caso real.
- **Contras:** ambiguidade é inerente; exige journal maduro, testes de desconexão, espaço livre, e UI de reconciliação. Aumenta muito o risco do MVP.

### C. Fallback silencioso para copiar+apagar

**Rejeitada.** Sem journal, sem verificação, sem estado explícito.

### D. Usar lixeira em vez de remover a origem

**Rejeitada para o MVP.** Envolve operações destrutivas e integração com a lixeira do sistema; não resolve a ambiguidade.

## Decisão

**MVP (v0.1): bloquear movimento entre FS**, com explicação e alternativa de cópia.

**P1:** implementar o protocolo staged (opção B) somente quando:
1. o journal/undo estiverem estáveis;
2. houver teste com USB real desconectado;
3. a UI de ambiguidade estiver especificada;
4. a ADR for revisada e aprovada.

## Justificativa

A confiança é o produto. Publicar o MVP com uma operação entre volumes que pode deixar estado ambíguo sem maturidade de recuperação seria contraditório. A cópia sem remoção da origem entrega valor imediato com risco baixo.

## Consequências

- **Positivas:** reduz risco no MVP; mantém promessa de integridade.
- **Negativas:** usuários de HD externo terão atrito; concorrência pode atender.
- **Mitigação:** mensagem clara + "copiar para o destino" + roadmap visível.

## Limitação que não pode ser maquiada

Renomear **não é** atômico entre volumes diferentes. Qualquer texto de produto que diga "movimento atômico entre discos" é falso. O máximo que se garante é: cópia durável e verificada, publicação sem sobrescrita, e remoção da origem só depois.

## Condições para revisar

- Demanda de usuários por HD externo.
- Estabilidade demonstrada do recovery.
- Disponibilidade de testes com NTFS/exFAT, USB real e NFS/SMB.

## Evidências

- man7 `rename(2)` (`EXDEV`): https://man7.org/linux/man-pages/man2/rename.2.html
- PoC: S12 (crash entre publicação e remoção), X17 (matriz de interrupções), X19 (movimento real com desfazer), X02 (ENOSPC injetado), X04 (destino desconectado simulado).
- organize #373 (NAS): https://github.com/tfeldmann/organize/issues/373
