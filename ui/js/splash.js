// Start-up screen: torch animation while the launcher loads and checks
// GitHub for a newer version. With automatic updates on, a found update is
// downloaded (signature checked by the backend), installed and the launcher
// restarts; otherwise the user gets a notice and the app opens normally.

import { call, on, errText, inTauri } from './api.js';

const $ = (id) => document.getElementById(id);
const MIN_VISIBLE_MS = 1100;
const shownAt = performance.now();

function fmtMb(b) {
  return `${(b / 1048576).toFixed(1)} MB`;
}

export function setSplash(text, sub = '') {
  $('splash-text').textContent = text;
  $('splash-sub').textContent = sub;
}

function setBar(fraction) {
  const bar = $('splash-bar');
  bar.hidden = fraction === null;
  if (fraction !== null) $('splash-fill').style.setProperty('transform', `scaleX(${Math.max(0.02, Math.min(1, fraction))})`);
}

export function showSplash(text) {
  document.body.classList.add('splash-on');
  $('splash').hidden = false;
  $('splash').classList.remove('leaving');
  setBar(null);
  setSplash(text);
}

export async function hideSplash() {
  const wait = MIN_VISIBLE_MS - (performance.now() - shownAt);
  if (wait > 0) await new Promise((r) => setTimeout(r, wait));
  const s = $('splash');
  s.classList.add('leaving');
  document.body.classList.remove('splash-on');
  setTimeout(() => { s.hidden = true; }, 450);
}

// The torch is the same pixel SVG as in the logo.
const logoTorch = document.querySelector('.logo-torch');
if (logoTorch) $('splash-torch').append(logoTorch.cloneNode(true));

let unlisten = null;
async function listenProgress() {
  if (unlisten) return;
  unlisten = await on('torchy://update', (p) => {
    if (p.finished) {
      setBar(1);
      setSplash('Instaluję aktualizację…', 'Za chwilę launcher uruchomi się ponownie.');
      return;
    }
    const frac = p.total ? p.downloaded / p.total : null;
    setBar(frac ?? 0.5);
    $('splash-sub').textContent = p.total ? `${fmtMb(p.downloaded)} z ${fmtMb(p.total)} (${Math.round(frac * 100)}%)` : fmtMb(p.downloaded);
  });
}

/** Download + install the update found by the last check (restarts the app on success). */
export async function installUpdate(version) {
  showSplash(`Pobieram Torchy ${version}…`);
  await listenProgress();
  try {
    await call('install_update');
    return null; // not reached: the app restarts
  } catch (e) {
    return errText(e);
  }
}

/**
 * Check for an update at start. Returns what the app should tell the user:
 * null (nothing), or { kind, text, version } for a notice.
 */
export async function startupUpdate(auto) {
  if (!inTauri) return null;
  setSplash('Sprawdzam aktualizacje…');
  let info;
  try {
    info = await Promise.race([
      call('check_update'),
      new Promise((_, reject) => setTimeout(() => reject(new Error('timeout')), 12000)),
    ]);
  } catch {
    return null; // offline or no release yet: just start
  }
  if (!info.available) return null;
  if (!info.canInstall) return { kind: 'manual', version: info.version, text: `Dostępna jest nowa wersja Torchy ${info.version}. ${info.reason || ''}` };
  if (!auto) return { kind: 'offer', version: info.version, text: `Dostępna jest nowa wersja Torchy ${info.version} (masz ${info.current}).` };
  const err = await installUpdate(info.version);
  return { kind: 'failed', version: info.version, text: err };
}
