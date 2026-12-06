// Smooth mouse-wheel scrolling for lists marked with data-smooth-scroll.
// A wheel notch moves the list towards a target and the motion eases out over
// a few frames instead of jumping. Touchpads (tiny pixel deltas, their own
// inertia), Ctrl+wheel zoom and "reduce motion" keep the native behaviour.

const reduceMotion = window.matchMedia('(prefers-reduced-motion: reduce)');
const LINE = 40; // px per wheel "line" (deltaMode 1)
const EASE = 0.2; // share of the remaining distance covered per frame
const anim = new WeakMap(); // element → { pos, target, raf }

function step(el, s) {
  const left = s.target - s.pos;
  if (Math.abs(left) < 0.5 || el.scrollTop !== Math.round(s.shown)) {
    // Done, or something else moved the list (scrollbar drag, keyboard): stop.
    if (Math.abs(left) < 0.5) el.scrollTop = s.target;
    s.raf = 0;
    return;
  }
  s.pos += left * EASE;
  el.scrollTop = s.pos;
  s.shown = el.scrollTop;
  s.raf = requestAnimationFrame(() => step(el, s));
}

function onWheel(e) {
  if (e.ctrlKey || reduceMotion.matches) return;
  const el = e.target.closest('[data-smooth-scroll]');
  if (!el) return;
  let dy = e.deltaY;
  if (e.deltaMode === 1) dy *= LINE;
  else if (e.deltaMode === 2) dy *= el.clientHeight;
  if (Math.abs(dy) < 4 || Math.abs(e.deltaX) > Math.abs(dy)) return; // touchpad / sideways
  const max = el.scrollHeight - el.clientHeight;
  if (max <= 0) return;

  let s = anim.get(el);
  if (!s) { s = { pos: 0, target: 0, shown: 0, raf: 0 }; anim.set(el, s); }
  if (!s.raf) { s.pos = el.scrollTop; s.target = el.scrollTop; s.shown = el.scrollTop; }
  const next = Math.min(max, Math.max(0, s.target + dy));
  // Already at the edge: let the wheel go to the page instead.
  if (next === s.target && (s.target <= 0 || s.target >= max)) return;
  e.preventDefault();
  s.target = next;
  if (!s.raf) s.raf = requestAnimationFrame(() => step(el, s));
}

export function setupSmoothScroll() {
  document.addEventListener('wheel', onWheel, { passive: false });
}
