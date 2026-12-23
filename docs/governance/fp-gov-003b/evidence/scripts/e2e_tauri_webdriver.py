#!/usr/bin/env python3
"""Executa o app Tauri/WebKitGTK REAL de ponta a ponta via W3C WebDriver.

Camadas: (4) Tauri real e (5) WebKitGTK real. NÃO é Playwright nem navegador
comum: usa `tauri-driver` + `WebKitWebDriver` na sessão gráfica do usuário.

Uso (na raiz do repositório, com o binário debug construído):
    cargo build -p fp-desktop
    python3 docs/governance/fp-gov-003b/evidence/scripts/e2e_tauri_webdriver.py

Fixtures: apenas /tmp/opencode/fp-e2e-003b (sintéticas, recriadas e removidas).
Nenhum caminho pessoal é autorizado ao app.
"""
from __future__ import annotations

import json
import shutil
import subprocess
import sys
import time
import urllib.error
import urllib.request
from pathlib import Path

REPO = Path(__file__).resolve().parents[5]
FIXTURE = Path("/tmp/opencode/fp-e2e-003b")
DRIVER_PORT = 4444
NATIVE_PORT = 4445
KEY = "element-6066-11e4-a52e-4f735466cecf"
SESSION: dict | None = None
LOG: list[str] = []


def say(tag: str, value: object) -> None:
    line = f"[{tag}] {' '.join(str(value).split())[:900]}"
    LOG.append(line)
    print(line, flush=True)


def http(method: str, url: str, body=None, timeout: int = 90):
    data = json.dumps(body).encode() if body is not None else None
    request = urllib.request.Request(
        url, method=method, data=data, headers={"Content-Type": "application/json"}
    )
    try:
        with urllib.request.urlopen(request, timeout=timeout) as response:
            return json.load(response)
    except urllib.error.HTTPError as err:
        return json.load(err)


def wd(method: str, path: str, body=None):
    assert SESSION, "sessão não criada"
    return http(method, f"http://127.0.0.1:{DRIVER_PORT}/session/{SESSION['sessionId']}{path}", body)


def find(css: str) -> str:
    return wd("POST", "/element", {"using": "css selector", "value": css})["value"][KEY]


def find_xpath(xpath: str) -> str:
    return wd("POST", "/element", {"using": "xpath", "value": xpath})["value"][KEY]


def find_all(css: str) -> list[str]:
    return [e[KEY] for e in wd("POST", "/elements", {"using": "css selector", "value": css})["value"]]


def text(element: str) -> str:
    return wd("GET", f"/element/{element}/text")["value"]


def click(element: str):
    return wd("POST", f"/element/{element}/click", {})


def keys(element: str, value: str):
    return wd("POST", f"/element/{element}/value", {"text": value})


def clear(element: str):
    return wd("POST", f"/element/{element}/clear", {})


def execute_async(script: str):
    return wd("POST", "/execute/async", {"script": script, "args": []})["value"]


def wait_text(css: str, needle: str, timeout: float = 25.0) -> str:
    deadline = time.time() + timeout
    last = ""
    while time.time() < deadline:
        try:
            last = text(find(css))
        except Exception:
            last = ""
        if needle in last:
            return last
        time.sleep(0.25)
    raise RuntimeError(f"timeout esperando {needle!r} em {css}: {last!r}")


def wait_element(css: str, timeout: float = 25.0) -> str:
    deadline = time.time() + timeout
    while time.time() < deadline:
        try:
            return find(css)
        except Exception:
            time.sleep(0.25)
    raise RuntimeError(f"timeout esperando elemento {css}")


def wait_http(url: str, timeout: float = 40.0) -> None:
    deadline = time.time() + timeout
    while time.time() < deadline:
        try:
            with urllib.request.urlopen(url, timeout=2):
                return
        except Exception:
            time.sleep(0.5)
    raise RuntimeError(f"serviço não respondeu: {url}")


def make_fixture() -> None:
    if FIXTURE.exists():
        shutil.rmtree(FIXTURE)
    (FIXTURE / "docs").mkdir(parents=True)
    (FIXTURE / "projetos").mkdir()
    (FIXTURE / "organizados").mkdir()
    (FIXTURE / "a.txt").write_bytes(b"AAA")
    (FIXTURE / "b.txt").write_bytes(b"AAA")
    (FIXTURE / "docs" / "relatorio.md").write_bytes(b"relatorio de teste 003b")
    (FIXTURE / "docs" / "nota.txt").write_bytes(b"nota")
    (FIXTURE / "projetos" / "app.rs").write_bytes(b"fn main() {}")


def make_mass(count: int = 20_000) -> None:
    """Massa adicionada só antes do teste de cancelamento, para não inflar o
    relatório de duplicatas dos passos anteriores."""
    mass = FIXTURE / "massa"
    mass.mkdir(exist_ok=True)
    for i in range(count):
        (mass / f"f{i:05}.txt").write_bytes(b"x")


def run_flow(vite: subprocess.Popen, driver: subprocess.Popen) -> None:
    global SESSION
    make_fixture()
    wait_http("http://localhost:1420")
    wait_http(f"http://127.0.0.1:{DRIVER_PORT}/status")
    app = REPO / "target/debug/fp-desktop"
    session = http(
        "POST",
        f"http://127.0.0.1:{DRIVER_PORT}/session",
        {
            "capabilities": {
                "alwaysMatch": {
                    "browserName": "wry",
                    "tauri:options": {"application": str(app)},
                }
            }
        },
    )
    if "value" not in session or "sessionId" not in session["value"]:
        raise RuntimeError(f"sessão não criada: {session}")
    SESSION = session["value"]
    say("sessao", SESSION["sessionId"])

    # 1) seleção de raiz sintética (única raiz autorizada pelo operador)
    say("1-raiz", wait_text("#ws-root", "fp-e2e-003b"))

    # 2-3) scan assíncrono + progresso
    click(find_xpath("//button[contains(., 'Iniciar varredura')]"))
    progress = wait_text(".ws-progress", "done")
    say("2-progresso", progress)
    say("3-snapshot", text(find(".ws-stats")))

    # 4) pesquisa
    clear(find("#ws-query"))
    keys(find("#ws-query"), "relatorio")
    clear(find("#ws-ext"))
    keys(find("#ws-ext"), "md")
    click(find_xpath("//button[contains(., 'Pesquisar')]"))
    say("4-pesquisa", wait_text(".workspace table", "relatorio"))

    # 5) inventário (espera a resposta assíncrona do comando)
    click(find_xpath("//button[contains(., 'Inventário')]"))
    deadline = time.time() + 15
    inventory_text = ""
    while time.time() < deadline:
        stats = find_all(".ws-stats")
        inventory_text = text(stats[-1])
        if "Bytes aparentes" in inventory_text:
            break
        time.sleep(0.25)
    say("5-inventario", inventory_text)
    assert "Bytes aparentes" in inventory_text, "inventário não chegou"

    # 6) duplicatas
    click(find_xpath("//button[contains(., 'Duplicatas')]"))
    time.sleep(1)
    for heading in find_all("h3"):
        if "duplicata" in text(heading).lower():
            sibling = wd(
                "POST",
                "/execute/sync",
                {
                    "script": "return arguments[0].nextElementSibling ? arguments[0].nextElementSibling.textContent : '';",
                    "args": [{KEY: heading}],
                },
            )["value"]
            say("6-duplicatas", sibling)

    # 7) prévia de plano (sem executar)
    clear(find("#ws-dest"))
    keys(find("#ws-dest"), "organizados")
    click(find_xpath("//button[contains(., 'Gerar prévia')]"))
    time.sleep(1)
    say("7-previa", text(find(".ws-preview")))

    # 8) cancelamento: massa sintética e início+cancelamento na mesma ida ao IPC real
    make_mass()
    cancel = execute_async(
        """
        const done = arguments[arguments.length - 1];
        (async () => {
          try {
            const op = await window.__TAURI_INTERNALS__.invoke('start_scan', { rootId: 1 });
            const cancelled = await window.__TAURI_INTERNALS__.invoke('cancel_scan', { operationId: op.operation_id });
            done({ op_id: op.operation_id, cancelled });
          } catch (e) { done({ error: e }); }
        })();
        """
    )
    say("8-cancelamento", json.dumps(cancel, ensure_ascii=False))
    if isinstance(cancel, dict) and "op_id" in cancel:
        final = execute_async(
            f"""
            const done = arguments[arguments.length - 1];
            (async () => {{
              for (let i = 0; i < 200; i++) {{
                const v = await window.__TAURI_INTERNALS__.invoke('scan_status', {{ operationId: {cancel['op_id']} }});
                if (v.state !== 'running') {{ done(v.state); return; }}
                await new Promise(r => setTimeout(r, 50));
              }}
              done('timeout');
            }})();
            """
        )
        say("8-estado-final", final)
        if cancel.get("cancelled"):
            assert final == "cancelled", f"cancelamento aceito mas estado final {final}"

    # 9) tratamento de erros no runtime real
    missing = execute_async(
        """
        const done = arguments[arguments.length - 1];
        window.__TAURI_INTERNALS__.invoke('scan_status', { operationId: 9999 })
          .then(v => done({ ok: true, value: v }))
          .catch(e => done({ ok: false, error: e, js_type: typeof e }));
        """
    )
    say("9-erro-operacao", json.dumps(missing, ensure_ascii=False))
    invalid = execute_async(
        """
        const done = arguments[arguments.length - 1];
        window.__TAURI_INTERNALS__.invoke('preview_plan', { rootId: 1, request: { dest_dir: '../fora', names: ['a.txt'] } })
          .then(v => done({ ok: true, value: v }))
          .catch(e => done({ ok: false, error: e, js_type: typeof e }));
        """
    )
    say("9-erro-payload", json.dumps(invalid, ensure_ascii=False))

    # 10) encerramento
    shutdown = http("DELETE", f"http://127.0.0.1:{DRIVER_PORT}/session/{SESSION['sessionId']}")
    SESSION = None
    say("10-delete-sessao", json.dumps(shutdown, ensure_ascii=False))
    deadline = time.time() + 10
    exited = False
    while time.time() < deadline:
        check = subprocess.run(
            ["pgrep", "-f", str(REPO / "target/debug/fp-desktop")],
            capture_output=True,
        )
        if check.returncode != 0:
            exited = True
            break
        time.sleep(0.5)
    say("10-app-encerrado", exited)
    say("FIM", "fluxo completo")


def main() -> int:
    driver = None
    vite = None
    env = dict(**__import__("os").environ, FP_WORKSPACE_ROOTS=str(FIXTURE))
    try:
        vite = subprocess.Popen(
            ["npm", "run", "dev"],
            cwd=REPO / "apps/desktop",
            stdout=open("/tmp/opencode/vite-003b.log", "wb"),
            stderr=subprocess.STDOUT,
            start_new_session=True,
        )
        driver = subprocess.Popen(
            [
                "tauri-driver",
                "--port",
                str(DRIVER_PORT),
                "--native-port",
                str(NATIVE_PORT),
            ],
            env=env,
            stdout=open("/tmp/opencode/tauri-driver-003b.log", "wb"),
            stderr=subprocess.STDOUT,
            start_new_session=True,
        )
        run_flow(vite, driver)
        return 0
    finally:
        if SESSION:
            http("DELETE", f"http://127.0.0.1:{DRIVER_PORT}/session/{SESSION['sessionId']}")
        for process in (driver, vite):
            if process is not None:
                process.terminate()
                try:
                    process.wait(timeout=5)
                except subprocess.TimeoutExpired:
                    process.kill()
        shutil.rmtree(FIXTURE, ignore_errors=True)


if __name__ == "__main__":
    sys.exit(main())
