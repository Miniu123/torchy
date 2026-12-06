// Custom profile icons: picked from a file by the launcher (decoded and saved
// again as a 128×128 PNG) and shown here as data: URLs.

import { call, errText } from './api.js';
import { state, toast, renderAll } from './app.js';

const cache = new Map(); // `${id}:${rev}` → Promise<string|null>

/** <img> with the profile's own icon, or null when it uses the generated art. */
export function customIcon(p, cls) {
  if (!p.icon) return null;
  const key = `${p.id}:${p.icon}`;
  let url = cache.get(key);
  if (!url) {
    url = call('profile_icon', { profileId: p.id }).catch(() => null);
    cache.set(key, url);
  }
  const img = document.createElement('img');
  img.className = cls;
  img.alt = '';
  img.draggable = false;
  img.setAttribute('aria-hidden', 'true');
  url.then((src) => { if (src) img.src = src; else img.remove(); });
  return img;
}

function replaceProfile(updated) {
  const i = state.profiles.findIndex((x) => x.id === updated.id);
  if (i >= 0) state.profiles[i] = updated;
  renderAll();
}

export async function chooseIcon(p) {
  try {
    const updated = await call('pick_profile_icon', { profileId: p.id });
    if (!updated) return;
    replaceProfile(updated);
    toast(`Ustawiono ikonę profilu „${updated.name}”.`, 'info');
  } catch (e) {
    toast(errText(e), 'error', 10000);
  }
}

export async function clearIcon(p) {
  try {
    replaceProfile(await call('clear_profile_icon', { profileId: p.id }));
  } catch (e) {
    toast(errText(e), 'error');
  }
}

/** Menu entries for profile menus. */
export function iconMenuItems(p) {
  return [
    { icon: 'folder', label: p.icon ? 'Zmień ikonę (z pliku)…' : 'Własna ikona z pliku…', action: () => chooseIcon(p) },
    p.icon ? { icon: 'restore', label: 'Przywróć ikonę automatyczną', action: () => clearIcon(p) } : undefined,
  ].filter(Boolean);
}
