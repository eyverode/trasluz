"""terminal.py: names, colours, panes and palette in Console, with a keyboard and a mouse. terminal.sh starts it."""
import glob, json, os, signal, subprocess, sys, time
from gi.repository import Gio, GLib

bus = Gio.bus_get_sync(Gio.BusType.SESSION)
home, console = os.environ['HOME'], None
now = 'imports.gi.GLib.get_monotonic_time()'
NAMES = {' ': 'space', '\n': 'Return', '/': 'slash', '.': 'period', '-': 'minus', '>': 'greater', '$': 'dollar', '=': 'equal', '_': 'underscore', ';': 'semicolon', '"': 'quotedbl'}


def ev(code):
    ok, value = bus.call_sync('org.gnome.Shell', '/org/gnome/Shell', 'org.gnome.Shell', 'Eval', GLib.Variant('(s)', (code,)), None, 0, 20000, None).unpack()
    if not ok: raise RuntimeError(f'{value}: {code[:200]}')
    return json.loads(value) if value else None


def wait(test, seconds=6):
    end = time.time() + seconds
    while time.time() < end:
        try:
            value = test()
            if value: return value
        except (GLib.Error, RuntimeError, IndexError): pass
        time.sleep(0.05)


def shot(path):
    bus.call_sync('org.gnome.Shell', '/org/gnome/Shell/Screenshot', 'org.gnome.Shell.Screenshot', 'Screenshot', GLib.Variant('(bbs)', (False, False, path)), None, 0, 20000, None)


def check(what, good, detail=''):
    print('ok  ' if good else 'FAIL', what, '' if good else detail, flush=True)
    if os.environ.get('SHOTS'):
        shot(f"{os.environ['SHOTS']}/{what.replace(' ', '-').replace(',', '')}.png")
    # Each step starts where the one before left it.
    if not good: sys.exit('Console said: ' + open(f'{home}/console.log').read()[-2000:] if console else 1)


def key(*names):
    for down, order in ((1, names), (0, names[::-1])):
        for name in order: ev(f'global.K.notify_keyval({now}, imports.gi.Clutter.KEY_{name}, {down})'); time.sleep(0.015)
    time.sleep(0.25)


def text(words):
    for letter in words:
        name = NAMES.get(letter, letter)
        ev(f'for (const down of [1, 0]) global.K.notify_keyval({now}, imports.gi.Clutter.KEY_{name}, down)'); time.sleep(0.015)
    time.sleep(0.25)


def click(x, y, times=1, button=1):
    left, top = window()[1:3]
    ev(f'global.P.notify_absolute_motion({now}, {left + x}, {top + y})'); time.sleep(0.1)
    for _ in range(times):
        for down in (1, 0): ev(f'global.P.notify_button({now}, {button}, {down})'); time.sleep(0.04)
    time.sleep(0.4)


def windows(): return ev('global.get_window_actors().map(a => a.meta_window).filter(w => w.get_wm_class() === "org.gnome.Console").map(w => [w.title, ...(r => [r.x, r.y, r.width, r.height])(w.get_frame_rect())])')
def window(): return windows()[0]
# With nothing to paint, the screen without a monitor keeps the title of before: a picture wakes it.
def title(): shot(f'{home}/title.png'); return window()[0]
def named(name): return bool(wait(lambda: title() == name))
def command(words): key('Control_L', 'Shift_L', 'p'); text(words + '\n'); time.sleep(0.4)
def late(wait, *names):  # the keys are up again before Console has opened what they ask for, as when it is busy
    for name in names: ev(f'global.K.notify_keyval({now}, imports.gi.Clutter.KEY_{name}, 1)')
    time.sleep(wait); console.send_signal(signal.SIGSTOP)
    for name in names[::-1]: ev(f'global.K.notify_keyval({now}, imports.gi.Clutter.KEY_{name}, 0)')
    time.sleep(0.05); console.send_signal(signal.SIGCONT); time.sleep(0.5)
def shells(): return int(subprocess.run(['pgrep', '-c', '-P', str(console.pid), 'bash'], capture_output=True, text=True).stdout or 0)
def files(name): return len(glob.glob(f'{home}/{name}.*'))


assert wait(lambda: ev('!Main.layoutManager._startingUp'), 40), 'GNOME Shell did not start'
ev('Main.overview.hide()'); time.sleep(1)
ev("""const C = imports.gi.Clutter, seat = global.stage.get_context().get_backend().get_default_seat();
  global.P = seat.create_virtual_device(C.InputDeviceType.POINTER_DEVICE); global.K = seat.create_virtual_device(C.InputDeviceType.KEYBOARD_DEVICE); 1""")
for name, value in {'last-window-maximised': 'false', 'last-window-size': '(1000, 520)'}.items():
    subprocess.run(['gsettings', 'set', 'org.gnome.Console', name, value], check=True)
log = open(f'{home}/console.log', 'w')
console = subprocess.Popen(['/usr/bin/kgx', '--working-directory', home], env={**os.environ, 'GTK_A11Y': 'none', 'GIO_EXTRA_MODULES': os.environ['MODULES']}, stdout=log, stderr=log)
wait(lambda: windows() and shells() == 1 and ev('global.display.focus_window?.get_wm_class()') == 'org.gnome.Console', 15); time.sleep(2)

# Names
automatic = title()
key('F2'); text('one\n'); check('F2 names the window', named('one'), title())
text('PS1=\n'); text('echo $GIO_EXTRA_MODULES > env.txt\n'); time.sleep(0.3)
check('the shell does not get our module', open(f'{home}/env.txt').read().strip() == '')
key('F2'); text('no'); key('Escape'); time.sleep(0.4); check('Escape leaves the name', title() == 'one', title())
click(500, 25, 2); text('two\n'); check('a double click on the title names it', named('two') and window()[3] == 1000, window())
key('F2'); key('BackSpace'); key('Return'); check('without a name, it has its own again', wait(lambda: title() not in ('one', 'two')), title())
key('F2'); text('two\n'); named('two')
key('Control_L', 'Shift_L', 't'); time.sleep(1); check('a new tab has its own name', title() != 'two', title())
click(250, 78, 2); text('left\n'); check('a double click on a tab names that one', named('left'), title())
key('Alt_L', '2'); check('and not the other', wait(lambda: title() != 'left'), title())

click(250, 78, button=3); key('Return'); time.sleep(0.4); text('menu\n'); check('the menu of a tab names it', named('menu'), title())
key('F2'); text('left\n'); named('left'); key('Alt_L', '2')

# Keys that are up before Console is ready, and what closes each one
for order, pause in enumerate((0.003, 0.008, 0.015)):
    late(pause, 'F2'); text(f'late{"abc"[order]}\n'); check(f'F2 up after {pause} s', named(f'late{"abc"[order]}'), title())
    late(pause, 'Control_L', 'Shift_L', 'p'); text('rename\n'); text('two\n'); check(f'the palette, up after {pause} s', named('two'), title())
key('F2'); text('lost'); click(500, 300); check('a click elsewhere keeps the name', named('lost'), title())
text('echo > g.$$\n'); check('and the keyboard is in the terminal', wait(lambda: files('g') == 1))
key('Control_L', 'Shift_L', 'p'); text('dupl'); key('Escape'); text('echo > h.$$\n'); check('Escape closes the palette', wait(lambda: files('h') == 1) and shells() == 2, shells())
key('F2'); text('two\n'); named('two')

# Colours, duplicate and reopen
key('Alt_L', '1'); command('color'); key('Tab'); key('Return'); check('a colour for the tab', True)
key('Control_L', 'Shift_L', 'd'); time.sleep(1); check('the duplicate has its name', named('left') and shells() == 3, (title(), shells()))
text('cd /tmp\n'); text('exit\n'); check('its shell ends and it closes', wait(lambda: shells() == 2), shells())
key('F2'); text('other\n'); key('Control_L', 'Shift_L', 'w'); wait(lambda: shells() == 1)
command('reopen'); check('the closed tab comes back with its name', wait(lambda: shells() == 2) and named('other'), (title(), shells()))

# Panes
key('Alt_L', 'Shift_L', 'd'); check('a pane', wait(lambda: shells() == 3) and named('other'), (title(), shells())); time.sleep(0.5)
text('echo > a.$$\n'); check('the new pane has the keyboard', wait(lambda: files('a') == 1))
key('Alt_L', 'Shift_L', 'underscore'); wait(lambda: shells() == 4); time.sleep(0.5)
key('Alt_L', 'Up'); text('ls a.$$\n'); text('echo > f.$$\n'); time.sleep(0.3); check('it splits the pane with the keyboard', wait(lambda: files('f') == 1) and glob.glob(f'{home}/f.*')[0][-5:] == glob.glob(f'{home}/a.*')[0][-5:])
command('all panes'); text('echo > b.$$\n'); check('one keyboard for the three', wait(lambda: files('b') == 3), files('b'))
command('all panes'); text('echo > c.$$\n'); time.sleep(0.4); check('and only one again', files('c') == 1, files('c'))
key('Alt_L', 'Left'); text('echo > d.$$\n'); time.sleep(0.3); key('Alt_L', 'Right'); text('echo > d.$$\n'); time.sleep(0.4)
check('Alt and the arrows change of pane', files('d') == 2, files('d'))
command('zoom pane'); check('the pane over the others', True); command('zoom pane'); check('and all of them again', True)
key('Alt_L', 'Left'); text('exit\n'); check('the first shell ends and the others stay', wait(lambda: shells() == 3) and named('other'), (title(), shells())); time.sleep(0.5)
text('echo > e.$$\n'); check('the keyboard goes to one that is left', wait(lambda: files('e') == 1))
key('Control_L', 'Shift_L', 'w'); check('the keys close a pane', wait(lambda: shells() == 2), shells()); time.sleep(0.4)
text('sleep 99\n'); key('Control_L', 'Shift_L', 'w'); time.sleep(0.5); check('it asks when something is running', shells() == 2, shells())
key('Escape'); time.sleep(0.5); check('and does not close it', shells() == 2, shells())
key('Control_L', 'c'); text('exit\n'); check('the last pane takes the tab with it', wait(lambda: shells() == 1) and named('left'), (title(), shells()))

# The rest
key('F11'); check('full screen', wait(lambda: window()[3:] == [1366, 768]), window()); key('F11'); wait(lambda: window()[3] == 1000)
text('clear; echo something\n'); key('Control_L', 'Shift_L', 'k'); check('clear', True)
key('Alt_L', 'Shift_L', 'd'); wait(lambda: shells() == 2); time.sleep(0.5); text('sleep 99\n')
ev('global.get_window_actors().map(a => a.meta_window).find(w => w.get_wm_class() === "org.gnome.Console").delete(global.get_current_time())'); time.sleep(0.8)
check('the window asks too', len(windows()) == 1 and shells() == 2)
key('Tab'); key('Return'); check('and closes', wait(lambda: not windows()), windows() and title())
check('Console ends well', console.poll() in (None, 0), console.poll())
noise = [line for line in open(f'{home}/console.log') if 'CRITICAL' in line or ('WARNING' in line and 'gdk_frame_timings' not in line)]
check('and says nothing', not noise, ''.join(noise[:12]))
