// The shortcuts of Windows that GNOME has no setting for. The rest are in settings() of install.sh.
import Gio from 'gi://Gio';
import GLib from 'gi://GLib';
import Meta from 'gi://Meta';
import Shell from 'gi://Shell';
import * as Main from 'resource:///org/gnome/shell/ui/main.js';
import {Shortcut} from './shortcut.js';

function closeWorkspace() { // its windows go to the one on the left; GNOME removes the empty one by itself
  const manager = global.workspace_manager, here = manager.get_active_workspace(), index = here.index();
  if (manager.n_workspaces < 2) return;
  const next = manager.get_workspace_by_index(index ? index - 1 : 1);
  here.list_windows().filter(window => !window.is_on_all_workspaces()).forEach(window => window.change_workspace(next));
  next.activate(global.get_current_time());
}

export class Keys {
  // Always a new window, in front. The setting of GNOME let Files open it behind the others, with a notice that it was ready.
  _files() {
    const app = Shell.AppSystem.get_default().lookup_app(Gio.AppInfo.get_default_for_type('inode/directory', true)?.get_id() ?? 'org.gnome.Nautilus.desktop');
    if (!app) return;
    const expected = (this._expected ?? 0) + 1;
    this._stopWaiting();
    this._expected = expected;
    global.window_manager.connectObject('map', (_, {meta_window: window}) => {
      if (window.window_type !== Meta.WindowType.NORMAL || Shell.WindowTracker.get_default().get_window_app(window) !== app) return;
      Main.activateWindow(window);
      if (!--this._expected) this._stopWaiting();
    }, this);
    this._timer = GLib.timeout_add_seconds(GLib.PRIORITY_DEFAULT, 10, () => { // it did not open: a window that comes later is another thing
      this._timer = null;
      this._stopWaiting();
      return GLib.SOURCE_REMOVE;
    });
    Main.overview.hide();
    if (app.can_open_new_window()) app.open_new_window(-1);
    else app.activate();
  }

  _stopWaiting() {
    global.window_manager.disconnectObject(this);
    if (this._timer) GLib.source_remove(this._timer);
    this._timer = this._expected = null;
  }

  enable() {
    this._shortcuts = [
      new Shortcut('<Super>x', () => Main.panel.statusArea.KiwiMenuButton?.menu.toggle()),
      new Shortcut('<Super><Control>F4', closeWorkspace),
      new Shortcut('<Super>e', () => this._files()),
    ];
  }

  disable() {
    this._stopWaiting();
    this._shortcuts.forEach(shortcut => shortcut.destroy());
    this._shortcuts = null;
  }
}
