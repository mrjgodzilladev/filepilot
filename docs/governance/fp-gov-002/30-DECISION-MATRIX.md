# 30 — Decision matrix

- **Data:** 2026-12-22
- **Escala:** 0–10 por critério, pesos do briefing (§20).
- **Regra:** item sem evidência é marcado como NÃO AVALIADO; nota agregada não compensa bloqueio crítico.

## 1. Matriz

| Critério | Peso | Nota | Contribuição | Evidência | Cobertura |
|---|---:|---:|---:|---|---|
| Segurança | 18% | 8 | 1,44 | Threat model, 97 testes, TOCTOU residual documentado, audit 0 vulns | Parcial (sem USB/rede/energia) |
| Integridade de dados | 17% | 8 | 1,36 | Journal CAS/WAL/FULL, recovery conservador, sem sobrescrita | Parcial (sem queda de energia/corrupção sutil) |
| Arquitetura | 12% | 8 | 0,96 | Crates coesos, sem ciclos, unsafe isolado | Boa |
| Acessibilidade | 12% | 5 | 0,60 | AT-SPI real, Orca falado, Qt comparado; humano pendente | Parcial |
| Desempenho | 10% | 8 | 0,80 | 10k completo, 250k scan/hash/plano | Boa para o dataset |
| Experiência | 10% | 6 | 0,60 | 3 direções, 54 estados, axe 0; sem teste humano | Parcial |
| Validação de produto | 10% | 2 | 0,20 | Nenhum usuário; pesquisa preparada apenas | **Não validado** |
| Testabilidade | 5% | 8 | 0,40 | Probes, fault injection, fixtures guardadas | Boa |
| Manutenibilidade | 4% | 7 | 0,28 | Código pequeno; dívidas registradas | Boa |
| Identidade | 2% | 5 | 0,10 | 3 direções, naming não decidido | Parcial |
| **Total** | **100%** | — | **6,74** | — | 100% dos critérios com alguma avaliação |

**Nota agregada: 6,74/10.**

A nota de "validação de produto" mede a **evidência disponível**, não o mérito do produto: não há dados de usuários, então a nota é baixa independentemente do potencial.

## 2. Notas dos conselhos

| Conselho | Nota | Diferença para a matriz |
|---|---:|---|
| V1 | 6,5 | -0,24 |
| V2 | 6,0 | -0,74 |
| V3 | 7,5 | +0,76 |
| V4 | 5,0 | -1,74 |
| Média | 6,25 | -0,49 |

A dispersão (5,0–7,5) mostra que a avaliação depende fortemente do peso dado a a11y/produto versus engenharia.

## 3. Sensibilidade

### 3.1 Peso da acessibilidade

A acessibilidade é o critério mais contestado. Variando seu peso e redistribuindo proporcionalmente os demais:

| Peso a11y | Nota agregada | Efeito |
|---:|---:|---|
| 6% | 6,83 | Sobe pouco |
| 12% (base) | 6,74 | Base |
| 18% | 6,65 | Desce |
| 24% | 6,56 | Desce mais |

A a11y **não** muda a nota agregada de forma dramática porque seu peso é 12%, mas muda a decisão de stack (ver `14-STACK-COMPARISON.md`), onde o peso é maior.

### 3.2 Peso da validação de produto

| Peso | Nota |
|---:|---:|
| 5% | 7,04 |
| 10% (base) | 6,74 |
| 20% | 6,14 |

Se a validação de produto for considerada central, a nota cai para ~6,1.

### 3.3 Cenários de evidência

| Cenário | Efeito esperado |
|---|---|
| Orca humano aprova | A11y 5 → 8; agregado ~7,1 |
| Orca humano reprova e troca para Qt | A11y 5 → 9, mas Rust integration/portabilidade caem; agregado ~6,8 com nova incerteza |
| Pesquisa com usuários positiva | Validação 2 → 6; agregado ~7,1 |
| Pesquisa negativa | Validação 2 → 1; agregado ~6,6 e produto questionado |
| Perda de dados em teste | Bloqueio crítico; agregado irrelevante |

## 4. Bloqueios críticos (não compensáveis)

1. **A11y humana pendente** → não homologar stack/UI.
2. **Validação de produto ausente** → não afirmar demanda.
3. **Plataformas reais não testadas** → não afirmar segurança além do ambiente atual.
4. **Nome/licença pendentes** → não publicar.

Nenhuma nota alta compensa qualquer um deles.

## 5. Conclusão

A fundação está **tecnicamente acima da média** (segurança, integridade, arquitetura, desempenho), mas a operação como um todo é **inconclusiva nos critérios que dependem de humanos** (acessibilidade real, produto, identidade). A matriz sustenta **GO CONDICIONAL** com condições, não GO.
