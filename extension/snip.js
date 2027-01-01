// The snipping bar on Super+Shift+S: the shortcut, the files, the clipboard, the text and the recording.
// What is seen is in snip/overlay.js.
import Clutter from 'gi://Clutter';
import Gio from 'gi://Gio';
import GLib from 'gi://GLib';
import Shell from 'gi://Shell';
import St from 'gi://St';
import * as Main from 'resource:///org/gnome/shell/ui/main.js';
import * as MessageTray from 'resource:///org/gnome/shell/ui/messageTray.js';
import {join, words} from './snip/logic.js';
import {Shortcut} from './shortcut.js';
import {Overlay} from './snip/overlay.js';

// Text on a screen is a third of the size that tesseract was trained for. "convert" is the name in ImageMagick 6 and 7.
const reader = `convert - -colorspace Gray -resize "$1%" -quality 10 png:- | tesseract stdin stdout -l "$2" --psm "$3" tsv 2>/dev/null`;
const recorder = ['org.gnome.Shell.Screencast', '/org/gnome/Shell/Screencast', 'org.gnome.Shell.Screencast'];

Gio._promisify(Shell.Screenshot.prototype, 'screenshot_stage_to_content');
Gio._promisify(Shell.Screenshot, 'composite_to_stream');
Gio._promisify(Gio.Subprocess.prototype, 'communicate_async');
Gio._promisify(Gio.DBusConnection.prototype, 'call');
Gio._promisify(Gio.File.prototype, 'replace_contents_bytes_async', 'replace_contents_finish');

// Where the videos go, inside Videos.
const recordings = {es: 'Grabaciones', zh: '录屏'}[GLib.get_language_names()[0].slice(0, 2)] ?? 'Recordings';
const system = text => GLib.dgettext('gnome-shell', text); // the same folders and names as GNOME's own screenshots

async function run(argv, input = null) {
  const process = Gio.Subprocess.new(argv, Gio.SubprocessFlags.STDOUT_PIPE | (input ? Gio.SubprocessFlags.STDIN_PIPE : 0)); // a pipe without input ends GNOME Shell
  const [output] = await process.communicate_async(input, null);
  if (!process.get_successful()) throw new Error(`${argv[0]} failed`);
  return output;
}

const needs = (arch, debian) => GLib.find_program_in_path('pacman') ? `sudo pacman -S ${arch}` : `sudo apt install ${debian}`;
const decode = bytes => new TextDecoder().decode(bytes.toArray());

async function png({content, scale, x, y}, rect) {
  const stream = Gio.MemoryOutputStream.new_resizable();
  const texture = content.get_texture();
  const pixel = (value, limit) => Math.min(Math.max(Math.round(value * scale), 0), limit);
  const left = pixel(rect.x - x, texture.get_width() - 1), top = pixel(rect.y - y, texture.get_height() - 1);
  const width = pixel(rect.x + rect.width - x, texture.get_width()) - left, height = pixel(rect.y + rect.height - y, texture.get_height()) - top;
  await Shell.Screenshot.composite_to_stream(texture, left, top, Math.max(width, 1), Math.max(height, 1), scale, null, 0, 0, 1, stream);
  stream.close(null);
  return stream.steal_as_bytes();
}

export class Snip {
  constructor(extension, settings) {
    this.path = extension.path;
    this.settings = settings;
  }

  enable() {
    this._shortcut = new Shortcut('<Super><Shift>s', () => this.toggle());
    this._monitors = Main.layoutManager.connect('monitors-changed', () => this.overlay?.close());
  }

  disable() {
    this._shortcut.destroy();
    Main.layoutManager.disconnect(this._monitors);
    this.overlay?.close(true);
    this.stop();
    this._shortcut = this._latest = this._monitors = this._told = null;
  }

  async toggle() {
    if (this.recording) return this.stop();
    if (this.overlay) return this.overlay.close();
    if (this._opening) return;
    this._opening = true;
    const tray = Main.messageTray, own = this._told && tray._notification === this._told; // the notice of the snip before is not part of this one
    if (own) tray.hide();
    try {
      const [content, scale] = await new Shell.Screenshot().screenshot_stage_to_content();
      if (this._monitors) this.overlay = new Overlay(this, {content, scale, x: 0, y: 0});
    } catch (error) {
      logError(error, 'macos27: the screen could not be captured');
    }
    if (own) tray.show();
    this._opening = false;
  }

  copy(text) {
    St.Clipboard.get_default().set_text(St.ClipboardType.CLIPBOARD, text);
  }

  // Copies and saves at once, as the options say. What it returns can be finished later, with marks over it.
  take(source, rect, path = null) {
    const snip = {scale: source.scale, path, source, rect, copy: this.settings.get_boolean('snip-copy'), save: this.settings.get_boolean('snip-save')};
    this._latest = snip;
    snip.original = png(source, rect);
    if (path) this.finish(snip, []);
    else snip.stored = snip.original.then(bytes => this._store(snip, bytes));
    snip.stored.catch(error => this._failed('The snip could not be saved', error));
    return snip;
  }

  done({copy, file}) {
    return copy && file ? 'Copied and saved' : file ? 'Saved' : copy ? 'Copied' : 'Not copied or saved yet';
  }

  // After a snip that closed at once: what was taken, and the way back to draw on it.
  async show(snip, shot) {
    try {
      await snip.stored;
      if (!this._monitors) return; // disabled meanwhile
      const edit = () => {
        if (this.overlay || this.recording) return;
        this._latest = snip;
        this.overlay = new Overlay(this, shot, snip);
      };
      const {file} = snip;
      this.tell(this.done(snip), file?.get_basename() ?? '', {picture: Gio.BytesIcon.new(await snip.original), open: edit,
        actions: [['Draw on it', edit], ...(file ? [[system('Show in Files'), () => this._open(file.get_parent())]] : [])]});
    } catch { /* take() has told about it */ }
  }

  finish(snip, strokes) { // one after another, so that the last one stays
    const plain = strokes.map(({tool, colour, points}) => JSON.stringify({tool, colour, points}));
    const before = Promise.resolve(snip.stored).catch(() => {});
    snip.stored = before.then(async () =>
      this._store(snip, await run(['gjs', '-m', `${this.path}/snip/compose.js`, `${snip.scale}`, JSON.stringify(snip.path), ...plain], await snip.original)));
    return snip.stored;
  }

  async _store(snip, bytes) {
    if (snip.copy && snip === this._latest) St.Clipboard.get_default().set_content(St.ClipboardType.CLIPBOARD, 'image/png', bytes);
    const lockdown = new Gio.Settings({schema_id: 'org.gnome.desktop.lockdown'}), forbidden = lockdown.get_boolean('disable-save-to-disk');
    lockdown.run_dispose();
    if (forbidden || !snip.save) return;
    if (!snip.file) {
      const folder = GLib.build_filenamev([GLib.get_user_special_dir(GLib.UserDirectory.DIRECTORY_PICTURES) ?? GLib.get_home_dir(), system('Screenshots')]);
      GLib.mkdir_with_parents(folder, 0o755);
      const name = system('Screenshot From %s').replace('%s', GLib.DateTime.new_now_local().format('%Y-%m-%d %H-%M-%S'));
      for (let n = 0; !snip.file || snip.file.query_exists(null); n++) snip.file = Gio.File.new_for_path(`${folder}/${name}${n ? `-${n}` : ''}.png`);
    }
    await snip.file.replace_contents_bytes_async(bytes, null, false, Gio.FileCreateFlags.NONE, null);
  }

  async read(source, rect) {
    if (!GLib.find_program_in_path('tesseract')) throw new Error(`Install it with: ${needs('tesseract tesseract-data-spa', 'tesseract-ocr')}`);
    // shortcut: every installed language, which gets slow with tesseract-ocr-all; when someone installs that.
    // The first one weighs more, and English reads accents badly.
    this._languages ??= decode(await run(['tesseract', '--list-langs'])).split('\n').slice(1).filter(name => name && name !== 'osd')
      .sort((a, b) => (a === 'eng') - (b === 'eng')).join('+') || 'eng';
    const factor = Math.round(100 * Math.min(3 / source.scale, Math.sqrt(16e6 / (rect.width * rect.height)) / source.scale)) / 100;
    const image = await png(source, rect);
    for (const layout of ['3', '6']) { // a page; when that finds nothing, a block, which is better with one word
      const tsv = decode(await run(['sh', '-c', reader, 'sh', `${factor * 100}`, this._languages, layout], image));
      const found = words(tsv, factor * source.scale, rect);
      if (found.length || layout === '6') return found;
    }
  }

  join(list) {
    return join(list);
  }

  async record(rect) {
    const [x, y, width, height] = [rect.x, rect.y, rect.width - rect.width % 2, rect.height - rect.height % 2].map(Math.floor); // video needs even sizes
    this.recording = {};
    try { // up to 3 s: the service leaves two seconds after a recording, and while it does it has the name but does not answer
      const [ok, file] = await this._recorder('ScreencastArea', new GLib.Variant('(iiiisa{sv})', [x, y, width, height,
        GLib.build_filenamev([recordings, system('Screencast From %d %t')]), {'draw-cursor': new GLib.Variant('b', true)}]), 15);
      if (!ok) throw new Error('It did not start');
      if (!this._monitors) return this._recorder('StopScreencast'); // disabled meanwhile
      this.recording.file = file;
      this._showRecording({x, y, width, height});
    } catch (error) {
      this.recording = null;
      this._failed('Recording did not start', error, `It needs: ${needs('gst-plugin-pipewire gst-plugins-good', 'gjs gstreamer1.0-pipewire gstreamer1.0-plugins-good')}`);
    }
  }

  async _recorder(method, parameters = null, tries = 1) {
    try {
      // Without a limit of time: a recording that starts after it would have nobody to stop it.
      return (await Gio.DBus.session.call(...recorder, method, parameters, null, Gio.DBusCallFlags.NONE, GLib.MAXINT32, null)).deepUnpack();
    } catch (error) {
      if (tries <= 1 || !['NO_REPLY', 'UNKNOWN_METHOD', 'UNKNOWN_OBJECT'].some(code => error.matches?.(Gio.DBusError, Gio.DBusError[code]))) throw error;
    }
    await new Promise(done => GLib.timeout_add(GLib.PRIORITY_DEFAULT, 200, () => { done(); return GLib.SOURCE_REMOVE; }));
    return this._recorder(method, parameters, tries - 1);
  }

  _showRecording({x, y, width, height}) {
    const {recording} = this;
    const label = new St.Label({text: '0:00', y_align: Clutter.ActorAlign.CENTER});
    const inner = new St.BoxLayout();
    inner.add_child(new St.Icon({gicon: this.icon('stop')}));
    inner.add_child(label);
    recording.button = new St.Button({style_class: 'macos27-snip-stop', child: inner, can_focus: true, track_hover: true,
      y_align: Clutter.ActorAlign.CENTER, accessible_name: 'Stop recording'});
    recording.button.connect('clicked', () => this.stop());
    Main.panel._rightBox.insert_child_at_index(recording.button, 0);
    const line = 3;
    recording.frame = new St.Widget({style_class: 'macos27-snip-frame', x: x - line, y: y - line, width: width + 2 * line, height: height + 2 * line, style: `border-width: ${line / St.ThemeContext.get_for_stage(global.stage).scale_factor}px;`});
    Main.uiGroup.add_child(recording.frame); // around what is recorded, so that it is not in the video
    const start = GLib.get_monotonic_time();
    recording.timer = GLib.timeout_add(GLib.PRIORITY_DEFAULT, 1000, () => {
      const seconds = Math.round((GLib.get_monotonic_time() - start) / 1e6);
      label.text = `${Math.floor(seconds / 60)}:${`${seconds % 60}`.padStart(2, '0')}`;
      return GLib.SOURCE_CONTINUE;
    });
    // GNOME Shell itself tells about an error; a service that disappears, only this knows.
    recording.error = Gio.DBus.session.signal_subscribe(null, recorder[2], 'Error', recorder[1], null, Gio.DBusSignalFlags.NONE, () => this._hideRecording());
    recording.watch = Gio.bus_watch_name(Gio.BusType.SESSION, recorder[0], Gio.BusNameWatcherFlags.NONE, null, () => {
      this._hideRecording();
      this._failed('The recording ended by itself', new Error('The service stopped'));
    });
  }

  _hideRecording() {
    const {recording} = this;
    this.recording = null;
    if (!recording?.button) return;
    GLib.source_remove(recording.timer);
    Gio.DBus.session.signal_unsubscribe(recording.error);
    Gio.bus_unwatch_name(recording.watch);
    recording.button.destroy();
    recording.frame.destroy();
  }

  async stop() {
    const file = this.recording?.file;
    if (!file) return; // none, or still starting
    this._hideRecording();
    try {
      await this._recorder('StopScreencast');
      this._recorded(Gio.File.new_for_path(file));
    } catch (error) {
      this._failed('The recording could not be closed', error);
    }
  }

  _recorded(file) {
    const copy = this.settings.get_boolean('snip-copy');
    if (copy) St.Clipboard.get_default().set_content(St.ClipboardType.CLIPBOARD, 'text/uri-list', new GLib.Bytes(`${file.get_uri()}\r\n`)); // the file, for a chat or a folder
    this.tell(copy ? 'Recording copied and saved' : 'Recording saved', file.get_basename(), {name: 'camera-video-symbolic', open: () => this._open(file),
      actions: [[system('Show in Files'), () => this._open(file.get_parent())]]});
  }

  _open(file) {
    Gio.AppInfo.launch_default_for_uri(file.get_uri(), global.create_app_launch_context(0, -1));
  }

  tell(title, body, {name = 'camera-photo-symbolic', picture = null, open = null, actions = []} = {}) {
    const source = new MessageTray.Source({title: 'Snipping', iconName: name});
    Main.messageTray.add(source);
    const notification = new MessageTray.Notification({source, title, body, isTransient: true, ...(picture && {gicon: picture})});
    if (open) notification.connect('activated', open);
    actions.forEach(([label, action]) => notification.addAction(label, action));
    this._told = notification;
    notification.connect('destroy', () => { if (this._told === notification) this._told = null; });
    source.addNotification(notification);
  }

  _failed(title, error, body = error.message) {
    console.error(`macos27: ${title}: ${error.message}`);
    Main.notify(title, body);
  }

  icon(name) {
    return Gio.FileIcon.new(Gio.File.new_for_path(`${this.path}/icons/${name}.svg`));
  }
}
