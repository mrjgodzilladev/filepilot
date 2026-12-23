# Naming e identidade de distribuição (recomendação)

- **Data:** 2026-12-23
- **Decisão:** apenas **recomendação** ao proprietário; nada foi renomeado.

## 1. Fatos verificados

| Fonte | Resultado |
|---|---|
| Conta GitHub | `mrjgodzilladev` (autenticada) |
| `mrjgodzilladev/filepilot` | **Livre** (`gh repo view` → not found) |
| Busca GitHub "FilePilot" | **Concorrido**: vários repositórios homônimos (gerenciadores/organizadores de arquivos) |
| npm `filepilot` | **Ocupado** (1.0.5) |
| npm `file-pilot` | Livre (404) |
| crates.io | `publish = false` no workspace; o nome `filepilot` não foi confirmado como livre |
| Identificador Tauri | `dev.mrjgodzilla.filepilot.spike` |
| Marca registrada | **Não pesquisada**; nenhuma conclusão jurídica |

## 2. Produto ≠ identificador técnico

- **Nome do produto:** “FilePilot” continua sendo o codinome de trabalho. Uma
  decisão pública (C2) pode mantê-lo ou trocá-lo.
- **Identificador de distribuição:** não precisa ser igual ao nome do produto.
  - GitHub: caminho `mrjgodzilladev/filepilot` (livre hoje).
  - npm: **não** usar `filepilot` (ocupado). Se um pacote JS for publicado,
    usar escopo `@mrjgodzilladev/...` (requer que o proprietário controle o
    escopo) ou outro nome verificável.
  - crates.io: o workspace não publica crates (`publish = false`); não há
    urgência de reservar nome.
  - Desktop: o identificador do bundle deve ser estável e próprio
    (`dev.mrjgodzilladev.filepilot` seria o padrão recomendado, em vez do
    `.spike` atual, antes do primeiro instalador).

## 3. Recomendação

1. **Manter “FilePilot”** como nome do repositório e do app por enquanto: há
   evidência interna consolidada e o caminho GitHub está livre.
2. **Não renomear automaticamente**; qualquer troca exige decisão do
   proprietário.
3. **Não declarar clearance.** Antes de uso comercial ou de publicar em loja,
   fazer busca de marca profissional.
4. Se houver distribuição via npm, usar pacote **scoped**, nunca o nome global
   ocupado.
5. Atualizar o identificador Tauri para algo sem “spike” **antes** de um
   instalador; hoje não há bundle.

## 4. Estado

C2 continua **pendente**. Este documento reduz a incerteza, não a substitui pela
decisão humana.
