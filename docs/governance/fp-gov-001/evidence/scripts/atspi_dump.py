import sys
import gi

gi.require_version("Atspi", "2.0")
from gi.repository import Atspi

Atspi.init()
desktop = Atspi.get_desktop(0)
needle = (sys.argv[1] if len(sys.argv) > 1 else "filepilot").lower()
geometry_mode = "--frame-geometry" in sys.argv
print(f"apps no desktop: {desktop.get_child_count()}", file=sys.stderr if geometry_mode else sys.stdout)

count = 0
MAX_NODES = int(sys.argv[2]) if len(sys.argv) > 2 else 220
MAX_DEPTH = int(sys.argv[3]) if len(sys.argv) > 3 else 9


def safe(fn, default=""):
    try:
        value = fn()
        return default if value is None else value
    except Exception as exc:  # noqa: BLE001
        return f"<erro: {exc}>"


def walk(node, depth, lines):
    global count
    if count >= MAX_NODES:
        return
    count += 1
    name = safe(node.get_name)
    role = safe(node.get_role_name)
    children = safe(node.get_child_count, 0)
    lines.append(f"{'  ' * depth}{role} :: {name!r} [children={children}]")
    if depth >= MAX_DEPTH:
        return
    for i in range(children if isinstance(children, int) else 0):
        child = node.get_child_at_index(i)
        if child is not None:
            walk(child, depth + 1, lines)


found = 0
for i in range(desktop.get_child_count()):
    app = desktop.get_child_at_index(i)
    if app is None:
        continue
    name = safe(app.get_name)
    if needle in name.lower():
        found += 1
        if geometry_mode:
            frame = None
            for c in range(safe(app.get_child_count, 0)):
                candidate = app.get_child_at_index(c)
                if candidate is not None and safe(candidate.get_role_name) == "frame":
                    frame = candidate
                    break
            if frame is None:
                print("sem frame", file=sys.stderr)
                sys.exit(1)
            ext = frame.get_extents(Atspi.CoordType.SCREEN)
            print(f"{ext.x},{ext.y} {ext.width}x{ext.height}")
            sys.exit(0)
        lines = []
        count = 0
        walk(app, 0, lines)
        print(f"\n===== {name} ({count} nós exibidos) =====")
        print("\n".join(lines))
if not found:
    print("nenhuma aplicação casou; nomes disponíveis:")
    for i in range(desktop.get_child_count()):
        app = desktop.get_child_at_index(i)
        if app is not None:
            print("-", safe(app.get_name))
