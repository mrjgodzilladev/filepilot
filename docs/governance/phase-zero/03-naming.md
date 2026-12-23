# Naming e governança de marca

- **Data:** 2026-12-22
- **Status:** `FilePilot` é **codinome provisório**. Nenhum nome público foi aprovado.
- **Aviso jurídico:** esta pesquisa é **preliminar e não é opinião jurídica**. Disponibilidade de domínio, registro de marca ou liberdade de uso **não foram** verificadas em bases de marcas (INPI, USPTO, EUIPO).

---

## 1. Conflito com "File Pilot" / "FilePilot"

| Fonte | O que é | Evidência |
|---|---|---|
| https://filepilot.tech/ | **File Pilot**, gerenciador de arquivos para Windows (Voidstar / Vuk Rajacic), beta 0.8.5, marca "File Pilot ™" exibida no site, 400k+ downloads declarados. | [DOC] Site oficial consultado em 2026-12-22. |
| https://filepilot.io/ | **FilePilot** (Países Baixos): "copiloto digital para gestão de documentos", organização automática de anexos de e-mail no Google Drive com IA. | [DOC] Título e descrição retornados na busca (o site falhou ao ser buscado diretamente: erro de transporte em 2026-12-22). |
| https://filepilot.tax/ | **Filepilot**: automação de fluxo contábil/fiscal. | [DOC] Resultado de busca. |
| https://filepilot.co/ | Também aponta para o **File Pilot** gerenciador de arquivos Windows. | [DOC] Resultado de busca. |
| Microsoft Store (`9np2lgw7kwlv`) | **FilePilot**: analisador de armazenamento e automação de arquivos para Windows 11, com organizador e regras. | [DOC] Listagem da Store exibida na busca. |
| G2 (listagem de produtos GitHub) | **FilePilot**: cliente desktop open-source de transferência SFTP/FTP/S3/WebDAV em Tauri + Rust. | [DOC] Descrição indexada na busca. |
| https://filepilot.handmade.network/ | Página do File Pilot no Handmade Network. | [DOC] |

### Conclusão

1. `FilePilot` está **ocupado em múltiplos segmentos** exatamente no nosso campo (gerenciamento/organização de arquivos), incluindo um concorrente direto de nome e outro de função.
2. Usar `FilePilot` publicamente criaria confusão de marca e risco de reclamação, além de SEO impossível.
3. Portanto: manter `FilePilot` apenas como **codinome interno**; nenhum artefato público, repositório remoto ou release deve usar esse nome até decisão humana.

---

## 2. Critérios para o nome

1. Pronunciável em pt-BR e inglês; curto (2–3 sílabas).
2. Sem conotação negativa nos idiomas principais.
3. Baixa colisão em GitHub, npm, PyPI, crates.io e domínio.
4. Relacionado a organização, navegação, segurança ou controle de arquivos.
5. Memorável e distinto de "File Pilot", "Hazel", "Mouzi", "organize".
6. Livre de marcas registradas no setor (a verificar juridicamente).

---

## 3. Verificação preliminar executada

Método (2026-12-22, nesta máquina): consulta DNS de A para `.com`, `.io`, `.dev`; existência de pacote em crates.io, PyPI e npm; contagem de repositórios no GitHub com o nome (`in:name`). Ferramenta: script local em `/tmp/opencode`, nenhuma compra, conta ou criação de repositório.

> **Leitura correta:** `existe` = há registro DNS A naquele momento (pode ser domínio estacionado, não significa indisponível para compra). `sem-A` = sem registro A (não significa disponível). `livre?` = nenhum pacote com esse nome exato naquele registro naquele momento (não garante reserva futura). `github` = quantidade de repositórios com o termo no nome.

| Nome | .com | .io | .dev | crates.io | PyPI | npm | GitHub (nº repos) |
|---|---|---|---|---|---|---|---|
| Prumo | existe | existe | existe | existe | existe | livre? | 548 |
| Espalier | existe | existe | existe | existe | existe | existe | 41 |
| Binnacle | existe | sem-A | sem-A | existe | existe | existe | 150 |
| Rhumb | existe | existe | existe | livre? | existe | existe | 117 |
| Keelson | existe | existe | existe | existe | existe | existe | 147 |
| Filewright | existe | sem-A | sem-A | livre? | existe | livre? | 7 |
| **Filedger** | existe | sem-A | sem-A | livre? | livre? | livre? | **2** |
| Sortwise | existe | sem-A | sem-A | livre? | existe | livre? | 61 |
| Marline | existe | sem-A | existe | livre? | livre? | existe | 122 |
| Plimsoll | existe | sem-A | existe | existe | existe | existe | 97 |

Nenhum `.com` está livre de registro DNS; isso é esperado e não decide nada. O perfil de colisão de pacotes é o sinal mais informativo nesta etapa.

---

## 4. Candidatos

| Nome | Significado / metáfora | Força | Risco preliminar |
|---|---|---|---|
| **Filedger** | file + ledger: registro durável de tudo que aconteceu com os arquivos. | Colisão muito baixa (2 repos, pacotes livres); comunica auditoria e histórico, o núcleo da proposta. | Prefixo "File" lembra o espaço do File Pilot; pode ser grafado errado ("Filedger" vs "File Ledger"). |
| **Rhumb** | linha de rumo: direção constante sem desvio. | Curto, distinto, memorável. | Significado obscuro; PyPI/npm já ocupados. |
| **Filewright** | file + wright (artesão, como shipwright). | Comunica ofício e controle; poucas colisões. | Prefixo "File"; PyPI ocupado; som pouco claro em pt-BR. |
| **Binnacle** | estojo da bússola a bordo: protege e orienta. | Metáfora de segurança + navegação. | Longo, difícil de soletrar; 150 repos; pacotes ocupados. |
| **Espalier** | treliça que conduz a árvore a uma forma deliberada. | Metáfora de organização intencional. | Longo; pacotes ocupados; pronúncia ambígua. |
| **Keelson** | viga interna que dá rigidez à quilha. | Estrutura, estabilidade. | Obscuro; 147 repos; pacotes ocupados. |
| **Prumo** | fio de prumo: alinhamento e precisão. | Curto, identidade brasileira, bonito em pt-BR. | 548 repos; pacotes ocupados; pouco internacional. |
| **Plimsoll** | linha de carga máxima segura do navio. | Metáfora forte de limite e segurança. | 97 repos; pacotes ocupados; difícil de pronunciar. |
| **Marline** | corda náutica fina usada para amarrar. | Sonoro, curto. | npm ocupado; 122 repos; significado opaco. |
| **Sortwise** | ordenar com critério. | Claro e descritivo. | Genérico, cara de SaaS; PyPI ocupado; 61 repos. |

---

## 5. Recomendação

**Shortlist para decisão humana (G2):**

1. **Filedger** — melhor perfil de colisão e a semântica mais alinhada (auditoria, journal, confiança).
2. **Rhumb** — melhor distintividade e memorabilidade; aceitar que pacotes em PyPI/npm já existam.
3. **Filewright** — alternativa de marca "artesanal", com colisões moderadas.

Nenhum é declarado disponível. Todos os `.com` têm registro DNS ativo; a disponibilidade comercial precisa ser checada em registrador e em busca de marca.

---

## 6. Questões para o proprietário

1. Preferência por nome **descritivo** (Filedger, Sortwise) ou **metafórico** (Rhumb, Binnacle)?
2. O projeto deve evitar o prefixo "File" para não se aproximar do File Pilot?
3. Idiomas-alvo de marca: pt-BR, inglês, ambos?
4. Autoriza contratar busca de marca (INPI/USPTO/EUIPO) antes do G2?
5. Quem aprova o nome final: apenas o proprietário ou há conselho?

**Decisão necessária antes de qualquer repositório remoto, release ou material público.**
