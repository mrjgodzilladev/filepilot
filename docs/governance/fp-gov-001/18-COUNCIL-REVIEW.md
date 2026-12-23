# 18 — Council review (V1–V4) sobre M0

- **Data:** 2026-12-22
- **Natureza:** perspectivas analíticas simuladas sobre a mesma evidência. **Não são pareceres de pessoas reais independentes.** Divergências são mantidas, não suavizadas.

## V1 — Estratégia, sustentabilidade, utilidade e controle de escopo

**Parecer:** continuar com condições; não declarar GO.

- O escopo M0 foi respeitado: nenhum executor via IPC, nenhuma ação destrutiva, M1 não iniciado.
- A fundação Rust é útil e reutilizável, mas ainda não há produto utilizável. O valor para o usuário continua não testado (nenhuma entrevista).
- Nome público, licença e modelo de sustentação seguem indefinidos. Nenhum deles impede M0, todos impedem lançamento.
- O spike de acessibilidade revelou um custo real (texto estático não chega ao leitor de tela), o que afeta a promessa de clareza.
- **Recomendação:** autorizar a pesquisa com usuários e o teste humano de Orca antes de M1; não investir em mais UI até isso.

## V2 — Experiência desktop, acessibilidade, clareza e confiança

**Parecer:** cauteloso. A experiência conceitual é forte; a acessibilidade não está provada.

- Os protótipos A/B comunicam controle e previsibilidade; a linguagem "nada foi alterado" é boa.
- A-4 é denso; B-5 é claro. A recomendação A com modo B parece correta, mas precisa de teste com iniciantes.
- **Achado crítico:** no WebKitGTK, texto estático puro não é exposto ao AT-SPI. Uma UI que explica decisões por texto pode ser silenciosa para leitores de tela. A mitigação por `aria-label` funciona, mas exige disciplina em cada elemento informativo.
- O diálogo funciona por AT-SPI (abrir, alterar rádio, fechar), o que é um bom sinal.
- **Não homologar** a acessibilidade sem uma sessão humana com Orca.
- **Recomendação:** manter Tauri condicionalmente, com o teste humano como gate; se falhar, Qt é a alternativa com melhor a11y nativa observada.

## V3 — Rust, arquitetura, filesystem, segurança, desempenho, manutenibilidade

**Parecer:** fundação sólida, com ressalvas mensuráveis.

- Separação de crates correta; `unsafe` isolado em `fp-sys`; domínio independente de UI; 89 testes; clippy limpo no conjunto padrão.
- Protocolo de FS ancorado por descritores + `RENAME_NOREPLACE` + journal é a escolha certa. A janela TOCTOU residual está documentada, não escondida.
- Desempenho: scan/hash/plano escalam bem (100k em ~1,4 s somados). O journal domina a execução (2,0 s de 2,65 s em 10k) e o RSS em 100k chega a 185 MB. Antes de M1, vale medir retenção e compactação do journal.
- O executor é de processo único; M2 precisa de paralelismo controlado.
- Sem Windows/macOS, sem queda de energia, sem USB/NFS.
- **Recomendação:** seguir com M1 após o gate de a11y; manter os limites de escopo.

## V4 — Falhas de premissa, corrupção, perda de dados, cenários hostis, bloqueios de release

**Parecer:** nenhum bloqueio para concluir M0; vários bloqueios para release.

- **Premissa que falhou parcialmente:** "a a11y do webview será aceitável" ainda não é verdade nem mentira; é não testada com humano. O achado de texto estático é sério.
- **Perda de dados:** o MVP bloqueia entre FS, não tem delete e usa NOREPLACE. Residuais: TOCTOU, corrupção de journal, queda de energia, falso positivo aprovado pelo usuário.
- **Cenários hostis não cobertos:** USB real, NFS/SMB, journal adulterado, parser de documentos (P1), IPC comprometido.
- **Bloqueios de release (não de M0):** teste humano de a11y, nome, licença, pesquisa com usuários, recuperação em hardware real, revisão de segurança do IPC com rate limit.
- **Recomendação:** não chamar M0 de "seguro para uso real"; a classificação correta é fundação validada com ressalvas.

---

## Contrapontos

### C1 — V1 × V4: acelerar ou parar?
- **V1:** há valor em entregar algo e aprender com uso.
- **V4:** sem teste humano de a11y e com recuperação não testada em hardware real, "entregar" pode queimar a confiança que é o produto.
- **Síntese proposta:** não parar a engenharia, mas não lançar nem homologar; fazer o teste de Orca e a pesquisa antes de M1.

### C2 — V2 × V3: webview vale a pena?
- **V2:** a a11y nativa do Qt foi demonstrada; a do WebKitGTK tem lacunas.
- **V3:** Rust + Tauri dá segurança de núcleo, binário leve e portabilidade; trocar para Python/Qt tem custos de distribuição e segurança.
- **Síntese:** decisão empírica: teste Orca. Se o webview for utilizável com nomes explícitos, manter; se não, trocar.

### C3 — V3 × V1: otimizar o journal agora?
- **V3:** o journal domina; medir retenção e batching.
- **V1:** não otimizar antes de ter uso real; o custo atual é aceitável para 10k.
- **Síntese:** medir e documentar, sem mudar o protocolo antes de M2.

### C4 — V4 × V2: densidade
- **V4:** excesso de informação aumenta erro de aprovação.
- **V2:** A precisa ser rápido para lotes; B é lento.
- **Síntese:** A como base, B como modo de revisão; testar qual reduz erro.

## Divergências registradas

| ID | Divergência | Situação |
|---|---|---|
| D-M0-01 | Homologar a stack Tauri agora? V3 aceita; V2/V4 não. | **Pendente** de teste humano com Orca. |
| D-M0-02 | Fazer pesquisa com usuários antes de M1? V1/V2 sim; V3 vê engenharia paralela. | **Pendente** de autorização do proprietário. |
| D-M0-03 | Nome público. | **Pendente** do proprietário. |
| D-M0-04 | Licença final. | **Pendente** do proprietário. |
| D-M0-05 | Otimizar journal antes de M1? | Adiado para M2. |
| D-M0-06 | Direção visual A vs B. | **Pendente** de teste com usuários. |

## Conclusão do conselho (síntese, não unanimidade)

Prosseguir com M0 como **fundação validada com ressalvas**, não homologar a11y/stack, não iniciar M1 antes do G9 e da sessão humana de Orca.
