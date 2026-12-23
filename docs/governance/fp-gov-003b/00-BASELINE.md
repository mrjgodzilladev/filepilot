# 00 — Baseline e preservação (FP-GOV-003B)

- **Data:** 2026-12-23
- **Raiz:** `~/Documentos/Github/filepilot` (confirmada; nenhum repositório pai)
- **Branch:** `main` · **HEAD de abertura:** `bfd9953` · **5 commits** ·
  **358 arquivos rastreados** · árvore limpa · nenhum remoto.

## 1. Conferência da baseline relatada

| Dado | Confirmado? | Medição |
|---|---|---|
| HEAD `bfd9953`, 5 commits | **Sim** | `git rev-parse`/`git log` |
| 358 arquivos rastreados, tree limpa | **Sim** | `git ls-files`, `git status` |
| Nenhum remoto | **Sim** | `git remote -v` vazio |
| 176 testes Rust | **Sim** | Reproduzido |
| 35 cenários Python | **Sim** | `35 PASS, 0 FAIL` |
| 13 testes Playwright | **Sim** | Reproduzido |
| Cobertura Rust 82,12% linhas / 80,41% funções | **Sim** | Relatório da 003A preservado |
| SBOM 497 componentes | **Sim** | CycloneDX 1.5 |
| Dataset máximo 200.000 | **Sim** | Bench 003A |
| Tauri/WebKitGTK real validado | **Sim** | Transcrição 003A |
| Executor bloqueado, M1 NO-GO | **Sim** | Nenhuma capacidade nova |
| Manifestos 003A 60/60 e projeto 485/485 | **Sim** | `sha256sum -c` |
| Matriz 54 requisitos: 36 A + 18 não integrais | **Sim** | 17 A/P + 1 P |

## 2. Preservação durável (fora do repositório público)

- A baseline privada em `/tmp/opencode` foi **verificada por SHA-256** e
  **copiada** para um diretório dedicado em armazenamento físico local
  (`~/.local/share/`, btrfs em disco, permissões `0700` no diretório e `0600`
  nos arquivos).
- A cópia original em `/tmp` foi **mantida**, não apagada.
- Nenhum serviço externo de backup foi usado.
- A verificação foi repetida na cópia durável: **SHA-256 idêntico**.
- O caminho privado exato e os hashes ficam em um README privado **dentro** do
  diretório de backup, não neste relatório público.
- O ícone original substituído também foi preservado lá, com hash.

Isso remove a dependência exclusiva de armazenamento temporário para a baseline
de 003A. A operação 003B gera sua própria baseline ao final.

## 3. Estado no início da 003B

- Núcleo somente leitura funcional: scan, pesquisa, inventário, duplicatas,
  prévia e IPC assíncrono.
- Integração desktop real validada em Linux.
- Executor de produção ausente; M1 formal bloqueado por C1–C6.
- Publicação não executada; remoto inexistente.
- Pendências de publicação: caminhos pessoais em evidência, e-mail pessoal nos
  commits, 100 PNG + 2 ZIP sem revisão, C2/C3, CI remota.

## 4. Estado ao final

Ver `13-MASTER-REPORT` §2. Resumo: 192 testes Rust, 14 Playwright, cobertura
Rust remedida (78,28% no total da árvore, denominador maior), cobertura de
frontend 93,91% de bytes JS, benchmarks em btrfs físico, capabilities `[]`,
erros IPC tipados, case folding completo, avisos de terceiros, ícone original e
snapshot público sanitizado preparado.
