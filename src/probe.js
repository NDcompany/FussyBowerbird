// Runs inside the cover page. Reads where every run of text sits and what is drawn over and under it.
(async () => {
const W = innerWidth, H = innerHeight, out = [], fonts = new Set();
const say = (level, rule, text, why) => out.push({level, rule, text: (text || '').trim().replace(/\s+/g, ' ').slice(0, 60), why});
await document.fonts.ready;
const loaded = new Set([...document.fonts].filter(f => f.status === 'loaded').map(f => f.family.replace(/["']/g, '')));
const generic = /^(serif|sans-serif|monospace|cursive|fantasy|system-ui|ui-.*|math|emoji)$/;
const ctx = document.createElement('canvas').getContext('2d');
const rgb = c => { const m = /rgba?\(([\d.]+)[, ]+([\d.]+)[, ]+([\d.]+)(?:[, /]+([\d.]+%?))?\)/.exec(c); if (m) return [+m[1], +m[2], +m[3], m[4] === undefined ? 1 : parseFloat(m[4])];
  ctx.clearRect(0, 0, 1, 1); ctx.fillStyle = '#000'; ctx.fillStyle = c; ctx.fillRect(0, 0, 1, 1); const d = ctx.getImageData(0, 0, 1, 1).data; return [d[0], d[1], d[2], d[3] / 255]; };
const lum = c => { const f = v => (v /= 255) <= .03928 ? v / 12.92 : ((v + .055) / 1.055) ** 2.4; return .2126 * f(c[0]) + .7152 * f(c[1]) + .0722 * f(c[2]); };
const ratio = (a, b) => { const x = lum(a), y = lum(b); return (Math.max(x, y) + .05) / (Math.min(x, y) + .05); };
const far = (a, b) => Math.abs(a[0]-b[0]) + Math.abs(a[1]-b[1]) + Math.abs(a[2]-b[2]) > 60;

// every run of text: its ink box as a quad in screen pixels, and sample points along it
const runs = [];
let words = 0; // per text node: a wrapped node has one quad per line but its words once
const ink = (cs, s) => { ctx.font = `${cs.fontStyle} ${cs.fontWeight} ${cs.fontSize} ${cs.fontFamily}`; return ctx.measureText(s); };
const walk = document.createTreeWalker(document.body, NodeFilter.SHOW_TEXT);
for (let n; n = walk.nextNode();) {
  const s = n.textContent, el = n.parentElement;
  if (!s.trim() || !el || /^(SCRIPT|STYLE|TITLE|DESC)$/i.test(el.tagName) || el.closest('defs,[data-ignore]')) continue;
  const cs = getComputedStyle(el);
  if (cs.visibility === 'hidden' || cs.display === 'none' || +cs.opacity === 0) continue;
  const m = ink(cs, s.trim());
  const fam = cs.fontFamily.split(',')[0].trim().replace(/["']/g, '');
  if (!generic.test(fam)) { fonts.add(fam); if (!loaded.has(fam)) say('FAIL', 'font', s, `"${fam}" did not load, so a fallback face was drawn`); }
  const svg = el.ownerSVGElement && el.getStartPositionOfChar;
  let quads = [], scale = 1;
  if (svg) {
    const M = el.getScreenCTM(), p = (x, y) => { const q = new DOMPoint(x, y).matrixTransform(M); return [q.x, q.y]; };
    let bb, y0; try { bb = el.getBBox(); y0 = el.getStartPositionOfChar(0).y; } catch (e) { continue; }
    if (!bb.width) continue;
    scale = Math.hypot(M.a, M.b);
    const t = y0 - m.actualBoundingBoxAscent, b = y0 + m.actualBoundingBoxDescent;
    quads = [[p(bb.x, t), p(bb.x + bb.width, t), p(bb.x + bb.width, b), p(bb.x, b)]];
  } else {
    const r = document.createRange(); r.selectNodeContents(n);
    for (const c of r.getClientRects()) {
      if (c.width < 2) continue;
      const cap = (c.height - m.actualBoundingBoxAscent - m.actualBoundingBoxDescent) / 2, k = Math.max(0, Math.min(cap, c.height * .3));
      quads.push([[c.left, c.top + k], [c.right, c.top + k], [c.right, c.bottom - k], [c.left, c.bottom - k]]);
    }
  }
  if (quads.length) words += s.split(/\s+/).filter(w => /[\p{L}\p{N}]/u.test(w)).length;
  for (const q of quads) runs.push({s, el, q, cs, px: parseFloat(cs.fontSize) * scale});
}
const at = (q, u, v) => [0, 1].map(i => (q[0][i] * (1-u) + q[1][i] * u) * (1-v) + (q[3][i] * (1-u) + q[2][i] * u) * v);

for (const r of runs) {
  const xs = r.q.map(p => p[0]), ys = r.q.map(p => p[1]), bleed = r.el.closest('[data-bleed]');
  const l = Math.min(...xs), R = Math.max(...xs), t = Math.min(...ys), b = Math.max(...ys);
  if (!bleed) {
    if (l < -1 || t < -1 || R > W + 1 || b > H + 1) say('FAIL', 'cut', r.s, `runs off the picture by ${Math.ceil(Math.max(-l, -t, R - W, b - H))}px`);
    else if (Math.min(l, t, W - R, H - b) < W * .015) say('WARN', 'edge', r.s, `only ${Math.round(Math.min(l, t, W - R, H - b))}px from the edge`);
  }
  if (r.px < W * .0167) say('WARN', 'small', r.s, `${Math.round(r.px)}px type will be unreadable on a card`);
  const box = r.el.closest('[data-in]');
  if (box) {
    const h = document.getElementById(box.dataset.in);
    if (!h) say('FAIL', 'holder', r.s, `data-in="${box.dataset.in}" matches no element`);
    else { const c = h.getBoundingClientRect(), o = Math.max(c.left - l, c.top - t, R - c.right, b - c.bottom); if (o > 0) say('FAIL', 'spill', r.s, `spills ${Math.ceil(o)}px out of #${box.dataset.in}`); }
  }
  // what is on top of the words, and what is under them
  const N = 17, under = []; let hid = 0, seen = 0, low = 99;
  // a pattern counts as the colour of the shape that fills its tile; dots and lines on nothing stay see-through, and so do gradients
  const tile = s => { const p = document.getElementById((/#([^"')]+)/.exec(s) || [])[1]); if (!p || p.tagName !== 'pattern' || p.getAttribute('patternUnits') !== 'userSpaceOnUse') return null;
    const all = p.width.baseVal.value * p.height.baseVal.value; for (const e of p.querySelectorAll('rect,path,polygon')) { const b = e.getBBox(); if (b.width * b.height >= all * .9) { const k = paint(e); if (k) return k; } } return null; };
  const paint = e => { const c = getComputedStyle(e), s = e.ownerSVGElement ? c.fill : c.backgroundColor; if (!s || s === 'none') return null; if (/url\(/.test(s)) return tile(s); const k = rgb(s); return k[3] * (e.ownerSVGElement ? +c.fillOpacity : 1) * +c.opacity < .6 ? null : k; };
  const me = rgb(r.el.ownerSVGElement ? r.cs.fill : r.cs.color);
  for (let i = 0; i < N; i++) {
    const [x, y] = at(r.q, (i + .5) / N, .5); if (x < 0 || y < 0 || x >= W || y >= H) continue;
    const st = document.elementsFromPoint(x, y), k = st.findIndex(e => e === r.el || r.el.contains(e) || e.contains(r.el) && e.tagName === 'text'); seen++;
    if (k < 0) continue;
    if (st.slice(0, k).some(e => e.tagName !== 'text' && e.tagName !== 'tspan' && e.tagName !== 'svg' && paint(e))) { hid++; continue; }
    let bg = null; for (const e of st.slice(k + 1)) { if (e.tagName === 'text' || e.tagName === 'tspan') continue; bg = paint(e); if (bg) break; }
    bg = bg || rgb(getComputedStyle(document.documentElement).backgroundColor); if (bg[3] < .6) bg = [255, 255, 255, 1];
    under.push(bg); low = Math.min(low, ratio(me, bg));
  }
  if (!r.el.closest('[data-covered]') && seen && hid / seen > .1) say('FAIL', 'covered', r.s, `something drawn later hides about ${Math.round(hid / seen * 100)}% of it`);
  if (under.length > 4 && r.s.trim().length > 2 && !r.el.closest('[data-crosses]')) {
    const key = c => c.slice(0, 3).join(), n = {}; under.forEach(c => n[key(c)] = (n[key(c)] || 0) + 1);
    const main = Object.entries(n).sort((a, b) => b[1] - a[1])[0][0].split(',').map(Number), off = c => far(c, main);
    let e = 0; while (e < under.length && off(under[under.length - 1 - e])) e++; let s = 0; while (s < under.length && off(under[s])) s++;
    if (Math.max(e, s) && Math.max(e, s) < under.length * .5) say('WARN', 'crosses', r.s, `the ${e >= s ? 'end' : 'start'} of it runs onto another colour; did it outgrow its box?`);
  }
  if (me[3] > .5 && low < 2.5) say('WARN', 'contrast', r.s, `contrast falls to ${low.toFixed(1)} to 1`);
}

// words on words: separating-axis test on the ink quads
const gap = (a, b) => { let best = 1e9; for (const q of [a, b]) for (let i = 0; i < 2; i++) { const dx = q[i+1][0] - q[i][0], dy = q[i+1][1] - q[i][1], L = Math.hypot(dx, dy) || 1, ax = [-dy / L, dx / L];
  const pr = k => k.map(p => p[0] * ax[0] + p[1] * ax[1]), A = pr(a), B = pr(b); best = Math.min(best, Math.min(Math.max(...A), Math.max(...B)) - Math.max(Math.min(...A), Math.min(...B))); if (best <= 0) return 0; } return best; };
for (let i = 0; i < runs.length; i++) for (let j = i + 1; j < runs.length; j++) {
  const a = runs[i], b = runs[j];
  if (a.el === b.el || a.s.trim() === b.s.trim() || Math.max(a.s.trim().length, b.s.trim().length) < 2 || a.el.closest('[data-covered]') || b.el.closest('[data-covered]')) continue;
  const g = gap(a.q, b.q); if (g > Math.min(a.px, b.px) * .12) say('FAIL', 'overlap', a.s, `touches "${b.s.trim().slice(0, 40)}" by ${Math.round(g)}px`);
}
if (!runs.length) say('WARN', 'empty', '', 'no live text found; nothing to check');
return JSON.stringify({out, fonts: [...fonts], words});
})()
