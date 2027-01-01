import GdkPixbuf from 'gi://GdkPixbuf';
import Gio from 'gi://Gio';
import * as Main from 'resource:///org/gnome/shell/ui/main.js';

const WIDTH = 256; // of the small copy that is measured: the text only asks how light its strip is

// How much light, from 0 to 1, comes from the strip of the wallpaper behind the bar. GNOME fills the monitor with the picture and cuts what is left over.
export function light(pixels, {width, height, stride, channels}, monitor, bar) {
  const scale = Math.max(monitor.width / width, monitor.height / height);
  const cut = side => Math.floor((side === 'x' ? width - monitor.width / scale : height - monitor.height / scale) / 2);
  const left = cut('x'), top = cut('y'), rows = Math.max(1, Math.round(bar / scale));
  const linear = value => (value /= 255) <= 0.04045 ? value / 12.92 : ((value + 0.055) / 1.055) ** 2.4;
  let sum = 0, count = 0;
  for (let y = top; y < Math.min(height, top + rows); y++) {
    for (let x = left; x < width - left; x++, count++) {
      const at = y * stride + x * channels;
      sum += 0.2126 * linear(pixels[at]) + 0.7152 * linear(pixels[at + 1]) + 0.0722 * linear(pixels[at + 2]);
    }
  }
  return count ? sum / count : 0;
}

// macOS: the text of the menu bar is black over a light wallpaper and white over the others. It looks once for each wallpaper.
export class Bar {
  enable() {
    this._background = new Gio.Settings({schema_id: 'org.gnome.desktop.background'});
    this._interface = new Gio.Settings({schema_id: 'org.gnome.desktop.interface'});
    this._background.connectObject('changed::picture-uri', () => this._look(), 'changed::picture-uri-dark', () => this._look(), this);
    this._interface.connectObject('changed::color-scheme', () => this._look(), this);
    Main.layoutManager.connectObject('monitors-changed', () => this._look(), this);
    this._look();
  }

  disable() {
    this._cancel?.cancel();
    this._background.disconnectObject(this);
    this._interface.disconnectObject(this);
    Main.layoutManager.disconnectObject(this);
    this._background.run_dispose();
    this._interface.run_dispose();
    this._background = this._interface = this._cancel = null;
    Main.panel.remove_style_class_name('macos27-over-light');
  }

  async _look() {
    this._cancel?.cancel();
    const cancel = this._cancel = new Gio.Cancellable();
    const dark = this._interface.get_string('color-scheme') === 'prefer-dark';
    let over = false;
    try {
      const file = Gio.File.new_for_uri(this._background.get_string(dark ? 'picture-uri-dark' : 'picture-uri'));
      const stream = await new Promise((resolve, reject) => file.read_async(0, cancel, (_, result) => {
        try { resolve(file.read_finish(result)); } catch (error) { reject(error); }
      }));
      const picture = await new Promise((resolve, reject) => GdkPixbuf.Pixbuf.new_from_stream_at_scale_async(stream, WIDTH, -1, true, cancel, (_, result) => {
        try { resolve(GdkPixbuf.Pixbuf.new_from_stream_finish(result)); } catch (error) { reject(error); }
      }));
      const monitor = Main.layoutManager.primaryMonitor;
      if (monitor) {
        over = light(picture.get_pixels(), {width: picture.width, height: picture.height, stride: picture.rowstride, channels: picture.n_channels},
          monitor, Main.panel.height) > 0.25; // from here on black is read better than white, with room for a strip that is not even
      }
    } catch { /* a slide show, a colour or a picture that cannot be read: white text with its shadow, as always */ }
    if (cancel.is_cancelled()) return;
    if (over) Main.panel.add_style_class_name('macos27-over-light');
    else Main.panel.remove_style_class_name('macos27-over-light');
  }
}
