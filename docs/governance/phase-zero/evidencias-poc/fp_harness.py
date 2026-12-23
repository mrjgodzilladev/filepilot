#!/usr/bin/env python3
"""Harness do PoC: workspaces isolados, manifesto de conteúdo e registro de cenários."""
from __future__ import annotations

import hashlib
import json
import os
import platform
import shutil
import stat
import subprocess
import sys
import time
import traceback
from pathlib import Path

from fp_journal import Journal

WORK = Path("/tmp/opencode/filepilot-poc/work")
SHM = Path("/dev/shm/filepilot-poc")
RUNNER = Path(__file__).resolve().with_name("fp_run.py")
WORK.mkdir(parents=True, exist_ok=True)
SHM.mkdir(parents=True, exist_ok=True)

SCENARIOS: list[tuple[str, str, object, dict]] = []


def scenario(sid: str, name: str, cross: bool = False):
    def deco(fn):
        SCENARIOS.append((sid, name, fn, {"cross": cross}))
        return fn

    return deco


def check(name: str, cond, detail: str = "") -> tuple[str, bool, str]:
    return (name, bool(cond), "" if detail is None else str(detail))


class WS:
    """Workspace isolado: raízes autorizadas a/b, fora, journal e manifesto."""

    def __init__(self, sid: str, cross: bool = False):
        self.sid = sid
        self.base = WORK / sid
        shutil.rmtree(self.base, ignore_errors=True)
        self.base.mkdir(parents=True)
        self.a = self.base / "a"
        self.b = self.base / "b"
        self.outside = self.base / "outside"
        self.shm: Path | None = None
        for d in (self.a, self.b, self.outside):
            d.mkdir(parents=True)
        if cross:
            self.shm = SHM / sid
            shutil.rmtree(self.shm, ignore_errors=True)
            self.b = self.shm / "b"
            self.b.mkdir(parents=True)
        self.j = Journal(self.base / "journal.db")
        self.manifest = Manifest([self.a, self.b, self.outside])

    def close(self) -> None:
        self.j.close()
        if self.shm is not None:
            shutil.rmtree(self.shm, ignore_errors=True)

    def roots(self) -> list[Path]:
        return [self.a, self.b, self.outside]


class Manifest:
    def __init__(self, roots: list[Path]):
        self.roots = roots
        self.hashes: set[str] = set()

    def register(self, data: bytes) -> None:
        self.hashes.add(hashlib.sha256(data).hexdigest())

    def present(self) -> set[str]:
        found: set[str] = set()
        for root in self.roots:
            if not root.exists():
                continue
            for dirpath, _dirnames, filenames in os.walk(root):
                for name in filenames:
                    p = os.path.join(dirpath, name)
                    try:
                        st = os.lstat(p)
                        if stat.S_ISREG(st.st_mode):
                            found.add(file_sha(p))
                    except OSError:
                        pass
        return found

    def missing(self) -> list[str]:
        present = self.present()
        return sorted(h for h in self.hashes if h not in present)


def file_sha(path: str | os.PathLike) -> str:
    h = hashlib.sha256()
    with open(path, "rb") as fh:
        for chunk in iter(lambda: fh.read(1 << 20), b""):
            h.update(chunk)
    return h.hexdigest()


def write_file(root: Path, rel: str, data: bytes) -> Path:
    p = root / rel
    p.parent.mkdir(parents=True, exist_ok=True)
    p.write_bytes(data)
    return p


def read_bytes(root: Path, rel: str) -> bytes:
    return (root / rel).read_bytes()


def tree_snapshot(root: Path) -> dict:
    out: dict[str, tuple] = {}
    for dirpath, dirnames, filenames in os.walk(root):
        for d in dirnames:
            p = os.path.join(dirpath, d)
            out[os.path.relpath(p, root) + "/"] = ("dir",)
        for f in filenames:
            p = os.path.join(dirpath, f)
            st = os.lstat(p)
            rel = os.path.relpath(p, root)
            if stat.S_ISLNK(st.st_mode):
                out[rel] = ("link", os.readlink(p))
            elif stat.S_ISREG(st.st_mode):
                out[rel] = ("file", st.st_size, st.st_mtime_ns, file_sha(p))
            else:
                out[rel] = ("other", st.st_mode)
    return out


def run_worker(ws: WS, session: str, *, crash: str | None = None, journal_fault: str | None = None,
               enospc: bool = False, worker: str | None = None, timeout: int = 180,
               delay_ms: int = 0) -> subprocess.CompletedProcess:
    cmd = [
        sys.executable, str(RUNNER), "worker",
        "--db", str(ws.j.path),
        "--session", session,
        "--worker", worker or f"w-{os.getpid()}-{time.time_ns()}",
    ]
    if crash:
        cmd += ["--crash-at", crash]
    if delay_ms:
        cmd += ["--delay-ms", str(delay_ms)]
    env = os.environ.copy()
    if journal_fault:
        env["FP_FAULT_JOURNAL"] = journal_fault
    if enospc:
        env["FP_FAULT_ENOSPC"] = "1"
    return subprocess.run(cmd, capture_output=True, text=True, timeout=timeout, env=env)


def start_worker(ws: WS, session: str, worker: str, delay_ms: int = 0) -> subprocess.Popen:
    cmd = [
        sys.executable, str(RUNNER), "worker",
        "--db", str(ws.j.path),
        "--session", session,
        "--worker", worker,
        "--delay-ms", str(delay_ms),
    ]
    return subprocess.Popen(cmd, stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True)


def run_one(sid: str, name: str, fn, opts: dict) -> dict:
    t0 = time.perf_counter()
    ws = WS(sid, cross=opts.get("cross", False))
    checks: list[tuple[str, bool, str]] = []
    error = ""
    try:
        checks = list(fn(ws) or [])
    except Exception as exc:  # noqa: BLE001
        error = f"{type(exc).__name__}: {exc}"
        checks = [check("cenário não lança exceção", False, error + "\n" + traceback.format_exc(limit=4))]
    finally:
        ws.close()
    dur = time.perf_counter() - t0
    passed = bool(checks) and all(c[1] for c in checks) and not error
    return {
        "id": sid,
        "name": name,
        "status": "PASS" if passed else "FAIL",
        "duration_s": round(dur, 4),
        "checks": [{"name": c[0], "ok": c[1], "detail": c[2]} for c in checks],
    }


def run_all(only: str | None = None) -> int:
    results = []
    for sid, name, fn, opts in SCENARIOS:
        if only and not sid.startswith(only):
            continue
        r = run_one(sid, name, fn, opts)
        results.append(r)
        print(f"[{r['status']}] {sid} {name} ({len(r['checks'])} checks, {r['duration_s']:.2f}s)")
        for c in r["checks"]:
            if not c["ok"]:
                print(f"    - FALHOU: {c['name']}: {c['detail'][:600]}")
    passed = sum(1 for r in results if r["status"] == "PASS")
    failed = len(results) - passed
    print(f"\nRESUMO: {passed} PASS, {failed} FAIL, {len(results)} cenários")
    out = WORK.parent / "results.json"
    env = {
        "date": time.strftime("%Y-%m-%dT%H:%M:%S%z"),
        "python": sys.version,
        "platform": platform.platform(),
        "machine": platform.machine(),
        "kernel": " ".join(os.uname()),
        "work_dir": str(WORK),
        "work_dev": os.stat(WORK).st_dev,
        "shm_dir": str(SHM),
        "shm_dev": os.stat(SHM).st_dev,
        "cross_fs": os.stat(WORK).st_dev != os.stat(SHM).st_dev,
    }
    out.write_text(json.dumps({"environment": env, "results": results}, indent=2, ensure_ascii=False))
    print(f"resultados completos: {out}")
    return 0 if failed == 0 else 1
