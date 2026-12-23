# 33 — M1 recommendation

- **Data:** 2026-12-22
- **Recomendação formal:** **GO CONDICIONAL** para M1.
- **M1 NÃO está autorizado.** Esta recomendação não inicia nada; G9 é do proprietário.

## 1. Justificativa

A fundação tem qualidade técnica suficiente para sustentar M1 somente leitura:

- 97 testes Rust, 35 cenários Python reproduzidos, 10 Playwright.
- Journal com CAS, WAL/FULL, recovery idempotente e evidência.
- FS ancorado por descritores, sem sobrescrita.
- Auditoria encontrou e corrigiu defeitos reais.
- Benchmarks reproduzíveis até 250k arquivos.

Mas há bloqueios que impedem M1 **amplo**:

- acessibilidade real não homologada por humano;
- validação de produto ausente;
- nome e licença abertos;
- plataformas reais não testadas.

## 2. Condições para GO

| ID | Condição | Quem |
|---|---|---|
| C1 | Teste humano com Orca aprovado (ou stack de apresentação trocada). | Proprietário + participante |
| C2 | Nome público decidido (ou autorização explícita para manter codinome em M1 interno). | Proprietário |
| C3 | Licença confirmada (Apache-2.0 ou outra). | Proprietário |
| C4 | Escopo P0 aprovado. | Proprietário |
| C5 | Pesquisa com usuários autorizada; executada ou explicitamente adiada com justificativa. | Proprietário |
| C6 | G9 assinado. | Proprietário |

Se qualquer condição não for atendida, a recomendação é **NO-GO**.

## 3. Escopo recomendado de M1 (se autorizado)

- Scanner com metadados e classificação de tipo.
- Exclusões e raízes autorizadas.
- Motor de regras declarativo.
- Planner com conflito/ciclo/collisions e ordem topológica.
- Prévia explicada por item, com filtros e sumário.
- UI somente leitura (direção D1 como base, D2 como modo).
- Nenhum executor de produção, nenhuma automação, nenhum delete, nenhum entre-FS.

## 4. Itens de engenharia recomendados para M1 (não bloqueiam o início, mas o sucesso)

1. DTOs IPC por **IDs opacos de plano**, nunca caminho.
2. `RootId` na persistência do journal (tabela de raízes).
3. Instância única do app.
4. Lease/heartbeat de claim.
5. Streaming do plano antes de 1M.
6. Cobertura medida em CI.
7. `cargo-deny` + SBOM assinado.
8. Teste de contrato IPC por comando.

## 5. O que faria esta recomendação virar NO-GO

- Orca humano reprovar sem alternativa de stack.
- Pesquisa com usuários indicar que o problema não existe ou que o esforço de revisão é pior.
- Qualquer perda de dados em teste.
- Proprietário não aprovar nome/licença/escopo.
- Evidência de que o mercado não sustenta o projeto.

## 6. Decisão solicitada ao proprietário

Aprovar ou não as condições C1–C6 e autorizar G9. O agente **não** inicia M1 em nenhuma hipótese nesta operação.
