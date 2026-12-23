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


def find_app(needle="fp-desktop"):
    for i in range(desktop.get_child_count()):
        app = desktop.get_child_at_index(i)
        if app is not None and needle in (safe(app.get_name) or "").lower():
            return app
    return None


def find_all(node, predicate, acc=None, limit=4000):
    acc = [] if acc is None else acc
    if node is None or len(acc) >= limit:
        return acc
    try:
        if predicate(node):
            acc.append(node)
    except Exception:  # noqa: BLE001
        pass
    children = safe(node.get_child_count, 0)
    for i in range(children if isinstance(children, int) else 0):
        find_all(node.get_child_at_index(i), predicate, acc, limit)
    return acc


def role(node):
    return safe(node.get_role_name, "")


def name(node):
    return safe(node.get_name, "")


def descendants(node, depth=0, lines=None, max_depth=6):
    lines = [] if lines is None else lines
    lines.append(f"{'  ' * depth}{role(node)} :: {name(node)!r} [children={safe(node.get_child_count, 0)}]")
    if depth < max_depth:
        for i in range(safe(node.get_child_count, 0) or 0):
            descendants(node.get_child_at_index(i), depth + 1, lines, max_depth)
    return lines


app = find_app()
print("app encontrado:", safe(app.get_name) if app else None)
if app is None:
    raise SystemExit(1)

buttons = find_all(app, lambda n: role(n) in ("button", "push button", "toggle button"))
print("\nbotões:", [(name(b), role(b)) for b in buttons])

resolve = next((b for b in buttons if "Resolver conflito" in (name(b) or "")), None)
print("\n-- botão resolver conflito:", resolve)
if resolve is not None:
    print("métodos relevantes:", [m for m in dir(resolve) if any(k in m for k in ("action", "focus", "state"))][:30])
    print("action names:", safe(lambda: [resolve.get_action_name(i) for i in range(4)]))
    print("grab_focus:", safe(resolve.grab_focus))
    print("do_action(0):", safe(lambda: resolve.do_action(0)))
    time.sleep(0.6)
    dialogs = find_all(app, lambda n: role(n) == "dialog")
    print(f"\ndiálogos encontrados: {len(dialogs)}")
    for d in dialogs[:1]:
        print("\n".join(descendants(d, max_depth=7)))
        radios = find_all(d, lambda n: role(n) == "radio button")
        if radios:
            radio = radios[1]
            before = safe(lambda: radio.get_state_set().contains(Atspi.StateType.CHECKED))
            action = safe(lambda: radio.do_action(0))
            time.sleep(0.2)
            after = safe(lambda: radio.get_state_set().contains(Atspi.StateType.CHECKED))
            print("radio", name(radio), "antes:", before, "ação:", action, "depois:", after)
        cancel = next((n for n in find_all(d, lambda n: role(n) in ("button", "push button")) if "Cancelar" in (name(n) or "")), None)
        if cancel is not None:
            print("fechando por AT-SPI:", safe(lambda: cancel.do_action(0)))
            time.sleep(0.5)
            print("diálogos após fechar:", len(find_all(app, lambda n: role(n) == "dialog")))

# Árvore de diretórios
trees = find_all(app, lambda n: role(n) == "tree")
if trees:
    items = find_all(trees[0], lambda n: role(n) == "tree item")
    print("\ntree items:", len(items), [name(i) for i in items[:8]])
    if items:
        print("grab_focus tree item:", safe(items[2].grab_focus))

# Tabela
tables = find_all(app, lambda n: role(n) == "table")
if tables:
    rows = find_all(tables[0], lambda n: role(n) == "table row")
    cells = find_all(tables[0], lambda n: role(n) == "table cell")
    headers = find_all(tables[0], lambda n: role(n) == "column header")
    print("\ntabela:", name(tables[0]))
    print("linhas:", len(rows), "células:", len(cells), "cabeçalhos:", len(headers))
    print("nomes de células não vazios:", sum(1 for c in cells if name(c)), "de", len(cells))
    if cells:
        cell = cells[0]
        print("célula[0] métodos de texto:", [m for m in dir(cell) if "text" in m.lower()][:15])
        print("célula[0] get_text(0,-1):", safe(lambda: cell.get_text(0, -1)))
        print("célula[0] attrs:", safe(cell.get_attributes))
        chars = find_all(cells[0], lambda n: role(n) in ("text", "static"), limit=10)
        print("filhos textuais da célula[0]:", [(role(c), name(c)) for c in chars])
    if len(rows) > 1:
        print("grab_focus segunda linha:", safe(lambda: rows[1].grab_focus()))
        time.sleep(0.3)

# Lista virtualizada
lists = find_all(app, lambda n: role(n) in ("list", "list box") and "virtualizada" in (name(n) or "").lower())
if lists:
    options = find_all(lists[0], lambda n: role(n) == "list item")
    print("\nlistbox virtualizado:", name(lists[0]), "opções renderizadas:", len(options))

# Checkbox
boxes = find_all(app, lambda n: role(n) == "check box")
print("\ncheckboxes:", len(boxes), [name(b)[:45] for b in boxes[:6]])
if boxes:
    target = next((b for b in boxes if "logo-final" in (name(b) or "")), boxes[0])
    print("ações:", safe(lambda: [target.get_action_name(i) for i in range(4)]))
    state_before = safe(lambda: target.get_state_set().contains(Atspi.StateType.CHECKED))
    results = [safe(lambda i=i: target.do_action(i)) for i in range(3)]
    time.sleep(0.4)
    state_after = safe(lambda: target.get_state_set().contains(Atspi.StateType.CHECKED))
    print("estado antes:", state_before, "resultados:", results, "estado depois:", state_after)

toggles = [b for b in buttons if role(b) == "toggle button"]
if toggles:
    t = toggles[1]
    before = safe(lambda: t.get_state_set().contains(Atspi.StateType.CHECKED))
    action = safe(lambda: t.do_action(0))
    time.sleep(0.3)
    after = safe(lambda: t.get_state_set().contains(Atspi.StateType.CHECKED))
    print("toggle", name(t), "antes:", before, "ação:", action, "depois:", after)

print("\n-- resumo --")
print("documentos web:", len(find_all(app, lambda n: role(n) == "document web")))
print("nós totais:", len(find_all(app, lambda n: True)))
