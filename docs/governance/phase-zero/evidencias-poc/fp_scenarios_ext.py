#!/usr/bin/env python3
"""Cenários estendidos do PoC (falhas, concorrência, escala, Unicode, propriedades)."""
from __future__ import annotations

import hashlib
import os
import random
import resource
import threading
import time

from fp_engine import PlanItem, Planner, Rule, decide, execute_session, plan_undo, recover
from fp_harness import WS, check, file_sha, read_bytes, run_worker, scenario, start_worker, write_file
from fp_journal import TERMINAL


def plan_one(ws, src_rel, dst_rel, src_root=None, dst_root=None) -> PlanItem:
    item = PlanItem("MOVE", str(src_root or ws.a), src_rel, str(dst_root or ws.b), dst_rel)
    return Planner().plan([item])[0]


@scenario("X01", "Falha de permissão")
def x01(ws):
    write_file(ws.a, "x.txt", b"DADOS")
    locked = ws.b / "locked"
    locked.mkdir()
    item = plan_one(ws, "x.txt", "locked/y.txt")
    sid = ws.j.create_session("move", [item.to_op()])
    os.chmod(locked, 0o500)
    try:
        execute_session(ws.j, sid, worker="test")
    finally:
        os.chmod(locked, 0o700)
    op = ws.j.ops(sid)[0]
    return [
        check("operação falha com permissão negada", op["state"] == "FAILED", f"{op['state']} / {op['error']}"),
        check("origem intacta", read_bytes(ws.a, "x.txt") == b"DADOS"),
        check("destino não criado", not (locked / "y.txt").exists()),
    ]


@scenario("X02", "Falta de espaço simulada (injeção de ENOSPC)", cross=True)
def x02(ws):
    write_file(ws.a, "big.bin", os.urandom(64 * 1024))
    item = plan_one(ws, "big.bin", "big.bin")
    sid = ws.j.create_session("move", [item.to_op()])
    run_worker(ws, sid, enospc=True)
    op = ws.j.ops(sid)[0]
    temps = list(ws.b.glob(".big.bin.fp*.part"))
    return [
        check("operação falha", op["state"] == "FAILED", f"{op['state']} / {op['error']}"),
        check("nenhum arquivo final publicado", not (ws.b / "big.bin").exists()),
        check("temporário limpo", not temps, str(temps)),
        check("origem intacta", (ws.a / "big.bin").stat().st_size == 64 * 1024),
        check("limitação registrada: ENOSPC foi injetado, não real", True, "injeção em fp_engine._execute_cross_fs"),
    ]


@scenario("X03", "Origem removida externamente")
def x03(ws):
    write_file(ws.a, "x.txt", "SERÁ REMOVIDO".encode())
    item = plan_one(ws, "x.txt", "y.txt")
    sid = ws.j.create_session("move", [item.to_op()])
    os.unlink(ws.a / "x.txt")
    execute_session(ws.j, sid, worker="test")
    op = ws.j.ops(sid)[0]
    return [
        check("operação falha", op["state"] == "FAILED", f"{op['state']} / {op['error']}"),
        check("nenhum destino criado", not (ws.b / "y.txt").exists()),
        check("erro registrado no journal", bool(op["error"]), op["error"] or ""),
    ]


@scenario("X04", "Destino removível desconectado (simulado)")
def x04(ws):
    write_file(ws.a, "x.txt", b"ORIGEM")
    usb = ws.b / "usb"
    usb.mkdir()
    item = plan_one(ws, "x.txt", "usb/y.txt")
    sid = ws.j.create_session("move", [item.to_op()])
    os.rename(usb, ws.b / "usb-desconectado")
    execute_session(ws.j, sid, worker="test")
    op = ws.j.ops(sid)[0]
    return [
        check("operação falha", op["state"] == "FAILED", f"{op['state']} / {op['error']}"),
        check("origem intacta", read_bytes(ws.a, "x.txt") == b"ORIGEM"),
        check("nada publicado no destino desconectado", not (ws.b / "usb-desconectado" / "y.txt").exists()),
        check("limitação registrada: desconexão foi simulada por renomeação de diretório", True),
    ]


@scenario("X05", "Falha de journal", cross=True)
def x05(ws):
    checks = []
    # A: falha antes de qualquer rename (mesmo FS)
    write_file(ws.a, "a.txt", b"A")
    item = plan_one(ws, "a.txt", "a-dst.txt", dst_root=ws.a)
    sid = ws.j.create_session("move", [item.to_op()])
    proc = run_worker(ws, sid, journal_fault="PREPARED")
    op = ws.j.ops(sid)[0]
    checks += [
        check("A: worker termina com erro", proc.returncode != 0, f"rc={proc.returncode}"),
        check("A: journal não avançou", op["state"] in ("CLAIMED", "PREPARED"), op["state"]),
    ]
    recover(ws.j)
    op = ws.j.get_op(op["id"])
    checks += [
        check("A: recuperação ABORTED", op["state"] == "ABORTED", op["state"]),
        check("A: origem intacta", (ws.a / "a.txt").exists()),
    ]
    # B: falha depois do rename (mesmo FS)
    write_file(ws.a, "b.txt", b"B")
    item = plan_one(ws, "b.txt", "b-dst.txt", dst_root=ws.a)
    sid = ws.j.create_session("move", [item.to_op()])
    proc = run_worker(ws, sid, journal_fault="PUBLISHED")
    recover(ws.j)
    op = ws.j.ops(sid)[0]
    checks += [
        check("B: worker termina com erro", proc.returncode != 0, f"rc={proc.returncode}"),
        check("B: recuperação reconhece COMMITTED", op["state"] == "COMMITTED", op["state"]),
        check("B: destino íntegro", read_bytes(ws.a, "b-dst.txt") == b"B"),
        check("B: origem consumida", not (ws.a / "b.txt").exists()),
    ]
    # C: falha entre FS com temporário já criado
    write_file(ws.a, "c.bin", os.urandom(32 * 1024))
    item = plan_one(ws, "c.bin", "c.bin")
    sid = ws.j.create_session("move", [item.to_op()])
    proc = run_worker(ws, sid, journal_fault="TEMP_READY")
    recover(ws.j)
    op = ws.j.ops(sid)[0]
    temps = list(ws.b.glob(".c.bin.fp*.part"))
    checks += [
        check("C: worker termina com erro", proc.returncode != 0, f"rc={proc.returncode}"),
        check("C: recuperação ABORTED", op["state"] == "ABORTED", op["state"]),
        check("C: temporário limpo", not temps, str(temps)),
        check("C: origem intacta", (ws.a / "c.bin").exists()),
        check("C: nenhum destino final", not (ws.b / "c.bin").exists()),
    ]
    return checks


@scenario("X06", "Reinício inesperado da aplicação", cross=True)
def x06(ws):
    checks = []
    write_file(ws.a, "x.txt", b"X")
    item = plan_one(ws, "x.txt", "y.txt")
    sid = ws.j.create_session("move", [item.to_op()])
    proc = run_worker(ws, sid, crash="PREPARED")
    checks.append(check("worker caiu", proc.returncode == 42, f"rc={proc.returncode}"))
    recover(ws.j)
    op = ws.j.ops(sid)[0]
    checks.append(check("recuperação ABORTED", op["state"] == "ABORTED", op["state"]))
    execute_session(ws.j, sid, worker="retry")
    checks.append(check("não repete automaticamente", (ws.a / "x.txt").exists() and not (ws.b / "y.txt").exists()))
    # crash entre FS em TEMP_READY
    write_file(ws.a, "z.bin", os.urandom(16 * 1024))
    item = plan_one(ws, "z.bin", "z.bin")
    sid = ws.j.create_session("move", [item.to_op()])
    proc = run_worker(ws, sid, crash="TEMP_READY")
    recover(ws.j)
    op = ws.j.ops(sid)[0]
    temps = list(ws.b.glob(".z.bin.fp*.part"))
    checks += [
        check("crash em TEMP_READY", proc.returncode == 42, f"rc={proc.returncode}"),
        check("recuperação ABORTED", op["state"] == "ABORTED", op["state"]),
        check("temporário limpo", not temps, str(temps)),
        check("origem intacta", (ws.a / "z.bin").exists()),
    ]
    return checks


@scenario("X07", "Repetição da mesma operação")
def x07(ws):
    write_file(ws.a, "x.txt", b"REPETIR")
    item = plan_one(ws, "x.txt", "y.txt")
    sid = ws.j.create_session("move", [item.to_op()])
    execute_session(ws.j, sid, worker="test")
    before = ws.j.counts()
    execute_session(ws.j, sid, worker="test-again")
    after = ws.j.counts()
    novo = plan_one(ws, "x.txt", "z.txt")
    return [
        check("segunda execução não altera estados", before == after, f"{before} -> {after}"),
        check("destino não duplicado", (ws.b / "y.txt").exists() and not (ws.b / "z.txt").exists()),
        check("novo plano detecta origem ausente", novo.status == "SRC_MISSING", f"{novo.status}: {novo.reason}"),
    ]


@scenario("X08", "Duas operações concorrentes")
def x08(ws):
    checks = []
    expected = {}
    items = []
    (ws.b / "out").mkdir(parents=True, exist_ok=True)
    for i in range(40):
        data = f"file-{i}".encode()
        write_file(ws.a, f"m/{i}.txt", data)
        expected[f"{i}.txt"] = data
        items.append(PlanItem("MOVE", str(ws.a), f"m/{i}.txt", str(ws.b), f"out/{i}.txt"))
    plan = Planner().plan(items)
    sid = ws.j.create_session("move", [p.to_op() for p in plan if p.status == "OK"])
    procs = [start_worker(ws, sid, f"W{i}", delay_ms=1) for i in range(2)]
    for p in procs:
        p.wait(timeout=120)
    ops = ws.j.ops(sid)
    checks += [
        check("40 operações concluídas", len(ops) == 40 and all(o["state"] == "COMMITTED" for o in ops), str(ws.j.counts())),
        check("todos os destinos corretos", all((ws.b / "out" / k).read_bytes() == v for k, v in expected.items())),
        check(
            "cada op reivindicada exatamente uma vez",
            all(sum(1 for e in ws.j.events(o["id"]) if e["state"] == "CLAIMED") == 1 for o in ops),
        ),
    ]
    # duas sessões disputando a mesma origem
    write_file(ws.a, "s.txt", b"UNICO")
    i1 = plan_one(ws, "s.txt", "s1.txt")
    i2 = plan_one(ws, "s.txt", "s2.txt")
    s1 = ws.j.create_session("move", [i1.to_op()])
    s2 = ws.j.create_session("move", [i2.to_op()])
    procs = [start_worker(ws, s1, "A"), start_worker(ws, s2, "B")]
    for p in procs:
        p.wait(timeout=120)
    o1, o2 = ws.j.ops(s1)[0], ws.j.ops(s2)[0]
    vencedores = [o for o in (o1, o2) if o["state"] == "COMMITTED"]
    checks += [
        check("exatamente uma operação vence", len(vencedores) == 1, f"{o1['state']}/{o2['state']}"),
        check("exatamente um destino existe", (ws.b / "s1.txt").exists() != (ws.b / "s2.txt").exists()),
        check("conteúdo preservado", any((ws.b / n).exists() and (ws.b / n).read_bytes() == b"UNICO" for n in ("s1.txt", "s2.txt"))),
        check("origem consumida", not (ws.a / "s.txt").exists()),
    ]
    return checks


@scenario("X09", "Regras contraditórias")
def x09(ws):
    docs = Rule("Docs", 10, "*.pdf", "docs/")
    fin = Rule("Finance", 20, "invoice*.pdf", "finance/")
    backup = Rule("Backup", 20, "invoice*.pdf", "backup/")
    d1 = decide("invoice-2026.pdf", [docs, fin, backup])
    d2 = decide("manual.pdf", [docs, fin, backup])
    d3 = decide("invoice-2026.pdf", [docs, fin])
    d4 = decide("foto.jpg", [docs, fin])
    return [
        check("empate de prioridade gera CONFLICT", d1.status == "CONFLICT", d1.explanation),
        check("conflito lista as regras", set(d1.matched) == {"Docs", "Finance", "Backup"}, str(d1.matched)),
        check("regra única decide", d2.status == "OK" and d2.rule == "Docs" and d2.dest == "docs/", d2.explanation),
        check("maior prioridade vence", d3.status == "OK" and d3.rule == "Finance", d3.explanation),
        check("sem correspondência", d4.status == "NO_MATCH", d4.explanation),
        check("explicação sempre presente", all(d.explanation for d in (d1, d2, d3, d4))),
    ]


@scenario("X10", "Ciclos de movimentação")
def x10(ws):
    checks = []
    write_file(ws.a, "a1.txt", b"A")
    write_file(ws.a, "a2.txt", b"B")
    items = [
        PlanItem("MOVE", str(ws.a), "a1.txt", str(ws.a), "a2.txt"),
        PlanItem("MOVE", str(ws.a), "a2.txt", str(ws.a), "a1.txt"),
    ]
    plan = Planner().plan(items)
    checks.append(check("ciclo direto detectado", all(p.status == "CYCLE" for p in plan), [(p.status, p.reason) for p in plan]))
    checks.append(check("arquivos intactos", read_bytes(ws.a, "a1.txt") == b"A" and read_bytes(ws.a, "a2.txt") == b"B"))
    # cadeia a→b, b→c precisa ser executada na ordem inversa
    write_file(ws.a, "c1.txt", b"1")
    write_file(ws.a, "c2.txt", b"2")
    chain = [
        PlanItem("MOVE", str(ws.a), "c1.txt", str(ws.a), "c2.txt"),
        PlanItem("MOVE", str(ws.a), "c2.txt", str(ws.a), "c3.txt"),
    ]
    plan = Planner().plan(chain)
    ok = [p for p in plan if p.status == "OK"]
    ordem = [p.src_rel for p in sorted(ok, key=lambda p: p.exec_order or 0)]
    checks.append(check("cadeia ordenada topologicamente", ordem == ["c2.txt", "c1.txt"], str(ordem)))
    sid = ws.j.create_session("move", [p.to_op() for p in sorted(ok, key=lambda p: p.exec_order or 0)])
    execute_session(ws.j, sid, worker="test")
    checks += [
        check("cadeia executada sem sobrescrita", read_bytes(ws.a, "c2.txt") == b"1" and read_bytes(ws.a, "c3.txt") == b"2"),
        check("journal completo", all(o["state"] == "COMMITTED" for o in ws.j.ops(sid))),
    ]
    return checks


@scenario("X11", "Nomes Unicode")
def x11(ws):
    names = ["café-NFC.txt", "cafe\u0301-NFD.txt", "📄-orçamento.pdf", "مرحبا.txt", "zero\u200bwidth.txt"]
    for n in names:
        write_file(ws.a, n, f"conteudo de {n!r}".encode())
    items = [PlanItem("MOVE", str(ws.a), n, str(ws.b), n) for n in names]
    plan = Planner().plan(items)
    sid = ws.j.create_session("move", [p.to_op() for p in plan if p.status == "OK"])
    execute_session(ws.j, sid, worker="test")
    moved = sorted(os.listdir(ws.b))
    checks = [
        check("todos os nomes são movidos", all(p.status == "OK" for p in plan), [(p.status, p.reason) for p in plan]),
        check("bytes dos nomes preservados", moved == sorted(names), f"{moved}"),
        check("NFC e NFD coexistem no Linux", "café-NFC.txt" in moved and "cafe\u0301-NFD.txt" in moved),
    ]
    # colisão após normalização
    write_file(ws.a, "n1.txt", b"N1")
    write_file(ws.a, "n2.txt", b"N2")
    col = [
        PlanItem("MOVE", str(ws.a), "n1.txt", str(ws.b), "café.txt"),
        PlanItem("MOVE", str(ws.a), "n2.txt", str(ws.b), "cafe\u0301.txt"),
    ]
    plan = Planner().plan(col)
    checks.append(check("colisão NFC detectada", all(p.status == "DEST_COLLISION_NORMALIZED" for p in plan), [(p.status, p.reason) for p in plan]))
    return checks


@scenario("X12", "Caracteres especiais e nomes longos")
def x12(ws):
    names = [
        "linha\nquebrada.txt",
        "-rf.txt",
        "$(reboot).txt",
        "`id`.txt",
        "a;b.txt",
        'quote"duplo.txt',
        "single'quote.txt",
        "back\\slash.txt",
        "x" * 200 + ".txt",
    ]
    for n in names:
        write_file(ws.a, n, n.encode())
    items = [PlanItem("MOVE", str(ws.a), n, str(ws.b), n) for n in names]
    plan = Planner().plan(items)
    sid = ws.j.create_session("move", [p.to_op() for p in plan if p.status == "OK"])
    execute_session(ws.j, sid, worker="test")
    moved = sorted(os.listdir(ws.b))
    checks = [
        check("todos movidos", all(p.status == "OK" for p in plan), [(p.status, p.reason) for p in plan]),
        check("nomes exatos preservados", moved == sorted(names), f"{moved}"),
        check("conteúdo íntegro", all((ws.b / n).read_bytes() == n.encode() for n in names)),
    ]
    write_file(ws.a, "ok.txt", b"OK")
    long_item = plan_one(ws, "ok.txt", "y" * 300 + ".txt")
    checks.append(check("nome > NAME_MAX é sinalizado", long_item.status == "NAME_TOO_LONG", f"{long_item.status}: {long_item.reason}"))
    return checks


def _scale(ws, n: int):
    (ws.b / "dst").mkdir(parents=True, exist_ok=True)
    for i in range(n):
        write_file(ws.a, f"src/{i:05d}.bin", f"conteudo-{i}\n".encode())
    t0 = time.perf_counter()
    items = [PlanItem("MOVE", str(ws.a), f"src/{i:05d}.bin", str(ws.b), f"dst/{i:05d}.bin") for i in range(n)]
    plan = Planner().plan(items)
    t_plan = time.perf_counter() - t0
    sid = ws.j.create_session("move", [p.to_op() for p in plan if p.status == "OK"])
    t1 = time.perf_counter()
    execute_session(ws.j, sid, worker="scale")
    t_exec = time.perf_counter() - t1
    ops = ws.j.ops(sid)
    rss_mb = resource.getrusage(resource.RUSAGE_SELF).ru_maxrss / 1024
    detail = f"n={n} plan={t_plan:.2f}s exec={t_exec:.2f}s rss={rss_mb:.1f}MB"
    return [
        check(f"{n}: todas planejadas", all(p.status == "OK" for p in plan), detail),
        check(f"{n}: todas executadas", len(ops) == n and all(o["state"] == "COMMITTED" for o in ops), detail),
        check(f"{n}: destino íntegro", (ws.b / f"dst/{n - 1:05d}.bin").read_bytes() == f"conteudo-{n - 1}\n".encode(), detail),
    ]


@scenario("X13", "Escala com 100 arquivos")
def x13(ws):
    return _scale(ws, 100)


@scenario("X14", "Escala com 1.000 arquivos")
def x14(ws):
    return _scale(ws, 1000)


@scenario("X15", "Escala com 10.000 arquivos")
def x15(ws):
    return _scale(ws, 10000)


@scenario("X16", "Cancelamento de operação em andamento")
def x16(ws):
    n = 100
    (ws.b / "out").mkdir(parents=True, exist_ok=True)
    for i in range(n):
        write_file(ws.a, f"c/{i:03d}.txt", f"c-{i}".encode())
    items = [PlanItem("MOVE", str(ws.a), f"c/{i:03d}.txt", str(ws.b), f"out/{i:03d}.txt") for i in range(n)]
    plan = Planner().plan(items)
    sid = ws.j.create_session("move", [p.to_op() for p in plan if p.status == "OK"])
    cancel = threading.Event()

    def run():
        from fp_journal import Journal

        jt = Journal(ws.j.path)
        try:
            execute_session(jt, sid, worker="cancel", cancel=cancel, delay_s=0.004)
        finally:
            jt.close()

    th = threading.Thread(target=run)
    th.start()
    deadline = time.time() + 30
    while time.time() < deadline:
        if sum(1 for o in ws.j.ops(sid) if o["state"] == "COMMITTED") >= 10:
            break
        time.sleep(0.005)
    cancel.set()
    th.join(timeout=30)
    counts = ws.j.counts()
    committed = counts.get("COMMITTED", 0)
    cancelled = counts.get("CANCELLED", 0)
    checks = [
        check("cancelou no meio", 10 <= committed < n, f"{counts}"),
        check("restante marcado CANCELLED", cancelled == n - committed, f"{counts}"),
        check("nenhum estado não terminal", all(o["state"] in TERMINAL for o in ws.j.ops(sid)), str(counts)),
    ]
    first = next(o for o in ws.j.ops(sid) if o["state"] == "COMMITTED")
    usid, reason = plan_undo(ws.j, first["id"])
    if usid:
        execute_session(ws.j, usid, worker="undo")
    checks.append(check("desfazer do subconjunto concluído", reason == "OK" and usid is not None, reason))
    return checks


@scenario("X17", "Interrupções em diferentes pontos")
def x17(ws):
    checks = []
    cases = [
        ("PREPARED", False, "ABORTED"),
        ("AFTER_RENAME", False, "COMMITTED"),
        ("TEMP_READY", True, "ABORTED"),
        ("AFTER_PUBLISH", True, "AMBIGUOUS_BOTH_EXIST"),
        ("SRC_REMOVED", True, "COMMITTED"),
    ]
    for point, cross, expected in cases:
        w = WS(f"X17-{point}", cross=cross)
        try:
            data = os.urandom(128 * 1024) if cross else b"DADOS-X17"
            write_file(w.a, "f.bin", data)
            item = plan_one(w, "f.bin", "g.bin")
            sid = w.j.create_session("move", [item.to_op()])
            proc = run_worker(w, sid, crash=point)
            recover(w.j)
            op = w.j.ops(sid)[0]
            hashes = set()
            for root in (w.a, w.b):
                for dp, _dn, fs in os.walk(root):
                    for f in fs:
                        if f.endswith(".part"):
                            continue
                        hashes.add(file_sha(os.path.join(dp, f)))
            checks += [
                check(f"{point}: estado {expected}", op["state"] == expected, f"rc={proc.returncode} estado={op['state']}"),
                check(f"{point}: conteúdo preservado", hashlib.sha256(data).hexdigest() in hashes, f"hashes={len(hashes)}"),
            ]
        finally:
            w.close()
    return checks


@scenario("X18", "Teste de propriedades com falhas aleatórias")
def x18(ws):
    rng = random.Random(424242)
    checks = []
    rounds = 20
    for r in range(rounds):
        w = WS(f"X18-r{r}")
        try:
            (w.b / "d").mkdir(parents=True, exist_ok=True)
            contents: dict[str, str] = {}
            for i in range(rng.randint(4, 8)):
                data = f"r{r}-f{i}-{rng.randrange(1 << 30)}".encode()
                rel = f"f{i}.txt"
                write_file(w.a, rel, data)
                contents[rel] = hashlib.sha256(data).hexdigest()
            items = []
            for _ in range(rng.randint(3, 8)):
                src = rng.choice(list(contents.keys()))
                dst = rng.choice([f"d/{rng.randrange(5)}.bin", src, f"d/{src}"])
                items.append(PlanItem("MOVE", str(w.a), src, str(w.b), dst))
            plan = Planner().plan(items)
            ok = [p for p in plan if p.status == "OK"]
            if ok:
                sid = w.j.create_session("move", [p.to_op() for p in ok])
                if rng.random() < 0.5:
                    point = rng.choice(["PREPARED", "AFTER_RENAME", "TEMP_READY", "AFTER_PUBLISH", "SRC_REMOVED"])
                    run_worker(w, sid, crash=point)
                    recover(w.j)
                else:
                    execute_session(w.j, sid, worker="prop")
                present = set()
                for root in (w.a, w.b):
                    for dp, _dn, fs in os.walk(root):
                        for f in fs:
                            if f.endswith(".part"):
                                continue
                            present.add(file_sha(os.path.join(dp, f)))
                missing = [h for h in contents.values() if h not in present]
                checks.append(check(f"rodada {r}: nenhum conteúdo perdido", not missing, f"faltando={len(missing)}"))
                nonterm = w.j.nonterminal()
                checks.append(check(f"rodada {r}: journal reconciliado", not nonterm, f"{len(nonterm)} não terminais"))
                bad = [
                    o["id"]
                    for o in w.j.ops(sid)
                    if o["state"] == "COMMITTED" and not os.path.exists(os.path.join(o["dst_root"], o["dst_rel"]))
                ]
                checks.append(check(f"rodada {r}: destinos commitados existem", not bad, str(bad)))
        finally:
            w.close()
    return checks


@scenario("X19", "Movimento real entre sistemas de arquivos com desfazer", cross=True)
def x19(ws):
    data = os.urandom(1 << 20)
    write_file(ws.a, "big.bin", data)
    item = plan_one(ws, "big.bin", "big.bin")
    sid = ws.j.create_session("move", [item.to_op()])
    execute_session(ws.j, sid, worker="test")
    op = ws.j.ops(sid)[0]
    checks = [
        check("plano detecta troca de sistema de arquivos", item.cross_fs is True),
        check("operação concluída", op["state"] == "COMMITTED", op["state"]),
        check("conteúdo íntegro no destino", read_bytes(ws.b, "big.bin") == data),
        check("origem removida", not (ws.a / "big.bin").exists()),
        check("journal registra cópia entre FS", '"cross_fs": true' in (op["result"] or ""), op["result"] or ""),
    ]
    usid, reason = plan_undo(ws.j, op["id"])
    if usid:
        execute_session(ws.j, usid, worker="undo")
        uop = ws.j.ops(usid)[0]
        checks += [
            check("desfazer entre FS concluído", uop["state"] == "COMMITTED", uop["state"]),
            check("conteúdo restaurado na origem", read_bytes(ws.a, "big.bin") == data),
            check("destino removido", not (ws.b / "big.bin").exists()),
        ]
    else:
        checks.append(check("desfazer entre FS planejado", False, reason))
    return checks


@scenario("X20", "Caminho profundo")
def x20(ws):
    parts = [f"{'d' * 40}{i:02d}" for i in range(80)]
    rel = "/".join(parts + ["arquivo.txt"])
    write_file(ws.a, rel, b"PROFUNDO")
    (ws.b / "destino").mkdir()
    item = plan_one(ws, rel, "destino/final.txt")
    sid = ws.j.create_session("move", [item.to_op()])
    execute_session(ws.j, sid, worker="test")
    op = ws.j.ops(sid)[0]
    return [
        check("caminho com ~3.3k caracteres planejado", item.status == "OK", f"{item.status}: {item.reason} (len={len(rel)})"),
        check("movimento concluído", op["state"] == "COMMITTED", op["state"]),
        check("conteúdo íntegro", read_bytes(ws.b, "destino/final.txt") == b"PROFUNDO"),
        check("limitação registrada: > PATH_MAX exige resolução componente a componente", True, f"len={len(rel)}"),
    ]


@scenario("X21", "Tipos especiais, colisões e permissão de leitura")
def x21(ws):
    os.mkfifo(ws.a / "fifo")
    i_fifo = plan_one(ws, "fifo", "fifo-out")
    write_file(ws.a, "ok.txt", b"OK")
    (ws.b / "dir").mkdir()
    i_dir = plan_one(ws, "ok.txt", "dir")
    write_file(ws.a, "A.txt", b"A")
    write_file(ws.a, "B.txt", b"B")
    case_plan = Planner().plan([
        PlanItem("MOVE", str(ws.a), "A.txt", str(ws.b), "Doc.txt"),
        PlanItem("MOVE", str(ws.a), "B.txt", str(ws.b), "doc.txt"),
    ])
    write_file(ws.a, "secret.txt", b"SEGREDO")
    os.chmod(ws.a / "secret.txt", 0o000)
    try:
        i_perm = plan_one(ws, "secret.txt", "secret-out.txt")
    finally:
        os.chmod(ws.a / "secret.txt", 0o600)
    return [
        check("FIFO rejeitado como tipo especial", i_fifo.status == "SRC_NOT_REGULAR", f"{i_fifo.status}: {i_fifo.reason}"),
        check("destino diretório tratado como conflito", i_dir.status == "DEST_EXISTS", f"{i_dir.status}: {i_dir.reason}"),
        check("colisão por caixa detectada", all(p.status == "DEST_COLLISION_CASE" for p in case_plan), [(p.status, p.reason) for p in case_plan]),
        check("arquivo ilegível reportado, não move", i_perm.status == "SRC_UNREADABLE", f"{i_perm.status}: {i_perm.reason}"),
        check("nada foi movido nos casos inválidos", not (ws.b / "fifo-out").exists() and (ws.a / "secret.txt").exists()),
    ]
