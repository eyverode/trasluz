// How a mark looks. The screen and compose.js share it, so that the saved image is what was drawn.
import Cairo from 'cairo';

export const tools = {
  pen: {width: 4, alpha: 1},
  highlighter: {width: 20, alpha: 0.4},
  lasso: {width: 2, alpha: 1},
  // From one corner or end to the other: two points.
  line: {width: 4, alpha: 1, shape: true},
  arrow: {width: 4, alpha: 1, shape: true},
  square: {width: 4, alpha: 1, shape: true},
  ellipse: {width: 4, alpha: 1, shape: true},
};

// The line that a mark follows, also for the eraser and for how much room it takes.
export function outline({tool, points}) {
  if (!tools[tool].shape) return points;
  const [[x, y], [toX, toY] = points[0]] = points;
  if (tool === 'line') return [[x, y], [toX, toY]];
  if (tool === 'square') return [[x, y], [toX, y], [toX, toY], [x, toY], [x, y]];
  if (tool === 'ellipse') return Array.from({length: 97}, (_, i) => [Math.cos(i * Math.PI / 48), Math.sin(i * Math.PI / 48)])
    .map(([a, b]) => [(x + toX + a * (toX - x)) / 2, (y + toY + b * (toY - y)) / 2]);
  const angle = Math.atan2(toY - y, toX - x), length = Math.min(22, Math.hypot(toX - x, toY - y) / 2);
  const barb = turn => [toX - length * Math.cos(angle + turn), toY - length * Math.sin(angle + turn)];
  return [[x, y], [toX, toY], barb(0.5), [toX, toY], barb(-0.5)];
}

export function trace(cr, points) {
  const [first, ...rest] = points;
  let [x, y] = first;
  cr.moveTo(x, y);
  for (const [i, [nextX, nextY]] of rest.entries()) { // curves through the middle of each pair, so that no corner shows
    const last = i === rest.length - 1;
    const endX = last ? nextX : (x + nextX) / 2, endY = last ? nextY : (y + nextY) / 2;
    cr.curveTo(x, y, x, y, endX, endY);
    [x, y] = [nextX, nextY];
  }
  if (!rest.length) cr.lineTo(x, y); // a dot
}

export function paint(cr, stroke) {
  const {width, alpha, shape} = tools[stroke.tool], {colour} = stroke;
  cr.setSourceRGBA(...[1, 3, 5].map(i => parseInt(colour.slice(i, i + 2), 16) / 255), alpha);
  cr.setLineWidth(width);
  cr.setLineCap(Cairo.LineCap.ROUND);
  cr.setLineJoin(Cairo.LineJoin.ROUND);
  if (shape) outline(stroke).forEach(([x, y], i) => i ? cr.lineTo(x, y) : cr.moveTo(x, y));
  else trace(cr, stroke.points);
  cr.stroke();
}
