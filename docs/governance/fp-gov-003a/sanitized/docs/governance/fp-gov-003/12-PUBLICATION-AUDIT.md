# 12 — Auditoria de exposição e publicação

- **Data:** 2026-12-23
- **Raiz:** `<REPO>` (confirmada)
- **Remoto candidato:** `mrjgodzilladev/filepilot` — **não confirmado**
- **Git:** **inexistente** nesta operação
- **Visibilidade/publicação:** inalteradas; **nada foi publicado**

## 1. Checklist exigido

| Item | Resultado | Evidência |
|---|---|---|
| Arquivos staged | Nenhum (sem Git) | `ls -a`; nenhum `.git` |
| Histórico Git | Não existe | idem |
| Segredos | **Nenhum encontrado** por padrão de chaves/tokens/senhas | grep de `BEGIN … PRIVATE KEY`, `api_key`, `secret`, `password`, `AKIA…`, `ghp_…` |
| Dados pessoais | Caminhos `/home/<usuario>` em **23 arquivos** de documentação/evidência; handle do proprietário em documentos e identificador Tauri | `grep -rl` |
| Caminhos locais sensíveis | Sem caminhos de clientes, Downloads reais ou discos externos; apenas a raiz do projeto | idem |
| Dumps e fixtures | Nenhum dump real; fixtures de evidência são sintéticas | Busca por `.db/.sqlite`: 0 |
| Arquivos binários | **100 PNG** (screenshots de protótipos) + **2 ZIP** de evidência = 20 MB | `find`/`du` |
| Licenças | Workspace Apache-2.0; `LICENSE`/`NOTICE` preparados; inventário de licenças de dependências **incompleto** (cargo-license ausente) | `cargo metadata` |
| Relatórios privados | Documentos de governança contêm riscos, estratégia e evidências internas; decisão de publicar é do proprietário | `docs/governance/` |
| Permissões Tauri | `core:default`, sem plugins de FS/shell/diálogo/HTTP | `10-IPC-AUDIT` |
| `.gitignore` | Preparado (target, dist, node_modules, journals, segredos, test-results) | `.gitignore` |

## 2. Detalhes dos achados

### Privacidade de caminhos
Os 23 arquivos com `/home/<usuario>` são documentos de governança, scripts de
evidência e logs históricos. Eles revelam o nome de usuário local e a estrutura
de diretórios. O handle público `mrjgodzilladev` já aparece no identificador
Tauri `dev.mrjgodzilla.filepilot.spike`.

Opções (decisão humana, não tomada):
1. sanitizar os caminhos antes do primeiro commit (substituir por
   `/caminho/do/projeto`);
2. publicar como estão, aceitando a exposição do username;
3. manter parte de `docs/governance` fora do repositório público.

Alterar evidência histórica sem decisão violaria a preservação de baseline.

### Binários
Screenshots e pacotes ZIP de evidência são intencionais e sintéticos. Nenhum
binário executável ou instalador está no repositório (`bundle.active=false`).
O `target/` local não deve ser versionado.

### Licenças
O `LICENSE` Apache-2.0 está presente. A auditoria completa das licenças das
dependências transitivas não foi feita nesta operação; antes de publicar,
recomenda-se gerar inventário (cargo-license/cargo-deny) e SBOM.

## 3. Segredos: limite do método
A busca é baseada em padrões. Ela não prova ausência de segredo ofuscado ou em
binário. Antes de publicar, o proprietário deve revisar manualmente os arquivos
que contenham configuração ou logs.

## 4. Preparação do remoto (sem publicar)

- `.gitignore`, templates de issue/PR e workflow de CI estão prontos.
- Sugestão de sequência, **somente após aprovação de exposição**:
  1. `git init` na raiz confirmada;
  2. revisar `git status` e os 23 caminhos pessoais;
  3. commits incrementais (domínio → fs → core → desktop → docs);
  4. criar remoto `mrjgodzilladev/filepilot` (nome a confirmar) com visibilidade
     decidida pelo proprietário;
  5. `git push` normal, nunca force push.

## 5. Veredito

**NÃO PUBLICADO.** A superfície técnica está majoritariamente limpa (sem
segredos, sem dumps reais, sem binários executáveis), mas a publicação depende
de decisões humanas pendentes:

- [ ] aprovar exposição final;
- [ ] decidir sobre caminhos pessoais nas evidências (RR-15);
- [ ] confirmar nome público (C2) e licença (C3);
- [ ] definir quais documentos de governança são públicos;
- [ ] executar a CI em ambiente remoto pela primeira vez;
- [ ] gerar inventário de licenças/SBOM.

Até lá, o repositório remoto não deve ser criado, tornado público ou receber
push.
