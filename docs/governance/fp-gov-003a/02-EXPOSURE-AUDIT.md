# 02 — Auditoria de exposição pública

- **Data:** 2026-12-23
- **Raiz auditada:** a árvore do projeto (caminho abreviado neste relatório;
  nenhum caminho local é reproduzido aqui)
- **Classificação por máquina:** `evidence/exposure-classification.json`
- **Cópias sanitizadas:** `sanitized/INDEX.json`

## 1. Método

Varredura recursiva de todos os arquivos candidatos (excluindo `target/`,
`node_modules/`, `dist/`, `test-results/` e `.git/`), com:

1. detecção do caminho absoluto do projeto em texto e binário;
2. classificação por tipo (texto, bytecode, PNG, ZIP);
3. inspeção de créditos, e-mails, identificadores e configuração;
4. geração de cópia sanitizada para cada texto afetado;
5. verificação de que as cópias não contêm mais o valor privado.

O método detecta **padrões**, não prova ausência de segredo ofuscado ou em
binário. Ele não substitui revisão humana.

## 2. Classes

| Classe | Significado | Ação de publicação |
|---|---|---|
| **PUBLIC SAFE** | Nenhum caminho local detectado | Pode entrar no Git público |
| **PUBLIC AFTER SANITIZATION** | Texto com caminho local | Publicar somente a cópia sanitizada |
| **PRIVATE ONLY** | Binário/bytecode com caminho local | Nunca publicar |
| **REVIEW REQUIRED** | Binário visual ou pacote ZIP não auditável por texto | Revisão humana antes; fora do Git até lá |

## 3. Resultado por classe

Contagens no fechamento (a lista completa por arquivo está no JSON):

| Classe | Arquivos |
|---|---:|
| PUBLIC SAFE | 332 |
| PUBLIC AFTER SANITIZATION | 22 |
| PRIVATE ONLY | 6 |
| REVIEW REQUIRED | 102 (100 PNG + 2 ZIP) |
| **Total** | **462** |

As contagens crescem ao longo da operação porque novos documentos e evidências
são adicionados; o JSON é a fonte final.

## 4. PUBLIC AFTER SANITIZATION (texto)

Arquivos de governança, evidência e scripts que citam o caminho local:
documentos de baseline das operações 001, 002, 002A, 002B e 003, logs de build,
scripts de captura de protótipo, `apps/desktop/shots.mjs`, os `Cargo.toml` de
laboratório e o LCOV de cobertura desta operação.

Exposição real: nome de usuário local e estrutura de diretórios. Não há
credencial, token ou chave entre eles.

## 5. PRIVATE ONLY

Seis arquivos `__pycache__/*.pyc` gerados ao executar o PoC Python. São
artefatos de build sem valor de evidência; contêm o caminho local compilado.
Nunca devem ser versionados.

## 6. REVIEW REQUIRED

- **100 PNG** de screenshots de protótipos e prévias: podem conter texto visível
  com caminhos ou nomes. Sem OCR confiável nesta operação, não são declarados seguros.
- **2 ZIP** de evidência das operações 002/002B: como empacotam arquivos
  originais não sanitizados, precisam ser **regenerados** a partir das versões
  públicas antes de qualquer publicação.

## 7. Outras categorias inspecionadas

| Categoria | Resultado |
|---|---|
| Credenciais/tokens/chaves | Nenhum encontrado por padrão (`AKIA`, `ghp_`, `BEGIN … PRIVATE KEY`, `api_key`, `secret`, `password`) |
| E-mail do proprietário | Nenhuma ocorrência em arquivos |
| E-mails de terceiros | Presentes em SBOM npm (autores de pacotes); são metadados públicos de dependências |
| Nomes pessoais | Handle público do proprietário em documentos de autoria; identificador Tauri `dev.mrjgodzilla.filepilot.spike` |
| Usuário do sistema | Caminho local em 22 textos + 6 bytecodes (tratados acima) |
| Configuração privada | Sem `.env`, sem chaves locais versionadas |
| Logs | Logs de build/teste são sintéticos, mas contêm o caminho local (sanitizar) |
| Fixtures | Sintéticas, sob diretórios temporários; nenhum dado pessoal |
| Backups | Nenhum backup de dados reais |
| Binários | PNG/ZIP acima; nenhum executável ou instalador |
| Metadados | Não foi feita inspeção EXIF dos PNGs (REVIEW REQUIRED) |
| Relatórios de segurança | Documentos internos de risco; decisão de publicar é do proprietário |
| Documentação interna | Estratégia, riscos e evidências; decisão do proprietário |

## 8. Conclusão

- Nenhum segredo ou dado pessoal sensível além do caminho local.
- Publicação segura exige: usar as cópias sanitizadas, excluir bytecode,
  revisar/regenerar binários e confirmar a licença/nome.
- **Nada foi publicado.** A decisão final é do proprietário.
