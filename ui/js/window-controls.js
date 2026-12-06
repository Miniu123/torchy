// Custom title bar: the system frame is off (tauri.conf.json "decorations": false),
// so the window is moved by elements with data-tauri-drag-region (double-click
// maximises) and these buttons minimise, maximise/restore and close it.

import { inTauri } from './api.js';
import { icon } from './icons.js';

const $ = (id) => document.getElementById(id);

export function setupWindowControls() {
  const box = $('win-controls');
  if (!inTauri || !window.__TAURI__.window) {
    box.hidden = true; // browser preview: the browser has its own frame
    return;
  }
  const win = window.__TAURI__.window.getCurrentWindow();
  const maxBtn = $('win-max');

  async function syncMaximised() {
    let max = false;
    try { max = await win.isMaximized(); } catch { /* keep the default */ }
    maxBtn.replaceChildren(icon(max ? 'win-restore' : 'win-max'));
    maxBtn.title = max ? 'Przywróć' : 'Maksymalizuj';
    maxBtn.setAttribute('aria-label', max ? 'Przywróć rozmiar okna' : 'Maksymalizuj okno');
    document.body.classList.toggle('win-maximised', max);
  }

  $('win-min').addEventListener('click', () => win.minimize());
  maxBtn.addEventListener('click', () => win.toggleMaximize());
  $('win-close').addEventListener('click', () => win.close());
  win.onResized(syncMaximised);
  syncMaximised();
}
