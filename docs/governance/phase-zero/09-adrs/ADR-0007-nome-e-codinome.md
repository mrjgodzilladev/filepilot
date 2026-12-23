# ADR-0007 — Nome público e codinome

- **Status:** proposta; decisão final do proprietário pendente
- **Data:** 2026-12-22

## Contexto

`FilePilot` foi o codinome provisório. A pesquisa encontrou múltiplos produtos ativos com esse nome no mesmo campo de arquivos (File Pilot em filepilot.tech/.co, FilePilot em filepilot.io, FilePilot na Microsoft Store, FilePilot no G2, filepilot.tax). Continuar com esse nome criaria confusão de marca, SEO impossível e risco de reclamação.

## Alternativas

1. **Manter FilePilot.** Rejeitada: colisão direta e no mesmo segmento.
2. **Variação ortográfica** (FilePilott, File-Pilot, PilotFile). Rejeitada: ainda confunde e parece imitação.
3. **Nome metafórico curto** (Rhumb, Binnacle, Keelson). Bom para distintividade; significado exige explicação.
4. **Nome descritivo/auditável** (Filedger, Sortwise). Bom para explicar; risco de genericidade.
5. **Nome artesanal** (Filewright). Bom equilíbrio, mas compartilha o prefixo "File".

## Decisão

- `FilePilot` permanece **apenas** como codinome interno nesta fase.
- Nenhum repositório remoto, release, pacote ou material público usar o nome FilePilot.
- A shortlist para o G2 é: **Filedger**, **Rhumb**, **Filewright** (ver `03-naming.md`).
- O nome final é decisão humana do proprietário, condicionada a busca de marca.

## Justificativa

A evidência de colisão é forte e recente; a assimetria de risco (trocar depois é caro) favorece decidir antes de qualquer publicação.

## Consequências

- Documentação interna pode continuar dizendo FilePilot.
- Estruturas de diretório/namespace provisórios não devem gravar o nome em locais difíceis de migrar (ex.: nome de pacote publicado).
- O nome escolhido precisa passar por verificação de domínio, marca e handles antes do G2.

## Condições para revisar

- O proprietário pode decidir manter um codinome interno diferente.
- Uma busca de marca pode eliminar os três finalistas; nesse caso, gerar nova rodada.

## Evidências

- `03-naming.md` (tabela de conflitos e verificação preliminar de 2026-12-22).
