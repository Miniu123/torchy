// Keyboard shortcuts of the launcher. One list drives both the key handling
// and the table in Settings, so they cannot drift apart.

const SHORTCUTS = [
  { keys: ['Enter'], label: 'Graj (ekran Start, gdy nic nie jest zaznaczone)', id: 'play' },
  { keys: ['Ctrl', 'N'], label: 'Nowy profil', id: 'newProfile' },
  { keys: ['Ctrl', 'L'], label: 'Pokaż / ukryj log', id: 'log' },
  { keys: ['Ctrl', ','], label: 'Ustawienia', id: 'settings' },
  { keys: ['Ctrl', '1'], label: 'Start', id: 'home' },
  { keys: ['Ctrl', '2'], label: 'Profile', id: 'profiles' },
  { keys: ['Ctrl', '3'], label: 'Cosmetics (demo)', id: 'cosmetics' },
  { keys: ['Ctrl', '4'], label: 'Ustawienia', id: 'settings', hidden: true },
  { keys: ['Esc'], label: 'Wstecz / zamknij okno lub log', id: null },
];

const BY_CTRL_KEY = { n: 'newProfile', l: 'log', ',': 'settings', 1: 'home', 2: 'profiles', 3: 'cosmetics', 4: 'settings' };

function typing(target) {
  return target instanceof HTMLElement
    && (target.isContentEditable || /^(INPUT|TEXTAREA|SELECT)$/.test(target.tagName));
}

/** `actions` maps shortcut ids to functions; `canPlay()` says whether Enter may start the game. */
export function setupShortcuts(actions) {
  document.addEventListener('keydown', (ev) => {
    if (ev.defaultPrevented || ev.isComposing || ev.repeat) return;
    if (document.querySelector('dialog[open]') || document.querySelector('.pop-menu')) return;
    const ctrl = ev.ctrlKey || ev.metaKey;
    if (ctrl && !ev.altKey && !ev.shiftKey) {
      const id = BY_CTRL_KEY[ev.key.toLowerCase()];
      if (id && actions[id]) {
        ev.preventDefault();
        actions[id]();
      }
      return;
    }
    if (ev.key === 'Enter' && !ctrl && !ev.altKey && !ev.shiftKey && !typing(ev.target)) {
      // Only when focus is on nothing in particular: Enter on a button keeps clicking that button.
      const t = ev.target;
      if (t !== document.body && t !== document.documentElement && !(t instanceof HTMLElement && t.matches('h2[tabindex="-1"]'))) return;
      if (actions.canPlay?.()) {
        ev.preventDefault();
        actions.play();
      }
    }
  });
}

/** Fill a <dl> with the shortcut table for Settings. */
export function renderShortcutList(dl) {
  const items = [];
  for (const s of SHORTCUTS) {
    if (s.hidden) continue;
    const dt = document.createElement('dt');
    s.keys.forEach((k, i) => {
      if (i) dt.append(' + ');
      const kbd = document.createElement('kbd');
      kbd.textContent = k;
      dt.append(kbd);
    });
    if (s.id === 'settings') dt.append(' lub ', Object.assign(document.createElement('kbd'), { textContent: 'Ctrl' }), ' + ', Object.assign(document.createElement('kbd'), { textContent: '4' }));
    const dd = document.createElement('dd');
    dd.textContent = s.label;
    items.push(dt, dd);
  }
  dl.replaceChildren(...items);
}
