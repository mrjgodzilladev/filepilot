import gi

gi.require_version("Gtk", "3.0")
gi.require_version("WebKit2", "4.1")
from gi.repository import Gtk, WebKit2

HTML = """<!doctype html><html lang="pt-BR"><head><meta charset="utf-8"><title>Células</title></head>
<body><h1>Teste de células</h1>
<table><caption>Tabela de variantes</caption>
<tr><th>Coluna</th></tr>
<tr>
  <td>texto puro</td>
  <td><span>texto em span</span></td>
  <td aria-label="rótulo aria">visível</td>
  <td><button>botão na célula</button></td>
</tr>
</table>
<p>parágrafo puro</p>
<p><span>parágrafo em span</span></p>
</body></html>"""

win = Gtk.Window(title="WebKit Células")
win.set_default_size(640, 480)
view = WebKit2.WebView()
view.load_html(HTML, "file:///")
win.add(view)
win.connect("destroy", Gtk.main_quit)
win.show_all()
Gtk.main()
