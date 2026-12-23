import gi

gi.require_version("Gtk", "4.0")
from gi.repository import Gtk


def on_activate(app):
    win = Gtk.ApplicationWindow(application=app, title="GTK4 A11y Min")
    win.set_default_size(520, 320)
    box = Gtk.Box(orientation=Gtk.Orientation.VERTICAL, spacing=8)
    win.set_child(box)
    box.append(Gtk.Label(label="Rótulo estático do GTK4"))
    box.append(Gtk.Button(label="Botão GTK4"))
    box.append(Gtk.CheckButton(label="Caixa de seleção GTK4"))
    entry = Gtk.Entry()
    entry.set_placeholder_text("Campo de texto")
    box.append(entry)
    win.present()


app = Gtk.Application(application_id="dev.mrjgodzilla.A11yMin")
app.connect("activate", on_activate)
app.run(None)
