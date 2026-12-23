# 06 — Produto, concorrência e naming

- **Data:** 2026-12-22
- **Regra:** fato documentado ≠ hipótese. Personas sintéticas são análise hipotética, **não** pesquisa humana.

## 1. Reavaliação da pesquisa competitiva

### 1.1 Afirmações conferidas contra fontes públicas (consulta 2026-12-22)

| Afirmação anterior | Fonte consultada | Veredito |
|---|---|---|
| Hazel é macOS e pago | noodlesoft.com / resenhas 2026 | **Confirmado** (licença única US$ 42 na versão 6) |
| DropIt é Windows e parou em 2018 | SourceForge do projeto | **Confirmado** (8.5.1, 2018-02-10, Windows) |
| Advanced Renamer é Win/mac/Linux | advancedrenamer.com | **Confirmado** (v4.30, 2026-12-09, "Windows, macOS and Linux") |
| File Pilot já ocupa o nome no segmento | GitHub/npm/PyPI/DNS | **Confirmado** (158 repositórios GitHub; `filepilot` no npm e PyPI; .com/.io ativos) |
| Bulk Rename Utility é Windows-only | — | **Não reverificado nesta rodada** (herdado; sem fonte nova consultada) |

### 1.2 Afirmações sem fonte ou insuficientes

- Números de issue (`Mouzi #18`, `organize #373`, `fclones #353`) sem URL.
- "Revert limitado do Hazel" sem documento.
- Preços não comparados em profundidade; modelos comerciais descritos de forma genérica.
- Matriz de diferenciais: "Duplicatas integradas ✔ (P0)" para FilePilot é **proposta**, não capacidade existente no M0: o planner não agrupa duplicatas e o `Condition` atual do motor de regras **não tem variante de hash**. A detecção de duplicatas é escopo P0 futuro, não código.
- Nenhum concorrente foi executado; a experiência de uso é descrita por documentação pública.

### 1.3 Concorrentes avaliados de forma insuficiente

F2, FileBot, Czkawka e Dolphin só por documentação; nenhuma ferramenta de automação para Linux além do Mouzi foi examinada; nenhuma ferramenta comercial teve preço/fluxo verificados.

## 2. Os quatro pilares: diferencial percebido ou qualidade técnica?

| Pilar | Evidência técnica | Evidência de percepção pelo público |
|---|---|---|
| **Predictability** | Planner determinístico, status por item, ordem topológica | Só protótipo estático; não testado com pessoas |
| **Explainability** | `PlanItem::explanation`, razões por item, validação de regras | Protótipo; não testado |
| **Recoverability** | Journal CAS, recovery conservador, undo verificado no harness | Backend real em M0; **UI de recovery é protótipo**; não testado |
| **Auditability** | Eventos append-only, `recovery_records` | **Não há UI de auditoria**; protótipo de histórico apenas |

**Leitura:** hoje os quatro são majoritariamente **qualidades técnicas internas**. Explainability e Recoverability têm alguma representação visual; Auditability quase nenhuma. Nenhum foi testado como diferencial percebido. A hipótese "confiança/auditoria é o espaço defensável" continua **não validada**.

## 3. Simulações de uso (HIPOTÉTICAS, personas sintéticas)

> Estas linhas são raciocínio estruturado, não entrevistas. Não há participantes.

| Perfil | Necessidade principal | Frequência hip. | Alternativas atuais | Barreira de confiança | Utilidade potencial |
|---|---|---|---|---|---|
| Desenvolvedor | Downloads/builds/artefatos misturados | Alta | scripts, organize, fclones | prefere CLI e reversibilidade | Média-alta se scriptável |
| Designer | Versões PSD/PNG/fontes | Alta | Finder/Explorer, Bridge | medo de quebrar referências | Alta com preview de conflito |
| Fotógrafo | Milhares de fotos, duplicatas, EXIF | Muito alta | Lightroom, digiKam, Czkawka | move para disco externo (entre-FS) | Alta só com entre-FS (P1) |
| Editor de vídeo | Proxies, renders, takes grandes | Alta | gerenciador, scripts | arquivos enormes, discos externos | Média (depende de entre-FS) |
| Estudante | Documentos, slides, PDFs | Média | manual | pouca experiência | Baixa-média |
| Profissional de TI | NAS, servidores, estações | Alta | rsync, scripts, gerenciadores | exige logs e headless | Alta para journal (nicho) |
| Usuário comum | Bagunça ocasional | Baixa-média | gerenciador do SO | medo de perder algo | Média com D2 |
| Usuário avançado | Bibliotecas grandes, regras | Alta | organize, scripts | quer controle total | Alta com D1 |
| Usuário com tecnologia assistiva | Operar por teclado/leitor de tela | Depende | gerenciador + AT | precisa de nomes e foco previsíveis | **Não aferível sem teste humano** |

**Consequências:** o público mais beneficiado (fotógrafos/editores com discos externos) colide com a restrição de entre-FS bloqueada no MVP. Isso é uma tensão de escopo real, não um detalhe. Os devs/TI são o público mais compatível com o MVP atual.

## 4. Hipóteses priorizadas e critérios de validação

| Prior. | Hipótese | Critério para validar | Critério para falsificar |
|---|---|---|---|
| H1 | Usuários confiam mais quando veem prévia explicada antes de executar | ≥6/12 participantes entendem a prévia sem ajuda e preferem-na | Maioria prefere automação direta |
| H2 | Journal/undo verificado é decisivo para adoção | ≥6/12 citam undo/journal como fator de confiança | Ninguém usa o histórico |
| H3 | Conflitos e nomes não-UTF8 são dor real | ≥4/12 relatam ocorrência | Nenhum relato |
| H4 | Entre-FS é bloqueante para criadores | ≥6/12 de fotógrafos/editores exigem | Aceitam copiar manualmente |
| H5 | A11y por teclado é suficiente para AT | Teste Orca aprova F1–F6 | Bloqueio crítico |
| H6 | O público Linux existe e paga (ou doa) | Evidência de pesquisa real | Nenhum interesse |

Nenhuma foi testada. Não há disposição de pagamento estimada.

## 5. Naming

### 5.1 Reverificação independente (2026-12-22)

DNS A, registries e GitHub consultados agora:

| Nome | .com | .io | .dev | crates | npm | PyPI | GitHub repos |
|---|---|---|---|---|---|---|---|
| FilePilot | **ativo** | **ativo** | ativo (1ª consulta falhou, repetida ativa) | livre | **ocupado** | **ocupado** | **158** |
| Sortanchor | sem A | sem A | sem A | livre | livre | livre | **0** |
| Quaystone | **ativo** | sem A | sem A | livre | livre | livre | **0** |
| Folderledger | sem A | sem A | sem A | livre | livre | livre | **0** |
| Filedger | **ativo** | sem A | sem A | livre | livre | livre | 2 |
| Foldwright | **ativo** | sem A | sem A | livre | livre | livre | (consulta limitada por rate limit) |

"Sem A" **não** significa domínio disponível para compra; significa apenas sem registro DNS A no momento. Nenhuma busca de marca foi feita.

### 5.2 Candidatos

| Nome | Conceito | Vantagens | Desvantagens | Conflitos | Limitações |
|---|---|---|---|---|---|
| **Sortanchor** | organizar + âncora de segurança | colisão mínima, registries livres, une os dois eixos (ordem e estabilidade) | longo (10), pode soar utilitário | nenhum produto encontrado | sem busca jurídica; estética não testada |
| **Quaystone** | pedra do cais/porto seguro | memorável, boa sonoridade, curto conceitualmente | pronúncia PT "queistone" incerta; .com ocupado por empresas homônimas | empresas de imóveis/finanças/construção; .com ativo | marca não verificada |
| **Folderledger** | pasta + livro-razão | descreve organização + registro, ótimo para auditoria | 12 letras, burocrático, "folder" é neutro | nenhum | pouco apelativo; .com sem A mas pode estar à venda por terceiros |
| *FilePilot* | referência | familiar | ocupado no segmento | npm/PyPI/.com/.io + 158 repos | **não usar publicamente** |

### 5.3 Avaliação por vozes (simuladas)

| Nome | V1 produto | V2 design | V3 engenharia | V4 risco | Média |
|---|---:|---:|---:|---:|---:|
| Sortanchor | 7,5 | 6,5 | 8,0 | 7,0 | **7,25** |
| Folderledger | 6,5 | 5,5 | 7,5 | 7,0 | **6,6** |
| Quaystone | 7,0 | 8,0 | 7,0 | 5,5 | **6,9** |

### 5.4 Simulações de apresentação

- **README GitHub:** `Sortanchor` → "Sort files, anchored by evidence." `Folderledger` → claro mas longo. `Quaystone` → bonito, exige subtítulo explicativo.
- **Website:** Quaystone tem melhor potencial visual; Sortanchor comunica melhor o benefício; Folderledger parece ferramenta contábil.
- **Pacote (`crates`/`npm`/`PyPI`):** os três estão livres hoje; Sortanchor e Folderledger são mais previsíveis em minúsculas (`sortanchor`, `folderledger`).
- **App desktop:** `Sortanchor` cabe no título e no ícone (âncora + setas); `Folderledger` cabe mas é feio em fonte pequena; `Quaystone` cabe.
- **Documentação:** Folderledger dá o melhor nome para "ledger de eventos"; Sortanchor dá o melhor nome para o produto.
- **Recomendação entre usuários:** "usa o Sortanchor" funciona; "usa o Folderledger" soa genérico; "usa o Quaystone" precisa de explicação.

### 5.5 Ranking final

1. **Sortanchor** — menor risco de colisão combinado com semântica de organização + segurança.
2. **Folderledger** — melhor semântica de auditoria, pior estética e comprimento.
3. **Quaystone** — melhor som/visual, .com já ocupado e pronúncia PT incerta.

Nenhum nome é homologado. Nenhum domínio, marca ou conta foi registrado. Nenhuma rodada nova de nomes é necessária antes de o proprietário testar pronúncia e preferência; se nenhum agradar, uma nova rodada deve partir de outro campo semântico (não de variações dos três).
