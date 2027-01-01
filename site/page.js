import { glass } from './glass.js';
const $ = s => document.querySelector(s), $$ = s => [...document.querySelectorAll(s)], clamp = (v, a, b) => Math.min(b, Math.max(a, v));
const calm = matchMedia('(prefers-reduced-motion: reduce)').matches, root = document.documentElement;
root.classList.add('js');

// Sound: a struck sheet of glass, made here. Nothing sounds before the first touch.
let out, mute = false;
try { mute = localStorage.getItem('trasluz-mute') === '1'; } catch { /* private window */ }
function ting(note = 0, loud = .05, long = .5) {
  if (mute) return;
  out ??= new AudioContext(); out.resume();
  for (const [partial, part, last] of [[1, 1, 1], [2.76, .34, .5], [5.4, .13, .25]]) {
    const o = out.createOscillator(), g = out.createGain(), t = out.currentTime;
    o.frequency.value = 523.25 * 2 ** (note / 12) * partial;
    g.gain.setValueAtTime(0, t); g.gain.linearRampToValueAtTime(loud * part, t + .004); g.gain.exponentialRampToValueAtTime(.0001, t + long * last);
    o.connect(g).connect(out.destination); o.start(t); o.stop(t + long * last);
  }
}
const quiet = $('.mute');
quiet.setAttribute('aria-pressed', mute);
quiet.addEventListener('click', () => { mute = !mute; quiet.setAttribute('aria-pressed', mute); try { localStorage.setItem('trasluz-mute', mute ? '1' : '0'); } catch { /* private window */ } ting(7); });
document.addEventListener('click', e => { const b = e.target.closest('a, button'); if (b && !b.matches('.mute, .dock button, .cmd button')) ting(0, .035, .3); });

// The sheet of glass. It follows the hand with some weight, and the lit copy of the scene is cut to its shape.
const SCALE = [0, 2, 4, 7, 9, 12, 14];
function sheet(stage, { from, rest, notes }) {
  const pane = stage.querySelector('.pane'), lit = stage.querySelector('.lit');
  let x = 0, y = 0, tx = 0, ty = 0, u = rest, frame = 0, hand = false, note = -1, W, H, w, h, whole = 0, goal = 0;
  const draw = () => {
    stage.style.setProperty('--x', x.toFixed(1) + 'px'); stage.style.setProperty('--y', y.toFixed(1) + 'px');
    const far = side => (side * (1 - whole)).toFixed(1) + 'px';
    for (const [k, v] of [['--t', y], ['--l', x], ['--rt', W - x - w], ['--b', H - y - h]]) lit.style.setProperty(k, far(v));
    lit.style.setProperty('--cut', `calc(var(--r) * ${(1 - whole).toFixed(3)})`);
  };
  const step = () => {
    const k = hand ? .3 : .11; x += (tx - x) * k; y += (ty - y) * k; whole += (goal - whole) * .12;
    frame = Math.abs(tx - x) + Math.abs(ty - y) > .2 || Math.abs(goal - whole) > .002 ? requestAnimationFrame(step) : 0;
    if (!frame) { x = tx; y = ty; whole = goal; }
    draw();
  };
  const go = () => {
    tx = clamp(tx, -w * .25, W - w * .75); ty = clamp(ty, -h * .12, H - h * .88);
    u = [tx / W, ty / H]; pane.setAttribute('aria-valuenow', Math.round((tx + w / 2) / W * 100));
    if (calm) { x = tx; y = ty; whole = goal; draw(); } else frame ||= requestAnimationFrame(step);
  };
  const sing = () => { if (!notes) return; const n = clamp(Math.floor((tx + w / 2) / W * 7), 0, 6); if (n !== note) { note = n; ting(SCALE[n], .045, .9); } };
  const size = () => { W = stage.clientWidth; H = stage.clientHeight; w = pane.offsetWidth; h = pane.offsetHeight; tx = x = u[0] * W; ty = y = u[1] * H; go(); draw(); };
  new ResizeObserver(size).observe(stage); size();
  let dx, dy;
  const hold = e => { stage.setPointerCapture(e.pointerId); dx = e.clientX - tx; dy = e.clientY - ty; hand = true; };
  stage.addEventListener('pointerdown', e => {
    if (e.button || goal || e.target.closest('.say')) return;
    if (e.target !== pane) { // a touch anywhere calls the glass; on a phone it must not stop the page from scrolling
      const r = stage.getBoundingClientRect(); tx = e.clientX - r.left - w / 2; ty = e.clientY - r.top - h / 2;
      if (e.pointerType !== 'mouse') { go(); sing(); return; }
    }
    hold(e); sing(); go();
  });
  stage.addEventListener('pointermove', e => { if (!hand) return; tx = e.clientX - dx; ty = e.clientY - dy; go(); sing(); });
  for (const k of ['pointerup', 'pointercancel']) stage.addEventListener(k, () => { hand = false; });
  pane.addEventListener('keydown', e => {
    const d = { ArrowLeft: [-1, 0], ArrowRight: [1, 0], ArrowUp: [0, -1], ArrowDown: [0, 1] }[e.key]; if (!d) return;
    e.preventDefault(); tx += d[0] * W * .05; ty += d[1] * H * .05; go(); sing();
  });
  glass(pane, { refract: 34, blur: 0 });
  return {
    arrive() { if (calm) return; x = from[0] * W; y = from[1] * H; tx = rest[0] * W; ty = rest[1] * H; draw(); go(); },
    open(on) { goal = +on; stage.classList.toggle('whole', on); go(); },
  };
}
const narrow = innerWidth <= 820;
const name = sheet($('.hero'), { from: [-.35, .2], rest: narrow ? [.42, .13] : [.5, .17], notes: true }), desk = sheet($('.desk'), { from: [-.4, .5], rest: narrow ? [.2, .18] : [.28, .43] });
document.fonts.ready.then(() => name.arrive());
const whole = $('.plain');
whole.addEventListener('click', () => { const on = whole.getAttribute('aria-pressed') !== 'true'; whole.setAttribute('aria-pressed', on); whole.textContent = on ? whole.dataset.part : whole.dataset.whole; desk.open(on); });
glass($('.bar'), { refract: 8, blur: 7 }); glass($('.dock'), { refract: 14, blur: 5 });

// What comes into view
const once = (els, fn, threshold = .4) => { const o = new IntersectionObserver(es => es.forEach(e => { if (e.isIntersecting) { fn(e.target); o.unobserve(e.target); } }), { threshold }); els.forEach(el => o.observe(el)); };
once($$('h2, .frost'), el => el.classList.add('clear'), .25);
once([$('.desk')], () => desk.arrive(), .6);
once([$('.gone')], el => el.classList.add('left'), .55);

// The dock: one real recording at a time, and the icons grow under the pointer
const dock = $('.dock'), apps = $$('.dock button'), shot = $('.shot'), says = $('.says');
const choose = b => { apps.forEach(a => a.setAttribute('aria-pressed', a === b)); shot.src = `${shot.dataset.base}${b.dataset.shot}${calm ? '-still' : ''}.webp`; shot.alt = 'Trasluz: ' + b.dataset.name; says.firstElementChild.textContent = b.dataset.name; says.lastElementChild.textContent = b.dataset.say; };
apps.forEach((b, i) => b.addEventListener('click', () => { choose(b); ting(SCALE[i]); }));
once([shot], () => choose(apps.find(a => a.ariaPressed === 'true')), .1);
const swell = at => {
  const s = apps.map(b => at === null ? 1 : 1 + .36 * Math.exp(-(((at - b.offsetLeft - b.offsetWidth / 2) / 74) ** 2))), extra = s.map((v, i) => (v - 1) * apps[i].offsetWidth), all = extra.reduce((a, v) => a + v, 0);
  let gone = 0; apps.forEach((b, i) => { b.style.setProperty('--s', s[i].toFixed(3)); b.style.setProperty('--go', (gone + extra[i] / 2 - all / 2).toFixed(1) + 'px'); gone += extra[i]; });
};
if (!calm && matchMedia('(hover: hover) and (pointer: fine)').matches) {
  dock.addEventListener('pointermove', e => { dock.classList.add('near'); swell(e.clientX - dock.getBoundingClientRect().left); });
  dock.addEventListener('pointerleave', () => { dock.classList.remove('near'); swell(null); });
}

// Your system
const systems = $$('fieldset input'), pick = () => { const v = systems.find(i => i.checked).value; $$('.fits').forEach(d => { d.hidden = d.dataset.for !== v; }); };
systems.forEach((i, n) => i.addEventListener('change', () => { pick(); ting(SCALE[n]); })); pick();

// Copy
$$('.cmd button').forEach(b => b.addEventListener('click', async () => {
  const code = b.parentElement.querySelector('code');
  try { await navigator.clipboard.writeText(code.textContent); } catch { getSelection().selectAllChildren(code); document.execCommand('copy'); }
  ting(4); setTimeout(ting, 90, 11); b.textContent = b.dataset.done; clearTimeout(b.t); b.t = setTimeout(() => { b.textContent = b.dataset.copy; }, 1800);
}));

// Menu and addresses: each section has its own, without reloading the page
const menu = $('.menu'), panel = $('.sheet'), open = on => { menu.setAttribute('aria-expanded', on); panel.classList.toggle('open', on); panel.inert = !on; };
menu.addEventListener('click', () => open(!panel.classList.contains('open')));
document.addEventListener('keydown', e => { if (e.key === 'Escape' && panel.classList.contains('open')) { open(false); menu.focus(); } });
document.addEventListener('pointerdown', e => { if (!e.target.closest('.sheet, .menu')) open(false); });
const show = (id, smooth) => document.getElementById(id)?.scrollIntoView({ behavior: smooth && !calm ? 'smooth' : 'instant', block: 'start' });
document.addEventListener('click', e => {
  const a = e.target.closest('a[data-go]'); if (!a || e.ctrlKey || e.metaKey || e.shiftKey) return;
  e.preventDefault(); open(false); if (a.pathname !== location.pathname) history.pushState(a.dataset.go, '', a.pathname); show(a.dataset.go, true);
});
const here = () => $$('[data-go]').find(a => a.pathname === location.pathname)?.dataset.go || 'top';
addEventListener('popstate', () => show(here()));
if (document.body.dataset.start) { history.scrollRestoration = 'manual'; document.fonts.ready.then(() => show(document.body.dataset.start)); }

// The bar: black over the light wallpaper, and the section where you are
const bar = $('.bar'), day = $('[data-day]'), places = ['look', 'film', 'changes', 'system', 'back', 'install'].map(id => document.getElementById(id));
const look = () => {
  const r = day.getBoundingClientRect(); bar.classList.toggle('day', r.top < 28 && r.bottom > 28);
  const now = places.findLast(p => p.getBoundingClientRect().top < innerHeight * .4)?.id;
  $$('.wide a').forEach(a => a.dataset.go === now ? a.setAttribute('aria-current', 'true') : a.removeAttribute('aria-current'));
};
let wait; addEventListener('scroll', () => { wait ||= requestAnimationFrame(() => { wait = 0; look(); }); }, { passive: true }); look();
