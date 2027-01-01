"""widgets.py: the widgets of the desktop on a running GNOME Shell: what they show, what they do not take, and that nothing stays."""
import datetime, json, os, subprocess, sys, time
import gi
from gi.repository import Gio, GLib

if sys.argv[1:] == ['client']:  # any window
    gi.require_version('Gtk', '4.0')
    from gi.repository import Gtk
    Gtk.init(); window = Gtk.Window(title='cover', default_width=900, default_height=600); window.present(); GLib.MainLoop().run()

bus = Gio.bus_get_sync(Gio.BusType.SESSION)
failed = []


def call(path, method, args):
    interface, _, member = method.rpartition('.')
    return bus.call_sync('org.gnome.Shell', path, interface, member, args, None, Gio.DBusCallFlags.NONE, 20000, None).unpack()


def ev(code):
    ok, value = call('/org/gnome/Shell', 'org.gnome.Shell.Eval', GLib.Variant('(s)', (code,)))
    if not ok: raise RuntimeError(f'{value}: {code[:200]}')
    return json.loads(value) if value else None


def check(what, good, detail=''):
    print('ok  ' if good else 'FAIL', what, detail, flush=True)
    if not good: failed.append(what)


def until(what, code, seconds=8):
    end = time.time() + seconds
    while time.time() < end:
        try:
            value = ev(code)
            if value: return check(what, True) or value
        except (GLib.Error, RuntimeError): pass
        time.sleep(0.1)
    check(what, False, 'it never happened')


now = 'imports.gi.GLib.get_monotonic_time()'
def click(x, y, button=1):
    ev(f'global.P.notify_absolute_motion({now}, {x}, {y})'); time.sleep(0.2)
    for down in (1, 0): ev(f'global.P.notify_button({now}, {button}, {down})'); time.sleep(0.1)
    time.sleep(0.5)


def drag(x, y, to_x, to_y, steps=12):
    ev(f'global.P.notify_absolute_motion({now}, {x}, {y})'); time.sleep(0.2)
    ev(f'global.P.notify_button({now}, 1, 1)'); time.sleep(0.1)
    for i in range(1, steps + 1): ev(f'global.P.notify_absolute_motion({now}, {x + (to_x - x) * i / steps}, {y + (to_y - y) * i / steps})'); time.sleep(0.03)
    time.sleep(0.2); ev(f'global.P.notify_button({now}, 1, 0)'); time.sleep(0.5)


until('GNOME Shell starts', '!Main.layoutManager._startingUp && !!Main.extensionManager.lookup("macos27@eyverode")?.stateObj?._parts', 60)
ev('Main.overview.hide()'); time.sleep(2)
ev("""const C = imports.gi.Clutter; const seat = (C.get_default_backend ? C.get_default_backend() : global.stage.get_context().get_backend()).get_default_seat();
  global.P = seat.create_virtual_device(C.InputDeviceType.POINTER_DEVICE)""")
ev("""globalThis.W = () => Main.extensionManager.lookup('macos27@eyverode').stateObj._parts.find(p => p.constructor.name === 'Widgets');
  globalThis.named = (actor, name) => actor.get_name()?.startsWith(name) ? [actor, ...actor.get_children().flatMap(c => named(c, name))] : actor.get_children().flatMap(c => named(c, name));
  globalThis.texts = actor => [...(actor.text ? [actor.text] : []), ...actor.get_children().flatMap(texts)];
  globalThis.card = name => named(global.stage, 'macos27-widget-' + name)[0];
  globalThis.centre = actor => actor.get_transformed_position().map((v, i) => Math.round(v + actor.get_transformed_size()[i] / 2));
  globalThis.ours = actor => { for (; actor; actor = actor.get_parent()) if (actor.style_class?.startsWith?.('macos27-widget')) return true; return false; };
  globalThis.at = (x, y) => global.stage.get_actor_at_pos(imports.gi.Clutter.PickMode.REACTIVE, x, y);
  1""")

until('the calendar and the clock are on the desktop', "card('calendar')?.mapped && card('clock')?.mapped")
place = ev("(() => { const [x, y] = card('calendar').get_transformed_position(), m = Main.layoutManager.primaryMonitor; return [x - m.x, y - m.y, Main.panel.height, ...card('calendar').get_transformed_size(), St.ThemeContext.get_for_stage(global.stage).scale_factor]; })()".replace('St.', 'imports.gi.St.'))
x, y, bar, width, height, scale = place
check('at the top left, under the bar, in the size of macOS', x == 16 * scale and bar < y < bar + 40 * scale and width == height == 164 * scale, place)

today = datetime.date.today()
shown = ev("texts(card('calendar'))")
title = GLib.DateTime.new_now_local().format('%OB').upper()
marked = ev("(() => { const find = a => a.has_style_class_name?.('macos27-widget-today') ? [a.child.text] : a.get_children().flatMap(find); return find(card('calendar')); })()")
days = [t for t in shown if t.isdigit()]
check('the month and today, with the clock of the system', shown[0] == title and marked == [str(today.day)] and days[0] == '1' and int(days[-1]) >= 28, (shown[0], marked, days[-1]))

# The window of the desktop icons, where there is one, would take the clicks of anything under it.
under = "(() => { const all = global.window_group.get_children(), ours = all.findIndex(a => a.style_class === 'macos27-widgets'); return all.flatMap((a, i) => /ding$/.test(a.meta_window?.get_gtk_application_id() ?? '') ? [i < ours] : []); })()"
if os.path.isdir('/usr/share/gnome-shell/extensions/ding@rastersoft.com') and os.environ.get('GNOME_SHELL_SESSION_MODE') == 'ubuntu':
    until('the desktop icons are there', under + '.length > 0', 30); time.sleep(1)
    check('over the window of the desktop icons', all(ev(under)), ev(under))

# Clicks and focus: only the widgets themselves take anything.
right, bottom = ev("[global.stage.width - 100, global.stage.height - 100]")
check('it takes no click beside itself', not ev(f'ours(at({right}, {bottom}))') and not ev(f'ours(at({int(16 + 2 * 164 * scale + 100)}, {int(bar + 500)}))'))
check('solid while the desktop has the keyboard', ev("card('calendar').has_style_class_name('macos27-widget-solid')"))
window = subprocess.Popen([sys.executable, __file__, 'client'], env=dict(os.environ, WAYLAND_DISPLAY='wayland-0', GDK_DEBUG='no-portals', GTK_A11Y='none'))
win = "global.get_window_actors().map(a => a.meta_window).find(w => w.title === 'cover')"
until('a window opens', f"global.display.focus_window?.title === 'cover'", 40)
cx, cy = ev("centre(card('calendar'))")
grow = f'{win}.maximize(3)' if ev(f'!!{win}.get_maximize_flags === false') else f'{win}.maximize()'
# Asked again each time: a window that has just opened may lose the first request.
until('the window reaches the widgets', f'(() => {{ const r = {win}.get_frame_rect(); if (r.x <= {cx} && {cx} < r.x + r.width && r.y <= {cy} && {cy} < r.y + r.height) return true; {grow}; return false; }})()', 20); time.sleep(1)
order = "global.window_group.get_children().map(a => a.style_class ?? a.meta_window?.title ?? a.constructor.name)"
check('windows cover the widgets', not ev(f'ours(at({cx}, {cy}))'), ev(order))
check('glass while a window has the keyboard', ev("card('calendar').has_style_class_name('macos27-widget-glass')"))
ev(f'{win}.unmaximize(3)' if ev(f'!!{win}.get_maximize_flags === false') else f'{win}.unmaximize()'); time.sleep(1)
ev(f"{win}.move_resize_frame(true, {right - 900}, {bottom - 600}, 800, 500)"); time.sleep(1)
qx, qy = ev("centre(card('clock'))")
click(qx, qy, 2)  # the button that does nothing: the other one opens the application of the widget
check('a click on a widget leaves the focus alone', ev("global.display.focus_window?.title") == 'cover')

click(qx, qy, 3)
menu = "Main.uiGroup.get_children().map(a => a._delegate).filter(m => m?.sourceActor === card('clock'))[0]"
until('right click offers to remove it', f'!!{menu}?.isOpen')
item = ev(f"centre({menu}._getMenuItems()[0])")
click(*item)
until('it is removed', "!card('clock') && !!card('calendar')")
path = os.path.join(GLib.get_user_data_dir(), 'macos27', 'widgets.json')
check('and remembered', json.load(open(path))['removed'] == ['clock'])
window.kill(); window.wait(); time.sleep(1)

ev("Main.overview.show()"); time.sleep(2)
check('not in the overview', ev("!card('calendar').mapped"))
ev("Main.overview.hide()"); time.sleep(2)

extension = "Main.extensionManager.lookup('macos27@eyverode').stateObj"
ev(f'globalThis.PART = W(); PART.disable()'); time.sleep(1)
left = ev("[named(global.stage, 'macos27-widget').length, global.window_group.get_children().filter(a => a.style_class === 'macos27-widgets').length, PART._clock, PART._switch]")
check('disable() leaves nothing', left == [0, 0, None, None], left)
ev('PART.enable()')
until('enable() brings them back, without the removed one', "!!card('calendar') && !card('clock')")
ev('W()._switch.toggle()'); until('the switch removes them all', "!card('calendar')")
ev('W()._switch.toggle()'); until('and brings every one back', "!!card('calendar') && !!card('clock')")
# What the click asks for, without depending on the application starting in a container.
ev("W()._app = id => ({activate: () => (globalThis.OPENED = id)})"); time.sleep(0.5)
click(*ev("centre(card('calendar'))"))
until('a click on the calendar opens the calendar', "globalThis.OPENED === 'org.gnome.Calendar.desktop'")

# Dragging: it goes with the pointer and stays in the nearest place of the grid, the others stay, it is not a click, and it is remembered.
spot = lambda name: ev(f"card('{name}').get_transformed_position().map(Math.round)")
near = lambda a, b: all(abs(v - w) <= 2 for v, w in zip(a, b))
ev('globalThis.OPENED = null; 1')
calendar, clock = spot('calendar'), spot('clock')
cx, cy = ev("centre(card('calendar'))")
drag(cx, cy, cx + 700 * scale, cy + 330 * scale)
moved = [calendar[0] + 4 * 180 * scale, calendar[1] + 2 * 180 * scale]  # 164 px and 16 between them
check('a widget is dragged', near(spot('calendar'), moved), (calendar, spot('calendar')))
check('the others stay', spot('clock') == clock, (clock, spot('clock')))
check('dragging does not open the application', ev('globalThis.OPENED') is None)
cx, cy = ev("centre(card('clock'))")
drag(cx, cy, *ev("centre(card('calendar'))"))
apart = [abs(a - b) for a, b in zip(spot('clock'), spot('calendar'))]
check('two do not share a place', sorted(apart) in ([0, 180 * scale], [180 * scale] * 2), (spot('clock'), spot('calendar')))
drag(*ev("centre(card('clock'))"), cx, cy)
check('and it goes back', spot('clock') == clock, spot('clock')); ev('globalThis.OPENED = null; 1')
drag(cx, cy, cx + 2, cy + 1)
check('a hand that shakes is still a click', spot('clock') == clock and ev('globalThis.OPENED') == 'org.gnome.clocks.desktop', ev('globalThis.OPENED'))
ev('W()._render(); 1'); time.sleep(0.5)
check('it stays there when they are drawn again', near(spot('calendar'), moved) and near(spot('clock'), clock), (spot('calendar'), spot('clock')))
ev('PART.disable(); PART.enable(); 1'); time.sleep(1)
check('and after starting again', near(spot('calendar'), moved) and near(spot('clock'), clock), (spot('calendar'), spot('clock')))
ev("W()._app = id => ({activate: () => (globalThis.OPENED = id)}); 1")
cx, cy = ev("centre(card('calendar'))")
drag(cx, cy, *ev('[global.stage.width - 1, global.stage.height - 1]'))
area = ev("(() => { const a = Main.layoutManager.getWorkAreaForMonitor(Main.layoutManager.primaryIndex); return [a.x + a.width, a.y + a.height]; })()")
corner = [v + 164 * scale for v in spot('calendar')]
check('it does not leave the screen', all(0 < edge - v < (16 + 180) * scale for v, edge in zip(corner, area)), (corner, area))
# A place left on a bigger screen, and the file of 1.1.0, which was only a list.
ev('PART.disable(); 1'); json.dump({'removed': [], 'places': {'calendar': [9000, 9000], 'clock': 'x'}}, open(path, 'w')); ev('PART.enable(); 1'); time.sleep(1)
check('a place outside this screen comes back into it', near([v + 164 * scale for v in spot('calendar')], corner), spot('calendar'))
check('a place that makes no sense is the first free one', near(spot('clock'), calendar), spot('clock'))
ev('PART.disable(); 1'); json.dump(['clock'], open(path, 'w')); ev('PART.enable(); 1'); time.sleep(1)
check('the file of 1.1.0 is understood', ev("!card('clock') && !!card('calendar')") and near(spot('calendar'), calendar))
sys.exit(bool(failed))
