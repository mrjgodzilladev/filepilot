# 19 — Naming exploration

- **Data:** 2026-12-22
- **Regra:** FilePilot permanece codinome interno. Nenhum domínio, marca ou conta foi registrado. Disponibilidade aparente **não** é liberação jurídica.
- **Método:** nomes avaliados por semântica, pronúncia PT/EN, memorabilidade, coerência, colisão preliminar em DNS/registries/GitHub e busca web dos finalistas.

## 1. Nomes anteriores (avaliação)

| Nome | Colisão preliminar | Busca web | Leitura |
|---|---|---|---|
| FilePilot | Múltiplos produtos no mesmo segmento | Direta | Rejeitado para uso público. |
| Filedger | GitHub 2; registries livres | **Filedgr** (empresa de verificação de registros, Luxemburgo, `filedgr.com`) | **Demovido:** quase homófono e no mesmo território de auditoria/registro. |
| Quaystone | GitHub 0; registries livres | Várias empresas (imóveis, finanças, construção), nenhuma de software de arquivos | Mantido com ressalva. |
| Foldwright | GitHub 2; registries livres | Múltiplos produtos de software/jogos (`getfoldwright.com`, jogo, add-on Blender) | **Demovido:** colisão em software. |
| Rhumb | GitHub 117; PyPI/npm ocupados | Não pesquisado nesta rodada | Semifinalista. |
| Filewright | GitHub 7; PyPI ocupado | Não pesquisado nesta rodada | Semifinalista. |

## 2. Nova rodada: 24 propostas

Verificação automatizada em `evidence/naming-checks.tsv` (2026-12-22). `sem-A` = sem registro DNS A no momento; **não** significa domínio disponível. `livre?` = nenhum pacote com o nome exato naquele registry naquele momento.

| Nome | Categoria | .com | .io | .dev | crates | PyPI | npm | GitHub |
|---|---|---|---|---|---|---|---|---|
| Filesteer | autoral | existe | sem-A | sem-A | livre? | livre? | livre? | 0 |
| Folderledger | descritivo | sem-A | sem-A | sem-A | livre? | livre? | livre? | 0 |
| Sortanchor | metafórico | sem-A | sem-A | sem-A | livre? | livre? | livre? | 0 |
| Keepfile | descritivo | sem-A | sem-A | sem-A | livre? | livre? | livre? | 16 |
| Inodekeep | técnico | sem-A | sem-A | sem-A | livre? | livre? | livre? | 1 |
| Hashkeep | técnico | existe | sem-A | sem-A | livre? | existe | livre? | 13 |
| Dirguard | técnico | sem-A | sem-A | sem-A | livre? | livre? | livre? | 7 |
| Statwise | técnico | existe | sem-A | sem-A | livre? | existe | livre? | 45 |
| Anchorlight | metafórico | existe | existe | existe | livre? | existe | livre? | 10 |
| Harborline | metafórico | existe | sem-A | existe | livre? | livre? | livre? | 173 |
| Keelmark | metafórico | existe | sem-A | existe | livre? | livre? | livre? | 5 |
| Lanterna | autoral (pt) | existe | existe | existe | livre? | livre? | existe | 692 |
| Farol | autoral (pt) | existe | existe | existe | livre? | existe | existe | 1350 |
| Lastro | autoral (pt) | existe | sem-A | sem-A | livre? | livre? | livre? | 431 |
| Arquiva | descritivo (pt) | existe | sem-A | sem-A | livre? | livre? | livre? | 147 |
| Ordena | descritivo (pt) | existe | existe | sem-A | livre? | existe | livre? | 15243 |
| Guarda | confiança (pt) | existe | sem-A | existe | livre? | livre? | existe | 4140 |
| Trustsort | confiança | existe | sem-A | sem-A | livre? | livre? | livre? | 1 |
| Keepwell | confiança | existe | existe | sem-A | livre? | livre? | existe | 28 |
| Surepath | confiança | existe | existe | existe | livre? | livre? | livre? | 28 |
| Safekeep | confiança | sem-A | existe | existe | existe | existe | existe | 235 |
| Tidymark | organização | existe | sem-A | sem-A | livre? | livre? | livre? | 15 |
| Orderly | organização | existe | existe | sem-A | existe | existe | existe | 1429 |
| Neatfile | organização | existe | sem-A | sem-A | livre? | existe | livre? | 9 |

## 3. Redução

### 12 semifinalistas
Filesteer, Folderledger, Sortanchor, Trustsort, Inodekeep, Keelmark, Tidymark, Neatfile, Quaystone, Filedger, Foldwright, Rhumb.

### 6 finalistas
Sortanchor, Quaystone, Folderledger, Filedger, Foldwright, Filesteer.

### 3 recomendações

| Nome | Justificativa | Risco |
|---|---|---|
| **Sortanchor** | 0 repos, registries livres, pronúncia razoável em PT/EN, une organização + âncora (segurança). Busca web não encontrou produto. | Pode soar utilitário; longo (10 letras). |
| **Quaystone** | Memorável, metáfora de porto seguro, 0 repos; empresas homônimas fora de software de arquivos. | Pronúncia em PT ("queistone") e marcas não verificadas. |
| **Folderledger** | 0 repos, registries livres, significa organização + registro (auditoria). | Longo; busca web de produto **pendente**; pouco "bonito". |

**Demovidos:** Filedger (Filedgr) e Foldwright (vários produtos de software).

## 4. Posições dos conselhos (resumo)

- **V1 (produto):** Sortanchor comunica benefício; Folderledger explica o journal; Quaystone é memorável.
- **V2 (design):** Quaystone tem melhor potencial visual; Rhumb é o mais distinto; Folderledger é burocrático.
- **V3 (engenharia):** Sortanchor e Folderledger têm melhor perfil de colisão.
- **V4 (risco):** rejeitar Filedger e Foldwright; Quaystone exige busca de marca pelas empresas homônimas; nenhum nome é seguro até busca jurídica.

## 5. Pronúncia

| Nome | PT-BR (aprox.) | EN (aprox.) |
|---|---|---|
| Sortanchor | "sort-âncor" | /ˈsɔːrtˌæŋkər/ |
| Quaystone | "queistone" | /ˈkiːstoʊn/ |
| Folderledger | "fôlder-lédjer" | /ˈfoʊldərˌlɛdʒər/ |

## 6. Recomendação final

Apresentar **Sortanchor**, **Quaystone** e **Folderledger** ao proprietário. Nenhum é homologado. Antes da escolha: busca de marca (INPI/USPTO/EUIPO), domínio e handles, teste de pronúncia com falantes.

## 7. Limitações

- DNS existente não significa domínio indisponível comercialmente.
- Registries podem ser ocupados depois.
- Busca web não é busca de marca.
- Só 4 nomes foram pesquisados na web.
- Preferência estética é subjetiva e não foi testada com usuários.
