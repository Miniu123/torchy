// One small icon set for the whole UI (16×16, filled with currentColor), so
// buttons look the same on every system instead of depending on emoji fonts.
// Usage: icon('play') in JS, or <i data-icon="play"></i> in HTML (replaced on load).

const PATHS = {
  play: 'M4 2l10 6-10 6z',
  stop: 'M4 4h8v8H4z',
  plus: 'M7 2h2v5h5v2H9v5H7V9H2V7h5z',
  chevron: 'M3 6h10l-5 5z',
  back: 'M7 2l1.4 1.4L4.8 7H15v2H4.8l3.6 3.6L7 14 1 8z',
  home: 'M8 1l7 6v8h-5v-5H6v5H1V7z',
  folder: 'M1 3h5l1.5 2H15v8.5H1z',
  mods: 'M2 5h3.2A1.8 1.8 0 1 1 8.8 5H12v3.2a1.8 1.8 0 1 1 0 3.6V15H2z',
  more: 'M2 6.5h3v3H2zM6.5 6.5h3v3h-3zM11 6.5h3v3h-3z',
  edit: 'M11 1.5l3.5 3.5-8.5 8.5H2.5V10z',
  copy: 'M5 1h9v10H5zM2 4h2v9h8v2H2z',
  trash: 'M5 1h6v2h4v2H1V3h4zM2.5 6h11l-1 9h-9z',
  save: 'M1 1h11l3 3v11H1zM4 2.5v3.5h7V2.5zM4 9v4.5h8V9z',
  star: 'M8 1l2.1 4.6 5 .5-3.8 3.4 1.1 4.9L8 12l-4.4 2.4 1.1-4.9L.9 6.1l5-.5z',
  clock: 'M8 1a7 7 0 1 0 0 14A7 7 0 0 0 8 1zm0 2a5 5 0 1 1 0 10A5 5 0 0 1 8 3zM7 4h2v4h3v2H7z',
  restore: 'M3 3v4h4L5.4 5.4A4 4 0 1 1 4 8H2a6 6 0 1 0 1.9-4.4z',
  refresh: 'M13 3v4H9l1.6-1.6A4 4 0 1 0 12 8h2a6 6 0 1 1-1.9-4.4z',
  open: 'M9 1h6v6l-2.2-2.2L8 9.6 6.4 8l4.8-4.8zM1 3h5v2H3v8h8v-3h2v5H1z',
  gear: 'M7 1h2l.4 2 1.4.6 1.7-1.2 1.4 1.4-1.2 1.7.6 1.4 2 .4v2l-2 .4-.6 1.4 1.2 1.7-1.4 1.4-1.7-1.2-1.4.6L9 15H7l-.4-2-1.4-.6-1.7 1.2-1.4-1.4 1.2-1.7L2.7 9.4 1 9V7l1.7-.4.6-1.4-1.2-1.7 1.4-1.4 1.7 1.2 1.4-.6zm1 4.5a2.5 2.5 0 1 0 0 5 2.5 2.5 0 0 0 0-5z',
  users: 'M5.5 2a2.5 2.5 0 1 1 0 5 2.5 2.5 0 0 1 0-5zM1 14c0-3 2-5 4.5-5S10 11 10 14zM11 3a2 2 0 1 1 0 4 2 2 0 0 1 0-4zm0 5c2.4 0 4 1.8 4 5h-4c0-2-.6-3.6-1.6-4.6.5-.3 1-.4 1.6-.4z',
  sparkle: 'M8 1l1.6 4.4L14 7l-4.4 1.6L8 13l-1.6-4.4L2 7l4.4-1.6zM13 11l.7 1.3 1.3.7-1.3.7L13 15l-.7-1.3-1.3-.7 1.3-.7z',
  grid: 'M1 1h6v6H1zM9 1h6v6H9zM1 9h6v6H1zM9 9h6v6H9z',
  check: 'M2 8l2-2 2.5 2.5L12 3l2 2-7.5 7.5z',
  'win-min': 'M3 7.25h10v1.5H3z',
  'win-max': 'M3 3h10v10H3zM4.5 4.5v7h7v-7z',
  'win-restore': 'M6 2h8v8h-4V8.5h2.5v-5h-5V6H6zM2 6h8v8H2zM3.5 7.5v5h5v-5z',
  'win-close': 'M3.5 2.4L8 6.9l4.5-4.5 1.1 1.1L9.1 8l4.5 4.5-1.1 1.1L8 9.1l-4.5 4.5-1.1-1.1L6.9 8 2.4 3.5z',
  close: 'M3 1.6l5 5 5-5L14.4 3l-5 5 5 5-1.4 1.4-5-5-5 5L1.6 13l5-5-5-5z',
  log: 'M1 2h14v12H1zM3.2 5.2L6 8l-2.8 2.8 1.1 1.1L8.2 8 4.3 4.1zM9 10h4v1.5H9z',
  search: 'M6.5 1a5.5 5.5 0 0 1 4.4 8.8l4 4-1.4 1.4-4-4A5.5 5.5 0 1 1 6.5 1zm0 2a3.5 3.5 0 1 0 0 7 3.5 3.5 0 0 0 0-7z',
  download: 'M7 1h2v7l2.5-2.5L13 7l-5 5-5-5 1.5-1.5L7 8zM2 13h12v2H2z',
  dot: 'M8 4a4 4 0 1 1 0 8 4 4 0 0 1 0-8z',
  flame: 'M8 1c.9 2.6 4.6 4.3 4.6 8.4A4.6 4.6 0 0 1 8 15a4.6 4.6 0 0 1-4.6-4.6C3.4 7.6 5 6.2 5.6 4.4c.7 1.4 1.3 2 1.9 2.3C7.7 4.9 7.5 2.9 8 1zm0 8.2c-.6 1-1.6 1.6-1.6 2.8a1.6 1.6 0 0 0 3.2 0c0-1.2-1-1.8-1.6-2.8z',
  image: 'M1 2h14v12H1zM2.5 3.5v7.4l3-3.4 3 3 2-2 3 3V3.5zM11 4.6a1.4 1.4 0 1 1 0 2.8 1.4 1.4 0 0 1 0-2.8z',
  palette: 'M8 1a7 7 0 0 0 0 14c1.2 0 1.6-.8 1.2-1.6-.5-1 .1-2 1.2-2H12a3 3 0 0 0 3-3C15 4.1 11.9 1 8 1zM4.5 6.5a1.2 1.2 0 1 1 0 2.4 1.2 1.2 0 0 1 0-2.4zm2-3a1.2 1.2 0 1 1 0 2.4 1.2 1.2 0 0 1 0-2.4zm3.5 0a1.2 1.2 0 1 1 0 2.4 1.2 1.2 0 0 1 0-2.4zm2 3a1.2 1.2 0 1 1 0 2.4 1.2 1.2 0 0 1 0-2.4z',
  sun: 'M7.2 0h1.6v2.4H7.2zM7.2 13.6h1.6V16H7.2zM0 7.2h2.4v1.6H0zM13.6 7.2H16v1.6h-2.4zM2.2 3.3l1.1-1.1L5 3.9 3.9 5zM11 12.1l1.1-1.1 1.7 1.7-1.1 1.1zM2.2 12.7L3.9 11 5 12.1l-1.7 1.7zM11 3.9l1.7-1.7 1.1 1.1L12.1 5zM8 4a4 4 0 1 1 0 8 4 4 0 0 1 0-8z',
  keyboard: 'M1 3.5h14v9H1zM2.5 5v6h11V5zM3.5 6h1.5v1.5H3.5zM6 6h1.5v1.5H6zM8.5 6H10v1.5H8.5zM11 6h1.5v1.5H11zM5 8.8h6v1.4H5z',
  globe: 'M8 1a7 7 0 1 0 0 14A7 7 0 0 0 8 1zm-1 2.1C5.6 4.5 5 6.2 5 7h2zm2 0V7h2c0-.8-.6-2.5-2-3.9zM3.1 7H4c.1-1.2.5-2.4 1.1-3.3A5 5 0 0 0 3.1 7zm7.8-3.3c.6.9 1 2.1 1.1 3.3h.9a5 5 0 0 0-2-3.3zM3.1 9a5 5 0 0 0 2 3.3c-.6-.9-1-2.1-1.1-3.3zM5 9c0 .8.6 2.5 2 3.9V9zm4 0v3.9c1.4-1.4 2-3.1 2-3.9zm3 0c-.1 1.2-.5 2.4-1.1 3.3a5 5 0 0 0 2-3.3z',
};

const NS = 'http://www.w3.org/2000/svg';

export function icon(name, cls = 'i') {
  const svg = document.createElementNS(NS, 'svg');
  svg.setAttribute('viewBox', '0 0 16 16');
  svg.setAttribute('class', cls);
  svg.setAttribute('aria-hidden', 'true');
  svg.setAttribute('focusable', 'false');
  const path = document.createElementNS(NS, 'path');
  path.setAttribute('d', PATHS[name] || PATHS.dot);
  path.setAttribute('fill-rule', 'evenodd');
  svg.append(path);
  return svg;
}

/** Replace a node's content with an icon followed by text. */
export function setIconText(node, name, text) {
  node.replaceChildren(...(name ? [icon(name)] : []), document.createTextNode(text));
}

/** Turn every <i data-icon="…"> below root into an inline SVG. */
export function hydrateIcons(root = document) {
  for (const i of root.querySelectorAll('i[data-icon]')) {
    const svg = icon(i.dataset.icon, `i${i.className ? ` ${i.className}` : ''}`);
    i.replaceWith(svg);
  }
}

hydrateIcons();
