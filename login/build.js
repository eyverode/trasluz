#!/usr/bin/gjs -m
// The style of the login screen: the one of the installed GNOME Shell and then ours. A hook of pacman runs it after each update.
import Gio from 'gi://Gio';
import GLib from 'gi://GLib';
import System from 'system';

const here = GLib.path_get_dirname(GLib.filename_from_uri(import.meta.url)[0]);
const names = ['gnome-shell-dark.css', 'gnome-shell-light.css'];
const target = name => Gio.File.new_for_path(`${here}/theme/${name}`);
try {
  const shell = Gio.Resource.load('/usr/share/gnome-shell/gnome-shell-theme.gresource');
  const ours = Gio.File.new_for_path(`${here}/login.css`).load_contents(null)[1];
  const sheets = names.map(name => {
    const stock = shell.lookup_data(`/org/gnome/shell/theme/${name}`, Gio.ResourceLookupFlags.NONE).toArray();
    const sheet = new Uint8Array(stock.length + ours.length);
    sheet.set(stock);
    sheet.set(ours, stock.length);
    return sheet;
  });
  names.forEach((name, i) => target(name).replace_contents(sheets[i], null, false, Gio.FileCreateFlags.REPLACE_DESTINATION, null));
} catch (error) {
  // Better the screen of GNOME than ours over the style of another version.
  for (const name of names) GLib.unlink(target(name).get_path());
  printerr(`macos27: the login screen keeps the look of GNOME: ${error.message}`);
  System.exit(1);
}
