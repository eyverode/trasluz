"""still.py: a window of glass that keeps drawing. What is behind it is blurred again only when it changes, and when it changes it shows at once."""
import json, os, signal, subprocess, sys, time
import gi
from gi.repository import Gio, GLib

if sys.argv[1:]:  # TITLE: "behind" is red, and blue after a signal; "glass" is half transparent, with a square that moves
    import cairo
    gi.require_version('Gtk', '4.0')
    from gi.repository import Gdk, Gtk
    title = sys.argv[1]; colour, step, glass = [(.9, .1, .1)], [0], title == 'glass'
    GLib.set_prgname(title); Gtk.init()
    window, area = Gtk.Window(title=title, default_width=700 if glass else 1200, default_height=600 if glass else 800, decorated=False), Gtk.DrawingArea()
    def draw(_, context, width, height):
        context.set_operator(cairo.OPERATOR_SOURCE); context.set_source_rgba(*((.5, .5, .5, .3) if glass else (*colour[0], 1))); context.paint()
        if glass: context.set_source_rgba(1, 1, 1, 1); context.rectangle(step[0] % (width - 40), 10, 40, 40); context.fill()
    def move(*_): step[0] += 6; area.queue_draw(); return True
    def turn(): colour[0] = (.1, .2, .9); area.queue_draw(); return True
    area.set_draw_func(draw)
    if glass: area.add_tick_callback(move)
    GLib.unix_signal_add(0, signal.SIGUSR1, turn)
    css = Gtk.CssProvider(); css.load_from_string('window { background: none; border-radius: 0; }')
    Gtk.StyleContext.add_provider_for_display(Gdk.Display.get_default(), css, 900)
    window.set_child(area); window.present(); GLib.MainLoop().run()

gi.require_version('GdkPixbuf', '2.0')
from gi.repository import GdkPixbuf

bus = Gio.bus_get_sync(Gio.BusType.SESSION)
failed = []


def call(path, method, args):
    interface, _, member = method.rpartition('.')
    return bus.call_sync('org.gnome.Shell', path, interface, member, args, None, Gio.DBusCallFlags.NONE, 60000, None).unpack()


def ev(code):
    ok, value = call('/org/gnome/Shell', 'org.gnome.Shell.Eval', GLib.Variant('(s)', (code,)))
    if not ok: raise RuntimeError(f'{value}: {code[:200]}')
    return json.loads(value) if value else None


def check(what, good, detail=''):
    print('ok  ' if good else 'FAIL', what, detail, flush=True)
    if not good: failed.append(what)


def wait(code, seconds=40):
    end = time.time() + seconds
    while time.time() < end:
        try:
            if ev(code): return True
        except (GLib.Error, RuntimeError): pass
        time.sleep(0.2)
    return False


def colour(name):  # inside both windows, away from the square
    path = f'/out/still-{name}.png'
    call('/org/gnome/Shell/Screenshot', 'org.gnome.Shell.Screenshot.Screenshot', GLib.Variant('(bbs)', (False, False, path)))
    picture = GdkPixbuf.Pixbuf.new_from_file(path); at = 500 * picture.get_rowstride() + 600 * picture.get_n_channels()
    return tuple(picture.get_pixels()[at:at + 3])


folder = os.path.expanduser('~/.local/share/gnome-shell/extensions/blur-my-shell@aunetx')
capture = f'{folder}/render/backdrop/capture.js'
if not os.path.exists(capture): print('ok   this Blur my Shell does not blur in this way'); sys.exit()
check('Blur my Shell asks if anything changed', 'macos27Still' in open(capture).read())
wait('!Main.layoutManager._startingUp && !!globalThis.macos27Still', 60); ev('Main.overview.hide()')
source = Gio.SettingsSchemaSource.new_from_directory(f'{folder}/schemas', Gio.SettingsSchemaSource.get_default(), False)
blurred = Gio.Settings.new_full(source.lookup('org.gnome.shell.extensions.blur-my-shell.applications', False), None, None)
before = blurred['whitelist']; blurred['whitelist'] = [*before, 'glass']; Gio.Settings.sync(); time.sleep(1)
clients = []
for title, x, y, w, h in ('behind', 200, 80, 1200, 800), ('glass', 300, 200, 700, 600):
    clients.append(subprocess.Popen([sys.executable, __file__, title], env=dict(os.environ, WAYLAND_DISPLAY='wayland-0', GDK_DEBUG='no-portals', GTK_A11Y='none')))
    window = f"global.get_window_actors().map(a => a.meta_window).find(w => w.title === '{title}')"
    check(f'{title} opens', wait(f'!!{window}')); time.sleep(1); ev(f'{window}.move_resize_frame(true, {x}, {y}, {w}, {h})')
time.sleep(2)
ev("""globalThis.S = [0, 0]; const ask = globalThis.macos27Still;
  globalThis.macos27Still = (...a) => { const still = ask(...a); let o = a[0].get_actor(); while (o && !o.meta_window) o = o.get_parent(); if (o?.meta_window.title === 'glass') S[still ? 0 : 1]++; return still; }""")
time.sleep(3); again, blurs = ev('S'); check('while it draws, the same blur is used again', again > 5 * blurs, f'{again} times, and {blurs} new ones')
red = colour('red'); check('it shows the red behind it', red[0] > red[2] + 30, red)
clients[0].send_signal(signal.SIGUSR1); time.sleep(0.4)  # less than the 500 ms of AGAIN and the time of a picture
blue = colour('blue'); check('and the blue as soon as it changes', blue[2] > blue[0] + 30, blue)
for client in clients: client.kill()
blurred['whitelist'] = before; Gio.Settings.sync()
print('failed:', failed or 'nothing'); sys.exit(bool(failed))
