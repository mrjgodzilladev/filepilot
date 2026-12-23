# 28 — Council V4 (critical counterpoint)

> Perspectiva analítica simulada. Não é uma pessoa real nem um parecer independente de terceiro.

## Parecer inicial

**Nota: 5,0/10 · Confiança: alta nos bloqueios, média nas premissas · Recomendação: NO-GO para M1 agora**

## Fundamentação

1. **Acessibilidade não homologada:** AT-SPI automatizado ≠ Orca humano. Texto estático não é exposto no WebKitGTK; a mitigação é parcial; o Qt foi melhor nas estruturas equivalentes. Sem teste humano, a stack não está aprovada.
2. **Produto não validado:** nenhuma entrevista, nenhum teste de usabilidade, nenhuma evidência de disposição de uso.
3. **Evidência de plataforma limitada:** sem USB real, NFS/SMB, queda de energia, Windows/macOS. Benchmarks em tmpfs com arquivos minúsculos não generalizam.
4. **Nome e licença abertos:** decisão humana pendente; nenhum material público.
5. **Contagem de testes não é qualidade:** 97 testes não provam ausência de regressões; a cobertura não foi medida.
6. **Comparação Qt × Tauri não é equivalente:** o app Qt é mínimo e Python; o Tauri é complexo; a conclusão de "Qt melhor" só vale para as estruturas testadas.
7. **Recovery:** idempotente nos testes, mas sem bloqueio de sessão, sem integridade automática e sem teste de corrupção sutil.
8. **Journal:** ~1 KB/op e custo dominante; retenção não implementada.

## Evidências usadas

- `13-ACCESSIBILITY-AUDIT.md`, `14-STACK-COMPARISON.md`, `07-SECURITY-FINDINGS.md`, `11-PERFORMANCE-BENCHMARKS.md`, `18-USER-RESEARCH-PROTOCOL.md` (não executado).

## Condições para mudar para GO CONDICIONAL

1. Orca humano aprovando (ou reprovando e trocando a stack).
2. Pesquisa com usuários executada com sinal positivo mínimo.
3. Nome e licença decididos.
4. Recovery com bloqueio de sessão e integridade automática.
5. Testes em pelo menos um ambiente real de volume/rede.
6. Cobertura medida.

## Bloqueios atuais

- **B1 a11y humana pendente** (impede homologar stack/UI).
- **B2 validação de produto ausente** (impede afirmar demanda).
- **B3 plataformas reais não testadas** (impede afirmar segurança além do tmpfs).
- **B4 nome/licença pendentes** (impede identidade e publicação).

## Contestação das premissas

- "A fundação está pronta" → está pronta para fundação, não para produto.
- "Os testes passam" → passam nos cenários escolhidos; os não escolhidos são desconhecidos.
- "O Tauri é viável" → é viável para build/Wayland; a a11y é o ponto em aberto.
- "O mercado existe" → existem concorrentes; a disposição de uso do FilePilot não foi medida.
- "O PoC provou" → provou viabilidade em Python; a implementação Rust é outra.

## O que mudaria minha nota

- Para cima: homologação humana, pesquisa real, teste de plataforma.
- Para baixo: perda de dados, a11y reprovada, usuários não entenderem o valor.
