import time
import gi

gi.require_version("Atspi", "2.0")
from gi.repository import Atspi

Atspi.init()
desktop = Atspi.get_desktop(0)


def safe(fn, default=None):
    try:
        value = fn()
        return default if value is None else value
    except Exception as exc:  # noqa: BLE001
        return f"<erro: {exc}>"


def find_app(needle):
    for i in range(desktop.get_child_count()):
        app = desktop.get_child_at_index(i)
        if app is not None and needle in (safe(app.get_name) or "").lower():
            return app
    return None


def find_all(node, predicate, acc=None, limit=20000):
    acc = [] if acc is None else acc
    if node is None or len(acc) >= limit:
        return acc
    try:
        if predicate(node):
            acc.append(node)
    except Exception:  # noqa: BLE001
        pass
    for i in range(safe(node.get_child_count, 0) or 0):
        find_all(node.get_child_at_index(i), predicate, acc, limit)
    return acc


app = find_app("qt_a11y_compare")
print("app:", safe(app.get_name) if app else None)
if app is None:
    raise SystemExit(1)

rows = find_all(app, lambda n: safe(n.get_role_name) == "table cell")
if len(rows) > 3:
    print("foco em table cell 3:", safe(rows[3].grab_focus))
    time.sleep(1.2)

trees = find_all(app, lambda n: safe(n.get_role_name) == "tree")
if trees:
    items = find_all(trees[0], lambda n: safe(n.get_role_name) == "tree item")
    if len(items) > 2:
        print("foco em tree item 2:", safe(items[2].grab_focus))
        time.sleep(1.2)

buttons = find_all(app, lambda n: safe(n.get_role_name) in ("button", "push button"))
resolve = next((b for b in buttons if "Resolver conflito" in (safe(b.get_name) or "")), None)
if resolve is not None:
    print("foco no botão:", safe(resolve.grab_focus))
    time.sleep(1.2)
    print("ação:", safe(lambda: resolve.do_action(0)))
    time.sleep(1.5)
    dialogs = find_all(app, lambda n: safe(n.get_role_name) == "dialog")
    if dialogs:
        radios = find_all(dialogs[0], lambda n: safe(n.get_role_name) == "radio button")
        if radios:
            print("foco no rádio:", safe(radios[1].grab_focus))
            time.sleep(1.5)
        cancels = [b for b in find_all(dialogs[0], lambda n: safe(n.get_role_name) in ("button", "push button")) if "Cancelar" in (safe(b.get_name) or "")]
        if cancels:
            print("fecha:", safe(lambda: cancels[0].do_action(0)))
print("fim")
