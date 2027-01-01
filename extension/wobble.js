// The jelly of Compiz while a window is dragged, with Rounded Window Corners, which cuts the corners and draws the shadow of the windows
// that do not do it themselves: Chrome and most of the others that GNOME does not make. The cut came after the bend, so it trimmed the
// bent window to its straight shape, and the shadow did not bend at all. Here the cut comes first, and the shadow bends with its window.
import Clutter from 'gi://Clutter';
import GObject from 'gi://GObject';
import Meta from 'gi://Meta';

const WOBBLE = 'wobbly-compiz-effect', NAME = 'macos27-wobble';

const Follow = GObject.registerClass({GTypeName: 'Macos27Follow'}, class extends Clutter.DeformEffect {
  follow(window, wobble) {
    this._window = window;
    this._wobble = wobble;
    this.set_n_tiles(12, 12);
  }

  vfunc_modify_paint_volume() {
    return false;
  }

  // The same surface that bends the window (wobbly.js), a little beyond its edges.
  vfunc_deform_vertex(width, height, v) {
    const {wobblyModel: model, width: across, height: down, deltaX, deltaY} = this._wobble, shadow = this.get_actor();
    if (!model || !shadow) return;
    const left = shadow.x - this._window.x, top = shadow.y - this._window.y;
    const weights = t => [(1 - t) ** 3, 3 * t * (1 - t) ** 2, 3 * t * t * (1 - t), t ** 3];
    const columns = weights((left + v.tx * shadow.width) / across), rows = weights((top + v.ty * shadow.height) / down);
    let x = 0, y = 0;
    for (let i = 0; i < 16; i++) {
      const weight = columns[i % 4] * rows[i >> 2];
      x += weight * model.objects[i].x;
      y += weight * model.objects[i].y;
    }
    v.x = (x + deltaX - left) * width / shadow.width;
    v.y = (y + deltaY - top) * height / shadow.height;
  }
});

// Clutter puts the first effect around the next ones: the ones before the bend go behind it, to be inside.
function outermost(actor, bend) {
  const effects = actor.get_effects();
  for (const effect of effects.slice(0, effects.indexOf(bend))) {
    const {name} = effect;
    actor.remove_effect(effect);
    actor.add_effect_with_name(name, effect);
  }
}

export class Wobble {
  enable() {
    this._bent = new Map();
    global.display.connectObject('grab-op-begin', (_, window) => this._look(window?.get_compositor_private()), this);
    global.window_manager.connectObject('size-change', (_, actor) => this._look(actor), 'size-changed', (_, actor) => this._look(actor),
      'destroy', (_, actor) => this._release(actor), this);
  }

  disable() {
    global.display.disconnectObject(this);
    global.window_manager.disconnectObject(this);
    [...this._bent.keys()].forEach(actor => this._release(actor));
    this._bent = null;
  }

  // After the other extensions have answered to the same signal, whatever their order.
  _look(actor) {
    if (!actor) return;
    global.compositor.get_laters().add(Meta.LaterType.BEFORE_REDRAW, () => {
      const wobble = this._bent && actor.get_effect(WOBBLE), shadow = actor.rwcCustomData?.shadow;
      if (wobble) outermost(actor, wobble);
      if (!wobble?.wobblyModel || !wobble.timerId || !shadow || this._bent.get(actor)?.wobble === wobble) return false;
      this._release(actor);
      const effect = new Follow(), timer = wobble.timerId;
      effect.follow(actor, wobble);
      shadow.add_effect_with_name(NAME, effect);
      outermost(shadow, effect);
      const signals = [timer.connect('new-frame', () => effect.invalidate()), timer.connect('stopped', () => this._release(actor))];
      this._bent.set(actor, {wobble, shadow, timer, signals});
      return false;
    });
  }

  _release(actor) {
    const bent = this._bent?.get(actor);
    if (!bent) return;
    this._bent.delete(actor);
    bent.signals.forEach(id => bent.timer.disconnect(id));
    if (actor.rwcCustomData?.shadow === bent.shadow) bent.shadow.remove_effect_by_name(NAME); // or it is gone, with its window
  }
}
