# 13 — Plano de publicação

- **Data:** 2026-12-23
- **Repo candidato:** `mrjgodzilladev/filepilot`
- **Visibilidade atual:** não existe remoto. **Nada foi publicado.**

## 1. Disponibilidade do nome (consulta, não parecer jurídico)

| Fonte | Resultado |
|---|---|
| GitHub `mrjgodzilladev/filepilot` | **Livre** (repositório inexistente) |
| GitHub busca "FilePilot" | **Nome concorrido**: vários repositórios homônimos (gerenciadores de arquivos, ferramentas de organização) |
| npm `filepilot` | **Ocupado** (versão 1.0.5 existe) |
| npm `file-pilot` | Livre (404) |
| crates.io `filepilot` | Não apareceu na busca; confirmar com `cargo info` antes de publicar |

Consequência: o **repositório** pode usar o caminho, mas o **nome público do
produto** continua pendente (C2), e um eventual pacote npm precisará de outro
nome/escopo. Nada foi renomeado.

## 2. O que entra no Git público (após aprovação)

- Código-fonte Rust/TS/Svelte, testes, fixtures de teste (sintéticas).
- README, LICENSE, NOTICE, CONTRIBUTING, SECURITY, CHANGELOG, ROADMAP,
  BUILDING, docs/ARCHITECTURE, docs/SECURITY.
- `docs/governance/` com as cópias **sanitizadas** onde necessário.
- `.github/` (CI, templates).
- SBOM, cobertura, benchmarks e relatórios de governança sem dados privados.

## 3. O que fica fora (até decisão humana)

| Item | Motivo |
|---|---|
| 22 textos originais com caminho local | Evidência selada; cópia sanitizada é a pública |
| 6 `.pyc` | Bytecode com caminho local, sem valor |
| 2 ZIP de evidência | Empacotam originais não sanitizados; regenerar |
| 100 PNG | Metadados/OCR não auditados (REVIEW REQUIRED) |
| `target/`, `node_modules/`, `dist/`, `test-results/` | Build/cache |
| Arquivo de baseline e cópias privadas | Armazenamento privado |

## 4. Sequência proposta (exige aprovação)

1. Proprietário revisa esta operação e decide C2/C3 e os caminhos pessoais.
2. Confirmar as exclusões e rodar uma nova auditoria de exposição.
3. Criar remoto **privado** (`gh repo create mrjgodzilladev/filepilot --private`
   — **não executado**).
4. `git push -u origin main` (sem force).
5. Rodar CI no remoto pela primeira vez; corrigir o que falhar.
6. Revisar o repositório privado como se já fosse público.
7. Proprietário aprova a mudança de visibilidade.
8. Tornar público; proteger `main`.
9. Só depois: release, SBOM anexado, CHANGELOG e discussão.

## 5. Critérios de bloqueio antes de tornar público

- [ ] Aprovação final de exposição do proprietário.
- [ ] C2 resolvido (nome/codinome) e C3 confirmado.
- [ ] Caminhos pessoais: sanitizar ou aceitar formalmente.
- [ ] ZIPs regenerados e PNGs revisados ou excluídos.
- [ ] CI verde em ambiente remoto.
- [ ] Atribuições MPL-2.0 e aviso Unicode/Zlib revisados.
- [ ] Origem do ícone documentada.
- [ ] Nenhum segredo, dump ou dado pessoal em revisão manual.

## 6. Rollback

Como não há force push, o remoto só se desfaz por deleção do repositório
(decisão do proprietário) ou por commits corretivos. Não publicar antes dos
critérios é a única proteção real.

## 7. Estado remoto

Não criado, não configurado, nenhuma URL de remoto adicionada. A criação e a
visibilidade dependem da aprovação final.
