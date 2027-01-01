"""The switches of Control Center in a real GNOME Shell: one pill each, whose end with the arrow opens the menu and the rest turns it on and off.
Photos.sh runs it in the virtual machine and control.sh in a container. It only turns GSConnect on and off: the network is what the test itself uses."""
import json, os, sys, time
from pathlib import Path
from gi.repository import Gio, GLib

bus = Gio.bus_get_sync(Gio.BusType.SESSION)
failed = []


def ev(code):
    ok, value = bus.call_sync('org.gnome.Shell', '/org/gnome/Shell', 'org.gnome.Shell', 'Eval', GLib.Variant('(s)', (code,)), None, Gio.DBusCallFlags.NONE, 20000, None).unpack()
    if not ok: raise RuntimeError(f'{value}: {code[:200]}')
    return json.loads(value) if value else None


def check(what, good, detail=''):
    print('ok  ' if good else 'FAIL', what, detail, flush=True)
    if not good: failed.append(what)


def until(what, code, seconds=8):
    end = time.time() + seconds
    while time.time() < end:
        if ev(code): return check(what, True)
        time.sleep(0.2)
    check(what, False, 'it never happened')


def shot(name):
    if os.environ.get('CONTROL_OUT'):
        return bus.call_sync('org.gnome.Shell', '/org/gnome/Shell/Screenshot', 'org.gnome.Shell.Screenshot', 'Screenshot', GLib.Variant('(bbs)', (False, False, f"{os.environ['CONTROL_OUT']}/{name}-{os.environ['PHOTO_SCHEME']}.png")), None, Gio.DBusCallFlags.NONE, 20000, None)
    flag = Path('/tmp/captured'); flag.unlink(missing_ok=True)
    print(f"SCREEN:{os.environ['PHOTO_SCHEME']}-{name}", flush=True)
    for _ in range(200):
        if flag.exists(): return
        time.sleep(0.1)
    raise TimeoutError(name)


def click(box):
    now = 'imports.gi.GLib.get_monotonic_time()'
    ev(f'global.P.notify_absolute_motion({now}, {box[0] + box[2] / 2}, {box[1] + box[3] / 2})'); time.sleep(0.3)
    for down in (1, 0): ev(f'global.P.notify_button({now}, 1, {down})'); time.sleep(0.05)
    time.sleep(0.6)


until('GNOME Shell starts', '!Main.layoutManager._startingUp', 60)
ev("""(() => {
  const C = imports.gi.Clutter;
  global.P = (global.stage.context?.get_backend?.() ?? C.get_default_backend()).get_default_seat().create_virtual_device(C.InputDeviceType.POINTER_DEVICE);
  globalThis.control = Main.panel.statusArea.quickSettings.menu;
  const all = a => [a, ...a.get_children().flatMap(all)];
  const box = a => [...a.get_transformed_position(), ...a.get_transformed_size()];
  const clear = a => a.get_theme_node().get_background_color().alpha === 0;
  const blue = a => (c => c.red < 40 && c.green > 90 && c.blue > 200 && c.alpha === 255)(a.get_theme_node().get_background_color());
  const has = (a, name) => a.has_style_class_name?.(name);
  globalThis.pills = () => control._grid.get_children().filter(a => a.visible && ['quick-toggle-has-menu', 'quick-menu-toggle', 'quick-toggle'].some(name => has(a, name)) && !has(a, 'background-apps-quick-toggle')).map(a => {
    const parts = all(a), arrow = a._menuButton, inside = parts.find(b => has(b, 'quick-toggle'));
    const title = parts.find(b => has(b, 'quick-toggle-title'));
    return {title: a.title, on: a.checked, box: box(a), arrow: arrow?.visible ? box(arrow) : null, inside: box(inside),
      one: (inside === a || clear(inside)) && (!arrow?.visible || clear(arrow)) && clear(parts.find(b => has(b, 'quick-toggle-icon'))), blue: blue(a), cut: title.clutter_text.get_layout().is_ellipsized(), round: a.get_theme_node().get_border_radius(0) * 2 >= a.height};
  });
  globalThis.circles = () => all(Main.panel.statusArea.quickSettings._system._systemItem).filter(a => a.mapped && has(a, 'icon-button')).map(a => [a.width, a.height]);
  globalThis.phone = () => control._grid.get_children().find(a => a.title === 'GSConnect');
  return 1; })()""")
# The text of the bar: black over the light Iridescence, white over the dark wallpapers.
background = Gio.Settings.new('org.gnome.desktop.background')
if 'dark' not in os.environ['PHOTO_SCHEME']:
    before, own = background.get_string('picture-uri'), Path.home() / '.local/share/backgrounds/macos27/macos27-iridescence-light.jpg'
    background.set_string('picture-uri', own.as_uri())
    until('the bar is black over a light wallpaper', "Main.panel.has_style_class_name('macos27-over-light')")
    background.set_string('picture-uri', (own.parent / 'macos27-dark.jpg').as_uri())
until('and white over a dark one', "!Main.panel.has_style_class_name('macos27-over-light')")
if 'dark' not in os.environ['PHOTO_SCHEME']: background.set_string('picture-uri', before)
# The pointer starts in the corner, over the menu of the apple, which would open instead.
ev('global.P.notify_absolute_motion(imports.gi.GLib.get_monotonic_time(), 960, 700)'); time.sleep(0.3)
ev('control.open(false)')
until('the switches have their place', '(p => p.length > 0 && p.every(a => [...a.box, ...a.inside, ...a.arrow ?? []].every(Number.isFinite)))(pills())')
time.sleep(1.5)
shot('control')
look = 'dark' if 'dark' in os.environ['PHOTO_SCHEME'] else 'light'
check(f'the menus are {look} like the windows', ev('Main.getStyleVariant()') == look, ev('Main.getStyleVariant()'))
round_ones = ev('circles()')
check('the buttons at the top are circles', round_ones and all(abs(w - h) <= 1 for w, h in round_ones), round_ones)
pills = ev('pills()')
check('there are switches with a menu', any(p['arrow'] for p in pills))
for p in pills:
    x, y, w, h = p['box']
    check(f"{p['title']} is one round pill", p['one'] and p['round'], p)
    check('  all of it blue only while it is on', p['blue'] == bool(p['on']))
    for part in filter(None, (p['inside'], p['arrow'])):
        check('  with nothing out of it', part[0] >= x - 1 and part[1] >= y - 1 and part[0] + part[2] <= x + w + 1 and part[1] + part[3] <= y + h + 1)
phone = next(p for p in pills if p['title'] == 'GSConnect')
check('the name of the phone fits', not phone['cut'])
on = phone['on']
click(phone['arrow'])
check('its arrow opens the menu', ev('phone().menu.isOpen') and ev('phone().checked') == on)
shot('control-menu')
menu, grid = ev('(() => { const box = a => [...a.get_transformed_position(), ...a.get_transformed_size()]; return [box(phone().menu.box), box(control._grid)]; })()')
check('which is as wide as the switches', abs(menu[0] - grid[0]) < 2 and abs(menu[2] - grid[2]) < 2, [menu, grid])
ev('phone().menu.close(false)'); time.sleep(0.5)
for state in (not on, on):
    click(phone['inside'])
    until(f"the rest turns it {'on' if state else 'off'}", f"phone().checked === {str(state).lower()} && !phone().menu.isOpen")
    check('  and the whole pill changes', next(p for p in ev('pills()') if p['title'] == 'GSConnect')['blue'] == state)
    if state != on: shot('control-other')
ev('control.close(false)')
sys.exit(bool(failed))
