import Clutter from 'gi://Clutter';
import Gio from 'gi://Gio';
import St from 'gi://St';
import * as Main from 'resource:///org/gnome/shell/ui/main.js';

const THEME = 'user-theme@gnome-shell-extensions.gcampax.github.com';
const MODE = Clutter.AnimationMode.EASE_IN_OUT_CUBIC;

// Light and dark blend over the whole screen at once, as on macOS. GNOME covers the screen with its old picture while the
// applications are painted again, but only for its own switch, with an abrupt start, and a change half way is a cut.
export class Style {
  enable() {
    this._cover = Main.layoutManager.screenTransition;
    this._cover.run = () => this._blend();
    this._interface = new Gio.Settings({schema_id: 'org.gnome.desktop.interface'});
    this._changed = this._interface.connect('changed::color-scheme', () => { // an application, a schedule or a command
      this._blend();
      this._dress();
    });
    // Without a preference, the GNOME of Debian takes dark menus with light windows. As on Ubuntu, they are light.
    this._dark = Main.sessionMode.colorScheme === 'prefer-dark';
    if (this._dark) this._prefer('prefer-light');
    this._dress();
  }

  // The theme of the desktop itself is also light or dark. Blur my Shell only paints again the text that it knows: the rest was dark on dark.
  _dress() {
    const folder = Main.extensionManager.lookup(THEME)?.dir.get_child('schemas'), all = Gio.SettingsSchemaSource.get_default();
    if (!folder) return;
    const source = folder.query_exists(null) ? Gio.SettingsSchemaSource.new_from_directory(folder.get_path(), all, false) : all;
    const schema = source.lookup('org.gnome.shell.extensions.user-theme', true);
    if (!schema) return;
    const theme = new Gio.Settings({settings_schema: schema}), name = theme.get_string('name');
    const style = this._interface.get_string('color-scheme') === 'prefer-dark' ? 'Dark' : 'Light';
    const other = name.replace(/^(MacTahoe-)(Light|Dark)/, `$1${style}`); // only ours, and a colour chosen in Tweaks stays
    if (other !== name) theme.set_string('name', other);
    theme.run_dispose();
  }

  _prefer(scheme) {
    Main.sessionMode.colorScheme = scheme;
    St.Settings.get().notify('color-scheme'); // the theme and Blur my Shell look again
  }

  disable() {
    this._interface.disconnect(this._changed);
    if (this._dark) this._prefer('prefer-dark');
    delete this._cover.run; // the one of its class is back
    this._interface.run_dispose();
    this._cover = this._interface = null;
  }

  _blend() {
    const cover = this._cover, {content, opacity} = cover;
    if (!cover.visible) {
      Object.getPrototypeOf(cover).run.call(cover);
      const fade = cover.get_transition('opacity'); // none when animations are off
      if (fade) {
        fade.duration *= 1.2;
        fade.progress_mode = MODE;
      }
    } else if (opacity < 255) { // changed back half way: the picture that was leaving is what comes, so it returns from where it is
      cover.remove_transition('opacity'); // which hides it
      cover.set({content, opacity, visible: true});
      cover.ease({opacity: 255, duration: 250, mode: MODE, onComplete: () =>
        cover.ease({opacity: 0, delay: 250, duration: 600, mode: MODE, onStopped: () => cover.hide()})});
    }
  }
}
