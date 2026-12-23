#!/usr/bin/env python3
"""Journal transacional do PoC (SQLite/WAL, synchronous=FULL). Não é código de produto."""
from __future__ import annotations

import json
import os
import sqlite3
import time
from contextlib import contextmanager
from pathlib import Path

from fp_fs import JournalFault

SCHEMA = """
CREATE TABLE IF NOT EXISTS sessions (
  id TEXT PRIMARY KEY,
  mode TEXT NOT NULL,
  note TEXT,
  created_at INTEGER NOT NULL
);
CREATE TABLE IF NOT EXISTS ops (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  session_id TEXT NOT NULL REFERENCES sessions(id),
  seq INTEGER NOT NULL,
  kind TEXT NOT NULL,
  src_root TEXT NOT NULL,
  src_rel TEXT NOT NULL,
  dst_root TEXT NOT NULL,
  dst_rel TEXT NOT NULL,
  src_ident TEXT NOT NULL,
  state TEXT NOT NULL,
  worker TEXT,
  error TEXT,
  result TEXT,
  created_at INTEGER NOT NULL,
  updated_at INTEGER NOT NULL,
  UNIQUE(session_id, seq)
);
CREATE TABLE IF NOT EXISTS events (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  op_id INTEGER,
  session_id TEXT,
  state TEXT NOT NULL,
  at INTEGER NOT NULL,
  detail TEXT
);
CREATE INDEX IF NOT EXISTS idx_ops_session_state ON ops(session_id, state, seq);
CREATE INDEX IF NOT EXISTS idx_events_op ON events(op_id, id);
"""

TERMINAL = {"COMMITTED", "FAILED", "ABORTED", "AMBIGUOUS_BOTH_EXIST", "AMBIGUOUS_DST_MISMATCH", "AMBIGUOUS_MISSING_BOTH", "CANCELLED"}


def now_ms() -> int:
    return time.time_ns() // 1_000_000


class Journal:
    def __init__(self, path: str | os.PathLike, fault_at: str | None = None):
        self.path = Path(path)
        self.fault_at = fault_at or os.environ.get("FP_FAULT_JOURNAL") or None
        self._fault_fired = False
        self.db = sqlite3.connect(str(self.path), timeout=15, isolation_level=None)
        self.db.row_factory = sqlite3.Row
        self.db.execute("PRAGMA journal_mode=WAL")
        self.db.execute("PRAGMA synchronous=FULL")
        self.db.execute("PRAGMA foreign_keys=ON")
        self.db.execute("PRAGMA busy_timeout=15000")
        self.db.executescript(SCHEMA)

    def close(self) -> None:
        self.db.close()

    @contextmanager
    def tx(self):
        self.db.execute("BEGIN IMMEDIATE")
        try:
            yield self.db
            self.db.execute("COMMIT")
        except BaseException:
            self.db.execute("ROLLBACK")
            raise

    # --- escrita ---------------------------------------------------------
    def create_session(self, mode: str, ops: list[dict], note: str = "") -> str:
        sid = os.urandom(16).hex()
        ts = now_ms()
        with self.tx() as db:
            db.execute("INSERT INTO sessions(id, mode, note, created_at) VALUES(?,?,?,?)", (sid, mode, note, ts))
            for seq, op in enumerate(ops):
                db.execute(
                    "INSERT INTO ops(session_id, seq, kind, src_root, src_rel, dst_root, dst_rel, src_ident, state, created_at, updated_at)"
                    " VALUES(?,?,?,?,?,?,?,?,?,?,?)",
                    (
                        sid,
                        seq,
                        op["kind"],
                        op["src_root"],
                        op["src_rel"],
                        op["dst_root"],
                        op["dst_rel"],
                        json.dumps(op["src_ident"], sort_keys=True),
                        "PLANNED",
                        ts,
                        ts,
                    ),
                )
        return sid

    def claim_next(self, session_id: str, worker: str) -> dict | None:
        with self.tx() as db:
            row = db.execute(
                "SELECT * FROM ops WHERE session_id=? AND state='PLANNED' ORDER BY seq LIMIT 1",
                (session_id,),
            ).fetchone()
            if row is None:
                return None
            cur = db.execute(
                "UPDATE ops SET state='CLAIMED', worker=?, updated_at=? WHERE id=? AND state='PLANNED'",
                (worker, now_ms(), row["id"]),
            )
            if cur.rowcount != 1:
                return None
            db.execute(
                "INSERT INTO events(op_id, session_id, state, at, detail) VALUES(?,?,?,?,?)",
                (row["id"], session_id, "CLAIMED", now_ms(), worker),
            )
            return dict(row) | {"state": "CLAIMED", "worker": worker}

    def set_state(self, op_id: int, state: str, error: str | None = None, result: dict | None = None, detail: str | None = None) -> None:
        if self.fault_at == state and not self._fault_fired:
            self._fault_fired = True
            raise JournalFault(f"falha de journal injetada no estado {state}")
        with self.tx() as db:
            db.execute(
                "UPDATE ops SET state=?, error=COALESCE(?, error), result=COALESCE(?, result), updated_at=? WHERE id=?",
                (state, error, json.dumps(result, sort_keys=True) if result is not None else None, now_ms(), op_id),
            )
            db.execute(
                "INSERT INTO events(op_id, state, at, detail) VALUES(?,?,?,?)",
                (op_id, state, now_ms(), detail or error),
            )

    def event(self, op_id: int, state: str, detail: str | None = None) -> None:
        with self.tx() as db:
            db.execute(
                "INSERT INTO events(op_id, state, at, detail) VALUES(?,?,?,?)",
                (op_id, state, now_ms(), detail),
            )

    # --- leitura ---------------------------------------------------------
    def get_op(self, op_id: int) -> dict | None:
        row = self.db.execute("SELECT * FROM ops WHERE id=?", (op_id,)).fetchone()
        return dict(row) if row else None

    def ops(self, session_id: str | None = None) -> list[dict]:
        if session_id:
            rows = self.db.execute("SELECT * FROM ops WHERE session_id=? ORDER BY seq", (session_id,)).fetchall()
        else:
            rows = self.db.execute("SELECT * FROM ops ORDER BY id").fetchall()
        return [dict(r) for r in rows]

    def nonterminal(self) -> list[dict]:
        rows = self.db.execute(
            "SELECT * FROM ops WHERE state NOT IN (%s) ORDER BY id" % ",".join("?" * len(TERMINAL)),
            tuple(sorted(TERMINAL)),
        ).fetchall()
        return [dict(r) for r in rows]

    def counts(self) -> dict[str, int]:
        rows = self.db.execute("SELECT state, COUNT(*) AS n FROM ops GROUP BY state").fetchall()
        return {r["state"]: r["n"] for r in rows}

    def events(self, op_id: int) -> list[dict]:
        return [dict(r) for r in self.db.execute("SELECT * FROM events WHERE op_id=? ORDER BY id", (op_id,)).fetchall()]
