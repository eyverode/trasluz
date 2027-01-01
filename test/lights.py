"""lights.py: the three buttons of macOS over the ones of Telegram, on a running GNOME Shell. The window is a drawing with the title bar of Telegram."""
import json, os, subprocess, sys, tempfile, time
import gi
from gi.repository import Gio, GLib

if sys.argv[1:2] == ['client']:
    gi.require_version('Gtk', '4.0')
    from gi.repository import Gtk

    def draw(area, c, width, height):
        c.set_source_rgb(0.07, 0.55, 0.82); c.paint()
        bar, icons = ((0x24, 0x2f, 0x3d), (0x57, 0x66, 0x73)) if sys.argv[2] == 'night' else ((240, 240, 240), (171, 171, 171))  # its own colours
        c.set_source_rgb(*(v / 255 for v in bar)); c.rectangle(0, 0, width, 24); c.fill()
        if sys.argv[2] == 'other': return
        c.set_source_rgb(*(v / 255 for v in icons)); c.set_line_width(1)
        c.move_to(13, 7); c.line_to(23, 17); c.move_to(23, 7); c.line_to(13, 17); c.stroke()
        c.rectangle(49, 15, 10, 1); c.fill()
        c.rectangle(84.5, 7.5, 11, 10); c.stroke()

    def open_window(app):
        window = Gtk.ApplicationWindow(application=app, title=sys.argv[2], decorated=False, default_width=600, default_height=300)
        area = Gtk.DrawingArea(); area.set_draw_func(draw); window.set_child(area); window.present()
    app = Gtk.Application(application_id='org.telegram.desktop', flags=Gio.ApplicationFlags.NON_UNIQUE)
    app.connect('activate', open_window); sys.exit(app.run([]))

gi.require_version('GdkPixbuf', '2.0')
from gi.repository import GdkPixbuf

bus = Gio.bus_get_sync(Gio.BusType.SESSION)
failed = []


def ev(code):
    ok, value = bus.call_sync('org.gnome.Shell', '/org/gnome/Shell', 'org.gnome.Shell', 'Eval', GLib.Variant('(s)', (code,)), None, 0, 20000, None).unpack()
    if not ok: raise RuntimeError(f'{value}: {code[:200]}')
    return json.loads(value) if value else None


def wait(test, seconds=20):
    end = time.time() + seconds
    while time.time() < end:
        try:
            value = test()
            if value: return value
        except (GLib.Error, RuntimeError): pass
        time.sleep(0.1)


def window(name): return ev(f'global.get_window_actors().map(a => a.meta_window).filter(w => w.title === "{name}").map(w => (r => [r.x, r.y])(w.get_frame_rect()))[0]')


def colours(name):
    """The colour of the bar where each button of macOS is, and of the place of the line of Telegram."""
    path = os.path.join(tempfile.gettempdir(), 'lights.png'); x, y = window(name)
    bus.call_sync('org.gnome.Shell', '/org/gnome/Shell/Screenshot', 'org.gnome.Shell.Screenshot', 'Screenshot', GLib.Variant('(bbs)', (False, False, path)), None, 0, 20000, None)
    picture = GdkPixbuf.Pixbuf.new_from_file(path); data, line, step = picture.get_pixels(), picture.get_rowstride(), picture.get_n_channels()
    if os.path.isdir('/out'): picture.savev(f'/out/lights-{name}.png', 'png', [], [])
    return [tuple(data[(y + b) * line + (x + a) * step:][:3]) for a, b in ((26, 12), (50, 12), (74, 12), (18, 12), (62, 12))]


def near(a, b): return max(abs(p - q) for p, q in zip(a, b)) < 14


def check(what, good, detail=''):
    print('ok  ' if good else 'FAIL', what, '' if good else detail, flush=True)
    if not good: failed.append(what)


RED, YELLOW, GREEN, GREY, BAR = (254, 98, 84), (253, 201, 45), (40, 211, 63), (197, 197, 197), (240, 240, 240)
assert wait(lambda: ev('!Main.layoutManager._startingUp'), 60), 'GNOME Shell did not start'
ev('Main.overview.hide()'); time.sleep(1)
clients = []
def start(name):
    clients.append(subprocess.Popen([sys.executable, __file__, 'client', name])); assert wait(lambda: window(name)), name
    ev(f'global.get_window_actors().map(a => a.meta_window).find(w => w.title === "{name}").activate(0)'); time.sleep(1.5)
try:
    start('telegram'); seen = colours('telegram')
    check('red, yellow and green', all(near(a, b) for a, b in zip(seen, (RED, YELLOW, GREEN))), seen)
    check('the ones of Telegram are not seen', near(seen[3], BAR), seen)
    start('other'); ev('global.get_window_actors().map(a => a.meta_window).find(w => w.title === "other").move_frame(true, 40, 400)'); time.sleep(1); seen = colours('other')
    check('another bar is left as it is', all(near(a, BAR) for a in seen), seen)
    ev('global.get_window_actors().map(a => a.meta_window).find(w => w.title === "telegram").move_frame(true, 700, 60)'); time.sleep(1); seen = colours('telegram')
    check('grey without the keyboard', all(near(a, GREY) for a in seen[:3]), seen)
    start('night'); ev('global.get_window_actors().map(a => a.meta_window).find(w => w.title === "night").move_frame(true, 700, 500)'); time.sleep(1); seen = colours('night')
    check('its night theme', all(near(a, b) for a, b in zip(seen, (RED, YELLOW, GREEN, (0x24, 0x2f, 0x3d)))), seen)
finally:
    for client in clients: client.kill()
sys.exit(bool(failed))
