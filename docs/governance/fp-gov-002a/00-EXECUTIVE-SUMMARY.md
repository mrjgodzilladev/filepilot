# 00 — Executive summary (FP-GOV-002A)

- **Projeto:** FilePilot (codinome interno)
- **Proprietário:** MRJGodzilla
- **Data:** 2026-12-22
- **Operação:** FP-GOV-002A — reavaliação independente, validação adversarial e prontidão para decisão
- **Classificação:** **REAUDITORIA CONCLUÍDA COM RESSALVAS**
- **M1:** **BLOQUEADO** (nenhuma condição C1–C6 está atendida)
- **G9:** permanece exclusivamente humano; nada aqui homologa.

## 1. O que foi feito

1. Recuperação e verificação da baseline: manifesto FP-GOV-002 **297/297**, Phase Zero **37/37**, pacotes de evidência com hash e conteúdo conferidos.
2. Reprodução das suítes: **97 testes Rust**, **35 cenários Python**, **10 testes Playwright**, Clippy e fmt limpos.
3. Reauditoria de AUD-01–05 no código real, com **reversão controlada em cópia isolada** para provar que os testes de regressão detectam o comportamento antigo.
4. **10 experimentos adversariais novos** (L1–L10) em fixtures descartáveis, incluindo uma **reprodução determinística da janela TOCTOU** e uma medição inédita de **WAL com leitor concorrente**.
5. Medição do journal em **100 mil operações** (lacuna declarada pela FP-GOV-002).
6. Reprocessamento dos benchmarks de 10k/100k e comparação normalizada.
7. Reavaliação da stack/acessibilidade, do produto, do naming e das direções visuais, com análise de estrutura DOM dos 54 estados.
8. Simulações estratégicas dos caminhos A–F e pareceres V1–V4 com contestação cruzada.

## 2. Achados materiais

| ID | Achado | Severidade | Estado |
|---|---|---|---|
| F-01 | `Journal::storage_bytes` calcula o caminho do WAL com `with_extension("db-wal")`; para banco sem extensão reporta WAL = 0 embora exista (86.552 B medidos). | Média | **Novo** |
| F-02 | Um leitor que segura um snapshot faz o WAL crescer **256,6 MiB** em 2.000 operações, contra **3,9 MiB** na passagem de controle (≈66×). `checkpoint_truncate` retorna sucesso sem truncar. | Média | **Novo** |
| F-03 | Falha de `renameat2` (destino criado durante o hash) deixa a operação em `EXECUTING` sem erro registrado; recovery a classifica depois. | Média | **Novo** |
| F-04 | `checkpoint_truncate` ignora o resultado `busy` do PRAGMA: sucesso reportado, truncamento não realizado. | Baixa | **Novo** |
| F-05 | Janela TOCTOU reproduzida de forma determinística: `RENAME_NOREPLACE` impede sobrescrita, o original é preservado, mas o objeto movido pode ser um impostor; a detecção é somente posterior. | Média | **Confirmado** |
| F-06 | `RelPath` em JSON DTO converte bytes não-UTF8 em U+FFFD de forma silenciosa (`caf\xe9` → `caf\xef\xbf\xbd`). | Alta se usado para executar | **Confirmado** |
| F-07 | `backup_to` grava em nome lossy quando o destino não é UTF-8. | Baixa | **Confirmado** |
| F-08 | Claim órfão de processo morto fica preso em `PLANNED` com worker; recovery não libera. | Média | **Confirmado** |
| F-09 | Casefold incompleto: `ß` × `SS` não é detectado como colisão case-insensitive. | Baixa | **Confirmado** |
| F-10 | Journal 100k: **20,829 s** (4.801 ops/s), DB **80,9 MiB**, **848 B/op**, WAL de pico amostrado 6,3 MiB, `integrity_check=ok`, recovery vazio em 18,1 ms. | Informativo | **Medido** |
| F-11 | AUD-04 não possui teste discriminante no Linux: a correção só é observável no Windows. | Média | **Parcial** |
| F-12 | Nos estados "tabela", D1 usa `<table>` semântica; D2 e D3 não têm semântica tabular alguma. axe não detecta estrutura ausente. | Média | **Novo** |
| F-13 | Nenhuma das três direções mostra o nome resultante da opção "manter ambos" no conflito. | Média | **Novo** |
| F-14 | Em D1-13, a coluna intitulada "ESTADO" contém datas (mtime), não estado. | Baixa | **Novo** |
| F-15 | Naming reverificado: Sortanchor e Folderledger sem registro DNS A em .com/.io/.dev e com registries livres; Quaystone tem .com ativo; FilePilot está ocupado (npm, PyPI, 158 repositórios GitHub). | Informativo | **Confirmado** |

## 3. O que resistiu à contestação

- A fundação Rust é coesa, sem ciclos, com `unsafe` isolado e documentado.
- As correções AUD-01, AUD-02, AUD-03 e AUD-05 são reais e verificáveis; os testes de regressão de 01–03 falham no código antigo e passam no atual.
- Nenhuma sobrescrita não autorizada foi observada em nenhum experimento.
- Os benchmarks herdados se reproduzem dentro do ruído (±6%), com carga concorrente de outro projeto no momento da medição.
- A conclusão de que a acessibilidade do WebKitGTK é estruturalmente limitada é sustentada por logs reais de AT-SPI e de fala do Orca.

## 4. O que não resistiu ou ficou enfraquecido

- "Journal em 100k não medido" deixou de ser lacuna, mas revelou que **WAL pode explodir com leitor longo** — a retenção é mais urgente do que o relatório anterior indicava.
- AUD-04 foi tratado como "corrigido" sem teste que o comprove.
- A afirmação de que D2 é boa em acessibilidade estrutural não se sustenta para os estados tabulares: não há tabela.
- A comparação Qt × Tauri continua não equivalente em esforço e escopo.
- Nenhuma alegação de demanda de mercado foi validada; personas sintéticas não são pesquisa.

## 5. Recomendação

**M1: NO-GO neste momento.** As condições C1–C6 da FP-GOV-002 continuam não atendidas (ver `09-C1-C6-AND-M1-READINESS.md`). Se o proprietário aprovar, em conjunto: teste humano com Orca, decisão de nome/licença/escopo e autorização de pesquisa (mesmo que adiada com justificativa), o caminho passa a **GO CONDICIONAL** para M1 somente leitura.

**Stack:** manter Tauri provisoriamente; Qt como fallback nativo; nenhuma homologação.
**Nome:** Sortanchor > Folderledger > Quaystone (nesta reauditoria).
**Licença:** Apache-2.0 como candidata, sem homologação jurídica.

## 6. Limites desta operação

Sem teste humano, sem usuários reais, sem USB/NFS/SMB/queda de energia/Windows/macOS, sem I/O de bloco real, sem medição de 250k+ nesta rodada, sem aprovação jurídica. Conselhos são simulações analíticas, não pessoas.
