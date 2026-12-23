#!/usr/bin/env python3
"""Motor descartável do PoC: Planner, Executor, Recovery, Undo e mini Rule Engine.

NÃO É CÓDIGO DE PRODUTO. Evidência experimental da fase zero.
"""
from __future__ import annotations

import errno
import hashlib
import json
import os
import stat
import sys
import time
import unicodedata
from dataclasses import dataclass, field

from fp_fs import (
    At,
    Conflict,
    Ident,
    Invalidated,
    JournalFault,
    PathPolicyError,
    at_path,
    exists_at,
    fsync_dir,
    identify_at,
    lstat_at,
    open_verified_source,
    rename_noreplace,
    split_rel,
)

CRASH_AT: str | None = None


def _crash(point: str) -> None:
    if CRASH_AT == point:
        print(f"CRASH injetado em {point}", file=sys.stderr, flush=True)
        os._exit(42)


def norm_rel(rel: str) -> str:
    return "/".join(split_rel(rel))


# ---------------------------------------------------------------------------
# Planner
# ---------------------------------------------------------------------------
@dataclass
class PlanItem:
    kind: str
    src_root: str
    src_rel: str
    dst_root: str
    dst_rel: str
    status: str = "OK"
    reason: str = ""
    src_ident: Ident | None = None
    dst_existing: Ident | None = None
    cross_fs: bool = False
    exec_order: int | None = None

    def src_key(self) -> tuple[str, str]:
        return (os.path.realpath(self.src_root), norm_rel(self.src_rel))

    def dst_key(self) -> tuple[str, str]:
        return (os.path.realpath(self.dst_root), norm_rel(self.dst_rel))

    def to_op(self) -> dict:
        assert self.src_ident is not None
        return {
            "kind": "UNDO" if self.kind == "UNDO" else "MOVE",
            "src_root": self.src_root,
            "src_rel": self.src_rel,
            "dst_root": self.dst_root,
            "dst_rel": self.dst_rel,
            "src_ident": self.src_ident.to_dict(),
        }


class Planner:
    def plan(self, items: list[PlanItem]) -> list[PlanItem]:
        for it in items:
            self._inspect(it)
        self._cross_item(items)
        return items

    def _inspect(self, it: PlanItem) -> None:
        for root in (it.src_root, it.dst_root):
            if not os.path.isabs(root) or not os.path.isdir(root):
                it.status, it.reason = "ROOT_INVALID", f"raiz inválida: {root}"
                return
        try:
            dst_name = os.path.basename(norm_rel(it.dst_rel))
        except PathPolicyError as exc:
            it.status, it.reason = "INVALID_PATH", str(exc)
            return
        if len(os.fsencode(dst_name)) > 255:
            it.status, it.reason = "NAME_TOO_LONG", "nome de destino excede NAME_MAX (255 bytes)"
            return
        try:
            with at_path(it.src_root, it.src_rel) as src:
                st = lstat_at(src)
                if stat.S_ISLNK(st.st_mode):
                    it.status, it.reason = "SRC_SYMLINK", "origem é symlink (rejeitada no MVP)"
                    return
                if not stat.S_ISREG(st.st_mode):
                    it.status, it.reason = "SRC_NOT_REGULAR", f"origem não é arquivo regular (mode={oct(st.st_mode)})"
                    return
                it.src_ident = identify_at(src)
                with at_path(it.dst_root, it.dst_rel) as dst:
                    if exists_at(dst):
                        d_ident = identify_at(dst)
                        it.dst_existing = d_ident
                        if (d_ident.dev, d_ident.ino) == (it.src_ident.dev, it.src_ident.ino):
                            if it.src_key() == it.dst_key():
                                it.status, it.reason = "SELF_MOVE", "origem e destino são o mesmo caminho"
                            else:
                                it.status, it.reason = "SELF_NOOP", "destino é outro hardlink do mesmo objeto"
                        else:
                            it.status, it.reason = "DEST_EXISTS", "destino já existe com conteúdo distinto"
                    else:
                        it.cross_fs = os.fstat(src.parent_fd).st_dev != os.fstat(dst.parent_fd).st_dev
        except FileNotFoundError as exc:
            if not os.path.isdir(it.src_root):
                it.status, it.reason = "ROOT_INVALID", "raiz de origem inválida"
            elif not os.path.lexists(os.path.join(it.src_root, it.src_rel)):
                it.status, it.reason = "SRC_MISSING", f"origem ausente: {it.src_rel}"
            else:
                it.status, it.reason = "DEST_PARENT_MISSING", f"diretório de destino ausente: {exc.filename or it.dst_rel}"
        except PathPolicyError as exc:
            it.status, it.reason = "INVALID_PATH", str(exc)
        except PermissionError as exc:
            it.status, it.reason = "SRC_UNREADABLE", f"sem permissão de leitura: {exc}"

    def _cross_item(self, items: list[PlanItem]) -> None:
        # 1) Detecção de ciclos entre itens encadeados (mesmo que o destino
        #    exista porque é a origem de outra operação do plano).
        candidates = [it for it in items if it.status in ("OK", "DEST_EXISTS") and it.src_ident is not None]
        src_map = {it.src_key(): it for it in candidates}
        edges: dict[int, list[int]] = {id(it): [] for it in candidates}
        for it in candidates:
            dep = src_map.get(it.dst_key())
            if dep is not None and dep is not it:
                edges[id(it)].append(id(dep))

        color: dict[int, int] = {}
        cycle_nodes: set[int] = set()
        by_id = {id(it): it for it in candidates}

        def visit(node: int, stack: list[int]) -> None:
            if color.get(node) == 1:
                if node in stack:
                    for n in stack[stack.index(node):]:
                        cycle_nodes.add(n)
                return
            if color.get(node) == 2:
                return
            color[node] = 1
            stack.append(node)
            for dep in edges[node]:
                visit(dep, stack)
            stack.pop()
            color[node] = 2

        for it in candidates:
            visit(id(it), [])
        for it in candidates:
            if id(it) in cycle_nodes:
                it.status, it.reason = "CYCLE", "ciclo de movimentação detectado; requer intervenção humana"

        # 2) Ponto fixo: um conflito de destino é transitório se outra operação
        #    do plano removerá aquele nome antes.
        changed = True
        while changed:
            changed = False
            ok_src = {it.src_key() for it in items if it.status == "OK"}
            for it in items:
                if it.status == "DEST_EXISTS" and it.dst_key() in ok_src:
                    it.status, it.reason = "OK", "destino será liberado por outra operação do plano"
                    changed = True

        # 3) Duplicidade entre operações efetivas.
        ok = [it for it in items if it.status == "OK"]
        seen_src: dict[tuple[str, str], PlanItem] = {}
        seen_dst: dict[tuple[str, str], PlanItem] = {}
        for it in ok:
            if it.src_key() in seen_src:
                it.status, it.reason = "DUPLICATE_SRC", "duas operações partem da mesma origem"
                seen_src[it.src_key()].status = "DUPLICATE_SRC"
                seen_src[it.src_key()].reason = "origem repetida no plano"
            else:
                seen_src[it.src_key()] = it
            if it.dst_key() in seen_dst:
                it.status, it.reason = "DUPLICATE_DST", "duas operações apontam para o mesmo destino"
                seen_dst[it.dst_key()].status = "DUPLICATE_DST"
                seen_dst[it.dst_key()].reason = "destino repetido no plano"
            else:
                seen_dst[it.dst_key()] = it

        # 4) Colisões que só aparecem após normalização Unicode ou em FS
        #    case-insensitive (macOS/Windows): exigem decisão, não execução silenciosa.
        seen_norm: dict[tuple[str, str], PlanItem] = {}
        seen_case: dict[tuple[str, str], PlanItem] = {}
        for it in [x for x in items if x.status == "OK"]:
            base = (os.path.realpath(it.dst_root), norm_rel(it.dst_rel))
            nk = (base[0], unicodedata.normalize("NFC", base[1]))
            ck = (base[0], unicodedata.normalize("NFC", base[1]).casefold())
            if nk in seen_norm and seen_norm[nk].dst_key() != it.dst_key():
                it.status = seen_norm[nk].status = "DEST_COLLISION_NORMALIZED"
                it.reason = seen_norm[nk].reason = "destinos colidem após normalização Unicode (NFC)"
            else:
                seen_norm.setdefault(nk, it)
            if ck in seen_case and seen_case[ck].dst_key() != it.dst_key():
                if it.status == "OK":
                    it.status = "DEST_COLLISION_CASE"
                    it.reason = "destino colide por caixa em FS case-insensitive (aviso de portabilidade)"
                if seen_case[ck].status == "OK":
                    seen_case[ck].status = "DEST_COLLISION_CASE"
                    seen_case[ck].reason = "destino colide por caixa em FS case-insensitive (aviso de portabilidade)"
            else:
                seen_case.setdefault(ck, it)

        # 5) Ordem topológica de execução entre operações efetivas.
        ok = [it for it in items if it.status == "OK"]
        src_map = {it.src_key(): it for it in ok}
        deps: dict[int, list[int]] = {id(it): [] for it in ok}
        for it in ok:
            dep = src_map.get(it.dst_key())
            if dep is not None and dep is not it:
                deps[id(it)].append(id(dep))
        order: list[PlanItem] = []
        seen: set[int] = set()

        def emit(node: int) -> None:
            if node in seen:
                return
            seen.add(node)
            for dep in deps[node]:
                emit(dep)
            order.append(by_id[node])

        for it in ok:
            emit(id(it))
        for idx, it in enumerate([x for x in order if x.status == "OK"]):
            it.exec_order = idx


# ---------------------------------------------------------------------------
# Executor
# ---------------------------------------------------------------------------
def _mark_failed(j, op_id: int, exc: BaseException) -> None:
    cur = j.get_op(op_id)
    if cur and (cur["state"] == "COMMITTED" or cur["state"].startswith("AMBIGUOUS")):
        return
    j.set_state(op_id, "FAILED", error=f"{type(exc).__name__}: {exc}")


def execute_session(j, session_id: str, worker: str = "w", cancel=None, delay_s: float = 0.0) -> None:
    while True:
        if cancel is not None and cancel.is_set():
            _cancel_remaining(j, session_id)
            return
        op = j.claim_next(session_id, worker)
        if op is None:
            return
        if cancel is not None and cancel.is_set():
            j.set_state(op["id"], "CANCELLED", detail="cancelado antes de iniciar")
            continue
        try:
            execute_op(j, op)
        except JournalFault:
            raise
        except BaseException as exc:  # noqa: BLE001 - registra a falha real no journal
            _mark_failed(j, op["id"], exc)
        if delay_s:
            time.sleep(delay_s)


def _cancel_remaining(j, session_id: str) -> None:
    for op in j.ops(session_id):
        if op["state"] == "PLANNED":
            j.set_state(op["id"], "CANCELLED", detail="sessão cancelada")


def execute_op(j, op: dict) -> None:
    expected = Ident.from_dict(json.loads(op["src_ident"]))
    with at_path(op["src_root"], op["src_rel"]) as src, at_path(op["dst_root"], op["dst_rel"]) as dst:
        sfd, cur = open_verified_source(src, expected)
        try:
            if exists_at(dst):
                d_ident = identify_at(dst)
                if (d_ident.dev, d_ident.ino) == (cur.dev, cur.ino):
                    raise Conflict("destino é o mesmo objeto da origem (no-op)")
                raise Conflict("destino passou a existir após a prévia")
            cross = os.fstat(src.parent_fd).st_dev != os.fstat(dst.parent_fd).st_dev
            tmp = f".{dst.name}.fp{op['id']}.part" if cross else None
            j.set_state(op["id"], "PREPARED", result={"temp": tmp} if tmp else None)
            _crash("PREPARED")
            if cross:
                _execute_cross_fs(j, op, src, dst, sfd, cur, tmp)
            else:
                _execute_same_fs(j, op, src, dst, sfd, cur)
        finally:
            os.close(sfd)


def _dst_ident_from_fd(fd: int, sha: str) -> dict:
    return Ident.from_stat(os.fstat(fd), sha).to_dict()


def _execute_same_fs(j, op: dict, src: At, dst: At, sfd: int, cur: Ident) -> None:
    rename_noreplace(src.parent_fd, src.name, dst.parent_fd, dst.name)
    _crash("AFTER_RENAME")
    fsync_dir(src.parent_fd)
    fsync_dir(dst.parent_fd)
    j.set_state(op["id"], "PUBLISHED", result={"dst_ident": _dst_ident_from_fd(sfd, cur.sha256 or ""), "cross_fs": False})
    j.set_state(op["id"], "COMMITTED")


def _execute_cross_fs(j, op: dict, src: At, dst: At, sfd: int, cur: Ident, tmp: str) -> None:
    enospc = os.environ.get("FP_FAULT_ENOSPC") == "1"
    out = os.open(tmp, os.O_CREAT | os.O_EXCL | os.O_WRONLY, 0o600, dir_fd=dst.parent_fd)
    h = hashlib.sha256()
    copied = 0
    try:
        while True:
            chunk = os.read(sfd, 1 << 20)
            if not chunk:
                break
            if enospc and copied + len(chunk) > 512:
                raise OSError(errno.ENOSPC, "ENOSPC injetado pelo PoC")
            view = memoryview(chunk)
            while view:
                n = os.write(out, view)
                view = view[n:]
            h.update(chunk)
            copied += len(chunk)
        os.fsync(out)
    except BaseException:
        os.close(out)
        try:
            os.unlink(tmp, dir_fd=dst.parent_fd)
        except FileNotFoundError:
            pass
        raise
    else:
        os.close(out)
    if copied != cur.size or h.hexdigest() != cur.sha256:
        try:
            os.unlink(tmp, dir_fd=dst.parent_fd)
        except FileNotFoundError:
            pass
        raise Invalidated("cópia temporária não confere com a origem")
    fsync_dir(dst.parent_fd)
    j.set_state(op["id"], "TEMP_READY", result={"temp": tmp, "sha256": h.hexdigest()})
    _crash("TEMP_READY")
    rename_noreplace(dst.parent_fd, tmp, dst.parent_fd, dst.name)
    _crash("AFTER_PUBLISH")
    fsync_dir(dst.parent_fd)
    j.set_state(op["id"], "PUBLISHED", result={"dst_ident": {"dev": 0, "ino": 0, "size": cur.size, "mtime_ns": 0, "ctime_ns": 0, "mode": cur.mode, "nlink": 1, "sha256": h.hexdigest()}, "cross_fs": True})
    try:
        os.unlink(src.name, dir_fd=src.parent_fd)
    except OSError as exc:
        j.set_state(op["id"], "AMBIGUOUS_BOTH_EXIST", error=f"publicado, mas origem não foi removida: {exc}")
        raise
    _crash("SRC_REMOVED")
    fsync_dir(src.parent_fd)
    j.set_state(op["id"], "SRC_REMOVED")
    j.set_state(op["id"], "COMMITTED")


# ---------------------------------------------------------------------------
# Recovery
# ---------------------------------------------------------------------------
def _observe(root: str, rel: str) -> dict:
    try:
        with at_path(root, rel) as at:
            if not exists_at(at):
                return {"exists": False, "ident": None, "error": None}
            return {"exists": True, "ident": identify_at(at), "error": None}
    except Exception as exc:  # noqa: BLE001 - observação deve reportar, não explodir
        return {"exists": None, "ident": None, "error": f"{type(exc).__name__}: {exc}"}


def recover(j) -> list[str]:
    actions: list[str] = []
    for op in j.nonterminal():
        state, detail = reconcile(j, op)
        j.set_state(op["id"], state, detail=detail)
        actions.append(f"op{op['id']}: {op['state']} -> {state} ({detail})")
    return actions


def reconcile(j, op: dict) -> tuple[str, str]:
    expected = Ident.from_dict(json.loads(op["src_ident"]))
    res = json.loads(op["result"]) if op["result"] else {}
    notes: list[str] = []
    temp = res.get("temp")
    if temp and op["state"] in ("CLAIMED", "PREPARED", "TEMP_READY"):
        try:
            with at_path(op["dst_root"], op["dst_rel"]) as dst:
                if not exists_at(dst):
                    try:
                        st = os.stat(temp, dir_fd=dst.parent_fd, follow_symlinks=False)
                        if stat.S_ISREG(st.st_mode):
                            os.unlink(temp, dir_fd=dst.parent_fd)
                            notes.append(f"temporário {temp} removido")
                    except FileNotFoundError:
                        pass
        except Exception as exc:  # noqa: BLE001
            notes.append(f"limpeza de temporário falhou: {exc}")
    src = _observe(op["src_root"], op["src_rel"])
    dst = _observe(op["dst_root"], op["dst_rel"])
    detail = "; ".join(notes)
    if dst["exists"]:
        if dst["ident"] and dst["ident"].sha256 and dst["ident"].sha256 == expected.sha256 and dst["ident"].size == expected.size:
            if src["exists"] and src["ident"] and src["ident"].same_object(expected):
                return "AMBIGUOUS_BOTH_EXIST", (detail + "; " if detail else "") + "origem e destino existem com o mesmo conteúdo; nenhuma remoção automática"
            return "COMMITTED", (detail + "; " if detail else "") + "destino verificado por conteúdo"
        return "AMBIGUOUS_DST_MISMATCH", (detail + "; " if detail else "") + "destino existe mas não confere com o conteúdo planejado"
    if src["exists"] and src["ident"] and src["ident"].same_object(expected):
        return "ABORTED", (detail + "; " if detail else "") + "origem intacta; nada foi publicado"
    if not src["exists"]:
        return "AMBIGUOUS_MISSING_BOTH", (detail + "; " if detail else "") + "origem e destino ausentes"
    return "ABORTED", (detail + "; " if detail else "") + "origem existe mas mudou; nada foi publicado"


# ---------------------------------------------------------------------------
# Undo
# ---------------------------------------------------------------------------
def plan_undo(j, op_id: int) -> tuple[str | None, str]:
    op = j.get_op(op_id)
    if not op or op["state"] != "COMMITTED":
        return None, "NOT_COMMITTED"
    orig = Ident.from_dict(json.loads(op["src_ident"]))
    try:
        with at_path(op["dst_root"], op["dst_rel"]) as dst:
            cur = identify_at(dst)
    except FileNotFoundError:
        j.event(op_id, "UNDO_REFUSED", "destino ausente")
        return None, "DEST_MISSING"
    if not orig.same_content(cur):
        j.event(op_id, "UNDO_REFUSED", "destino modificado desde a operação")
        return None, "DEST_MODIFIED"
    with at_path(op["src_root"], op["src_rel"]) as src:
        if exists_at(src):
            j.event(op_id, "UNDO_REFUSED", "caminho de origem recriado")
            return None, "SOURCE_RECREATED"
    item = PlanItem(
        kind="UNDO",
        src_root=op["dst_root"],
        src_rel=op["dst_rel"],
        dst_root=op["src_root"],
        dst_rel=op["src_rel"],
    )
    planned = Planner().plan([item])[0]
    if planned.status != "OK":
        j.event(op_id, "UNDO_REFUSED", f"plano inverso inválido: {planned.status} {planned.reason}")
        return None, planned.status
    sid = j.create_session("undo", [planned.to_op()], note=f"undo da operação {op_id}")
    return sid, "OK"


# ---------------------------------------------------------------------------
# Mini Rule Engine
# ---------------------------------------------------------------------------
@dataclass
class Rule:
    name: str
    priority: int
    pattern: str
    dest: str

    def matches(self, path: str) -> bool:
        import fnmatch

        return fnmatch.fnmatch(os.path.basename(path), self.pattern)


@dataclass
class Decision:
    status: str
    rule: str | None = None
    dest: str | None = None
    matched: list[str] = field(default_factory=list)
    explanation: str = ""


def decide(path: str, rules: list[Rule]) -> Decision:
    matched = [r for r in rules if r.matches(path)]
    if not matched:
        return Decision("NO_MATCH", explanation="nenhuma regra casou")
    matched.sort(key=lambda r: (-r.priority, r.name))
    top = matched[0]
    tied = [r for r in matched if r.priority == top.priority and r.dest != top.dest]
    names = [r.name for r in matched]
    if tied:
        return Decision(
            "CONFLICT",
            matched=names,
            explanation="regras de mesma prioridade apontam para destinos diferentes: " + ", ".join(r.name for r in matched if r.priority == top.priority),
        )
    return Decision("OK", top.name, top.dest, names, f"regra {top.name} (prioridade {top.priority}) venceu entre {len(matched)} candidata(s)")
