# ADR-0004 — Identidade de arquivo: caminho, objeto e conteúdo

- **Status:** proposta
- **Data:** 2026-12-22

## Contexto

"O mesmo arquivo" é ambíguo. Um caminho pode apontar para outro objeto; um hardlink tem dois nomes para o mesmo inode; uma cópia tem o mesmo conteúdo em objetos diferentes; um arquivo pode mudar mantendo o nome. As decisões de mover, agrupar duplicatas e desfazer dependem de qual identidade é usada.

## Alternativas

### A. Identidade por nome/caminho

- **Prós:** simples, rápido.
- **Contras:** falha em rename, hardlink, troca de arquivo e case-insensitive; é exatamente a fonte de sobrescrita acidental.
- **Veredito:** rejeitada como única identidade.

### B. Identidade por inode `(dev, ino)`

- **Prós:** distingue hardlink de cópia; estável no mesmo FS.
- **Contras:** não sobrevive a cópia entre FS, backup ou restauração; inode pode ser reutilizado após exclusão.
- **Veredito:** necessária, insuficiente.

### C. Identidade por hash de conteúdo

- **Prós:** detecta cópia real entre FS; base para duplicatas.
- **Contras:** caro; colisão teórica; dois arquivos vazios têm o mesmo hash; não distingue hardlink (mesmo conteúdo) de cópia; muda quando o conteúdo muda.
- **Veredito:** necessária, insuficiente.

### D. Modelo em camadas

- **Caminho** `(root_id, rel_path)` para localizar e exibir.
- **Objeto** `(dev, ino, size, mtime_ns, ctime_ns, mode, nlink)` para provar que é o mesmo objeto antes/depois.
- **Conteúdo** `sha256` (ou blake3) para provar equivalência entre objetos e detectar mudança.
- **Veredito:** adotada.

## Decisão

Adotar as três camadas, com papéis explícitos:

1. Toda operação é **endereçada** por caminho relativo ancorado.
2. Toda operação é **revalidada** por identidade de objeto.
3. Toda equivalência de duplicata/desfazer é **verificada** por hash de conteúdo.
4. Agrupamento de duplicatas: `hash → grupo`, subdividido por `(dev, ino)`; o mesmo inode conta como **uma** réplica.
5. Hash calculado sob demanda, com cache invalidado por `(dev, ino, size, mtime_ns, ctime_ns)`.
6. Arquivos vazios são tratados como conteúdo válido, mas o grupo de tamanho 0 não é oferecido para “limpeza” automática.

## Justificativa

Nenhuma identidade isolada responde às três perguntas do produto: *é o mesmo caminho?*, *é o mesmo objeto?*, *é o mesmo conteúdo?*. O modelo em camadas torna cada resposta explícita e testável.

## Consequências

- **Positivas:** hardlinks corretos; desfazer verificável; duplicatas entre FS corretas; detecção de troca de arquivo.
- **Negativas:** custo de hash; necessidade de cache; complexidade de explicar na UI.
- **Mitigação:** hash em segundo plano com progresso; explicar "mesmo arquivo (link)" vs "cópia idêntica".

## Condições para revisar

1. Hash se tornar gargalo em milhões de arquivos → usar hash parcial + amostragem com confirmação.
2. Necessidade de identificar arquivos entre máquinas/backups → adicionar hash de conteúdo persistente ao manifesto.
3. FS com inode instável (alguns FS de rede) → degradar para conteúdo + tamanho + mtime com aviso.

## Evidências

- PoC S13 (hardlink vs cópia), S14 (no-op), S10/S11 (destino modificado/origem recriada), X11 (Unicode).
- fclones #275 (Unicode invisível), #293 (dedupe), README seção de links: https://github.com/pkolaczk/fclones
- man7 `rename(2)` (hardlinks não são afetados pelo rename): https://man7.org/linux/man-pages/man2/rename.2.html
