# 34 — Human homologation packet

- **Data:** 2026-12-22
- **Destinatário:** MRJGodzilla (proprietário)
- **O que é:** pacote para a decisão humana (G9). Não é uma aprovação.

## 1. Decisões a tomar

| # | Decisão | Opções | Recomendação técnica |
|---|---|---|---|
| 1 | Nome público | Sortanchor / Quaystone / Folderledger / outra rodada | Testar os três; nenhum homologado |
| 2 | Licença | Apache-2.0 / MIT / MPL-2.0 | Apache-2.0 |
| 3 | Stack | Manter Tauri / trocar apresentação para Qt / GTK4 | Manter Tauri se o teste Orca passar; Qt se falhar |
| 4 | Escopo P0 | Aprovar / ajustar | Aprovar com exclusões atuais |
| 5 | Pesquisa com usuários | Autorizar / adiar | Autorizar antes de M1 amplo |
| 6 | Sustentação | Doações / patrocínio / comercial / indefinido | Indefinido por ora |
| 7 | G9 / M1 | Autorizar / não autorizar | Condicional ao teste Orca |

## 2. Teste humano com Orca (G5)

**Procedimento completo:** `15-ORCA-HUMAN-PROTOCOL.md`.

Comandos:

```bash
# 1) acessibilidade habilitada na sessão
gdbus call --session --dest org.a11y.Bus --object-path /org/a11y/bus \
  --method org.freedesktop.DBus.Properties.Set org.a11y.Status IsEnabled '<true>'

# 2) Orca
orca --replace --debug-file /tmp/orca-fp-gov-002.log &

# 3) frontend + app
cd apps/desktop && npm run dev
./target/debug/fp-desktop
```

Tarefas: F1–F10 de `15`. Critérios: concluir F1–F6 sem ajuda, sem bloqueio crítico; registrar F7–F10.

**Formulário de resultado (preencher à mão):**

```
Resultado: ( ) APTO  ( ) APTO COM RESSALVAS  ( ) REPROVADO
Participante: P__
Data:
Observações:
```

## 3. Avaliação visual

```bash
python3 -m http.server 4173 --bind 127.0.0.1 \
  --directory docs/governance/fp-gov-002/evidence/prototypes/preview
# abrir http://127.0.0.1:4173/index.html
# encerrar com Ctrl+C
```

Screenshots: `evidence/screenshots/previews/` (54) e `contact-sheet.png`.

## 4. Evidência a revisar

| Tema | Documento |
|---|---|
| Baseline | `02-BASELINE-RECOVERY.md` |
| Auditoria | `04`, `05` |
| Segurança | `06`, `07`, `08` |
| Journal/recovery | `09`, `10` |
| Desempenho | `11`, `12` |
| Acessibilidade/stack | `13`, `14`, `15` |
| Produto | `16`, `17`, `18` |
| Naming | `19` |
| Design | `20`, `21`, `22` |
| Conselhos | `25`–`30` |
| Riscos/gates | `31`, `32` |
| M1 | `33` |
| Relatório final | `35` |

## 5. O que "aprovar" significa

- **Aprovar a operação:** reconhecer que a investigação autorizada foi concluída com as ressalvas registradas. Não significa que o produto está pronto.
- **Aprovar a stack:** depois do teste Orca.
- **Aprovar M1 (G9):** autorizar o início de M1 somente leitura com as condições C1–C6 de `33`.

## 6. Termo de decisão (para assinatura do proprietário)

```
Eu, MRJGodzilla, revisei o relatório final da FP-GOV-002 e decido:

( ) Aprovo a conclusão da operação com as ressalvas registradas.
( ) Aprovo a stack de apresentação: ( ) Tauri  ( ) Qt  ( ) GTK4  ( ) adiar
( ) Aprovo o nome público: ______________________
( ) Aprovo a licença: ( ) Apache-2.0  ( ) MIT  ( ) MPL-2.0  ( ) adiar
( ) Autorizo a pesquisa com usuários: ( ) sim  ( ) não
( ) Autorizo G9 e o início de M1: ( ) sim  ( ) não

Data: __________  Assinatura: ______________________
```

## 7. Pendências que o proprietário deve conhecer

- Acessibilidade real com Orca: **não homologada**.
- Pesquisa com usuários: **não executada**.
- USB/NFS/queda de energia/Windows/macOS: **não testados**.
- Nome e licença: **não decididos**.
- M1: **não iniciado**.

## 8. O que este pacote não faz

Não substitui o teste humano, não dá aprovação jurídica, não valida mercado e não autoriza M1 por si.
