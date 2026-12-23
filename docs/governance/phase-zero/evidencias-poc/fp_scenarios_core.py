#!/usr/bin/env python3
"""Os 14 cenários de conceito centrais do PoC. Não é código de produto."""
from __future__ import annotations

import os

from fp_engine import PlanItem, Planner, execute_session, plan_undo, recover
from fp_harness import WS, check, read_bytes, run_worker, scenario, tree_snapshot, write_file


def plan_one(ws, src_rel, dst_rel, src_root=None, dst_root=None, kind="MOVE") -> PlanItem:
    item = PlanItem(kind, str(src_root or ws.a), src_rel, str(dst_root or ws.b), dst_rel)
    return Planner().plan([item])[0]


@scenario("S01", "Prévia somente leitura")
def s01(ws):
    for i in range(5):
        write_file(ws.a, f"doc{i}.txt", f"conteudo {i}\n".encode())
    write_file(ws.a, "sub/nota.md", b"# nota\n")
    before = tree_snapshot(ws.base)
    items = [PlanItem("MOVE", str(ws.a), f"doc{i}.txt", str(ws.b), f"mover-doc{i}.txt") for i in range(5)]
    items.append(PlanItem("MOVE", str(ws.a), "sub/nota.md", str(ws.b), "nota.md"))
    plan = Planner().plan(items)
    after = tree_snapshot(ws.base)
    return [
        check("plano sem conflitos", all(i.status == "OK" for i in plan), [(i.status, i.reason) for i in plan]),
        check("árvore idêntica antes/depois da prévia", before == after),
        check("journal não recebeu operações", ws.j.counts() == {}, str(ws.j.counts())),
        check("nenhum destino criado", not any((ws.b / f"mover-doc{i}.txt").exists() for i in range(5)) and not (ws.b / "nota.md").exists()),
    ]


@scenario("S02", "Movimento com integridade e desfazer")
def s02(ws):
    data = b"conteudo unico 123\n"
    write_file(ws.a, "x.txt", data)
    item = plan_one(ws, "x.txt", "y.txt")
    sid = ws.j.create_session("move", [item.to_op()])
    execute_session(ws.j, sid, worker="test")
    op = ws.j.ops(sid)[0]
    checks = [
        check("destino existe com o mesmo conteúdo", read_bytes(ws.b, "y.txt") == data),
        check("origem removida", not (ws.a / "x.txt").exists()),
        check("journal COMMITTED", op["state"] == "COMMITTED", op["state"]),
    ]
    states = [e["state"] for e in ws.j.events(op["id"])]
    checks.append(check("estados registrados", {"PREPARED", "PUBLISHED", "COMMITTED"} <= set(states), str(states)))
    undo_sid, reason = plan_undo(ws.j, op["id"])
    checks.append(check("desfazer planejado", reason == "OK" and undo_sid is not None, reason))
    if undo_sid:
        execute_session(ws.j, undo_sid, worker="test-undo")
        uop = ws.j.ops(undo_sid)[0]
        checks += [
            check("origem restaurada com o mesmo conteúdo", read_bytes(ws.a, "x.txt") == data),
            check("destino removido", not (ws.b / "y.txt").exists()),
            check("desfazer é operação journalada", uop["kind"] == "UNDO" and uop["state"] == "COMMITTED", f"{uop['kind']}/{uop['state']}"),
        ]
    return checks


@scenario("S03", "Destino existente")
def s03(ws):
    write_file(ws.a, "x.txt", b"ORIGEM")
    write_file(ws.b, "y.txt", b"DESTINO")
    item = plan_one(ws, "x.txt", "y.txt")
    checks = [check("plano marca conflito de destino", item.status == "DEST_EXISTS", f"{item.status}: {item.reason}")]
    sid = ws.j.create_session("move", [item.to_op()])
    execute_session(ws.j, sid, worker="test")
    op = ws.j.ops(sid)[0]
    checks += [
        check("executor recusa", op["state"] == "FAILED", op["state"]),
        check("destino preservado", read_bytes(ws.b, "y.txt") == b"DESTINO"),
        check("origem preservada", read_bytes(ws.a, "x.txt") == b"ORIGEM"),
    ]
    return checks


@scenario("S04", "Destino criado após a prévia")
def s04(ws):
    write_file(ws.a, "x.txt", b"ORIGEM")
    item = plan_one(ws, "x.txt", "y.txt")
    sid = ws.j.create_session("move", [item.to_op()])
    write_file(ws.b, "y.txt", b"CRIADO DEPOIS")
    execute_session(ws.j, sid, worker="test")
    op = ws.j.ops(sid)[0]
    return [
        check("operação falha", op["state"] == "FAILED", f"{op['state']} / {op['error']}"),
        check("destino tardio preservado", read_bytes(ws.b, "y.txt") == b"CRIADO DEPOIS"),
        check("origem preservada", read_bytes(ws.a, "x.txt") == b"ORIGEM"),
    ]


@scenario("S05", "Origem modificada após a prévia")
def s05(ws):
    write_file(ws.a, "x.txt", b"v1")
    item = plan_one(ws, "x.txt", "y.txt")
    sid = ws.j.create_session("move", [item.to_op()])
    with open(ws.a / "x.txt", "ab") as fh:
        fh.write(b"v2")
    execute_session(ws.j, sid, worker="test")
    op = ws.j.ops(sid)[0]
    return [
        check("operação invalidada", op["state"] == "FAILED", f"{op['state']} / {op['error']}"),
        check("nenhum destino criado", not (ws.b / "y.txt").exists()),
        check("origem preservada", read_bytes(ws.a, "x.txt") == b"v1v2"),
    ]


@scenario("S06", "Escape por symlink")
def s06(ws):
    write_file(ws.outside, "secret.txt", b"SEGREDO")
    os.symlink(ws.outside / "secret.txt", ws.a / "link.txt")
    os.symlink(ws.outside, ws.a / "linkdir")
    i1 = plan_one(ws, "link.txt", "roubado.txt")
    i2 = plan_one(ws, "linkdir/secret.txt", "roubado2.txt")
    return [
        check("symlink final rejeitado", i1.status == "SRC_SYMLINK", f"{i1.status}: {i1.reason}"),
        check("travessia por diretório symlink rejeitada", i2.status == "INVALID_PATH", f"{i2.status}: {i2.reason}"),
        check("segredo intacto", read_bytes(ws.outside, "secret.txt") == b"SEGREDO"),
        check("nada copiado/movido", not (ws.b / "roubado.txt").exists() and not (ws.b / "roubado2.txt").exists()),
    ]


@scenario("S07", "Symlink quebrado no destino")
def s07(ws):
    write_file(ws.a, "x.txt", b"ORIGEM")
    os.symlink(ws.outside / "fantasma.txt", ws.b / "y.txt")
    item = plan_one(ws, "x.txt", "y.txt")
    checks = [check("destino symlink é tratado como ocupado", item.status == "DEST_EXISTS", f"{item.status}: {item.reason}")]
    sid = ws.j.create_session("move", [item.to_op()])
    execute_session(ws.j, sid, worker="test")
    op = ws.j.ops(sid)[0]
    checks += [
        check("executor recusa", op["state"] == "FAILED", op["state"]),
        check("symlink quebrado preservado", (ws.b / "y.txt").is_symlink() and os.readlink(ws.b / "y.txt") == str(ws.outside / "fantasma.txt")),
        check("alvo do symlink não foi criado", not (ws.outside / "fantasma.txt").exists()),
        check("origem preservada", read_bytes(ws.a, "x.txt") == b"ORIGEM"),
    ]
    return checks


@scenario("S08", "Tentativas de traversal")
def s08(ws):
    write_file(ws.outside, "secret.txt", b"SEGREDO")
    write_file(ws.a, "sub/ok.txt", b"OK")
    (ws.b / "sub").mkdir(parents=True, exist_ok=True)
    cases = {
        "src com ..": PlanItem("MOVE", str(ws.a), "../outside/secret.txt", str(ws.b), "x1"),
        "src absoluto": PlanItem("MOVE", str(ws.a), "/etc/hostname", str(ws.b), "x2"),
        "src com .. no meio": PlanItem("MOVE", str(ws.a), "sub/../../outside/secret.txt", str(ws.b), "x3"),
        "dst com ..": PlanItem("MOVE", str(ws.a), "sub/ok.txt", str(ws.b), "../outside/x4"),
        "componente . e // normalizado": PlanItem("MOVE", str(ws.a), "sub/./ok.txt", str(ws.b), "sub//ok.txt"),
    }
    plan = Planner().plan(list(cases.values()))
    by_name = dict(zip(cases.keys(), plan))
    return [
        check(".. na origem rejeitado", by_name["src com .."].status == "INVALID_PATH", by_name["src com .."].reason),
        check("absoluto rejeitado", by_name["src absoluto"].status == "INVALID_PATH", by_name["src absoluto"].reason),
        check(".. no meio rejeitado", by_name["src com .. no meio"].status == "INVALID_PATH", by_name["src com .. no meio"].reason),
        check(".. no destino rejeitado", by_name["dst com .."].status == "INVALID_PATH", by_name["dst com .."].reason),
        check("normalização de . e // aceita", by_name["componente . e // normalizado"].status == "OK", by_name["componente . e // normalizado"].reason),
        check("segredo intacto", read_bytes(ws.outside, "secret.txt") == b"SEGREDO"),
    ]


@scenario("S09", "Arquivos de download incompleto")
def s09(ws):
    def classifica(nome: str) -> str:
        return "INCOMPLETE" if nome.endswith((".part", ".crdownload", ".download", ".tmp")) else "READY"

    names = ["a.part", "b.crdownload", "c.download", "d.tmp", "pronto.pdf", "pronto2.zip"]
    for n in names:
        write_file(ws.a, n, f"conteudo de {n}".encode())
    itens = [PlanItem("MOVE", str(ws.a), n, str(ws.b), n) for n in names if classifica(n) == "READY"]
    plan = Planner().plan(itens)
    sid = ws.j.create_session("move", [i.to_op() for i in plan if i.status == "OK"])
    execute_session(ws.j, sid, worker="test")
    incompletos_presentes = all((ws.a / n).exists() for n in names if classifica(n) == "INCOMPLETE")
    prontos_movidos = all((ws.b / n).exists() for n in names if classifica(n) == "READY")
    return [
        check("incompletos classificados e ignorados", incompletos_presentes),
        check("prontos movidos", prontos_movidos),
        check("journal sem operações para incompletos", len(ws.j.ops(sid)) == 2, str(len(ws.j.ops(sid)))),
    ]


@scenario("S10", "Destino modificado antes de desfazer")
def s10(ws):
    write_file(ws.a, "x.txt", b"ORIGINAL")
    item = plan_one(ws, "x.txt", "y.txt")
    sid = ws.j.create_session("move", [item.to_op()])
    execute_session(ws.j, sid, worker="test")
    op = ws.j.ops(sid)[0]
    with open(ws.b / "y.txt", "ab") as fh:
        fh.write(b" MODIFICADO")
    undo_sid, reason = plan_undo(ws.j, op["id"])
    return [
        check("desfazer recusado", undo_sid is None and reason == "DEST_MODIFIED", reason),
        check("destino modificado preservado", read_bytes(ws.b, "y.txt") == b"ORIGINAL MODIFICADO"),
        check("origem não recriada", not (ws.a / "x.txt").exists()),
        check("recusa registrada no journal", any(e["state"] == "UNDO_REFUSED" for e in ws.j.events(op["id"]))),
    ]


@scenario("S11", "Origem recriada antes de desfazer")
def s11(ws):
    write_file(ws.a, "x.txt", b"ORIGINAL")
    item = plan_one(ws, "x.txt", "y.txt")
    sid = ws.j.create_session("move", [item.to_op()])
    execute_session(ws.j, sid, worker="test")
    op = ws.j.ops(sid)[0]
    write_file(ws.a, "x.txt", b"NOVO CONTEUDO")
    undo_sid, reason = plan_undo(ws.j, op["id"])
    return [
        check("desfazer recusado", undo_sid is None and reason == "SOURCE_RECREATED", reason),
        check("arquivo recriado preservado", read_bytes(ws.a, "x.txt") == b"NOVO CONTEUDO"),
        check("arquivo movido preservado", read_bytes(ws.b, "y.txt") == b"ORIGINAL"),
    ]


@scenario("S12", "Interrupção entre nova referência e remoção da origem", cross=True)
def s12(ws):
    checks = []
    # Variante mesmo FS: rename atômico ocorreu, journal ainda em PREPARED.
    write_file(ws.a, "sf.txt", b"SAME-FS")
    item = plan_one(ws, "sf.txt", "sf-dst.txt", src_root=ws.a, dst_root=ws.a)
    sid = ws.j.create_session("move", [item.to_op()])
    proc = run_worker(ws, sid, crash="AFTER_RENAME")
    op = ws.j.ops(sid)[0]
    checks.append(check("mesmo FS: worker interrompido", proc.returncode == 42, f"rc={proc.returncode}"))
    checks.append(check("mesmo FS: journal não sabe do rename", op["state"] == "PREPARED", op["state"]))
    recover(ws.j)
    op = ws.j.get_op(op["id"])
    checks.append(check("mesmo FS: recuperação conclui COMMITTED", op["state"] == "COMMITTED", op["state"]))
    checks.append(check("mesmo FS: conteúdo íntegro", read_bytes(ws.a, "sf-dst.txt") == b"SAME-FS"))

    # Variante entre FS: publicado, mas origem ainda não removida.
    payload = os.urandom(256 * 1024)
    write_file(ws.a, "cf.bin", payload)
    item = plan_one(ws, "cf.bin", "cf.bin")
    sid = ws.j.create_session("move", [item.to_op()])
    proc = run_worker(ws, sid, crash="AFTER_PUBLISH")
    op = ws.j.ops(sid)[0]
    checks.append(check("entre FS: worker interrompido", proc.returncode == 42, f"rc={proc.returncode}"))
    checks.append(check("entre FS: duas cópias existem antes da recuperação", (ws.a / "cf.bin").exists() and (ws.b / "cf.bin").exists()))
    recover(ws.j)
    op = ws.j.get_op(op["id"])
    checks.append(check("entre FS: estado AMBIGUOUS_BOTH_EXIST", op["state"] == "AMBIGUOUS_BOTH_EXIST", op["state"]))
    checks.append(check("entre FS: nenhuma cópia apagada", (ws.a / "cf.bin").exists() and (ws.b / "cf.bin").exists()))
    checks.append(check("entre FS: conteúdo idêntico", read_bytes(ws.a, "cf.bin") == read_bytes(ws.b, "cf.bin") == payload))
    return checks


@scenario("S13", "Hard links versus cópias independentes")
def s13(ws):
    write_file(ws.a, "f.txt", b"CONTEUDO COMPARTILHADO")
    os.link(ws.a / "f.txt", ws.a / "g.txt")
    item = plan_one(ws, "f.txt", "h.txt")
    sid = ws.j.create_session("move", [item.to_op()])
    execute_session(ws.j, sid, worker="test")
    st_h = os.stat(ws.b / "h.txt")
    st_g = os.stat(ws.a / "g.txt")
    checks = [
        ("mesmo inode após mover um dos nomes", (st_h.st_dev, st_h.st_ino) == (st_g.st_dev, st_g.st_ino), f"{st_h.st_ino} vs {st_g.st_ino}"),
        ("link count preservado (2)", st_h.st_nlink == 2 and st_g.st_nlink == 2, f"{st_h.st_nlink}/{st_g.st_nlink}"),
        ("conteúdo acessível pelos dois nomes", read_bytes(ws.b, "h.txt") == read_bytes(ws.a, "g.txt") == b"CONTEUDO COMPARTILHADO", "g/h"),
    ]
    # duplicata exata: mesmo conteúdo, inode independente
    write_file(ws.b, "k.txt", b"CONTEUDO COMPARTILHADO")
    paths = [ws.a / "g.txt", ws.b / "h.txt", ws.b / "k.txt"]
    inodes = {(os.stat(p).st_dev, os.stat(p).st_ino) for p in paths}
    hashes = {file_digest(p) for p in paths}
    checks += [
        ("três nomes, duas réplicas independentes", len(paths) == 3 and len(inodes) == 2 and len(hashes) == 1, f"inodes={len(inodes)} hashes={len(hashes)}"),
        ("hard link não é contado como duplicata", len(inodes) == 2, f"inodes={len(inodes)}"),
    ]
    return checks


def file_digest(path) -> str:
    import hashlib

    h = hashlib.sha256()
    with open(path, "rb") as fh:
        for chunk in iter(lambda: fh.read(1 << 20), b""):
            h.update(chunk)
    return h.hexdigest()


@scenario("S14", "Movimento para o próprio arquivo")
def s14(ws):
    write_file(ws.a, "x.txt", b"EU MESMO")
    i1 = plan_one(ws, "x.txt", "x.txt", dst_root=ws.a)
    i2 = plan_one(ws, "x.txt", "./x.txt", dst_root=ws.a)
    os.link(ws.a / "x.txt", ws.b / "g.txt")
    i3 = plan_one(ws, "x.txt", "g.txt")
    checks = [
        check("mesmo caminho detectado", i1.status == "SELF_MOVE", f"{i1.status}: {i1.reason}"),
        check("caminho equivalente detectado", i2.status == "SELF_MOVE", f"{i2.status}: {i2.reason}"),
        check("hardlink de si mesmo é no-op", i3.status == "SELF_NOOP", f"{i3.status}: {i3.reason}"),
    ]
    sid = ws.j.create_session("move", [i3.to_op()])
    execute_session(ws.j, sid, worker="test")
    op = ws.j.ops(sid)[0]
    checks += [
        check("executor recusa o no-op", op["state"] == "FAILED", op["state"]),
        check("ambos os nomes preservados", read_bytes(ws.a, "x.txt") == b"EU MESMO" and read_bytes(ws.b, "g.txt") == b"EU MESMO"),
    ]
    return checks
