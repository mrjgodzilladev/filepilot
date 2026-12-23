# Contribuindo

Obrigado pelo interesse. O projeto está **experimental**, sem release e com o
executor de produção bloqueado. Contribuições são bem-vindas dentro desse
limite.

## Regras que não mudam por conveniência

1. **Nada de operação destrutiva habilitada** (mover, apagar, sobrescrever)
   sem invariantes demonstradas, revisão de governança e aprovação do
   proprietário. `Delete` não existe no domínio e não será adicionado por um PR
   isolado.
2. **Toda operação de escrita de teste acontece em fixture sintética
   descartável** sob `/tmp/opencode` ou `/dev/shm/fp-m0-rs-*`. Nunca use dados
   pessoais, downloads reais ou discos externos.
3. **Nenhum caminho absoluto atravessa o IPC.** O frontend é não confiável;
   raízes são abertas no backend e expostas como IDs opacos.
4. **Nenhum segredo, dump ou dado pessoal no repositório.**
5. Mudanças de segurança ou de invariantes exigem documentação em
   `docs/governance/` e testes que falhem no comportamento antigo.

## Fluxo

1. Abra uma issue descrevendo o problema (ou a limitação) antes de mudanças
   grandes.
2. Faça um fork/branch a partir de `main` (quando o repositório remoto existir).
3. Escreva primeiro um teste que falhe e depois a menor correção que o faça
   passar.
4. Rode localmente:

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
npm --prefix apps/desktop run build
npm --prefix apps/desktop run test:a11y
cargo audit
```

5. Descreva no PR: o que mudou, o que foi verificado, o que **não** foi, e
   qualquer risco novo.

## Estilo

- Rust idiomático, sem `unsafe` fora de `fp-sys` (a workspace nega `unsafe_code`).
- Erros tipados e explícitos; nada de `unwrap` em caminho de produção.
- Comentários em português, explicando o porquê (especialmente segurança).
- Mensagens de commit no formato Conventional Commits
  (`feat:`, `fix:`, `docs:`, `test:`, `refactor:`, `chore:`).

## Licença das contribuições

Ao enviar uma contribuição você concorda que ela é licenciada sob Apache-2.0,
a mesma do projeto. Não há CLA neste momento.
