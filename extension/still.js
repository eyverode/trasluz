// The glass behind a window that keeps drawing: a terminal, a video, a page that moves. Blur my Shell took what is behind it and blurred it
// again for every frame, and then did the same with every glass that the window touches, up to the whole screen, although nothing behind
// had changed: three quarters of the work of GNOME Shell while something moved. What a window draws cannot change what is behind it, nor
// behind what is under it. There the last blur is still good, and Blur my Shell already knows how to paint it again: install.sh adds the question.
import GLib from 'gi://GLib';
import Mtk from 'gi://Mtk';

const AGAIN = 500; // ms. What changes behind without any window saying so, a widget for example, waits this long at most

export class Still {
  enable() {
    this._serial = 0;
    this._drawn = new Map(); // window actor: when it last drew
    this._painted = new Map(); // view: when it was last painted, since each monitor goes at its own pace
    this._waiting = new Set();
    this._due = new Set();
    global.window_manager.connectObject('map', (_, actor) => this._watch(actor), this);
    global.window_group.connectObject('child-added', (_, actor) => this._watch(actor), 'child-removed', (_, actor) => this._drawn.delete(actor), this);
    global.get_window_actors().forEach(actor => this._watch(actor));
    global.stage.connectObject('before-paint', (_, view) => {
      this._since = this._painted.get(view) ?? this._serial;
      this._painted.set(view, this._serial);
      this._windows = null;
    }, this);
    global.backend.get_monitor_manager().connectObject('monitors-changed', () => this._painted.clear(), this);
    globalThis.macos27Still = (capture, view, context) => this._still(capture, view, context);
  }

  disable() {
    delete globalThis.macos27Still;
    if (this._timer) GLib.source_remove(this._timer);
    for (const object of [global.window_manager, global.window_group, global.stage, global.backend.get_monitor_manager(), ...this._drawn.keys()]) object.disconnectObject(this);
    this._timer = this._drawn = this._painted = this._waiting = this._due = this._windows = null;
  }

  _watch(actor) {
    if (!actor.meta_window || this._drawn.has(actor)) return;
    this._drawn.set(actor, 0);
    actor.connectObject('damaged', () => this._drawn.set(actor, ++this._serial), 'destroy', () => this._drawn?.delete(actor), this);
  }

  // Is all that is painted now over this glass the work of windows that are not behind it?
  _still(capture, view, context) {
    const surface = capture.get_actor(), content = capture.output?.get_parent(), target = capture.targets.get(view);
    if (!content) return false;
    content._bms_live_input = true;
    if (this._due.delete(capture) || !target?.valid || !target.geometry || !capture.actorGeometry) return false;
    let owner = surface;
    for (let parent = owner.get_parent(); parent !== global.window_group; parent = owner.get_parent()) {
      if (!parent) return false; // the bar, the dock and the menus have every window behind
      owner = parent;
    }
    const corners = surface.get_abs_allocation_vertices();
    if (!corners.every(({x, y}, i) => x === capture.actorGeometry[i * 3] && y === capture.actorGeometry[i * 3 + 1])) return false;
    const [{x: left, y: top}, , , {x: right, y: bottom}] = corners;

    this._windows ??= global.get_window_actors().map(actor => { // from the lowest to the highest
      const {x, y, width, height} = actor.meta_window.get_buffer_rect();
      return {actor, x, y, right: x + width, bottom: y + height, drew: this._drawn.get(actor) > this._since};
    });
    const own = this._windows.findIndex(({actor}) => actor === owner); // -1: a widget, under all of them
    if (this._windows.some((w, i) => i < own && w.drew && w.x < right && w.right > left && w.y < bottom && w.bottom > top)) return false;
    const above = this._windows.filter((w, i) => i >= own && w.drew), region = context.get_redraw_clip();
    if (!above.length || !region) return false;
    const iterator = new Mtk.RegionIterator();
    for (iterator.init(region); !iterator.at_end(); iterator.next()) {
      const {x, y, width, height} = iterator.rectangle;
      if (x >= right || x + width <= left || y >= bottom || y + height <= top) continue;
      if (!above.some(w => x >= w.x && y >= w.y && x + width <= w.right && y + height <= w.bottom)) return false;
    }

    content._bms_live_input = false;
    capture.target = target;
    this._waiting.add(capture);
    this._timer ??= GLib.timeout_add(GLib.PRIORITY_DEFAULT_IDLE, AGAIN, () => {
      this._timer = null;
      [this._due, this._waiting] = [this._waiting, new Set()];
      this._due.forEach(waiting => waiting.get_actor()?.queue_redraw());
      return GLib.SOURCE_REMOVE;
    });
    return true;
  }
}
