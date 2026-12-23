#!/usr/bin/env python3
"""CLI do PoC descartável: executa cenários ou um worker de journal."""
from __future__ import annotations

import argparse
import sys


def worker(args) -> int:
    import fp_engine
    from fp_engine import execute_session
    from fp_journal import Journal

    fp_engine.CRASH_AT = args.crash_at
    j = Journal(args.db)
    try:
        execute_session(j, args.session, worker=args.worker, delay_s=args.delay_ms / 1000)
    finally:
        j.close()
    return 0


def main(argv: list[str] | None = None) -> int:
    ap = argparse.ArgumentParser(prog="fp_run")
    sub = ap.add_subparsers(dest="cmd", required=True)
    w = sub.add_parser("worker")
    w.add_argument("--db", required=True)
    w.add_argument("--session", required=True)
    w.add_argument("--worker", required=True)
    w.add_argument("--crash-at")
    w.add_argument("--delay-ms", type=int, default=0)
    r = sub.add_parser("run")
    r.add_argument("--only")
    r.add_argument("--list", action="store_true")
    args = ap.parse_args(argv)

    if args.cmd == "worker":
        return worker(args)

    import fp_scenarios_core  # noqa: F401 - registra os cenários
    import fp_scenarios_ext  # noqa: F401 - registra os cenários
    from fp_harness import SCENARIOS, run_all

    if args.list:
        for sid, name, _fn, _opts in SCENARIOS:
            print(sid, name)
        return 0
    return run_all(args.only)


if __name__ == "__main__":
    sys.exit(main())
