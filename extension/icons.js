// The icons of the applications as in macOS: default, dark, clear and tinted. The files stay as they are: each icon is painted through a shader,
// in the dock, the applications, the search and the switcher. With the default look there is no shader at all.
import Gio from 'gi://Gio';
import Shell from 'gi://Shell';
import St from 'gi://St';
import {BaseIcon} from 'resource:///org/gnome/shell/ui/iconGrid.js';
import {InjectionManager} from 'resource:///org/gnome/shell/extensions/extension.js';
import * as Main from 'resource:///org/gnome/shell/ui/main.js';
import {shader} from './shader.js';

const NAME = 'macos27-icon';
const LOOKS = ['default', 'dark', 'clear', 'tinted'];
// The accents of GNOME, with the values of macOS.
const COLOURS = {
  blue: [0, 0.48, 1], teal: [0.19, 0.69, 0.78], green: [0.2, 0.78, 0.35], yellow: [1, 0.8, 0], orange: [1, 0.58, 0],
  red: [1, 0.23, 0.19], pink: [1, 0.18, 0.33], purple: [0.69, 0.32, 0.87], slate: [0.45, 0.5, 0.58],
};

const declarations = `
uniform float look;
uniform float night;
uniform vec3 colour;
vec4 plain(vec4 c) { return vec4(c.rgb / max(c.a, 0.001), c.a); }
float luma(vec3 c) { return dot(c, vec3(0.3, 0.59, 0.11)); }`;

// An icon is a tile and a drawing over it. The colour of the tile is the one that repeats near its edge; what differs from it is the drawing.
const code = `
vec2 uv = cogl_tex_coord_in[0].xy;
vec4 c = plain(texture2D(cogl_sampler0, uv));
vec3 ring[12];
for (int i = 0; i < 12; i++) {
  float a = float(i) * 0.5236;
  ring[i] = plain(texture2D(cogl_sampler0, vec2(0.5) + 0.37 * vec2(cos(a), sin(a)))).rgb;
}
vec3 tile = ring[0];
float most = 0.0; // how much of the edge shares one colour
for (int i = 0; i < 12; i++) {
  float same = 0.0;
  vec3 sum = vec3(0.0);
  for (int k = 0; k < 12; k++) {
    float near = 1.0 - step(0.3, distance(ring[i], ring[k]));
    same += near;
    sum += ring[k] * near;
  }
  if (same > most) { most = same; tile = sum / same; }
}
float full = 1.0, hole = 0.0; // if it is a tile at all, and how much of its middle is dark
for (int i = 0; i < 4; i++) full = min(full, texture2D(cogl_sampler0, vec2(i < 2 ? 0.21 : 0.79, i == 0 || i == 2 ? 0.21 : 0.79)).a);
for (int i = 0; i < 9; i++) {
  vec3 s = texture2D(cogl_sampler0, vec2(0.35 + 0.15 * mod(float(i), 3.0), 0.35 + 0.15 * floor(float(i) / 3.0))).rgb;
  hole += (1.0 - smoothstep(0.35, 0.5, luma(s))) / 9.0;
}
float drawing = smoothstep(0.10, 0.42, distance(c.rgb, tile));
float bright = luma(tile), light = luma(c.rgb);
float vivid = max(tile.r, max(tile.g, tile.b)) - min(tile.r, min(tile.g, tile.b));
float own = max(c.r, max(c.g, c.b)) - min(c.r, min(c.g, c.b));
float fall = 1.0 - uv.y;
float up = plain(texture2D(cogl_sampler0, uv - vec2(0.0, 0.022))).a, down = plain(texture2D(cogl_sampler0, uv + vec2(0.0, 0.022))).a;
float rim = clamp(c.a - up, 0.0, 1.0) * 0.55 + clamp(c.a - down, 0.0, 1.0) * 0.25;
vec3 dark = mix(vec3(0.075, 0.075, 0.085), vec3(0.19, 0.19, 0.205), fall);
vec3 paint;
float cover = 1.0;
if (look < 1.5) { // dark: the drawing takes the colour that the tile had
  vec3 lifted = tile * min(1.25, 0.95 / max(max(tile.r, max(tile.g, tile.b)), 0.01));
  vec3 grey = vec3(light > bright ? 0.5 + 0.45 * light : 1.0 - 0.9 * light); // on a grey tile the drawing ends up light, whichever it was
  vec3 ink = vivid > 0.22 ? mix(lifted * (0.3 + 0.7 * light), c.rgb, smoothstep(0.15, 0.4, own)) : mix(grey, c.rgb, smoothstep(0.1, 0.35, own));
  // Folders, the trash and the disks are not tiles, and a picture has no colour of its own: they stay, a little dimmer, as in macOS.
  bool whole = full < 0.9 || most < 4.5 || (vivid < 0.22 && hole > 0.7);
  paint = bright < 0.25 && full >= 0.9 ? c.rgb : whole ? c.rgb * 0.88 : mix(dark, ink, drawing);
  if (full < 0.9) rim = 0.0;
} else if (look < 2.5) { // clear: a tile of glass, the drawing in white
  paint = vec3(1.0);
  cover = mix(night > 0.5 ? 0.17 : 0.3, 0.72 + 0.25 * abs(light - bright), drawing);
} else { // tinted
  vec3 from = night > 0.5 ? mix(dark, colour, 0.12) : mix(vec3(1.0), colour, 0.2 + 0.14 * uv.y);
  vec3 to = night > 0.5 ? mix(colour, vec3(1.0), 0.12 + 0.35 * abs(light - bright)) : colour * (0.92 - 0.3 * abs(light - bright));
  paint = mix(from, to, drawing);
}
paint = min(paint + rim * (look < 2.5 && look > 1.5 ? 0.0 : 0.5), 1.0);
cover = min(cover + (look < 2.5 && look > 1.5 ? rim * 0.6 : 0.0), 1.0);
float shadow = (1.0 - smoothstep(0.4, 0.75, c.a)) * (1.0 - smoothstep(0.1, 0.3, light)); // the one some icons carry stays a shadow
paint = mix(paint, c.rgb, shadow);
cover = mix(cover, 1.0, shadow);
float alpha = c.a * cover * cogl_color_in.a;
cogl_color_out = vec4(paint * alpha, alpha);
`;
const Look = shader('Macos27IconLook', declarations, code);

const isApps = icon => icon instanceof St.Icon && /^view-app-grid/.test(icon.icon_name ?? ''); // Applications, in the dock

export class Icons {
  constructor(settings) {
    this._settings = settings;
  }

  enable() {
    this._interface = new Gio.Settings({schema_id: 'org.gnome.desktop.interface'});
    this._settings.connectObject('changed::icon-style', () => this._change(), 'changed::icon-tint', () => this._change(), this);
    this._interface.connectObject('changed::color-scheme', () => this._change(), 'changed::accent-color', () => this._change(), this);
    this._docks = new Set();
    Main.uiGroup.connectObject('child-added', (_, actor) => this._dock(actor), this);
    this._change();
  }

  disable() {
    this._settings.disconnectObject(this);
    this._interface.disconnectObject(this);
    Main.uiGroup.disconnectObject(this);
    this._look = 0;
    this._refresh();
    this._interface.run_dispose();
    this._interface = this._docks = null;
  }

  // The uniforms of the moment, or nothing.
  _values() {
    const night = this._interface.get_string('color-scheme') === 'prefer-dark';
    let name = this._settings.get_string('icon-tint');
    if (name === 'accent') name = this._interface.settings_schema.has_key('accent-color') ? this._interface.get_string('accent-color') : 'blue';
    return {look: [this._look], night: [night ? 1 : 0], colour: COLOURS[name] ?? COLOURS.blue};
  }

  _change() {
    this._look = LOOKS.indexOf(this._settings.get_string('icon-style'));
    this._refresh();
  }

  _refresh() {
    this._injections?.clear();
    this._injections = null;
    if (this._look > 0) { // from now on, each new icon
      const icons = this;
      this._injections = new InjectionManager();
      this._injections.overrideMethod(Shell.App.prototype, 'create_icon_texture', original => function (size) {
        return icons.dress(original.call(this, size));
      });
      this._injections.overrideMethod(BaseIcon.prototype, '_createIconTexture', original => function (size) {
        original.call(this, size);
        if (isApps(this.icon)) icons.dress(this.icon);
      });
    }
    // And the ones that are there. Dash2Dock hides the ones of the dash, so none is made again.
    const walk = (actor, app = false) => {
      app ||= !!(actor.app ?? actor._delegate?.app) || actor.has_style_class_name?.('app-folder');
      if (actor instanceof St.Icon && (app && !actor.has_style_class_name('app-grid-running-dot') || isApps(actor))) this.dress(actor);
      actor.get_children().forEach(child => walk(child, app));
    };
    walk(Main.uiGroup);
    Main.uiGroup.get_children().forEach(actor => this._dock(actor));
  }

  // Dash2Dock paints its own copies, and the calendar and the clock.
  _dock(actor) {
    const area = actor.renderArea;
    if (!(area instanceof St.Widget)) return;
    if (!this._docks.has(area)) {
      this._docks.add(area);
      area.connectObject('child-added', (_, icon) => this._own(icon), 'destroy', () => this._docks?.delete(area), this);
    }
    area.get_children().forEach(icon => this._own(icon));
    if (!this._look) {
      area.disconnectObject(this);
      this._docks.delete(area);
    }
  }

  _own(icon) {
    if (!/Overlay/.test(icon.constructor.name)) this.dress(icon._canvas ?? icon); // the dots and the badges keep their colours
  }

  dress(actor) {
    if (!actor) return actor;
    if (!this._look) return this.undress(actor);
    let effect = actor.get_effect(NAME);
    if (!effect) {
      effect = new Look();
      actor.add_effect_with_name(NAME, effect);
    }
    for (const [name, value] of Object.entries(this._values())) effect.put(name, value);
    effect.queue_repaint();
    return actor;
  }

  undress(actor) {
    if (actor.get_effect(NAME)) actor.remove_effect_by_name(NAME);
    return actor;
  }
}
