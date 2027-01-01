// The three buttons of macOS in the applications that draw their own title bar, with pictures of theirs that no theme can change: Telegram and
// the ones made from it. They are painted over the ones it has, which stay below and get the clicks. The shader first looks for the cross and
// the line of Telegram where they should be: if they are not there, because the bar is another one, the window is left as it is.
import GObject from 'gi://GObject';
import Meta from 'gi://Meta';
import {shader} from './shader.js';

const NAME = 'macos27-lights';
const APPS = /^(org\.telegram\.desktop|telegram-?desktop|telegram|com\.ayugram\.desktop|io\.github\.tdesktop_x64\.tdx|io\.github\.kukuruzka165\.materialgram)$/i;

const declarations = `
uniform vec2 size; // of the texture, in pixels
uniform vec3 origin; // of the window in it, and the pixels of a point
uniform float focused;
vec4 at(vec2 p) { return texture2D(cogl_sampler0, (origin.xy + p * origin.z) / size); }
float apart(vec2 p, vec2 q) { return distance(at(p).rgb, at(q).rgb); }
float line(float s) { // the one of minimizing, which the scale can leave a pixel away
  vec2 empty = vec2(54.0, 9.0) * s;
  return max(apart(vec2(54.0, 15.5) * s, empty), max(apart(vec2(54.0, 15.5) * s - vec2(0.0, 1.0), empty), apart(vec2(54.0, 15.5) * s + vec2(0.0, 1.0), empty)));
}
float disc(vec2 p, float r) { return clamp(r + 0.5 - length(p), 0.0, 1.0); }
float stroke(vec2 p, vec2 a, vec2 b) {
  vec2 d = b - a;
  return clamp(1.15 - length(p - a - d * clamp(dot(p - a, d) / dot(d, d), 0.0, 1.0)), 0.0, 1.0);
}`;

// Each button of Telegram is 36 by 24 points, times the scale chosen in its settings. The circles are 24 apart, as in the other windows,
// and each one is inside the button that gets its click.
const code = `
vec2 uv = cogl_tex_coord_in[0].xy;
vec4 c = texture2D(cogl_sampler0, uv);
vec2 p = (uv * size - origin.xy) / origin.z;
if (p.x >= 0.0 && p.y >= 0.0 && p.x < 216.0 && p.y < 48.0) {
  float k = 0.0;
  for (int i = 0; i < 5; i++) {
    float s = 1.0 + 0.25 * float(i);
    if (k == 0.0 && apart(vec2(18.0, 12.0) * s, vec2(8.0, 12.0) * s) > 0.08 && line(s) > 0.08
      && apart(vec2(112.0, 4.0) * s, vec2(112.0, 20.0) * s) < 0.02 && apart(vec2(112.0, 12.0) * s, vec2(130.0, 12.0) * s) < 0.02
      && apart(vec2(54.0, 9.0) * s, vec2(42.0, 15.5) * s) < 0.02) k = s;
  }
  vec2 q = p / max(k, 1.0);
  if (k > 0.0 && q.x < 108.0 && q.y < 24.0) {
    vec3 bar = at(vec2(112.0, 12.0) * k).rgb;
    float over = 0.0; // the button under the pointer has another colour
    for (int i = 0; i < 3; i++) over = max(over, step(0.015, distance(at(vec2(36.0 * float(i) + 7.0, 20.0) * k).rgb, bar)));
    vec3 paint = bar;
    for (int i = 0; i < 3; i++) {
      vec2 d = q - vec2(30.0 + 24.0 * float(i), 12.0);
      vec3 light = i == 0 ? vec3(0.996, 0.384, 0.329) : i == 1 ? vec3(0.992, 0.788, 0.176) : vec3(0.157, 0.827, 0.247);
      if (focused < 0.5 && over < 0.5) light = mix(bar, vec3(dot(bar, vec3(0.333)) > 0.5 ? 0.0 : 1.0), 0.18);
      paint = mix(paint, light, disc(d * k, 7.0 * k));
      float sign = i == 0 ? max(stroke(d, vec2(-2.4), vec2(2.4)), stroke(d, vec2(-2.4, 2.4), vec2(2.4, -2.4)))
        : i == 1 ? stroke(d, vec2(-3.0, 0.0), vec2(3.0, 0.0)) : max(stroke(d, vec2(-3.0, 0.0), vec2(3.0, 0.0)), stroke(d, vec2(0.0, -3.0), vec2(0.0, 3.0)));
      paint = mix(paint, light * 0.4, sign * over);
    }
    c = vec4(paint, 1.0) * c.a; // with the round corner that the window may have
  }
}
cogl_color_out = c * cogl_color_in.a;
`;
const Paint = GObject.registerClass({GTypeName: 'Macos27LightsPaint'}, class extends shader('Macos27Lights', declarations, code) {
  tell(name, values) { // a uniform that is the same must not ask for another frame
    this._told ??= {};
    if (`${values}` === this._told[name]) return;
    this._told[name] = `${values}`;
    this.put(name, values);
  }

  vfunc_paint_target(...args) {
    const actor = this.get_actor(), window = actor?.meta_window, [known, width, height] = this.get_target_size();
    if (known && window) {
      // Clutter leaves some pixels around, one more before than after.
      const scale = actor.get_resource_scale(), frame = window.get_frame_rect(), whole = window.get_buffer_rect();
      const edge = (all, part) => Math.max(0, Math.ceil((all - part * scale) / 2));
      this.tell('size', [width, height]);
      this.tell('origin', [edge(width, actor.width) + (frame.x - whole.x) * scale, edge(height, actor.height) + (frame.y - whole.y) * scale, scale]);
      this.tell('focused', [window.has_focus() ? 1 : 0]);
    }
    super.vfunc_paint_target(...args);
  }
});

export class Lights {
  enable() {
    this._windows = new Set();
    global.display.connectObject('window-created', (_, window) => this._watch(window), 'notify::focus-window', () => this._windows.forEach(window => this._put(window)), this);
    global.get_window_actors().forEach(actor => this._watch(actor.meta_window));
  }

  disable() {
    global.display.disconnectObject(this);
    for (const window of this._windows) {
      window.disconnectObject(this);
      window.get_compositor_private()?.remove_effect_by_name(NAME);
    }
    this._windows = null;
  }

  _watch(window) {
    if (this._windows.has(window) || window.get_window_type() !== Meta.WindowType.NORMAL) return;
    this._windows.add(window);
    const put = () => this._put(window);
    // The class can come after the window.
    window.connectObject('notify::wm-class', put, 'size-changed', put, 'shown', put, 'unmanaging', () => {
      window.disconnectObject(this);
      this._windows.delete(window);
    }, this);
    put();
  }

  _put(window) {
    const actor = window.get_compositor_private();
    if (!actor || !APPS.test(window.get_wm_class() ?? '')) return;
    if (!actor.get_effect(NAME)) actor.add_effect_with_name(NAME, new Paint());
    else actor.get_effect(NAME).queue_repaint();
  }
}
