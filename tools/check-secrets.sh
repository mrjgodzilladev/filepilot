#!/usr/bin/env bash
# Varredura de segredos e arquivos proibidos no candidato a repositório público.
#
# Uso: tools/check-secrets.sh [raiz]
# Opcional: FP_FORBIDDEN_STRING="..." para checar um valor local extra (não
# versionado, nunca impresso).
#
# Não é um scanner comercial: cobre padrões conhecidos e nomes proibidos.
# Falsos negativos são possíveis; rode também gitleaks/trufflehog quando houver.
set -euo pipefail

root="${1:-.}"
cd "$root"
fail=0

# 1) Nomes de arquivo proibidos (mesmo que ignorados por .gitignore).
while IFS= read -r -d '' path; do
  case "$path" in
    ./target/*|./apps/desktop/node_modules/*|./apps/desktop/dist/*|./.git/*|./docs/governance/fp-gov-003a/sanitized/*) continue ;;
  esac
  case "$(basename "$path")" in
    .env|.env.*|*.pem|*.key|id_rsa*|id_ed25519*|*.db|*.db-wal|*.db-shm|*.sqlite|*.sqlite-wal|*.sqlite-shm)
      echo "PROIBIDO: arquivo sensível por nome: $path" >&2
      fail=1
      ;;
  esac
done < <(find . -type f -print0 2>/dev/null)

# 2) Padrões de credencial em arquivos textuais.
patterns=(
  'BEGIN (RSA|OPENSSH|EC|PGP|DSA) PRIVATE KEY'
  'ghp_[A-Za-z0-9]{20,}'
  'github_pat_[A-Za-z0-9_]{20,}'
  'AKIA[0-9A-Z]{16}'
  'xox[baprs]-[A-Za-z0-9-]{10,}'
  'sk-[A-Za-z0-9]{20,}'
  'AIza[0-9A-Za-z_-]{30,}'
)
for pattern in "${patterns[@]}"; do
  if grep -rInE \
      --exclude-dir=target --exclude-dir=node_modules --exclude-dir=dist \
      --exclude-dir=.git --exclude-dir=test-results \
      --exclude='*.png' --exclude='*.zip' -- "$pattern" . >/dev/null 2>&1; then
    echo "SUSPEITO: padrão de credencial encontrado: $pattern" >&2
    fail=1
  fi
done

# 3) Valor local extra (ex.: caminho pessoal) — nunca impresso.
if [[ -n "${FP_FORBIDDEN_STRING:-}" ]]; then
  if grep -rIlF \
      --exclude-dir=target --exclude-dir=node_modules --exclude-dir=dist \
      --exclude-dir=.git --exclude-dir=test-results \
      -- "$FP_FORBIDDEN_STRING" . >/dev/null 2>&1; then
    echo "SUSPEITO: valor local proibido encontrado no diretório auditado" >&2
    fail=1
  fi
fi

if [[ "$fail" -eq 0 ]]; then
  echo "check-secrets: limpo"
fi
exit "$fail"
