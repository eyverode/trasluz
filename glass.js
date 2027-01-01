// Liquid Glass: an SVG displacement map bends what is behind an element.
// Adapted from liquid-glass, MIT License, Copyright (c) 2026 tombanaszek1-sketch. Full notice in liquid-glass-LICENSE.txt
let host, count = 0;
export function glass(el, { refract = 14, blur = 5 } = {}) {
  // Only Chromium renders url() backdrop filters: the rest keep the blur of the stylesheet
  if (!navigator.userAgentData?.brands?.some(b => b.brand === 'Chromium') || matchMedia('(prefers-reduced-transparency: reduce)').matches) return;
  if (!host) {
    host = document.createElementNS('http://www.w3.org/2000/svg', 'svg');
    for (const [k, v] of [['width', 0], ['height', 0], ['aria-hidden', true], ['class', 'defs']]) host.setAttribute(k, v);
    document.body.append(host);
  }
  const id = 'glass-' + ++count;
  host.insertAdjacentHTML('beforeend', `<filter id="${id}" x="0" y="0" width="100%" height="100%" primitiveUnits="userSpaceOnUse" color-interpolation-filters="sRGB"><feImage preserveAspectRatio="none" result="map"/>${blur ? `<feGaussianBlur in="SourceGraphic" stdDeviation="${blur}" result="soft"/>` : ''}<feDisplacementMap in="${blur ? 'soft' : 'SourceGraphic'}" in2="map" scale="0" xChannelSelector="R" yChannelSelector="G"/><feGaussianBlur stdDeviation=".5"/></filter>`);
  const img = host.lastElementChild.firstElementChild;
  new ResizeObserver(() => {
    const w = el.offsetWidth, h = el.offsetHeight;
    if (!w || !h) return;
    const hw = w / 2, hh = h / 2, r = Math.max(Math.min(parseFloat(getComputedStyle(el).borderTopLeftRadius) || 0, hw, hh), Math.min(16, hh)), bezel = r * .95; // no wider than the corner: the rim has no creases
    const c = Object.assign(document.createElement('canvas'), { width: w, height: h }), g = c.getContext('2d'), data = g.createImageData(w, h);
    for (let y = 0; y < h; y++) for (let x = 0; x < w; x++) {
      const qx = x + .5 - hw, qy = y + .5 - hh;
      const ax = Math.max(Math.abs(qx) - (hw - r), 0) * Math.sign(qx), ay = Math.max(Math.abs(qy) - (hh - r), 0) * Math.sign(qy), len = Math.hypot(ax, ay) || 1;
      const k = 1 - Math.min(Math.max((r - len) / bezel, 0), 1), b = k * k * .45 + (1 - Math.sqrt(Math.max(1 - k * k, 0))) * .55;
      data.data.set([128 + ax / len * b * 127, 128 + ay / len * b * 127, 128, 255], (y * w + x) * 4);
    }
    g.putImageData(data, 0, 0);
    host.querySelector(`#${id} feDisplacementMap`).setAttribute('scale', -2 * Math.min(refract, r * .42));
    for (const [k, v] of [['href', c.toDataURL()], ['x', 0], ['y', 0], ['width', w], ['height', h]]) img.setAttribute(k, v);
    el.style.backdropFilter = `url(#${id})${blur ? ' saturate(1.5)' : ''}`;
  }).observe(el);
}
