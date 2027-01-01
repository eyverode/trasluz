import Gio from 'gi://Gio';
import GLib from 'gi://GLib';
import Soup from 'gi://Soup?version=3.0';
import * as Main from 'resource:///org/gnome/shell/ui/main.js';
import * as MessageTray from 'resource:///org/gnome/shell/ui/messageTray.js';

const PUBLISHED = 'https://raw.githubusercontent.com/eyverode/trasluz/main/extension/metadata.json';
const UPDATE = 'curl -fsSL https://raw.githubusercontent.com/eyverode/trasluz/main/install.sh | bash -s -- --update; read -rp "Enter "';
const DAY = 86400;
const WORDS = {
  en: ['Software Update', version => `Trasluz ${version} is available.`, 'Update Now', 'What Is New'],
  es: ['Actualización de software', version => `Trasluz ${version} está disponible.`, 'Actualizar ahora', 'Novedades'],
  zh: ['软件更新', version => `Trasluz ${version} 现已推出。`, '立即更新', '新功能'],
};

export function newer(one, other) {
  const [a, b] = [one, other].map(version => String(version ?? '').split('.').map(part => parseInt(part) || 0));
  for (let i = 0; i < Math.max(a.length, b.length); i++) if ((a[i] ?? 0) !== (b[i] ?? 0)) return (a[i] ?? 0) > (b[i] ?? 0);
  return false;
}

// macOS: a notice when there is a new version. It reads one public file of the repository once a day at most and sends nothing;
// each version is announced once. To turn it off: gsettings, update-notice (README).
export class Update {
  constructor(extension, settings) {
    this._version = extension.metadata['version-name'];
    this._settings = settings;
  }

  enable() {
    this._cancel = new Gio.Cancellable();
    this._wait(120); // not while the session starts
  }

  disable() {
    this._cancel.cancel();
    if (this._timer) GLib.source_remove(this._timer);
    this._source?.destroy();
    this._cancel = this._timer = this._source = null;
  }

  _wait(seconds) {
    this._timer = GLib.timeout_add_seconds(GLib.PRIORITY_LOW, seconds, () => {
      this._timer = null;
      const left = this._settings.get_int64('update-checked') + DAY - Date.now() / 1000;
      if (left <= 0 || left > DAY) this._check();
      this._wait(left > 0 && left <= DAY ? Math.ceil(left) + 60 : DAY);
      return GLib.SOURCE_REMOVE;
    });
  }

  _check() {
    if (!this._settings.get_boolean('update-notice') || !Gio.NetworkMonitor.get_default().network_available) return;
    const session = new Soup.Session({timeout: 20, user_agent: 'macos27'}), message = Soup.Message.new('GET', PUBLISHED);
    session.send_and_read_async(message, GLib.PRIORITY_LOW, this._cancel, (_, result) => {
      let version;
      try {
        const bytes = session.send_and_read_finish(result);
        if (message.status_code !== 200) return;
        version = JSON.parse(new TextDecoder().decode(bytes.toArray()))['version-name'];
      } catch { return; } // no connection, or the session is ending: it looks again another day
      this._settings.set_int64('update-checked', Math.floor(Date.now() / 1000));
      if (/^\d+(\.\d+)*$/.test(version) && newer(version, this._version) && version !== this._settings.get_string('update-seen')) this._tell(version);
    });
  }

  _tell(version) {
    const [title, body, update, news] = WORDS[GLib.get_language_names()[0].slice(0, 2)] ?? WORDS.en, iconName = 'software-update-available-symbolic';
    this._source = new MessageTray.Source({title, iconName});
    this._source.connect('destroy', () => { this._source = null; });
    Main.messageTray.add(this._source);
    const notification = new MessageTray.Notification({source: this._source, title, body: body(version)});
    notification.addAction(update, () => Gio.AppInfo.create_from_commandline(`bash -c ${GLib.shell_quote(UPDATE)}`, 'macos27', Gio.AppInfoCreateFlags.NEEDS_TERMINAL)
      .launch([], global.create_app_launch_context(0, -1)));
    notification.addAction(news, () => Gio.AppInfo.launch_default_for_uri('https://github.com/eyverode/trasluz/releases/latest', global.create_app_launch_context(0, -1)));
    this._source.addNotification(notification);
    this._settings.set_string('update-seen', version);
  }
}
