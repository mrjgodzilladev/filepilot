# Personas e jornadas

- **Data:** 2026-12-22
- **Método:** simulação estruturada a partir dos 10 cenários do briefing, das evidências competitivas e do PoC. **Não houve entrevistas com usuários reais.** Personas são hipóteses a validar, não descobertas.

---

## 1. Prioridade dos públicos

| Nível | Públicos | Justificativa |
|---|---|---|
| **Primário (MVP)** | P1 Downloads, P2 Designer, P3 Desenvolvedor, P6 Iniciante cauteloso | Dores frequentes, dados locais, fluxo simples de prévia→execução; P6 força clareza. |
| **Secundário (MVP tardio / P1)** | P5 Pequena empresa, P10 Recuperação de regra errada | Alto valor, mas exigem documento/conteúdo e fluxos de recuperação mais maduros. |
| **Oportunista (P2)** | P4 Fotografias em massa, P7 Diretórios sincronizados | Grande volume e integração externa; dependem de hash em escala e regras de exclusão. |
| **Condição de segurança, não persona** | P8 Disco externo, P9 Pouco espaço | O MVP deve falhar com segurança nesses ambientes, mesmo sem automatizá-los. |

---

## 2. P1 — Downloads heterogêneo

- **Contexto:** centenas de PDFs, ZIPs, imagens, instaladores, arquivos sem extensão.
- **Necessidades:** separar por tipo/projeto/data; identificar duplicatas; não mover download em andamento.
- **Riscos:** mover `.part`/`.crdownload`; sobrescrever homônimos; organizar algo que o navegador ainda usa.
- **Fluxo principal:** autorizar `~/Downloads` → varredura → regras por extensão + tipo real + idade → prévia com 200 itens → resolver 3 conflitos → executar 197 → ver resumo.
- **Alternativas hoje:** manual; Hazel (macOS); File Juggler (Windows); organize (CLI); Mouzi.
- **Comportamento esperado:** incompletos ficam onde estão e são explicados; conflito nunca substitui; desfazer por item funciona.
- **Critérios de aceitação:**
  1. Nenhum arquivo com extensão temporária é movido por padrão.
  2. Nenhum destino existente é sobrescrito.
  3. Após a execução, o journal mostra contagem real (sucesso/falha/pulado).
  4. Desfazer restaura os executados e recusa os que mudaram.

## 3. P2 — Designer (PSD, PNG, fontes, materiais de projeto)

- **Necessidades:** agrupar por projeto/cliente, separar exports de fontes e arquivos-fonte, lidar com nomes iguais em versões diferentes.
- **Riscos:** quebrar referências de um projeto; mover fonte usada por outro arquivo; confundir "mesmo nome" com "mesmo conteúdo".
- **Fluxo principal:** raízes por projeto → regra por extensão + pasta → prévia com origem/destino → manter ambos quando o destino existe → executar.
- **Alternativas:** manual; Hazel; scripts próprios; Bridge/Finder.
- **Comportamento esperado:** o app nunca decide "substituir" sozinho; mostra hash/tamanho quando disponível; permite "manter ambos com sufixo".
- **Critérios:**
  1. Dois arquivos de mesmo nome e conteúdos diferentes nunca colidem em silêncio.
  2. Arquivos de fonte são tratados pelo tipo real, não só pela extensão.
  3. Histórico permite localizar para onde cada arquivo foi.

## 4. P3 — Desenvolvedor (documentos, downloads, builds)

- **Necessidades:** ignorar `node_modules`, `.git`, `target`, `dist`; separar artefatos de build de documentos; operar em Linux/Wayland.
- **Riscos:** varrer milhões de arquivos; mover algo de um repositório; seguir symlink para fora da raiz.
- **Fluxo principal:** autorizar pastas específicas → exclusões padrão → regra por nome/extensão/idade → prévia rápida → executar em lote.
- **Alternativas:** scripts shell, organize, fclones para duplicatas, gerenciador de arquivos.
- **Comportamento esperado:** performance previsível; nenhum symlink seguido para fora; cancelamento seguro.
- **Critérios:**
  1. Diretórios de VCS/build ignorados por padrão.
  2. 10.000 arquivos planejados e executados em menos de 10 s (alvo).
  3. Cancelar no meio deixa estado terminal e consistente.
  4. Nenhuma operação fora das raízes.

## 5. P4 — Milhares de fotografias

- **Necessidades:** agrupar por data/evento/EXIF; encontrar duplicatas exatas (e talvez similares no futuro); evitar mover a mesma foto duas vezes.
- **Riscos:** photos com mesmo nome (`IMG_0001.JPG`) em pastas diferentes; hardlinks; discos externos; lentidão.
- **Fluxo principal:** raiz de fotos → scan de metadados → grupos de duplicatas → prévia por grupo → manter a melhor cópia → mover as demais para uma pasta revisada.
- **Alternativas:** dupeGuru, Czkawka, fclones, Digikam.
- **Comportamento esperado:** identidade por conteúdo + inode; nunca apagar permanente no MVP; operação em lote com progresso.
- **Critérios:**
  1. Duplicatas exatas agrupadas corretamente.
  2. Hardlink não contado como cópia independente.
  3. Nenhuma foto perdida em caso de falha.
  4. Desempenho aceitável em 10k+ (meta a medir).

## 6. P5 — Pequena empresa (documentos)

- **Necessidades:** notas fiscais, contratos, planilhas; separar por cliente/ano/tipo; manter rastro do que foi movido; LGPD.
- **Riscos:** perda de documento fiscal; destino em pasta sincronizada; várias pessoas usando a mesma pasta.
- **Fluxo principal:** raiz `Documentos` → regra por conteúdo/nome/data → prévia com explicação → revisão do responsável → executar → exportar histórico.
- **Alternativas:** manual; File Juggler; organize; sistema de gestão documental (mais pesado).
- **Comportamento esperado:** nada sai do computador; journal exportável; operação exige confirmação humana.
- **Critérios:**
  1. Nenhum documento é alterado sem confirmação.
  2. Histórico exportável para auditoria.
  3. Sem nuvem/conta.
  4. Concorrência de duas instâncias não corrompe nada.

## 7. P6 — Iniciante com receio de automação

- **Necessidades:** entender o que vai acontecer; errar sem consequência; desfazer fácil; linguagem simples.
- **Riscos:** abandonar por medo; aceitar cegamente; configurar regra errada.
- **Fluxo principal:** tutorial curto → poucos arquivos de exemplo → prévia explicada → executar 1 item → ver histórico → desfazer → sentir-se no controle.
- **Alternativas:** não organizar; fazer manualmente; ferramenta automática que ele não entende.
- **Comportamento esperado:** nada automático por padrão; cada ação é explicada; o app mostra claramente "nada foi alterado ainda".
- **Critérios:**
  1. Em teste com 8–12 iniciantes, ≥ 90% explicam corretamente 10 decisões sem ajuda.
  2. Nenhum passo exige terminal.
  3. Desfazer é encontrável em ≤ 2 cliques após a execução.

## 8. P7 — Profissional com diretórios sincronizados

- **Contexto:** OneDrive/Google Drive/Dropbox.
- **Necessidades:** organizar sem conflitar com o cliente de sync; saber que arquivos podem estar em uso.
- **Riscos:** journal em pasta sincronizada; mover arquivo aberto; conflitos de sync; metadados diferentes.
- **Fluxo principal:** detectar que a raiz está em pasta sincronizada → avisar → sugerir organizar apenas após o sync estabilizar → journal no diretório local do app.
- **Alternativas:** organizar manualmente; deixar o cliente de sync resolver.
- **Comportamento esperado:** aviso explícito; journal nunca na pasta sincronizada (WAL não funciona em FS de rede, doc SQLite); operações em arquivos "em uso" são sinalizadas.
- **Critérios:**
  1. Aviso ao selecionar raiz sincronizada.
  2. Journal sempre local.
  3. Arquivo em uso não é movido sem confirmação.

## 9. P8 — Disco externo desconectado

- **Necessidades:** mover para/de HD externo; não perder nada se desconectar.
- **Riscos:** `EXDEV`; publicação no destino e falha ao remover a origem; destino sumiu no meio.
- **Fluxo:** autorizar HD → planejar → executar com verificação → se desconectar, estado explícito e nenhuma cópia apagada.
- **Alternativas:** gerenciador de arquivos; `mv` (com risco); backup manual.
- **Comportamento esperado:** no MVP, movimento entre FS é **bloqueado** com explicação (ADR-0005); após implementação, protocolo staged com ambiguidade explícita.
- **Critérios:**
  1. Nenhum arquivo perdido se o destino desaparecer.
  2. Estado no journal reflete a realidade.
  3. Nenhuma remoção da origem antes da publicação durável.

## 10. P9 — Usuário com pouco espaço livre

- **Necessidades:** organizar sem duplicar dados; saber quanto espaço a operação exige; não encher o disco.
- **Riscos:** cópia entre FS exige espaço temporário; ENOSPC no meio; arquivo de 0 byte; journal sem espaço.
- **Fluxo:** pré-checar espaço livre no destino (tamanho + margem) → avisar → bloquear se insuficiente → se falhar, limpar temporário e manter origem.
- **Alternativas:** liberar espaço manualmente; usar mesmo FS.
- **Comportamento esperado:** a prévia mostra o custo estimado; a falha é limpa e explicada.
- **Critérios:**
  1. Nenhum temporário órfão após falha.
  2. Origem intacta.
  3. Journal registra a falha com o motivo real.
  4. Nunca mover para destino sem espaço quando o movimento entre FS for bloqueado por espaço.

## 11. P10 — Recuperação após configuração incorreta de uma regra

- **Necessidades:** ver o que a regra fez, item por item; desfazer o que for recuperável; ser avisado quando não for.
- **Riscos:** arquivos reais já movidos; destino modificado; origem recriada; múltiplas sessões misturadas.
- **Fluxo:** histórico → filtrar sessão/regra/período → inspecionar cada item → selecionar elegíveis → revalidar → desfazer → relatório do que foi e do que não foi.
- **Alternativas:** backup; lixeira; desfazer do gerenciador (curto prazo).
- **Comportamento esperado:** nunca dizer "desfeito" sem verificar; mostrar exatamente o que impede o desfazer.
- **Critérios:**
  1. Desfazer recusa destino modificado e origem recriada (S10/S11).
  2. Relatório final separa desfeitos, recusados e pendentes.
  3. Nenhum arquivo é apagado durante a recuperação.

---

## 12. Jornada transversal de confiança

```
medo → prévia explicada → pequena execução → resultado honesto → desfazer verificado → confiança
```

O produto falha na jornada se qualquer seta for falsa: prometer demais, esconder falha ou não conseguir desfazer o que disse que desfaria.
