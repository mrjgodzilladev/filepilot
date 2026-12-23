# 07 — Naming, condições C1–C6 e procedimentos humanos

- **Data:** 2026-12-22
- **FilePilot permanece codinome.** Nenhum crate, diretório ou produto foi renomeado.

## 1. Registro de naming

| Nome | Estado | Evidência (2026-12-22) | Observação |
|---|---|---|---|
| **Sortanchor** | Candidato preferencial, **sem aprovação** | .com/.io/.dev sem A; registries livres; 0 repos GitHub | Melhor perfil de colisão da 002A |
| **Folderledger** | Candidato | Idem | Longo e burocrático |
| **Quaystone** | Candidato | .com com A ativo; .io/.dev sem A; registries livres; 0 repos | Pronúncia PT incerta |
| **FilePilot** | Codinome interno | .com/.io ativos; npm/PyPI ocupados; 158 repos | **Não usar publicamente** |

**Regras mantidas:**
- Verificação DNS **não** prova disponibilidade de domínio: “sem A” só significa que não há registro A naquele instante. O domínio pode estar registrado, estacionado ou à venda.
- Nenhuma marca foi declarada liberada. Não houve busca INPI/USPTO/EUIPO.
- Nenhum domínio, conta ou marca foi registrado.

## 2. Condições C1–C6 (recuperadas literalmente)

Fonte: `docs/governance/fp-gov-002/33-M1-RECOMMENDATION.md` §2.

| ID | Requisito original | Status atual (002B) |
|---|---|---|
| C1 | “Teste humano com Orca aprovado (ou stack de apresentação trocada).” | **PARCIALMENTE ATENDIDA** (automação feita; humano não) |
| C2 | “Nome público decidido (ou autorização explícita para manter codinome em M1 interno).” | **PENDENTE DE DECISÃO HUMANA** |
| C3 | “Licença confirmada (Apache-2.0 ou outra).” | **PENDENTE DE DECISÃO HUMANA** |
| C4 | “Escopo P0 aprovado.” | **PENDENTE DE DECISÃO HUMANA** |
| C5 | “Pesquisa com usuários autorizada; executada ou explicitamente adiada com justificativa.” | **NÃO ATENDIDA** |
| C6 | “G9 assinado.” | **PENDENTE DE DECISÃO HUMANA** |

Nenhuma condição foi alterada por esta operação. Pela regra herdada (qualquer condição não atendida ⇒ NO-GO), **M1 continua bloqueado**.

## 3. Procedimentos objetivos para o proprietário

### 3.1 Homologação com Orca (C1)

Pré-requisitos: sessão Wayland/KDE, Orca 51.2+, AT-SPI 2.62+, teclado e áudio/Braille, participante consentido, app compilado (existe `target/debug/fp-desktop`).

```bash
# 1) habilitar a ponte de acessibilidade (estado transitório)
gdbus call --session --dest org.a11y.Bus --object-path /org/a11y/bus \
  --method org.freedesktop.DBus.Properties.Set org.a11y.Status IsEnabled '<true>'

# 2) iniciar o Orca com log
orca --replace --debug-file /tmp/orca-fp-gov-002b.log &

# 3) frontend (terminal 1)
cd apps/desktop && npm run dev

# 4) app (terminal 2)
./target/debug/fp-desktop
```

Tarefas F1–F10 em `fp-gov-002/15-ORCA-HUMAN-PROTOCOL.md`. Critério: F1–F6 sem ajuda e sem bloqueio crítico; F7–F10 com ressalvas registradas. Encerrar app, Orca e Vite. Preencher o termo. **Nenhum agente pode preencher por você.**

### 3.2 Escolha do nome (C2)

1. Ler `fp-gov-002a/06-PRODUCT-AND-NAMING.md`.
2. Dizer os três nomes em voz alta em PT e EN; testar com 2–3 pessoas de confiança.
3. Consultar preço de domínio (sem comprar) e fazer busca de marca simples (site do INPI/USPTO/EUIPO) se houver intenção comercial.
4. Decidir: Sortanchor, Folderledger, Quaystone, nova rodada, **ou autorizar codinome no M1 interno**.
5. Registrar a decisão em `03-DECISION-REGISTER.md`.

### 3.3 Licença (C3)

| Opção | Prós | Contras |
|---|---|---|
| **Apache-2.0** (recomendada) | Cláusula de patente, explícita, permissiva | Mais longa; requer NOTICE |
| MIT | Simples e amplamente adotada | Sem cláusula de patente explícita |
| MPL-2.0 | Copyleft por arquivo, compatível com uso comercial | Obrigações de divulgação de modificações |

Nenhum conflito conhecido no SBOM atual. **Não é aprovação jurídica.** Decisão humana.

### 3.4 Escopo P0 (C4)

Ler `phase-zero/07-escopo-mvp.md` §2–3 e aprovar ou ajustar. O M1 proposto usa só: scan, regras, prévia explicada, UI leitura, estados/erros.

### 3.5 Pesquisa com usuários (C5)

Autorizar (ou adiar com justificativa) em `fp-gov-002/18-USER-RESEARCH-PROTOCOL.md`. Recrutamento e consentimento são humanos. Personas sintéticas **não** contam.

### 3.6 G9 (C6)

Assinar o termo de `fp-gov-002/34-HUMAN-HOMOLOGATION-PACKET.md` §6 somente depois de C1–C5. G9 é do proprietário; nenhum agente o homologa.

## 4. Decisão registrada nesta operação

Nenhuma decisão D1–D10 foi alterada. A recomendação de manter FilePilot como codinome foi preservada; Sortanchor continua preferencial **sem aprovação definitiva**.
