# 22 — Trust and safety UX

- **Data:** 2026-12-22
- **Objetivo:** comunicar garantias reais e seus limites, sem produzir falsa sensação de segurança.

## 1. Princípios

1. **Nunca afirmar sucesso antes de ele existir.** Estado planejado ≠ executado ≠ confirmado.
2. **Nenhuma promessa absoluta.** Proibido "100% seguro", "impossível perder arquivos".
3. **Confirmação proporcional ao risco.** Baixo: um clique; médio: resumo + confirmação; alto: confirmação explícita com detalhes.
4. **Mostrar evidência, não adjetivos.** "Destino verificado por conteúdo" é melhor que "confiável".
5. **Distinguir o que é reversível do que não é**, antes da ação.
6. **Falha é visível.** Nunca esconder atrás de toast que desaparece.
7. **Cancelar é seguro.** Cancelamento nunca deixa item pela metade.
8. **Interrupção tem estado explícito.** Após crash, informar o que se sabe e o que não se sabe.
9. **A cor nunca é a única informação.**
10. **A explicação é por decisão, não por marketing.**

## 2. Vocabulário

| Estado real | Texto recomendado | Nunca dizer |
|---|---|---|
| Planejado | "Planejado — nada foi alterado" | "Organizado" |
| Validado | "Verificado no momento da prévia" | "Garantido" |
| Executando | "Movendo…" | "Concluído" |
| Aplicado (não verificado) | "Movido, conferindo…" | "Sucesso" |
| Confirmado | "Concluído e conferido" | "Perfeito" |
| Recuperado | "Desfeito e conferido" | "Como se nada tivesse acontecido" |
| Falhou | "Falhou: <motivo>. Origem intacta." | "Erro inesperado" |
| Indeterminado | "Não foi possível determinar. Revisão necessária." | "Provavelmente deu certo" |
| Bloqueado | "Bloqueado por segurança: <motivo>" | "Indisponível" |

## 3. Matriz de estados na UI

| Estado | Ícone + texto | Tratamento | Ação oferecida |
|---|---|---|---|
| Planejado | "• planejado" | neutro | revisar |
| Validado | "✓ verificado na prévia" | info | executar |
| Executando | "↻ movendo" | progresso | cancelar (entre itens) |
| Aplicado | "… conferindo" | atenção discreta | aguardar |
| Confirmado | "✓ concluído e conferido" | sucesso | desfazer (se elegível) |
| Recuperado | "↩ desfeito e conferido" | sucesso | ver detalhes |
| Falhou | "✕ falhou: motivo" | perigo | ver detalhes; origem intacta |
| Indeterminado | "? requer revisão" | bloqueante | abrir recuperação |
| Conflito | "⚠ destino existe" | aviso | resolver |
| Bloqueado | "⛔ bloqueado: motivo" | bloqueante | restaurar backup |

## 4. Contrato da prévia

Cada item deve mostrar:

- origem e destino completos (com caminho relativo à raiz e raiz);
- tipo real, tamanho, data;
- regra vencedora e outras que casaram;
- motivo legível (não "match" genérico);
- risco (baixo/médio/alto) com justificativa;
- conflito (se houver) e opções;
- se é desfazível e sob quais condições;
- o que será perdido (metadados? nada?).

## 5. Diff de operações

```
Origem:   Downloads/logo-final.png       2,2 MB · 2026-12-10 · hash a1b2…
Destino:  Projetos/Marca/Logos/logo-final.png   (JÁ EXISTE)
          1,9 MB · 2026-06-02 · hash c9d8…

Decisão:  manter ambos → logo-final-2.png
Efeito:   move 1 arquivo; nenhum é sobrescrito; nenhum é excluído
Desfazer: possível se o destino não for alterado
```

## 6. Confirmações

| Nível | Quando | Como |
|---|---|---|
| Baixo | 1 item, mesmo FS, destino livre | botão direto |
| Médio | lote > 10, vários destinos, cópia | resumo + confirmar |
| Alto | qualquer ambiguidade, recuperação, sobrescrita (não existe no MVP) | diálogo com evidência + escolha explícita |

Nunca usar contagem enganosa ("287 itens" quando só 9 serão executados).

## 7. Histórico e recuperação

- Histórico mostra estados reais, inclusive falha e ambiguidade.
- Undo só aparece se elegível; se não, explicar o motivo.
- Recuperação mostra as duas pontas (tamanho/hash) e nunca apaga automaticamente.
- Default seguro: "manter as duas e investigar".

## 8. Interrupção e cancelamento

- Cancelar durante lote: itens concluídos permanecem válidos; restantes `CANCELLED`; nada pela metade.
- Crash: ao abrir, banner "X operações precisam de revisão"; nunca fingir que acabou.
- Desligar o app no meio: o journal reconcilia na próxima abertura.

## 9. Anti-padrões proibidos

- Check verde antes da execução.
- "Tudo certo!" com itens falhados.
- Barra de progresso que mascara falhas.
- Undo genérico que promete o que não pode.
- Toast único para erro de lote.
- Mensagem "100% seguro".
- Linguagem que culpa o usuário.
- Botão perigoso como default.
- Animação que atrasa a informação.
- Texto estático crítico sem nome acessível (ver A11Y-G2-01).

## 10. Microcopy (exemplos pt-BR)

- "Nada foi alterado. Esta é uma prévia."
- "9 de 12 itens serão movidos. 2 conflitos e 1 item inválido ficam de fora."
- "O destino já existe. Escolha: pular, manter ambos ou outro destino."
- "Movido e conferido. Pode ser desfeito enquanto o destino não mudar."
- "Não foi possível desfazer: o destino foi modificado."
- "Interrompido no meio. Uma operação precisa de revisão. Nada foi apagado."
- "Bloqueado: o histórico não pôde ser aberto. Movimentações estão desativadas."

## 11. Acessibilidade da confiança

- Regiões `role=status` / `aria-live=polite` para mudanças não críticas; `alert` para bloqueios.
- Foco no diálogo; retorno ao gatilho.
- Nomes acessíveis em todo texto informativo.
- Tabelas com cabeçalhos e `aria-label` por célula quando necessário.
- Nada de depender de cor/ícone.

## 12. Critérios de teste

1. ≥ 90% dos participantes explicam corretamente 10 estados.
2. Ninguém acredita que algo foi executado quando só foi planejado.
3. Todos encontram o motivo de uma falha.
4. Todos encontram o undo quando elegível e entendem uma recusa.
5. Ninguém interpreta "ambíguo" como "seguro".
6. Nenhuma mensagem absoluta é usada.

## 13. Dependências

- Teste humano de a11y (`15-ORCA-HUMAN-PROTOCOL.md`).
- Pesquisa com usuários (`18-USER-RESEARCH-PROTOCOL.md`).
- Implementação real de UI (M1) para validar.
