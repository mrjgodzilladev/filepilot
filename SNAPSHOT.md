# Snapshot público (pré-alfa)

Derivado do HEAD da FP-GOV-003B em 2026-12-23, **somente arquivos rastreados**.
Arquivos privados, bytecode, PNGs e ZIPs não auditados ficaram fora.

Diferenças em relação à árvore privada selada:
- `docs/governance/phase-zero/evidencias-poc/results.json`: o hostname local foi
  substituído por `<host>`.
- `docs/governance/**/evidence/*manifest*.sha256` referem-se à árvore privada
  original; por isso um manifesto antigo pode divergir neste snapshot. O
  `SNAPSHOT-MANIFEST.sha256` verifica este snapshot.

Este snapshot **não** é um release, não contém binários e mantém o executor de
produção bloqueado.
