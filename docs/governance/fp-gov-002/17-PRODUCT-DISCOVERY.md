# 17 — Product discovery

- **Data:** 2026-12-22
- **Regra:** separar **fato** (evidência documentada) de **hipótese** (não validada). Nenhuma disposição de pagamento ou demanda é afirmada sem pesquisa.

## 1. Segmentos

| Segmento | Problemas | Frequência (hip.) | Gravidade (hip.) | Alternativas atuais | Barreiras de adoção | Risco percebido | Necessidade de confiança | Disposição potencial |
|---|---|---|---|---|---|---|---|---|
| Desenvolvedores | Downloads misturados, builds, docs, artefatos | Alta | Média | scripts, organize, fclones | querem CLI/automação, não UI | baixo (técnicos) | média | **Hipótese:** usariam se for rápido e scriptável |
| Profissionais de TI | Organizar servidores, NAS, estações | Alta | Média | rsync, scripts, gerenciadores | precisam headless e logs | médio | alta (auditoria) | **Hipótese:** nicho forte para journal |
| Criadores de conteúdo | Vídeos, áudios, projetos, exports | Alta | Alta (volume) | gerenciadores, Explorer/Finder | fluxo interativo, não regras | médio | média | **Hipótese:** alto valor em lote |
| Designers | PSD, PNG, fontes, versões | Alta | Alta | Finder/Explorer, Bridge | medo de quebrar referências | alto | alta | **Hipótese:** exigem conflito e preview |
| Fotógrafos | Milhares de fotos, duplicatas, EXIF | Muito alta | Alta | Lightroom, digiKam, Czkawka | confiança no move, disco externo | alto | alta | **Hipótese:** forte se entre-FS existir |
| Editores de vídeo | Proxies, renders, takes | Alta | Alta (tamanho) | gerenciadores, scripts | arquivos enormes, discos externos | alto | alta | **Hipótese:** depende de entre-FS |
| Estudantes | Documentos, slides, PDFs | Média | Baixa | manual | pouca idade de arquivo, pouco tempo | baixo | baixa | **Hipótese:** baixa |
| Grandes bibliotecas digitais | Arquivos antigos, duplicatas, backup | Alta | Alta | scripts, dedupe | medo de perder, escala | alto | altíssima | **Hipótese:** ótimo para journal + hash |
| Profissionais com arquivos recorrentes | Notas fiscais, contratos, clientes | Alta | Alta | File Juggler, organize | precisa regra estável e auditoria | alto | alta | **Hipótese:** pequena empresa em P1 |

Nenhum desses campos de frequência/gravidade/disposição foi validado com pessoas reais. São hipóteses a testar.

## 2. Fatos documentados (não hipóteses)

- Usuários de organizadores relatam arquivos movidos antes de o download terminar (Mouzi #18).
- Usuários pedem desfazer e há limitações documentadas em Hazel.
- Movimentação para NAS e nomes longos geram erros em ferramentas maduras (organize #373, fclones #353).
- Existem ferramentas gratuitas e pagas no segmento.
- O File Pilot já ocupa o nome no segmento.
- Ferramentas de renomeação oferecem preview e undo de lote há anos.

## 3. Hipóteses de posicionamento

### H-A "Organizador de arquivos orientado à segurança"

- **Mensagem:** "Você vê, entende e pode desfazer antes de confiar."
- **Diferenciação:** alta contra automação "mágica".
- **Utilidade:** clara para iniciantes e pessoas com medo.
- **Complexidade:** média (precisa de explicação e journal).
- **Público:** cautelosos, pequenas empresas, fotógrafos.
- **Risco:** pode parecer lento/“só um preview”.

### H-B "Workspace de planejamento e reorganização de bibliotecas digitais"

- **Mensagem:** "Planeje, compare e reorganize bibliotecas inteiras."
- **Diferenciação:** média/alta (workspace, não regra mágica).
- **Utilidade:** alta para power users, devs, bibliotecas grandes.
- **Complexidade:** alta.
- **Público:** técnicos e profissionais.
- **Risco:** intimida iniciantes; mercado menor.

### H-C "Ferramenta profissional de transformação auditável de filesystems"

- **Mensagem:** "Cada operação é registrada, verificada e recuperável."
- **Diferenciação:** alta no discurso, mas abstrata.
- **Utilidade:** TI, NAS, compliance.
- **Complexidade:** muito alta (precisa de garantias reais e suporte).
- **Público:** empresas e profissionais de infraestrutura.
- **Risco:** prometer demais, público exige suporte/SLA, fora do MVP.

## 4. Avaliação comparativa

| Critério | H-A | H-B | H-C |
|---|---|---|---|
| Diferenciação | Alta | Média/Alta | Alta |
| Utilidade percebida | Alta | Alta | Média (nicho) |
| Complexidade de entrega | Média | Alta | Muito alta |
| Público no MVP (D6) | **Alto** | Alto | Baixo |
| Risco de promessa | Médio | Médio | **Alto** |
| Sustentabilidade | Desconhecida | Desconhecida | Mais provável (B2B) |

## 5. Recomendação

**H-A como posicionamento primário**, com H-B como narrativa secundária ("workspace de revisão") e H-C reservado para depois, quando houver journal comprovado em produção.

Justificativa:
1. Alinha com a proposta de confiança e com o público D6.
2. É demonstrável nos protótipos atuais.
3. Não promete o que ainda não existe (como SLA corporativo).
4. Não depende de entre-FS para ser útil.

Os conselhos podem contestar; ver `29-CROSS-DELIBERATION.md`.

## 6. O que falsificaria

- Usuários não verem valor na prévia (preferirem automação direta).
- Ninguém usar journal/histórico.
- Concorrentes gratuitos resolverem "bem o suficiente".
- O público inicial não ter o problema com frequência.
- O esforço de revisão ser maior que o ganho.

## 7. Lacunas

Nenhuma entrevista, survey ou teste de usabilidade foi executado. Nenhuma métrica de mercado foi medida. Tudo em §1–§4 depende de validação humana futura.
