# Segurança

Resumo operacional. O modelo de ameaça completo e os riscos residuais estão em
[`governance/fp-gov-003/03-THREAT-MODEL.md`](governance/fp-gov-003/03-THREAT-MODEL.md)
e [`governance/fp-gov-003/11-RESIDUAL-RISKS.md`](governance/fp-gov-003/11-RESIDUAL-RISKS.md).
A política de reporte está em [`../SECURITY.md`](../SECURITY.md).

## Ativos

1. Conteúdo dos arquivos do usuário.
2. Integridade do journal e das decisões de plano.
3. Isolamento da raiz autorizada (não ler/escrever fora dela).

## Fronteiras de confiança

| Zona | Confiança | Consequência |
|---|---|---|
| WebView/Svelte | **Não confiável** | Nenhum caminho absoluto, shell, rede ou diálogo; payload validado |
| IPC Tauri | Validação obrigatória | IDs opacos, `RelPath`, limites de tamanho |
| Backend Rust | Confiável, mas falível | Descritores, revalidação, journal |
| Filesystem | **Hostil/concorrente** | Pode mudar entre observar e agir |
| Operador | Autoriza raízes | Não é protegido contra si mesmo; G9 é humano |

## Ameaças e controles

| Ameaça | Controle atual | Cobertura |
|---|---|---|
| `..`/caminho absoluto no payload | `RelPath::new` rejeita; `deny_unknown_fields` no DTO | Testado |
| Symlink apontando para fora da raiz | `openat2 RESOLVE_BENEATH/NO_SYMLINKS`; scan não segue link | Testado (planner, workspace, integração) |
| Symlink circular | `O_NOFOLLOW`/resolução restrita; scan registra link e não desce | Testado |
| Escape de raiz por diretório-pai | `resolve_parent` ancora no descritor | Testado |
| TOCTOU entre validar e renomear | Revalidação imediatamente antes; detecção pós-fato; RENAME_NOREPLACE | **Parcial** — janela residual |
| Hardlink usado como "duplicata" | Inventário colapsa inode; candidatos ignoram mesmo objeto | Testado |
| Colisão Unicode NFC/NFD | Chave normalizada no planner; colisão reportada | Testado |
| Colisão por caixa em destino case-insensitive | Chave de caixa aproximada; status próprio | Testado (aproximação) |
| Nome não-UTF8 corrompido no IPC | Serialização lossless `$fp-bytes-hex`; round-trip | Testado |
| Recurso esgotado (árvore gigante, arquivo gigante) | Limites de entradas, resultados, hash, bytes e erros; truncamento explícito | Testado |
| Journal corrompido | Detecção de schema/corrupção; backup online verificado | Testado |
| Crash no meio da operação | Estados duráveis, recuperação, testes de crash |
| Claim órfão | Listagem e liberação só por identidade explícita; sem timeout mágico | Testado |
| WAL retido por leitor longo | Checkpoint reporta `busy`; **sem archive/prune** | **Residual** |
| WebView comprometida | Nenhuma permissão de plugin core (`permissions: []`), CSP restritiva, sem plugins de FS | Auditado |
| Nomes maliciosos/controle | Bytes preservados; UI escapa texto; tabela escapa `|` | Parcial |

## Garantias que NÃO são oferecidas

- **Eliminação de TOCTOU.** A janela entre a revalidação e a syscall por nome
  permanece; ela é reduzida e detectada, não eliminada.
- **Segurança contra outro processo do mesmo UID.** Ele tem os mesmos poderes.
- **Criptografia em repouso.** Não há.
- **Paridade de plataforma.** Só Linux foi validado.
- **Acessibilidade humana comprovada.** Testes automatizados não substituem
  leitor de tela e pessoa real.
- **Exclusão segura.** Não existe exclusão no produto. Se um dia existir,
  deverá usar a lixeira Freedesktop com metadados corretos e restauração
  protegida contra sobrescrita.

## Regras para quem for contribuir

1. Nunca adicione comando de escrita ao IPC sem projeto, invariantes, testes e
   aprovação de governança.
2. Nunca trate `canonicalize()` como proteção completa de TOCTOU.
3. Nunca use dados reais em testes; fixtures somente sob `/tmp/opencode` ou
   `/dev/shm`.
4. Nunca introduza segredo, dump ou dado pessoal no repositório.
5. Se um limite de recurso for atingido, ele deve ser reportado na saída.

## Verificação local

```bash
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo audit
npm --prefix apps/desktop run test:a11y
```
