# Política de segurança

O FilePilot (codinome interno) manipula arquivos do usuário. Segurança de dados
tem precedência sobre velocidade e funcionalidades.

## Versões suportadas

Nenhuma versão foi lançada. Só o código do branch principal recebe correções.

## Reportando uma vulnerabilidade

**Não abra issue pública com exploit, caminho sensível ou dados de terceiros.**

Quando o repositório remoto estiver publicado, use o canal privado de
vulnerabilidades do GitHub (Security Advisories) do projeto. Enquanto não houver
remoto público, entregue o relatório diretamente ao proprietário (MRJGodzilla)
pelo canal privado combinado. Se o canal privado não estiver disponível, abra
uma issue mínima pedindo contato, **sem detalhes exploráveis**.

Inclua: versão/commit, plataforma, passos reproduzíveis, impacto observado e a
menor prova de conceito que não destrua dados. Não teste em máquinas, dados ou
discos de terceiros sem autorização escrita.

## Escopo e modelo de ameaça (resumo)

Ativos: conteúdo dos arquivos, integridade do journal, integridade das decisões
de plano, confidencialidade de caminhos fora da raiz autorizada.

Fronteiras de confiança:

- O **frontend/WebView é não confiável**. Não há shell, rede, filesystem ou
  diálogo no conjunto de permissões Tauri (`permissions: []`, sem plugins).
- O **filesystem pode mudar concorrentemente** entre observação e efeito.
- O **operador** autoriza raízes na inicialização; o frontend só vê IDs opacos e
  caminhos relativos.

Defesas principais: raiz aberta como descritor, resolução relativa com
`openat2(RESOLVE_BENEATH|RESOLVE_NO_SYMLINKS)` (com caminhada `O_NOFOLLOW` como
fallback), identidade do objeto conferida por descritor, ausência de operações
destrutivas na interface, journal antes do efeito.

**Limites honestos:** existe uma janela TOCTOU residual entre a revalidação e a
syscall por nome; claims não têm lease; o case folding é uma aproximação; WAL
pode ser retido por leitores longos. Detalhes em
[`docs/SECURITY.md`](docs/SECURITY.md).

## Fora de escopo

- Processos com o mesmo UID já comprometidos (podem tudo o que o usuário pode).
- Ataques físicos, kernel ou firmware.
- Compatibilidade de plataformas não implementadas.
- Engenharia social do operador.

## Expectativa de divulgação

Correção antes de divulgação pública. O prazo e a forma final dependem do
proprietário; não há promessa de SLA neste estágio experimental.
