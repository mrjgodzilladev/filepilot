# Relatório mestre consolidado — Phase Zero

- **Projeto:** FilePilot (codinome provisório; nome público pendente)
- **Autoridade:** MRJGodzilla (proprietário)
- **Execução:** agente SubQ Savant 1.4 (OpenCode), ambiente CachyOS/KDE/Wayland
- **Data:** 2026-12-22
- **Classificação para entrada em implementação:** **GO CONDICIONAL**
- **G7:** **NÃO autorizado nesta operação.** Nenhuma implementação definitiva foi iniciada.

---

## 1. Status dos gates

| Gate | Status | Evidência |
|---|---|---|
| G0 Inventário e preservação | **Cumprido** | `00-inventario-inicial.md` |
| G1 Pesquisa competitiva e necessidades | **Cumprido** | `01`, `02` |
| G2 Naming, posicionamento e escopo | **Pendente de decisão humana** | `03`, `04`, `07` |
| G3 Arquitetura preliminar e ameaça | **Proposto** | `08`, `09-adrs/`, `10`, `11` |
| G4 Provas de conceito | **Cumprido com limitações** | `12`, `evidencias-poc/` |
| G5 Design e fluxo | **Proposto; protótipo visual não autorizado** | `14` |
| G6 Pareceres e contrapontos | **Simulação concluída; revisão humana pendente** | `15` |
| G7 Revisão humana | **Pendente** | Este relatório |

---

## 2. Sumário executivo

1. O diretório estava vazio e foi preservado; nada foi acessado fora dele, exceto fontes públicas na web e fixtures sintéticas em `/tmp` e `/dev/shm`.
2. A pesquisa confirma um mercado maduro de organização automática (Hazel, File Juggler, Mouzi, organize, DropIt) e mostra que **confiança, auditoria e recuperação verificada** são o espaço defensável.
3. `FilePilot` está ocupado por múltiplos produtos no mesmo campo; foi mantido apenas como codinome. A shortlist é Filedger, Rhumb e Filewright, sem qualquer alegação de disponibilidade jurídica.
4. A stack recomendada é **Rust + Tauri v2 + Svelte/TypeScript**, com núcleo de domínio independente, sob a condição de um spike de acessibilidade/Wayland; **Python + PySide6** é o fallback principal.
5. A persistência recomendada é **SQLite** com WAL e `synchronous=FULL`, em bancos separados para configuração e journal, sempre em disco local.
6. Um PoC descartável em Python executou **35 cenários e 224 verificações, todas aprovadas**, incluindo movimento real entre sistemas de arquivos distintos, crash, concorrência, Unicode, hardlinks e 10 mil arquivos.
7. A estratégia de produto recomendada é **B**: sugestões e revisão primeiro, automação supervisionada depois.
8. O MVP recomendado é conservador: nada de exclusão permanente, scripts, automação irrestrita ou movimento entre FS; o entre-FS fica para o P1.

---

## 3. Decisões recomendadas

| # | Decisão | Evidência | Confiança |
|---|---|---|---|
| D-01 | Manter FilePilot apenas como codinome; escolher nome público na shortlist | `03` | Alta (colisão comprovada) |
| D-02 | Rust + Tauri v2 + Svelte/TS, com spike de a11y/Wayland | `ADR-0001` | Média-alta (condicionada) |
| D-03 | Execução ancorada por descritores + `renameat2(NOREPLACE)` + journal | `ADR-0002`, PoC | Alta |
| D-04 | SQLite para config/regras/histórico/journal | `ADR-0003` | Alta |
| D-05 | Identidade em camadas (caminho, objeto, conteúdo) | `ADR-0004`, S13 | Alta |
| D-06 | Bloquear movimento entre FS no MVP; implementar staged no P1 | `ADR-0005`, S12/X19 | Média-alta |
| D-07 | Licença Apache-2.0 (alternativa MIT) | `ADR-0006` | Média (decisão do proprietário) |
| D-08 | MVP P0 de `07-escopo-mvp.md` com estratégia B | `15` | Média-alta |
| D-09 | Não incluir `delete`, scripts ou automação irrestrita | Invariantes 12 | Alta |
| D-10 | Prévia explicada + journal + undo verificado como núcleo do produto | `04`, `15` | Alta |

## 4. Alternativas rejeitadas (resumo)

| Alternativa | Motivo |
|---|---|
| Manter o nome FilePilot | Colisão direta em filepilot.tech/.co/.io e outros. |
| Python + PySide6 como primeira escolha | Distribuição mais pesada e LGPL do Qt; fica como fallback se a a11y da webview falhar. |
| Go + Wails v3 | Viable, mas núcleo de FS mais seguro em Rust; a11y de webview é o mesmo risco. |
| Electron | Consumo e superfície incompatíveis com o posicionamento. |
| `rename()` com checagem prévia | TOCTOU e sobrescrita silenciosa. |
| Movimento entre FS no MVP | Ambiguidade e risco de perda sem maturidade de recuperação. |
| Exclusão permanente | Invariante 12; fora do MVP. |
| Scripts inline | RCE e imprevisibilidade. |
| Estratégia C (automação total desde o início) | Repete modos de falha dos concorrentes e contradiz a confiança. |
| Estratégia A (100% manual) | Pouco valor; não resolve volume. |

---

## 5. Executado versus simulado

### Executado de verdade (nesta máquina)

- Inventário do ambiente e versões de toolchain.
- Pesquisa web em fontes públicas (sites oficiais, READMEs, issues via API do GitHub).
- Verificação DNS/registries/GitHub para 10 nomes (preliminar).
- PoC em Python com fixtures reais em tmpfs: 35 cenários, 224 checagens, 10 mil arquivos, movimento entre dois mounts distintos (`st_dev` 57 e 28), crash de processo, concorrência entre dois workers, SQLite WAL/FULL.
- Escrita de toda a documentação.

### Simulado (e declarado como tal)

- Falta de espaço (ENOSPC injetado, não disco cheio real).
- Desconexão de volume removível (diretório renomeado, não USB físico).
- Tempo de inatividade do MCP de journal (falha injetada).
- Reinício inesperado (crash de processo, não queda de energia).
- perspectiva V1–V4 (papéis analíticos, não pessoas independentes).
- Personas (sem entrevistas reais).

### Não feito

- Protótipo visual/HTML, UI ou app desktop.
- Implementação definitiva.
- Entrevistas com usuários.
- Busca de marca registrada.
- Teste em Windows/macOS, USB real, NFS/SMB, queda de energia, > PATH_MAX, 100k+ arquivos.
- Compra de domínio, criação de conta ou repositório remoto.

---

## 6. Testes pendentes

| Área | Pendência |
|---|---|
| UI/UX | Fluxos F1–F6, acessibilidade com teclado e leitor de tela, Wayland/KDE. |
| Plataformas | Windows 11, macOS, FS case-insensitive, NTFS/exFAT, USB real, NFS/SMB. |
| Robustez | Queda de energia real, journal corrompido/adulterado, disco cheio real, > PATH_MAX, 100k+ arquivos, arquivos > 4 GB, esparsos, sockets/devices. |
| Segurança | IPC/XSS, supply chain, parsers de PDF/DOCX/EXIF (P1), fuzz do schema de regras. |
| Produto | Compreensão da explicação, confiança percebida, intenção de uso, teste com personas reais. |
| Legal | Marca, domínio, licença final. |

---

## 7. Riscos condicionantes

1. **R-10 acessibilidade da webview** (bloqueante condicional): spike obrigatório antes de congelar a stack.
2. **R-06/R-07 nome público** (condicionante): nenhum material público antes da decisão.
3. **R-23 recovery/journal**: testes extensivos antes de qualquer release.
4. **R-01/R-02 valor percebido e mercado**: hipótese a validar com usuários.
5. **R-03 sustentabilidade**: modelo econômico indefinido.

Nenhum foi classificado como impeditivo absoluto; três condicionam a implementação.

---

## 8. Arquivos produzidos

```
docs/governance/phase-zero/
├── 00-inventario-inicial.md
├── 01-pesquisa-competitiva.md
├── 02-reclamacoes-e-oportunidades.md
├── 03-naming.md
├── 04-prd.md
├── 05-personas-e-jornadas.md
├── 06-matriz-funcionalidades.md
├── 07-escopo-mvp.md
├── 08-modelo-dominio.md
├── 09-adrs/
│   ├── ADR-0001-linguagem-e-stack.md
│   ├── ADR-0002-estrategia-operacoes-fs.md
│   ├── ADR-0003-persistencia-sqlite.md
│   ├── ADR-0004-identidade-de-arquivo.md
│   ├── ADR-0005-cross-filesystem.md
│   ├── ADR-0006-licenca.md
│   └── ADR-0007-nome-e-codinome.md
├── 10-threat-model.md
├── 11-matriz-casos-extremos.md
├── 12-relatorio-poc.md
├── 13-estrategia-testes.md
├── 14-direcoes-visuais.md
├── 15-avaliacao-v1-v4.md
├── 16-roadmap.md
├── 17-registro-riscos.md
├── 18-rastreabilidade.md
├── 19-relatorio-mestre.md
└── evidencias-poc/  (PoC arquivado + results.json + run.log)
```

---

## 9. Questões exatas para o proprietário

1. **Nome:** escolher entre Filedger, Rhumb, Filewright, ou pedir nova rodada? (Recomendação: Filedger, condicionado a busca de marca.)
2. **Licença:** Apache-2.0 ou MIT? (Recomendação: Apache-2.0.)
3. **Stack:** autorizar Rust + Tauri v2 + Svelte/TS com spike obrigatório de a11y/Wayland antes do M1? (Recomendação: sim.)
4. **Movimento entre FS:** concordar em bloquear no MVP e implementar no P1? (Recomendação: sim.)
5. **Automação agendada:** manter fora do MVP? (Recomendação: sim.)
6. **Público inicial:** priorizar power users/devs (P1–P3) + iniciante cauteloso (P6), deixando pequena empresa (P5) para P1?
7. **Pesquisa com usuários:** autorizar 8–12 entrevistas/testes antes de congelar o escopo?
8. **Protótipos visuais:** autorizar protótipos HTML locais com dados fictícios da direção A (e modo B)?
9. **Modelo de sustentação:** doações, patrocínio, edição paga ou indefinido por enquanto?
10. **G7:** autorizar o início da implementação da fatia M0 após as decisões acima, ou manter a fase zero congelada?

---

## 10. Próxima etapa proposta

Após as respostas:

1. Aplicar as decisões em `03`, `ADR-0001`, `ADR-0005`, `ADR-0006`.
2. Executar o **spike de acessibilidade/Wayland** (Tauri + WebKitGTK + leitor de tela + KDE) antes de qualquer UI de produção.
3. Se o spike passar: iniciar **M0** (fundação) com os critérios de saída do roadmap.
4. Se falhar: reavaliar para PySide6 ou GTK4 sem descartar o modelo de domínio.

---

## 11. Classificação

### GO CONDICIONAL

**Condições para virar GO:**

1. Nome público decidido e verificado minimamente (G2).
2. Stack aprovada após spike de a11y/Wayland.
3. Licença aprovada.
4. Escopo P0 aprovado.
5. G7 autorizado pelo proprietário.

**Justificativa:** a fase zero produziu evidência suficiente para começar com segurança, mas restam decisões humanas e uma incerteza técnica relevante (a11y da webview). Nenhuma condição exige refazer a pesquisa ou o PoC.

> Aprovar este pré-desenvolvimento **não** aprova release. Nenhuma implementação definitiva deve começar antes do G7.
