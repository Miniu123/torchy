// Top bar indicator: one underline + highlight that springs to the hovered (or focused)
// tab and settles back on the current section when the pointer leaves the bar.

export function setupNavInk() {
  const nav = document.getElementById('topnav');
  if (!nav) return;
  const glow = document.createElement('span');
  glow.className = 'topnav-glow';
  glow.setAttribute('aria-hidden', 'true');
  const ink = document.createElement('span');
  ink.className = 'topnav-ink';
  ink.setAttribute('aria-hidden', 'true');
  nav.prepend(glow);
  nav.append(ink);

  let hovered = null;

  const place = (node, btn) => {
    node.style.width = `${btn.offsetWidth}px`;
    node.style.transform = `translateX(${btn.offsetLeft}px)`;
  };
  const current = () => nav.querySelector('.topnav-btn[aria-current="page"]');

  const show = (btn) => {
    hovered = btn;
    place(ink, btn);
    place(glow, btn);
    glow.classList.add('on');
    ink.classList.toggle('off-page', btn !== current());
  };
  const rest = () => {
    hovered = null;
    const c = current();
    glow.classList.remove('on');
    ink.classList.remove('off-page');
    ink.classList.toggle('none', !c);
    if (c) place(ink, c);
  };
  // Jump without animation (first layout, window resize).
  const snap = () => {
    nav.classList.add('ink-snap');
    if (hovered) show(hovered); else rest();
    requestAnimationFrame(() => requestAnimationFrame(() => nav.classList.remove('ink-snap')));
  };

  nav.addEventListener('pointerover', (e) => {
    const btn = e.target.closest('.topnav-btn');
    if (btn && btn !== hovered) show(btn);
  });
  nav.addEventListener('pointerleave', rest);
  nav.addEventListener('focusin', (e) => {
    const btn = e.target.closest('.topnav-btn');
    if (btn && btn.matches(':focus-visible')) show(btn);
  });
  nav.addEventListener('focusout', () => { if (!nav.matches(':hover')) rest(); });

  // Section changed (click, shortcut, link elsewhere): follow the new current tab.
  new MutationObserver(() => { if (!hovered) rest(); })
    .observe(nav, { attributes: true, subtree: true, attributeFilter: ['aria-current'] });
  new ResizeObserver(snap).observe(nav);
  snap();
}
