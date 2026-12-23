# 09 — IPC security

- **Data:** 2026-12-22
- **Implementação:** `apps/desktop/src-tauri` (Tauri v2), frontend Svelte.
- **Premissa:** o frontend **não** é fronteira de confiança.

## 1. Superfície exposta em M0

| Comando | Entrada | Saída | Efeito no filesystem | Permissão |
|---|---|---|---|---|
| `app_info` | nenhuma | nome/versão/fase | **Nenhum** | `core:default` |
| `validate_rule` | string JSON ≤ 1 MiB | `{ok, rules}` ou erro | **Nenhum** | `core:default` |

Não existem comandos de: ler/escrever/mover/copiar/renomear/apagar arquivo, listar diretório, abrir diálogo nativo, executar shell, abrir URL, rede ou banco de dados.

## 2. Capabilities e configuração

`capabilities/default.json`:

```json
{
  "identifier": "main-capability",
  "windows": ["main"],
  "permissions": ["core:default"]
}
```

- Nenhum plugin Tauri (fs, shell, dialog, http, opener) está instalado.
- CSP: `default-src 'self'; style-src 'self' 'unsafe-inline'; img-src 'self' data:; connect-src ipc: http://ipc.localhost`.
- Nenhum carregamento remoto; nenhum `http://` externo no frontend.
- `frontendDist` é o bundle local; em debug usa `devUrl` local.

## 3. Validação no backend

`validate_rule`:

1. Rejeita payload > 1 MiB.
2. Faz parse estrito para `fp_domain::RuleSet` (Serde).
3. `RuleSet::validate`:
   - ≤ 1000 regras;
   - id e nome não vazios e únicos;
   - ≥ 1 condição por regra;
   - `dest_dir` é `RelPath` válido (relativo, sem `..`, sem NUL, não vazio);
   - `rename` sem efeito é rejeitado.
4. Retorna apenas contagem, nunca ecoa o payload.

Testes (6): regra válida; JSON malformado; destino absoluto; traversal; id duplicado; payload gigante.

## 4. Princípios aplicados

| Princípio | Como |
|---|---|
| Menor privilégio | Só `core:default`; dois comandos puros. |
| Nenhum comando genérico de FS | Não há API de caminho no IPC. |
| Raízes no backend | A UI não envia nem recebe caminho absoluto; DTO de prévia usa `root_id` + caminho relativo. |
| Planos revisados e identificados | Requisito de M1: `PlanFingerprint` e versão do plano antes de qualquer execução. **Não implementado em M0** porque não há execução via IPC. |
| Revalidação na execução | Implementada no harness, não exposta via IPC. |
| Rejeição de comandos adulterados | Validação de schema + limites. |
| Renderização segura | Svelte escapa por padrão; **`{@html}` não é usado** (verificado por grep). |
| Limites de IPC/recurso | 1 MiB, 1000 regras, strings ≤ 4096, 10k itens de plano. |
| Testes de conteúdo hostil | Testes de validação em Rust. |

## 5. O que uma WebView comprometida consegue fazer em M0

- Chamar `app_info` (inofensivo).
- Chamar `validate_rule` com até 1 MiB de JSON: parse + validação, custo limitado.
- **Não** acessa arquivos, rede, shell, diálogos ou o journal.
- Pode danificar a si mesma/UI, mas não os dados do usuário.

## 6. Riscos residuais

1. Vulnerabilidade de escape no WebKitGTK/Tauri core (fora do controle do app; atualizar).
2. DoS de UI com payloads repetidos (limite por tamanho, não por taxa; um rate limit de IPC é M1).
3. Engenharia social: usuário aprova um plano ruim. Mitigação é UX (explicação, prévia, undo), não IPC.

## 7. Requisitos para M1

- Rate limit de comandos e cancelamento.
- `PlanFingerprint` obrigatório: a execução referencia um plano revisado e imutável.
- Nenhum caminho absoluto no DTO.
- Teste de contrato por comando, incluindo entradas hostis.
- Teste de XSS com conteúdo de nome de arquivo malicioso.
- Auditoria do `tauri.conf.json` e das capabilities em CI.
