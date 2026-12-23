# 12 — Conselhos simulados V1–V4 (FP-GOV-003B)

> **Simulado.** Papéis de IA, não pessoas nem organizações. Não substitui G9.
> Regra: aprovação geral não esconde bloqueio crítico.

## 0. Dimensões avaliadas separadamente

| Dimensão | Veredito | Base |
|---|---|---|
| Núcleo somente leitura | **GO COM RESSALVAS** | 192 testes, cobertura medida, E2E real |
| Integração desktop | **GO (Linux)** | Tauri/WebKitGTK real, capabilities `[]` |
| Segurança do executor | **NO-GO** | TOCTOU, lease, WAL, energia |
| Prontidão de publicação | **CONDICIONAL** | Snapshot sanitizado necessário; C3 pendente |
| Qualidade da documentação | **GO COM RESSALVAS** | Bilíngue, honesta, mas volumosa |
| Reprodutibilidade | **GO COM RESSALVAS** | Scripts e logs; CI remota não executada |
| Sustentabilidade técnica | **CONDICIONAL** | Mantenedor solo, escopo amplo |

## V1 — Utilidade e sustentabilidade

**Veredito: GO CONDICIONAL para publicar o núcleo de leitura; NO-GO para escrita.**

- **Sustenta:** o produto agora tem um caminho real de ponta a ponta, benchmarks
  físicos e cobertura; a publicação pré-alpha é útil para atrair contribuição e
  validar a dor sem prometer estabilidade.
- **Condena:** escopo grande para mantenedor solo, documentação pesada, nenhuma
  validação com usuários (C5), nome de produto ainda em disputa.
- **Recomendação:** publicar como toolkit de análise/planejamento somente
  leitura, com roadmap curto e releases raros.

## V2 — Experiência, produto e portfólio

**Veredito: GO CONDICIONAL.**

- **Sustenta:** UI declara limites, estados de erro e “nada foi alterado”; E2E
  real em WebKitGTK é um diferencial; README honesto em dois idiomas.
- **Condena:** ainda convive com dados fictícios; histórico/detalhes incompletos;
  progresso por polling; sem seletor de pasta; a11y humana não medida.
- **Recomendação:** consolidar um caminho principal único antes de adicionar
  recursos.

## V3 — Engenharia de sistemas, Rust e segurança

**Veredito: GO para leitura; NO-GO para escrita.**

- **Sustenta:** `unsafe` confinado, DTOs fechados, capabilities `[]`, erros
  tipados, async isolado, cobertura medida, dependências auditadas, ícone com
  origem própria, SBOM e avisos.
- **Condena:** TOCTOU residual, claims sem lease, WAL sem poda, sem timeout,
  comandos síncronos restantes, `core:default` removido mas APIs core futuras
  exigirão revisão.
- **Recomendação:** manter escrita desligada; resolver P0 antes de qualquer
  promoção.

## V4 — Perda de dados, corridas e riscos residuais

**Veredito: NO-GO para o executor; GO COM RESSALVAS para leitura.**

- **Sustenta (leitura):** não há caminho de escrita; o pior caso é DoS local
  limitado ou leitura dentro de raízes autorizadas; limites explícitos.
- **Condena (escrita):** janela TOCTOU, sem fencing, sem política de WAL,
  recuperação não testada sob energia real. Qualquer um bloqueia.
- **Regra aplicada:** falha crítica de integridade impede a funcionalidade
  afetada; o núcleo de leitura segue independente.
- **Recomendação:** FP-EXEC-001 com teste de energia em VM e revisão V4 antes de
  qualquer habilitação.

## Síntese

| Conselho | Leitura | Escrita | Publicação |
|---|---|---|---|
| V1 | GO CONDICIONAL | NO-GO | Condicional |
| V2 | GO CONDICIONAL | NO-GO | Condicional |
| V3 | GO | NO-GO | Condicional |
| V4 | GO COM RESSALVAS | NO-GO | Condicional |

**Consenso:** publicar o núcleo somente leitura é defensável após snapshot sanitizado e C3; habilitar escrita não é.
