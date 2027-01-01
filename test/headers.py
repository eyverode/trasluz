"""The round buttons of a title bar are as wide as they are tall beside a hidden search field, as in Calendar, and beside a switcher, as in Clocks."""
import sys
import gi
gi.require_version('Gtk', '4.0')
from gi.repository import GLib, Gtk


class Switcher(Gtk.Box):
    __gtype_name__ = 'Switcher'


Switcher.set_css_name('viewswitcher')


def search():
    stack = Gtk.Stack()
    stack.add_child(Gtk.Button(icon_name='edit-find-symbolic'))
    stack.add_child(Gtk.SearchEntry())
    return stack


def switcher():
    box = Switcher()
    for name in 'World', 'Alarms':
        box.append(Gtk.ToggleButton(child=Gtk.Label(label=name)))
    return box


loop, bars = GLib.MainLoop(), {}
for name, piece in ('search', search()), ('switcher', switcher()):
    bar, button = Gtk.HeaderBar(), Gtk.Button(icon_name='open-menu-symbolic')
    bar.pack_start(piece)
    bar.pack_end(button)
    window = Gtk.Window(titlebar=bar, default_width=500, default_height=200)
    window.present()
    bars[name] = window, button
GLib.timeout_add(2000, loop.quit)
loop.run()
sizes = {name: (button.compute_bounds(button)[1].get_width(), button.compute_bounds(button)[1].get_height()) for name, (_, button) in bars.items()}
print('round buttons:', sizes)
sys.exit(any(width != height or not width for width, height in sizes.values()))
