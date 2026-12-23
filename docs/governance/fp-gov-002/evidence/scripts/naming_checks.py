#!/usr/bin/env python3
"""Verificação preliminar de colisão para a rodada de naming da FP-GOV-002.

Não compra domínios, não registra marcas, não cria contas.
Uso: python3 naming_checks.py > naming-checks.tsv
"""
import json
import socket
import time
import urllib.error
import urllib.parse
import urllib.request

NAMES = [
    "Filesteer", "Folderledger", "Sortanchor", "Keepfile", "Inodekeep", "Hashkeep",
    "Dirguard", "Statwise", "Anchorlight", "Harborline", "Keelmark", "Lanterna",
    "Farol", "Lastro", "Arquiva", "Ordena", "Guarda", "Trustsort", "Keepwell",
    "Surepath", "Safekeep", "Tidymark", "Orderly", "Neatfile",
]

UA = {"User-Agent": "filepilot-fp-gov-002-naming/0.1"}


def http_status(url):
    req = urllib.request.Request(url, headers=UA)
    try:
        with urllib.request.urlopen(req, timeout=12) as resp:
            return resp.status
    except urllib.error.HTTPError as exc:
        return exc.code
    except Exception as exc:  # noqa: BLE001
        return type(exc).__name__


def dns(host):
    try:
        socket.getaddrinfo(host, 80, proto=socket.IPPROTO_TCP)
        return "existe"
    except socket.gaierror:
        return "sem-A"
    except Exception:  # noqa: BLE001
        return "erro"


def github_count(name):
    url = f"https://api.github.com/search/repositories?q={urllib.parse.quote(name.lower())}+in:name&per_page=1"
    req = urllib.request.Request(url, headers={**UA, "Accept": "application/vnd.github+json"})
    try:
        with urllib.request.urlopen(req, timeout=15) as resp:
            return str(json.load(resp).get("total_count"))
    except Exception as exc:  # noqa: BLE001
        return f"erro({type(exc).__name__})"


print("nome\t.com\t.io\t.dev\tcrates\tpypi\tnpm\tgithub")
for name in NAMES:
    low = name.lower()
    crates = "existe" if http_status(f"https://crates.io/api/v1/crates/{low}") == 200 else "livre?"
    pypi = "existe" if http_status(f"https://pypi.org/pypi/{low}/json") == 200 else "livre?"
    npm = "existe" if http_status(f"https://registry.npmjs.org/{low}") == 200 else "livre?"
    gh = github_count(name)
    print(f"{name}\t{dns(low + '.com')}\t{dns(low + '.io')}\t{dns(low + '.dev')}\t{crates}\t{pypi}\t{npm}\t{gh}", flush=True)
    # GitHub Search API não autenticada: ~10 req/min.
    time.sleep(7)
