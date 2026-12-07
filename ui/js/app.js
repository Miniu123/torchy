// Torchy UI: navigation, state and rendering. All dynamic text is set
// via textContent (never innerHTML) so data from the network cannot inject markup.

import { call, on, errText, errKind, EV, inTauri } from './api.js';
import { askEula, confirmDialog, signInDialog } from './dialogs.js';
import { openProfileDialog } from './profile-dialog.js';
import { openMenu } from './menu.js';
import { icon, setIconText } from './icons.js';
import { openModsView } from './mods-view.js';
import { coverCanvas, themeFor } from './art.js';
import { openProfileView, renderProfileView, profileViewId } from './profile-view.js';
import { importPack } from './pack-import.js';
import { customIcon, iconMenuItems } from './profile-icons.js';
import { versionArt, resetVersionArt, updateName } from './version-art.js';
import { setupWindowControls } from './window-controls.js';
import { setupSmoothScroll } from './smooth-scroll.js';
import { setupNavInk } from './nav-ink.js';
import { setupShortcuts, renderShortcutList } from './shortcuts.js';
import { startupUpdate, installUpdate, hideSplash, setSplash } from './splash.js';

const $ = (id) => document.getElementById(id);

export const state = {
  info: null,
  settings: null,
  eula: { accepted: false, acceptedAt: null },
  account: { signedIn: false },
  versions: null,
  versionsError: null,
  profiles: [],
  preparing: false,
  preparingProfile: null,
  cancelling: false,
  progressText: '',
  signingIn: false,
  gameRunning: false,
  runningProfile: null,
  lastError: false,
  view: 'home',
  pick: null, // { group, version } picked on the home screen when it has no profile yet (else: the active profile)
  pfVersion: null, // version group filter of the Profiles view (set by "⋯" in the GRAJ panel)
  draft: { gameDir: null, javaPath: null },
  settingsDirty: false,
};

export const LOADER_LABEL = { vanilla: 'Vanilla', fabric: 'Fabric', quilt: 'Quilt', forge: 'Forge', neoforge: 'NeoForge' };

// ---------- helpers ----------

export function el(tag, props = {}, ...children) {
  const node = document.createElement(tag);
  for (const [k, v] of Object.entries(props)) {
    if (k === 'class') node.className = v;
    else if (k === 'onclick') node.addEventListener('click', v);
    else if (v !== undefined && v !== null && v !== false) node.setAttribute(k, v === true ? '' : v);
  }
  for (const c of children.flat()) {
    if (c === null || c === undefined || c === false) continue;
    node.append(c instanceof Node ? c : document.createTextNode(String(c)));
  }
  return node;
}

function put(container, ...nodes) {
  container.append(...nodes.filter((n) => n !== null && n !== undefined && n !== false));
}

export function fmtDate(iso) {
  if (!iso) return '';
  try {
    return new Date(iso).toLocaleString('pl-PL', { dateStyle: 'medium', timeStyle: 'short' });
  } catch { return iso; }
}

export function fmtDay(iso) {
  try { return new Date(iso).toLocaleDateString('pl-PL'); } catch { return ''; }
}

export function fmtBytes(n) {
  if (!n) return '0 MB';
  const mb = n / (1024 * 1024);
  return mb >= 1024 ? `${(mb / 1024).toFixed(2)} GB` : `${mb.toFixed(1)} MB`;
}

/** toast(text, type, timeout, { label, fn }) */
export function toast(text, type = 'info', timeout = 7000, action = null) {
  const box = $('toasts');
  const close = el('button', { 'aria-label': 'Zamknij powiadomienie' }, '×');
  const t = el('div', { class: `toast ${type}` }, el('p', {}, text),
    action ? el('button', { class: 'toast-action', onclick: () => { t.remove(); action.fn(); } }, action.label) : null,
    close);
  close.addEventListener('click', () => t.remove());
  box.append(t);
  if (timeout) setTimeout(() => t.remove(), timeout);
}

function clientIdConfigured() {
  return Boolean(state.info?.clientIdSource);
}

/** 3725 → "1 h 2 min" */
export function fmtDuration(secs) {
  if (!secs) return '—';
  if (secs < 60) return '< 1 min';
  const h = Math.floor(secs / 3600);
  const m = Math.floor((secs % 3600) / 60);
  return h ? `${h} h ${m} min` : `${m} min`;
}

/** "dziś", "wczoraj", "3 dni temu", … */
export function fmtAgo(iso) {
  if (!iso) return '';
  const t = new Date(iso).getTime();
  if (!Number.isFinite(t)) return '';
  const mins = Math.round((Date.now() - t) / 60000);
  if (mins < 2) return 'przed chwilą';
  if (mins < 60) return `${mins} min temu`;
  const startOfToday = new Date(); startOfToday.setHours(0, 0, 0, 0);
  if (t >= startOfToday.getTime()) return `${Math.floor(mins / 60)} godz. temu`;
  const days = Math.ceil((startOfToday.getTime() - t) / 86400000);
  if (days <= 1) return 'wczoraj';
  if (days < 7) return `${days} dni temu`;
  if (days < 31) return `${Math.floor(days / 7)} tyg. temu`;
  return fmtDay(iso);
}

/** Picture of a profile: the pixel-art announcement picture of its version
 *  (see version-art.js), or the generated cover when the user picked a cover
 *  theme, the feature is off or the version is older than 1.13. */
export function profileArt(p, kind, cls, w, h) {
  const fallback = coverCanvas(p.id, w, h, cls, profileTheme(p));
  return p.cover ? fallback : versionArt(groupOf({ id: p.versionId, kind: 'release' }).key, kind, cls, fallback);
}

/** Cover theme of a profile: its own choice or the theme of its version group. */
export function profileTheme(p) {
  if (p.cover) return p.cover;
  const v = state.versions?.versions.find((x) => x.id === p.versionId);
  return themeFor(groupOf(v || { id: p.versionId, kind: 'release' }).key);
}

export function plural(n, one, few, many) {
  if (n === 1) return one;
  const d = n % 10; const t = n % 100;
  return d >= 2 && d <= 4 && (t < 12 || t > 14) ? few : many;
}

export function loaderText(p) {
  const l = p.loader || { kind: 'vanilla' };
  return l.kind === 'vanilla' ? 'Vanilla' : `${LOADER_LABEL[l.kind]} ${l.version || ''}`.trim();
}

export function activeProfile() {
  const id = state.settings?.selectedProfile;
  return state.profiles.find((p) => p.id === id) || null;
}

// ---------- first steps ----------

function setupSteps() {
  return [
    {
      done: Boolean(state.eula.accepted),
      title: 'Zaakceptuj EULA Minecrafta',
      desc: 'Bez tego launcher nie pobierze ani nie uruchomi gry.',
      action: { label: 'Pokaż EULA', fn: () => askEula().then(afterEula) },
    },
    {
      done: clientIdConfigured(),
      title: 'Skonfiguruj logowanie Microsoft',
      desc: 'Ta kompilacja nie ma wbudowanego identyfikatora aplikacji Microsoft (src-tauri/ms-client-id.txt, patrz docs/MICROSOFT_AUTH.md).',
      action: { label: 'Szczegóły', fn: () => { closeSetup(); openSettingsTab('account'); } },
    },
    {
      done: Boolean(state.account.signedIn),
      title: 'Zaloguj się kontem z Minecraft: Java Edition',
      desc: 'Logowanie odbywa się w przeglądarce, na stronie Microsoft. Launcher nie zna Twojego hasła.',
      action: { label: 'Zaloguj się', fn: signIn, disabled: !clientIdConfigured() || state.signingIn },
    },
    {
      done: state.profiles.length > 0,
      title: 'Utwórz pierwszy profil',
      desc: 'Wybierz wersję gry i, jeśli chcesz grać z modami, modloader.',
      action: { label: 'Utwórz profil', fn: () => { closeSetup(); newProfile(); } },
    },
  ];
}

function setupRemaining() {
  return setupSteps().filter((s) => !s.done);
}

function renderSetup() {
  const steps = setupSteps();
  const done = steps.filter((s) => s.done).length;
  const chip = $('btn-setup-chip');
  chip.hidden = done === steps.length;
  chip.textContent = `Pierwsze kroki (${done}/${steps.length})`;
  if (!$('setup-dialog').open) return;
  $('setup-steps').replaceChildren(...steps.map((s) => el('li', { class: s.done ? 'done' : '' },
    el('span', {}, el('span', { class: 'step-title' }, s.title), el('span', { class: 'step-desc' }, s.desc)),
    s.done
      ? el('span', { class: 'ok-text' }, 'Gotowe')
      : el('button', { class: 'btn btn-primary btn-small', onclick: s.action.fn, disabled: s.action.disabled || undefined }, s.action.label))));
}

function openSetup() {
  const dlg = $('setup-dialog');
  if (!dlg.open) dlg.showModal();
  renderSetup();
  $('setup-close').focus();
}

function closeSetup() {
  if ($('setup-dialog').open) $('setup-dialog').close();
}

$('setup-close').addEventListener('click', closeSetup);
$('btn-setup-chip').addEventListener('click', openSetup);

// ---------- navigation ----------

const VIEWS = ['home', 'play', 'profile', 'mods', 'packs', 'cosmetics', 'settings'];

/** Let lists inside `node` play their entrance animation once (see .entering in CSS). */
function markEntering(node) {
  node.classList.remove('entering');
  void node.offsetWidth;
  node.classList.add('entering');
  clearTimeout(node.enteringTimer);
  node.enteringTimer = setTimeout(() => node.classList.remove('entering'), 700);
}

export function navigate(view) {
  if (!VIEWS.includes(view)) return;
  if (state.view !== view) markEntering($(`view-${view}`));
  state.view = view;
  document.body.dataset.view = view;
  for (const v of VIEWS) $(`view-${v}`).hidden = v !== view;
  for (const b of document.querySelectorAll('.topnav-btn')) {
    const match = (b.dataset.match || b.dataset.nav).split(' ');
    if (match.includes(view)) b.setAttribute('aria-current', 'page'); else b.removeAttribute('aria-current');
  }
  if (view === 'settings') fillSettingsForm();
  if (view === 'home') state.pfVersion = null;
  renderAll();
  const heading = $(`view-${view}`).querySelector('h2[tabindex="-1"]');
  if (heading) heading.focus();
}

/** Navigation that asks before discarding unsaved settings. */
async function go(view) {
  if (state.view === 'settings' && view !== 'settings' && state.settingsDirty) {
    const ok = await confirmDialog('Odrzucić niezapisane zmiany?', 'Zmiany w ustawieniach nie zostały zapisane.', 'Odrzuć zmiany');
    if (!ok) return;
    state.settingsDirty = false;
  }
  navigate(view);
}

document.addEventListener('click', (ev) => {
  const nav = ev.target.closest('[data-nav]');
  if (nav) { go(nav.dataset.nav); return; }
  const link = ev.target.closest('[data-link]');
  if (link) {
    call('open_link', { kind: link.dataset.link }).catch((e) => toast(errText(e), 'error'));
    return;
  }
  const folder = ev.target.closest('[data-folder]');
  if (folder) openFolder(folder.dataset.folder, folder.dataset.profile || null);
});

document.addEventListener('keydown', (ev) => {
  if (ev.key !== 'Escape' || document.querySelector('dialog[open]') || document.querySelector('.pop-menu')) return;
  if (!$('log-drawer').hidden) { ev.preventDefault(); setLogOpen(false, true); return; }
  if (state.view === 'mods') {
    ev.preventDefault();
    go(state.modsReturn || 'play');
  } else if (state.view === 'packs') {
    ev.preventDefault();
    go('profile');
  } else if (state.view === 'profile') {
    ev.preventDefault();
    go('play');
  } else if (state.view !== 'home') {
    ev.preventDefault();
    go('home');
  }
});

// ---------- versions (home tiles and the profile dialog) ----------

export function visibleVersions(showSnap = state.settings?.showSnapshots, showOld = state.settings?.showHistorical) {
  if (!state.versions) return [];
  return state.versions.versions.filter((v) =>
    v.kind === 'release'
    || (v.kind === 'snapshot' && showSnap)
    || ((v.kind === 'old_beta' || v.kind === 'old_alpha') && showOld));
}

/** Major group of a version id: 1.21.11 → "1.21", 26.4-snapshot-3 → "26.4", 24w14a → snapshots 2024. */
export function groupOf(v) {
  if (v.kind === 'old_beta') return { key: 'beta', label: 'Beta' };
  if (v.kind === 'old_alpha') return { key: 'alpha', label: 'Alpha' };
  const weekly = /^(\d{2})w\d{2}/.exec(v.id);
  if (weekly) return { key: `w${weekly[1]}`, label: `Snapshoty 20${weekly[1]}` };
  const base = v.id.split(/[- ]/)[0];
  const m = /^(\d+)\.(\d+)/.exec(base);
  if (m) return { key: `${m[1]}.${m[2]}`, label: `${m[1]}.${m[2]}` };
  return { key: 'other', label: 'Inne' };
}

function buildGroups() {
  const groups = new Map(); // manifest order = newest first
  for (const v of visibleVersions()) {
    const g = groupOf(v);
    if (!groups.has(g.key)) groups.set(g.key, { ...g, versions: [] });
    groups.get(g.key).versions.push(v);
  }
  return [...groups.values()];
}

function kindLabel(v) {
  if (v.kind === 'release') return '';
  if (/-rc-?\d/i.test(v.id)) return 'release candidate';
  if (/-pre|pre-release/i.test(v.id)) return 'pre-release';
  if (v.kind === 'snapshot') return 'snapshot';
  return v.kind === 'old_beta' ? 'beta' : 'alpha';
}

/** Fill a <select> with grouped versions. */
export function fillVersionSelect(sel, selected, showSnap, showOld) {
  sel.replaceChildren();
  if (!state.versions) {
    sel.append(el('option', { value: '' }, state.versionsError ? 'Nie udało się pobrać listy wersji' : 'Ładowanie listy wersji…'));
    sel.disabled = true;
    return;
  }
  sel.disabled = false;
  const { latestRelease, latestSnapshot } = state.versions;
  const groups = new Map();
  for (const v of visibleVersions(showSnap, showOld)) {
    const g = groupOf(v);
    if (!groups.has(g.key)) groups.set(g.key, { label: g.label, items: [] });
    let label = v.id;
    if (v.id === latestRelease) label += ' — najnowsza';
    else if (v.id === latestSnapshot) label += ' — najnowszy snapshot';
    const k = kindLabel(v);
    if (k && v.id !== latestSnapshot) label += ` (${k})`;
    groups.get(g.key).items.push(el('option', { value: v.id }, label));
  }
  for (const g of groups.values()) sel.append(el('optgroup', { label: g.label }, g.items));
  const ids = new Set(visibleVersions(showSnap, showOld).map((v) => v.id));
  sel.value = selected && ids.has(selected) ? selected : latestRelease;
}

const profileGroup = (p) => groupOf({ id: p.versionId, kind: 'release' }).key;
const byLastPlayed = (a, b) => String(b.lastPlayed || b.createdAt || '').localeCompare(String(a.lastPlayed || a.createdAt || ''));

/** What the home screen has selected: version group, exact version and its profile (null = PLAY creates one). */
function homeChoice() {
  const active = activeProfile();
  if (state.pick) return { group: state.pick.group, version: state.pick.version, profile: null };
  if (active) return { group: profileGroup(active), version: active.versionId, profile: active };
  const latest = state.versions?.latestRelease;
  return latest ? { group: groupOf({ id: latest, kind: 'release' }).key, version: latest, profile: null } : null;
}

/** Newest release of a version group. */
function latestInGroup(key) {
  const vs = state.versions?.versions.filter((v) => groupOf(v).key === key) || [];
  return (vs.find((v) => v.kind === 'release') || vs[0])?.id;
}

/** Pick an exact version: its most recently played profile becomes active, else PLAY will create one. */
function pickVersion(group, version) {
  const own = state.profiles.filter((p) => p.versionId === version).sort(byLastPlayed)[0];
  if (own) {
    state.pick = null;
    selectProfile(own.id);
  } else {
    state.pick = { group, version };
    renderAll();
  }
}

/** A main version tile: continue with the last played profile of that version, else its newest release. */
function pickGroup(key) {
  const own = state.profiles.filter((p) => profileGroup(p) === key).sort(byLastPlayed)[0];
  if (own) pickVersion(key, own.versionId);
  else { const v = latestInGroup(key); if (v) pickVersion(key, v); }
}

/** Version group whose tile is currently drawn lifted (the chosen one). */
let liftedGroup = null;

function renderTiles() {
  const tilesEl = $('vp-tiles');
  const msg = $('vp-msg');
  $('vp-selected').textContent = '';
  $('vp-credit').hidden = true;

  if (state.versionsError || !state.versions) {
    tilesEl.replaceChildren();
    tilesEl.hidden = true;
    msg.className = state.versionsError ? 'hint err-text' : 'hint';
    msg.textContent = state.versionsError || 'Ładowanie listy wersji…';
    return;
  }

  const groups = buildGroups();
  const chosen = homeChoice()?.group;
  // The tile that was lifted until now drops back with an animation.
  const dropping = liftedGroup !== chosen ? liftedGroup : null;
  liftedGroup = chosen;
  $('vp-selected').textContent = 'Wybierz wersję główną, podwersję wybierzesz obok';
  tilesEl.hidden = false;
  tilesEl.replaceChildren(...groups.map((g) => {
    const releases = g.versions.filter((v) => v.kind === 'release').length;
    const n = g.versions.length;
    const year = new Date(g.versions[g.versions.length - 1].releaseTime).getFullYear();
    const installed = g.versions.some((v) => v.installed);
    const usedBy = state.profiles.filter((p) => profileGroup(p) === g.key).length;
    const snapshotsOnly = releases === 0 && g.versions[0].kind === 'snapshot';
    const meta = [Number.isFinite(year) ? year : '', snapshotsOnly
      ? `${n} ${plural(n, 'snapshot', 'snapshoty', 'snapshotów')}`
      : `${n} ${plural(n, 'wersja', 'wersje', 'wersji')}`].filter(Boolean).join(' · ');
    const isCurrent = g.key === chosen;
    const label = `${g.label}${updateName(g.key) ? ` (${updateName(g.key)})` : ''}: ${meta}${installed ? ', pobrana' : ''}${usedBy ? `, profile: ${usedBy}` : ''}`;
    return el('li', {},
      el('button', {
        class: `btn tile${isCurrent ? ' is-current' : ''}${g.key === dropping ? ' is-dropping' : ''}`,
        'data-group': g.key,
        'aria-label': label,
        'aria-pressed': String(isCurrent),
        disabled: state.preparing || undefined,
        onclick: () => pickGroup(g.key),
      },
      el('span', { class: 'tile-poster' },
        versionArt(g.key, 'tile', 'tile-art', coverCanvas(g.key, 72, 96, 'tile-art'), () => { $('vp-credit').hidden = false; }),
        updateName(g.key) ? el('span', { class: 'tile-title', 'aria-hidden': 'true' }, updateName(g.key)) : null,
        el('span', { class: 'tile-badges', 'aria-hidden': 'true' },
          isCurrent ? el('span', { class: 'tile-badge ok' }, icon('check'), ' wybrana') : null,
          usedBy && !isCurrent ? el('span', { class: 'tile-badge' }, `${usedBy} ${plural(usedBy, 'profil', 'profile', 'profili')}`) : null,
          installed && !usedBy && !isCurrent ? el('span', { class: 'tile-badge ok', title: 'pobrana' }, icon('check')) : null,
          snapshotsOnly ? el('span', { class: 'tile-badge snap' }, 'snapshot') : null)),
      el('span', { class: 'tile-foot' },
        el('span', { class: 'tile-name' }, g.label),
        el('span', { class: 'tile-play', 'aria-hidden': 'true' }, icon(isCurrent ? 'check' : 'play'))),
      el('span', { class: 'tile-meta' }, meta)));
  }));
  msg.className = 'hint';
  msg.textContent = '';
}

// ---------- rendering ----------

function accountBox(container) {
  container.replaceChildren();
  const a = state.account;
  if (!clientIdConfigured()) {
    put(container, el('span', { class: 'grow warn-text' },
      'Ta kompilacja Torchy nie ma wbudowanego identyfikatora aplikacji Microsoft, więc logowanie nie działa. Zobacz docs/MICROSOFT_AUTH.md (plik src-tauri/ms-client-id.txt).'));
    return;
  }
  if (a.signedIn) {
    put(container,
      el('span', { class: 'grow' },
        'Zalogowano jako ', el('strong', {}, a.name),
        a.remembered ? '' : el('span', { class: 'warn-text' }, ' · sesja nie jest zapamiętywana'),
        a.warning ? el('span', { class: 'warn-text block' }, a.warning) : null),
      el('button', { type: 'button', class: 'btn btn-small', onclick: signOut, disabled: state.preparing || undefined }, 'Wyloguj'),
    );
  } else {
    put(container,
      el('span', { class: 'grow' }, 'Nie zalogowano.',
        a.warning ? el('span', { class: 'warn-text block' }, a.warning) : null),
      el('button', { type: 'button', class: 'btn btn-primary btn-small', onclick: signIn, disabled: state.signingIn || undefined },
        state.signingIn ? 'Logowanie…' : 'Zaloguj przez Microsoft'),
    );
  }
}

/** Offline alts (settings.offlineAlts / activeAlt), usable only while signed in. */
function altBox(container) {
  const a = state.account;
  const alts = state.settings?.offlineAlts || [];
  const active = state.settings?.activeAlt || null;
  if (!a.signedIn) {
    container.replaceChildren(el('p', { class: 'muted alt-locked' }, icon('users'),
      ' Dostępne po zalogowaniu kontem Microsoft, które ma Minecraft: Java Edition.'));
    return;
  }
  const busy = state.preparing || state.gameRunning;
  const choice = (value, label, sub) => {
    const id = `alt-${value || 'msa'}`;
    return el('li', { class: `alt-row${(value || null) === active ? ' is-active' : ''}` },
      el('input', { type: 'radio', name: 'alt-choice', id, checked: (value || null) === active || undefined, disabled: busy || undefined, onclick: () => { if ((value || null) !== (state.settings?.activeAlt || null)) setActiveAlt(value || null); } }),
      el('label', { for: id }, el('strong', {}, label), el('small', {}, sub)),
      value ? el('button', { type: 'button', class: 'btn btn-icon', title: 'Usuń konto offline', 'aria-label': `Usuń konto offline ${value}`, disabled: busy || undefined, onclick: () => removeAlt(value) }, icon('trash')) : null);
  };
  const input = el('input', { id: 'alt-name', maxlength: '16', autocomplete: 'off', spellcheck: 'false', placeholder: 'Nazwa gracza (3–16 znaków)', 'aria-label': 'Nazwa nowego konta offline' });
  const add = () => addAlt(input.value.trim());
  input.addEventListener('keydown', (ev) => { if (ev.key === 'Enter') { ev.preventDefault(); add(); } });
  container.replaceChildren(
    el('p', { class: 'label' }, 'Graj jako'),
    el('ul', { class: 'alt-list', role: 'radiogroup', 'aria-label': 'Graj jako' },
      choice(null, a.name, 'konto Microsoft · online'),
      ...alts.map((n) => choice(n, n, 'offline · singleplayer, LAN, serwery offline'))),
    alts.length < 20 ? el('div', { class: 'inline alt-add' }, input,
      el('button', { type: 'button', class: 'btn btn-small', onclick: add, disabled: busy || undefined }, icon('plus'), ' Dodaj konto offline')) : null);
}

async function setActiveAlt(name) {
  try {
    await saveSettings({ activeAlt: name });
    toast(name ? `Grasz jako „${name}” (offline).` : `Grasz kontem Microsoft (${state.account.name}).`, 'info', 3500);
  } catch (e) { toast(errText(e), 'error'); }
  renderAll();
}

async function addAlt(name) {
  if (!/^[A-Za-z0-9_]{3,16}$/.test(name)) {
    toast('Nazwa konta offline: 3–16 znaków, tylko litery, cyfry i _.', 'warn');
    return;
  }
  const alts = state.settings?.offlineAlts || [];
  if (alts.some((n) => n.toLowerCase() === name.toLowerCase())) { toast(`Konto „${name}” już jest na liście.`, 'warn'); return; }
  try {
    await saveSettings({ offlineAlts: [...alts, name] });
    toast(`Dodano konto offline „${name}”. Wybierz je w „Graj jako”.`, 'info', 4000);
  } catch (e) { toast(errText(e), 'error'); }
  renderAll();
}

async function removeAlt(name) {
  const s = state.settings || {};
  try {
    await saveSettings({ offlineAlts: (s.offlineAlts || []).filter((n) => n !== name), activeAlt: s.activeAlt === name ? null : s.activeAlt });
    toast(`Usunięto konto offline „${name}”.`);
  } catch (e) { toast(errText(e), 'error'); }
  renderAll();
}

/** Name the game will use: the active alt, or the Microsoft account. */
function playerLabel() {
  const alt = state.account.signedIn ? state.settings?.activeAlt : null;
  return alt ? `${alt} (offline)` : state.account.name;
}

function eulaBox(container) {
  container.replaceChildren();
  const e = state.eula;
  if (e.accepted) {
    put(container,
      el('span', { class: 'grow' }, el('span', { class: 'ok-text' }, 'Potwierdzono'), ` ${fmtDate(e.acceptedAt)}`),
      el('button', { type: 'button', class: 'btn btn-small', 'data-link': 'eula' }, 'Otwórz EULA'),
      el('button', { type: 'button', class: 'btn btn-small btn-danger', onclick: revokeEula, disabled: state.preparing || undefined }, 'Wycofaj zgodę'),
    );
  } else {
    put(container,
      el('span', { class: 'grow warn-text' }, 'Nie zaakceptowano — gra nie zostanie pobrana ani uruchomiona.'),
      el('button', { type: 'button', class: 'btn btn-small', onclick: () => askEula().then(afterEula) }, 'Pokaż informację o EULA'),
    );
  }
}

function renderAccountChip() {
  const b = $('btn-account');
  const a = state.account;
  b.replaceChildren();
  if (state.signingIn) {
    b.textContent = 'Logowanie…';
    b.disabled = true;
    return;
  }
  b.disabled = false;
  if (a.signedIn) {
    const alt = state.settings?.activeAlt;
    put(b, el('span', { class: `dot ${alt ? 'warn' : 'ok'}`, 'aria-hidden': 'true' }), ` ${alt || a.name} `,
      alt ? el('span', { class: 'chip-offline' }, 'offline') : null, ' ', icon('chevron'));
    b.setAttribute('aria-label', `Konto: ${playerLabel()}. Otwórz menu konta`);
    b.setAttribute('aria-haspopup', 'menu');
  } else {
    b.textContent = clientIdConfigured() ? 'Zaloguj się' : 'Skonfiguruj logowanie';
    b.removeAttribute('aria-label');
    b.removeAttribute('aria-haspopup');
  }
}

$('btn-account').addEventListener('click', (ev) => {
  const a = state.account;
  if (a.signedIn) {
    openMenu(ev.currentTarget, [
      { icon: 'gear', label: `Konto Microsoft: ${a.name}`, action: () => openSettingsTab('account') },
      ...(state.settings?.offlineAlts?.length ? [null,
        { icon: state.settings.activeAlt ? 'dot' : 'check', label: `Graj jako ${a.name} (online)`, action: () => setActiveAlt(null) },
        ...state.settings.offlineAlts.map((n) => ({ icon: state.settings.activeAlt === n ? 'check' : 'dot', label: `Graj jako ${n} (offline)`, action: () => setActiveAlt(n) }))] : []),
      { icon: 'users', label: 'Konta offline…', action: () => openSettingsTab('account') },
      null,
      { label: 'Wyloguj', action: signOut },
    ]);
  } else if (clientIdConfigured()) {
    signIn();
  } else {
    openSettingsTab('account');
  }
});

// ---------- profile list: search, sort, filter, groups ----------

const LIST_PREFS_KEY = 'torchy.profileList';
const listPrefs = (() => {
  let p = {};
  try { p = JSON.parse(localStorage.getItem(LIST_PREFS_KEY)) || {}; } catch { /* storage unavailable */ }
  return { sort: p.sort || 'played', loader: p.loader || '', collapsed: Array.isArray(p.collapsed) ? p.collapsed : [] };
})();
function saveListPrefs() {
  try { localStorage.setItem(LIST_PREFS_KEY, JSON.stringify(listPrefs)); } catch { /* ignore */ }
}
$('pf-sort').value = listPrefs.sort;
$('pf-loader').value = listPrefs.loader;
$('pf-sort').addEventListener('change', (ev) => { listPrefs.sort = ev.target.value; saveListPrefs(); renderProfiles(); });
$('pf-loader').addEventListener('change', (ev) => { listPrefs.loader = ev.target.value; saveListPrefs(); renderProfiles(); });
$('pf-search').addEventListener('input', () => renderProfiles());

function versionTime(id) {
  const v = state.versions?.versions.find((x) => x.id === id);
  return v ? new Date(v.releaseTime).getTime() : 0;
}

function sortProfiles(list) {
  const by = {
    played: (a, b) => String(b.lastPlayed || '').localeCompare(String(a.lastPlayed || '')) || String(b.createdAt).localeCompare(String(a.createdAt)),
    name: (a, b) => a.name.localeCompare(b.name, 'pl', { numeric: true, sensitivity: 'base' }),
    version: (a, b) => versionTime(b.versionId) - versionTime(a.versionId) || b.versionId.localeCompare(a.versionId, 'en', { numeric: true }),
    time: (a, b) => (b.playTimeSecs || 0) - (a.playTimeSecs || 0),
    created: (a, b) => String(b.createdAt).localeCompare(String(a.createdAt)),
  }[listPrefs.sort] || (() => 0);
  return [...list].sort(by);
}

function toggleGroup(key) {
  const i = listPrefs.collapsed.indexOf(key);
  if (i >= 0) listPrefs.collapsed.splice(i, 1); else listPrefs.collapsed.push(key);
  saveListPrefs();
  renderProfiles();
  document.querySelector(`.pgroup-head[data-key="${CSS.escape(key)}"]`)?.focus();
}

function profileMenu(button, p) {
  const active = p.id === state.settings?.selectedProfile;
  openMenu(button, [
    { icon: 'open', label: 'Otwórz szczegóły', action: () => openProfileView(p.id) },
    active ? undefined : { icon: 'star', label: 'Ustaw jako aktywny', action: () => selectProfile(p.id) },
    { icon: 'edit', label: 'Edytuj', action: () => editProfile(p) },
    { icon: 'copy', label: 'Duplikuj (ze światami i modami)', action: () => duplicateProfile(p) },
    ...iconMenuItems(p),
    null,
    { icon: 'trash', label: 'Usuń (do kosza)', danger: true, action: () => deleteProfile(p) },
  ].filter((x) => x !== undefined));
}

function profileCard(p) {
  const active = p.id === state.settings?.selectedProfile;
  const running = state.gameRunning && state.runningProfile === p.id;
  const preparingThis = state.preparing && state.preparingProfile === p.id;
  const kind = p.loader?.kind || 'vanilla';
  const played = p.lastPlayed ? `grano ${fmtAgo(p.lastPlayed)}` : 'jeszcze nie grano';
  const time = p.playTimeSecs ? `${fmtDuration(p.playTimeSecs)} gry` : null;
  const playBtn = running
    ? el('button', { class: 'btn btn-danger', onclick: stopGame }, icon('stop'), ' Zatrzymaj')
    : el('button', {
      class: 'btn btn-primary',
      'aria-label': `Graj: ${p.name}`,
      onclick: () => play(p.id),
      disabled: state.preparing || state.gameRunning || !state.versions || undefined,
    }, preparingThis ? 'Przygotowywanie…' : [icon('play'), ' Graj']);
  return el('li', { class: `pcard${active ? ' is-active' : ''}` },
    el('button', {
      class: 'pcard-open',
      'aria-label': `${p.name}: ${p.versionId}, ${loaderText(p)}, ${played}${active ? ', aktywny profil' : ''}. Otwórz szczegóły.`,
      onclick: () => openProfileView(p.id),
    },
    el('span', { class: 'pcard-art' },
      profileArt(p, 'banner', 'pcard-cover', 64, 28),
      customIcon(p, 'own-icon pcard-icon'),
      el('span', { class: 'pcard-badges', 'aria-hidden': 'true' },
        active ? el('span', { class: 'tile-badge ok' }, icon('star'), ' aktywny') : null,
        running ? el('span', { class: 'tile-badge ok' }, icon('dot'), ' działa') : null,
        preparingThis ? el('span', { class: 'tile-badge snap' }, 'przygotowywanie') : null),
      el('span', { class: 'pcard-loader', 'aria-hidden': 'true' }, el('i', { class: `lp-icon lp-${kind}` }), LOADER_LABEL[kind])),
    el('span', { class: 'pcard-body' },
      el('span', { class: 'pcard-name' }, p.name),
      el('span', { class: 'pcard-meta' }, kind === 'vanilla' ? `Minecraft ${p.versionId}` : `${p.versionId} · ${LOADER_LABEL[kind]} ${p.loader.version || ''}`.trim()),
      el('span', { class: 'pcard-meta' }, [played, time].filter(Boolean).join(' · ')))),
    el('div', { class: 'pcard-actions' },
      playBtn,
      kind === 'vanilla' ? null : el('button', { class: 'btn btn-icon', title: 'Mody', 'aria-label': `Mody profilu ${p.name}`, onclick: () => openModsView(p) }, icon('mods')),
      el('button', {
        class: 'btn btn-icon', title: 'Foldery', 'aria-haspopup': 'menu', 'aria-expanded': 'false',
        'aria-label': `Foldery profilu ${p.name}`,
        onclick: (ev) => profileFolderMenu(ev.currentTarget, p),
      }, icon('folder')),
      el('button', {
        class: 'btn btn-icon', title: 'Więcej', 'aria-haspopup': 'menu', 'aria-expanded': 'false',
        'aria-label': `Więcej opcji profilu ${p.name}`,
        onclick: (ev) => profileMenu(ev.currentTarget, p),
      }, icon('more'))));
}

function renderProfiles() {
  const box = $('profile-list');
  const total = state.profiles.length;
  for (const id of ['pf-search', 'pf-sort', 'pf-loader']) $(id).disabled = total === 0;
  if (!total) {
    $('pf-count').textContent = '';
    box.replaceChildren(el('div', { class: 'profiles-empty' },
      el('p', {}, 'Nie masz jeszcze żadnego profilu.'),
      el('button', { class: 'btn btn-primary btn-small', onclick: () => newProfile() }, icon('plus'), ' Utwórz pierwszy profil')));
  } else {
    const q = $('pf-search').value.trim().toLowerCase();
    const filtered = state.profiles.filter((p) => {
      const kind = p.loader?.kind || 'vanilla';
      if (state.pfVersion && profileGroup(p) !== state.pfVersion) return false;
      if (listPrefs.loader && kind !== listPrefs.loader) return false;
      return !q || [p.name, p.versionId, p.group || '', LOADER_LABEL[kind]].join(' ').toLowerCase().includes(q);
    });
    $('pf-count').textContent = filtered.length === total
      ? `${total} ${plural(total, 'profil', 'profile', 'profili')}`
      : `${filtered.length} z ${total}`;
    const forVersion = state.pfVersion && latestInGroup(state.pfVersion);
    if (!filtered.length) {
      box.replaceChildren(el('div', { class: 'profiles-empty' },
        el('p', {}, state.pfVersion && !q && !listPrefs.loader
          ? `Nie masz jeszcze profilu dla wersji ${state.pfVersion}.`
          : 'Żaden profil nie pasuje do wyszukiwania lub filtra.'),
        forVersion ? el('button', { class: 'btn btn-primary btn-small', onclick: () => newProfile(forVersion) }, icon('plus'), ` Nowy profil ${forVersion}`) : null,
        el('button', {
          class: 'btn btn-small',
          onclick: () => {
            $('pf-search').value = '';
            listPrefs.loader = '';
            $('pf-loader').value = '';
            state.pfVersion = null;
            saveListPrefs();
            renderProfiles();
          },
        }, 'Wyczyść filtr')));
    } else {
      const groups = new Map();
      for (const p of sortProfiles(filtered)) {
        const k = p.group || '';
        if (!groups.has(k)) groups.set(k, []);
        groups.get(k).push(p);
      }
      const keys = [...groups.keys()].sort((a, b) => (a === '' ? 1 : b === '' ? -1 : a.localeCompare(b, 'pl')));
      const heads = keys.length > 1 || keys[0] !== '';
      box.replaceChildren(...keys.map((k, i) => {
        const items = groups.get(k);
        const collapsed = heads && !q && listPrefs.collapsed.includes(k);
        const ul = el('ul', { class: 'pcards', id: `pgroup-${i}`, 'aria-label': k || 'Bez grupy' }, items.map(profileCard));
        ul.hidden = collapsed;
        return el('section', { class: 'pgroup' },
          heads ? el('button', {
            class: 'pgroup-head', 'data-key': k, 'aria-expanded': String(!collapsed), 'aria-controls': `pgroup-${i}`,
            onclick: () => toggleGroup(k),
          }, icon('chevron', 'i chev'), k || 'Bez grupy', el('span', { class: 'count' }, `(${items.length})`)) : null,
          ul);
      }));
    }
  }
  // What is still missing before playing?
  const notice = $('play-notice');
  const missing = setupRemaining().filter((s) => s.title !== 'Utwórz pierwszy profil');
  notice.hidden = !missing.length;
  if (missing.length) {
    notice.replaceChildren(
      el('span', { class: 'grow' }, 'Zanim zagrasz: ', missing.map((s) => s.title.charAt(0).toLowerCase() + s.title.slice(1)).join(', '), '.'),
      el('button', { class: 'btn btn-small', onclick: missing[0].action.fn, disabled: missing[0].action.disabled || undefined }, missing[0].action.label),
      el('button', { class: 'btn btn-small', onclick: openSetup }, 'Pierwsze kroki'));
  }
  $('btn-new-profile').disabled = state.preparing;
  const vchip = $('pf-version');
  vchip.hidden = !state.pfVersion;
  if (state.pfVersion) {
    vchip.replaceChildren(`Wersja ${state.pfVersion}`, icon('close'));
    vchip.setAttribute('aria-label', `Pokazuję profile wersji ${state.pfVersion}. Kliknij, aby pokazać wszystkie.`);
    vchip.title = 'Pokaż wszystkie wersje';
  }
}

/** Profiles view showing only one version group (from "⋯" in the GRAJ panel). */
function manageVersion(group) {
  state.pfVersion = group;
  $('pf-search').value = '';
  go('play');
}
$('pf-version').addEventListener('click', () => { state.pfVersion = null; renderProfiles(); $('pf-search').focus(); });

function renderHome() {
  const choice = homeChoice();
  const p = choice?.profile || null;
  const main = $('home-play-main');
  const name = $('home-play-name');
  const sub = $('home-play-sub');
  const btn = $('btn-home-play');
  const running = state.profiles.find((x) => x.id === state.runningProfile);
  // The profile PLAY would use (or a stand-in for the vanilla profile it creates).
  const shown = p || (choice ? { id: `new-${choice.version}`, versionId: choice.version, loader: { kind: 'vanilla' } } : null);
  btn.disabled = false;
  sub.replaceChildren();
  if (state.preparing) {
    main.textContent = state.cancelling ? 'Anulowanie…' : 'Pobieranie…';
    name.textContent = state.progressText || 'Pobieranie plików gry';
    btn.disabled = true;
  } else if (state.gameRunning) {
    setIconText(main, 'dot', ' GRA DZIAŁA');
    name.textContent = running ? running.name : '';
    btn.disabled = true;
  } else if (!shown) {
    setIconText(main, 'play', ' Graj');
    name.textContent = 'Wybierz wersję gry';
    btn.disabled = true;
  } else {
    setIconText(main, 'play', ' Graj');
    name.textContent = p ? p.name : `Nowy profil ${choice.version}`;
  }
  const info = state.gameRunning ? running : shown;
  if (info && !state.preparing) {
    const kind = info.loader?.kind || 'vanilla';
    sub.append(el('i', { class: `lp-icon lp-${kind}`, 'aria-hidden': 'true' }), ` ${info.versionId} · ${loaderText(info)}`);
  }
  btn.setAttribute('aria-label', `${main.textContent.trim()}. ${name.textContent}. ${sub.textContent.trim()}${shown && !p ? '. Utworzy profil Vanilla.' : ''}`);
  btn.title = shown && !p && !state.preparing && !state.gameRunning ? `Utworzy profil Vanilla ${choice.version} i uruchomi grę` : '';
  $('home-play-icon').replaceChildren(...(shown ? profileIcon(shown) : [icon('play')]));
  $('home-play-icon').classList.toggle('empty', !shown);
  renderSubVersions(choice);
  const tm = $('chk-torchy-mode');
  tm.checked = state.settings?.torchyMode !== false;
  tm.disabled = state.preparing;
  setTorchyLit(tm.checked);
  torchyModeHint(p, tm.checked);

  const dot = $('home-dot');
  const status = $('home-status');
  const actions = $('home-status-actions');
  actions.replaceChildren();
  const missing = setupRemaining().filter((s) => s.title !== 'Utwórz pierwszy profil');
  let text; let cls;
  if (state.gameRunning) {
    text = 'Gra uruchomiona'; cls = 'ok';
    actions.append(el('button', { class: 'link-btn', onclick: stopGame }, 'Zatrzymaj grę'));
  } else if (state.preparing) {
    text = 'Przygotowuję pliki gry'; cls = 'warn';
    actions.append(el('button', { class: 'link-btn', onclick: () => showLog() }, 'Pokaż postęp'));
    actions.append(el('button', { class: 'link-btn', onclick: cancelPrepare, disabled: state.cancelling || undefined },
      state.cancelling ? 'Anulowanie…' : 'Anuluj'));
  } else if (missing.length) {
    text = `${missing.length} ${plural(missing.length, 'krok', 'kroki', 'kroków')} do gry`; cls = 'warn';
    actions.append(el('button', { class: 'link-btn', onclick: openSetup }, 'Pierwsze kroki'));
  } else {
    text = 'Gotowe do gry'; cls = 'ok';
  }
  if (state.lastError && !state.preparing) actions.append(el('button', { class: 'link-btn', onclick: () => showLog() }, 'Pokaż log'));
  status.textContent = text;
  dot.className = `dot ${cls}`;
}

/** Hint under the Tryb Torchy switch: does the PLAY profile get Torchy Client? */
function torchyModeHint(profile, on) {
  const hint = $('torchy-mode-hint');
  const mod = state.info?.torchyMod;
  $('torchy-mode-badge').textContent = mod?.available ? `Client ${mod.version.split('.').slice(0, 2).join('.')}` : 'Client';
  if (!mod?.available) {
    hint.textContent = 'Ten build launchera nie zawiera Torchy Client.';
    return;
  }
  const supported = profile && profile.loader?.kind === 'fabric' && profile.versionId === mod.minecraft;
  if (!on) {
    hint.textContent = 'Włącz, aby grać z HUD, minimapą i celownikiem Torchy.';
  } else if (supported) {
    hint.textContent = `Uruchomi się z tym profilem. Menu modów w grze: Prawy Shift.`;
  } else {
    hint.replaceChildren(`Działa z profilami Fabric ${mod.minecraft}. `,
      el('button', { type: 'button', class: 'link-btn', onclick: createTorchyProfile, disabled: state.preparing || undefined }, 'Utwórz profil Torchy'));
  }
}

/** New Fabric profile for the version Torchy Client supports, with the newest stable loader. */
async function createTorchyProfile() {
  const mc = state.info?.torchyMod?.minecraft;
  if (!mc || state.preparing) return;
  try {
    const loaders = await call('list_loader_versions', { loader: 'fabric', mcVersion: mc });
    const loader = (loaders.find((v) => v.stable) || loaders[0])?.version;
    if (!loader) throw { message: `Brak Fabric dla Minecraft ${mc}.` };
    const p = await call('create_profile', { input: { name: `Torchy ${mc}`, versionId: mc, loader: { kind: 'fabric', version: loader } } });
    await loadProfiles();
    state.pick = null;
    await selectProfile(p.id);
    toast(`Utworzono profil „${p.name}” (Fabric ${loader}). Kliknij Graj, żeby zagrać z Torchy Client.`, 'info', 8000);
  } catch (e) {
    toast(errText(e), 'error', 10000);
  }
  renderAll();
}

/** Cover of the profile's version with its modloader logo in the corner. */
function profileIcon(p) {
  const kind = p.loader?.kind || 'vanilla';
  return [customIcon(p, 'pi-art') || profileArt(p, 'tile', 'pi-art', 24, 24), el('i', { class: `lp-icon lp-${kind} pi-loader` })];
}

const MONTHS = ['sty', 'lut', 'mar', 'kwi', 'maj', 'cze', 'lip', 'sie', 'wrz', 'paź', 'lis', 'gru'];

/** Sub-versions of the chosen main version, and the profiles of the chosen one. */
function renderSubVersions(choice) {
  const list = $('sv-list');
  const busy = state.preparing || undefined;
  const group = choice && buildGroups().find((g) => g.key === choice.group);
  $('pp-manage').hidden = !choice;
  if (!group) {
    $('pp-title').textContent = 'Wersja';
    list.replaceChildren();
    $('pp-pick').hidden = true;
    return;
  }
  $('pp-title').textContent = `Wersja ${group.label}${updateName(group.key) ? ` · ${updateName(group.key)}` : ''}`;
  $('pp-manage').setAttribute('aria-label', `Zarządzaj profilami wersji ${group.label}`);
  $('pp-manage').title = `Profile wersji ${group.label}`;
  const latest = state.versions.latestRelease;
  list.replaceChildren(...group.versions.map((v) => {
    const own = state.profiles.filter((p) => p.versionId === v.id);
    const on = v.id === choice.version;
    const d = new Date(v.releaseTime);
    const when = Number.isFinite(d.getTime()) ? `${MONTHS[d.getMonth()]} ${d.getFullYear()}` : '';
    const kinds = [...new Set(own.map((p) => p.loader?.kind || 'vanilla'))];
    const k = kindLabel(v);
    const note = v.id === latest ? 'najnowsza' : k || when;
    return el('li', {},
      el('button', {
        class: `sv-tile${on ? ' is-active' : ''}${k ? ' is-snap' : ''}`,
        'aria-pressed': String(on),
        'aria-label': `${v.id}${k ? ` (${k})` : ''}, ${when}${v.installed ? ', pobrana' : ''}${own.length ? `, profile: ${own.length}` : ''}`,
        disabled: busy,
        onclick: () => pickVersion(group.key, v.id),
      },
      el('span', { class: 'sv-id' }, v.id),
      el('span', { class: 'sv-meta' }, note),
      el('span', { class: 'sv-marks', 'aria-hidden': 'true' },
        ...kinds.map((kind) => el('i', { class: `lp-icon lp-${kind}`, title: LOADER_LABEL[kind] })),
        v.installed && !own.length ? el('span', { class: 'sv-dl', title: 'pobrana' }, icon('check')) : null)));
  }));
  list.querySelector('.is-active')?.scrollIntoView({ block: 'nearest' });

  // Profiles of the chosen version (PLAY creates a vanilla one when there is none).
  const own = state.profiles.filter((p) => p.versionId === choice.version).sort(byLastPlayed);
  $('pp-pick').hidden = false;
  $('pp-pick-title').textContent = own.length > 1 ? `Profile ${choice.version}` : `Profil ${choice.version}`;
  $('pp-profiles').replaceChildren(...own.map((p) => {
    const kind = p.loader?.kind || 'vanilla';
    const sel = p.id === choice.profile?.id;
    return el('button', {
      class: `pp-chip pp-prof${sel ? ' on' : ''}`,
      'aria-pressed': String(sel),
      'aria-label': `${p.name}: ${loaderText(p)}`,
      title: loaderText(p),
      disabled: busy,
      onclick: () => selectProfile(p.id),
    }, customIcon(p, 'own-icon pp-prof-icon') || el('i', { class: `lp-icon lp-${kind}`, 'aria-hidden': 'true' }), p.name);
  }));
  $('pp-none').hidden = own.length > 0;
  $('pp-none').textContent = `Nie masz profilu dla ${choice.version}. Graj utworzy profil Vanilla; modloader dodasz przez ⋯.`;
}

/** PLAY for a version without a profile: create a vanilla one and start it. */
async function createAndPlay(version) {
  let p;
  try {
    p = await call('create_profile', { input: { name: version, versionId: version, loader: { kind: 'vanilla', version: null } } });
  } catch (e) {
    toast(errText(e), 'error');
    return;
  }
  state.pick = null;
  await loadProfiles();
  state.settings = await call('get_settings');
  toast(`Utworzono profil „${p.name}” (Vanilla).`, 'info');
  renderAll();
  play(p.id);
}

$('pp-manage').addEventListener('click', () => { const c = homeChoice(); if (c) manageVersion(c.group); });
function homePlay() {
  const c = homeChoice();
  if (!c) return;
  if (c.profile) play(c.profile.id);
  else createAndPlay(c.version);
}
$('btn-home-play').addEventListener('click', homePlay);

function renderCancelButton() {
  $('btn-cancel-prepare').disabled = !state.preparing || state.cancelling;
  $('cancel-prepare-text').textContent = state.cancelling ? 'Anulowanie…' : 'Anuluj';
}

/** "Anuluj" on the PLAY panel and in the log: stops the download in progress. */
async function cancelPrepare() {
  if (!state.preparing || state.cancelling) return;
  state.cancelling = true;
  renderAll();
  try {
    await call('cancel_prepare');
  } catch (e) {
    state.cancelling = false;
    toast(errText(e), 'error');
    renderAll();
  }
}

function renderStatusbar() {
  const p = activeProfile();
  $('sb-launcher').textContent = state.info ? `Torchy v${state.info.version}` : 'Torchy';
  $('sb-version').textContent = `Wersja gry: ${p ? `${p.versionId} (${loaderText(p)})` : '—'}`;
  $('sb-login').textContent = state.account.signedIn ? `Konto: ${playerLabel()}` : 'Niezalogowano';
  $('sb-profile').textContent = `Profil: ${p ? p.name : '—'}`;
  const running = state.profiles.find((x) => x.id === state.runningProfile);
  const game = state.gameRunning ? `Gra działa (${running ? running.name : ''})` : state.preparing ? (state.progressText || 'Przygotowywanie…') : '';
  if (game) setIconText($('sb-game'), 'dot', ` ${game}`); else $('sb-game').replaceChildren();
}

function renderSettingsBoxes() {
  accountBox($('set-account'));
  altBox($('alt-box'));
  eulaBox($('set-eula'));
  $('chk-snapshots').checked = Boolean(state.settings?.showSnapshots);
  $('chk-historical').checked = Boolean(state.settings?.showHistorical);
  $('chk-version-art').checked = state.settings?.versionArt !== false;
  $('chk-notifications').checked = state.settings?.notifications !== false;
  $('chk-auto-update').checked = state.settings?.autoUpdate !== false;
  for (const id of ['btn-save', 'btn-reset', 'btn-delete-all', 'btn-pick-dir', 'btn-default-dir', 'btn-pick-java', 'btn-auto-java', 'chk-snapshots', 'chk-historical', 'chk-version-art', 'chk-notifications', 'chk-auto-update', 'btn-check-update']) {
    $(id).disabled = state.preparing;
  }
}

export function renderAll() {
  renderTiles();
  renderProfiles();
  renderProfileView();
  renderHome();
  renderStatusbar();
  renderCancelButton();
  renderSettingsBoxes();
  renderAccountChip();
  renderSetup();
}

// ---------- log & progress ----------

const MAX_LOG_LINES = 1500;
const logEl = $('log');

function appendLog({ stream, line }) {
  const stick = logEl.scrollTop + logEl.clientHeight >= logEl.scrollHeight - 20;
  logEl.append(el('span', { class: `l-${stream}` }, line + '\n'));
  while (logEl.childNodes.length > MAX_LOG_LINES) logEl.firstChild.remove();
  if (stick) logEl.scrollTop = logEl.scrollHeight;
  $('log-count').textContent = `(${logEl.childNodes.length} linii)`;
}

function setLogOpen(open, focus = false) {
  $('log-drawer').hidden = !open;
  $('sb-log').setAttribute('aria-expanded', String(open));
  document.body.classList.toggle('log-open', open);
  if (open) {
    logEl.scrollTop = logEl.scrollHeight;
    if (focus) $('log-title').focus();
  } else if (focus) {
    $('sb-log').focus();
  }
}

function showLog() {
  setLogOpen(true, true);
}

function progressPct(ev) {
  if (ev.bytesTotal > 0) return Math.min(100, (ev.bytesDone / ev.bytesTotal) * 100);
  if (ev.filesTotal > 0) return (ev.filesDone / ev.filesTotal) * 100;
  return null;
}

function showProgress(ev) {
  $('progress-wrap').hidden = false;
  $('home-progress').hidden = false;
  const bar = $('progress-bar');
  $('progress-label').textContent = ev.label;
  const pct = progressPct(ev);
  state.progressText = pct === null ? ev.label : `${ev.label} — ${Math.round(pct)}%`;
  if (pct === null) {
    bar.classList.add('indeterminate');
    $('home-progress').querySelector('.progress').classList.add('indeterminate');
    bar.removeAttribute('aria-valuenow');
    $('progress-fill').style.width = '';
    $('home-progress-fill').style.width = '';
    $('progress-detail').textContent = '';
  } else {
    bar.classList.remove('indeterminate');
    $('home-progress').querySelector('.progress').classList.remove('indeterminate');
    bar.setAttribute('aria-valuenow', String(Math.round(pct)));
    $('progress-fill').style.width = `${pct.toFixed(1)}%`;
    $('home-progress-fill').style.width = `${pct.toFixed(1)}%`;
    $('progress-detail').textContent = `${ev.filesDone}/${ev.filesTotal} plików · ${fmtBytes(ev.bytesDone)} / ${fmtBytes(ev.bytesTotal)}`;
  }
  renderHome();
  renderStatusbar();
  renderCancelButton();
}

function hideProgress() {
  $('progress-wrap').hidden = true;
  $('home-progress').hidden = true;
  state.progressText = '';
}

// ---------- actions ----------

async function loadVersions(refresh = false) {
  state.versionsError = null;
  if (refresh) state.versions = null;
  renderTiles();
  try {
    state.versions = await call('list_versions', { refresh });
  } catch (e) {
    state.versionsError = `${errText(e)} Sprawdź połączenie i spróbuj ponownie.`;
  }
  renderAll();
}

export async function loadProfiles() {
  if (!inTauri) return;
  try {
    state.profiles = await call('list_profiles');
  } catch (e) { toast(errText(e), 'error'); }
}

export async function saveSettings(patch) {
  const next = { ...state.settings, ...patch };
  if (!inTauri) { state.settings = next; return next; }
  const saved = await call('save_settings', { settings: next });
  state.settings = saved;
  state.info = await call('app_info');
  return saved;
}

function afterEula(accepted) {
  return call('eula_status').then((s) => { state.eula = s; renderAll(); return accepted; });
}

async function revokeEula() {
  const ok = await confirmDialog('Wycofać zgodę na EULA?',
    'Launcher usunie zapisane potwierdzenie. Do czasu ponownej akceptacji gra nie będzie pobierana ani uruchamiana.', 'Wycofaj zgodę');
  if (!ok) return;
  try {
    state.eula = await call('eula_revoke');
    toast('Zgoda na EULA została wycofana.');
  } catch (e) { toast(errText(e), 'error'); }
  renderAll();
}

async function signIn() {
  if (state.signingIn) return;
  if (!clientIdConfigured()) { openSettingsTab('account'); return; }
  state.signingIn = true;
  renderAll();
  const dlg = signInDialog(() => {
    dlg.status('Anulowanie…');
    call('cancel_sign_in').catch(() => {});
  });
  try {
    state.account = await call('sign_in');
    toast(`Zalogowano jako ${state.account.name}.`);
    if (state.account.warning) toast(state.account.warning, 'warn', 12000);
  } catch (e) {
    const kind = errKind(e);
    toast(errText(e), kind === 'no_ownership' || kind === 'not_configured' ? 'warn' : 'error', 15000);
  } finally {
    dlg.close();
    state.signingIn = false;
    renderAll();
  }
}

async function signOut() {
  try {
    state.account = await call('sign_out');
    toast('Wylogowano. Zapamiętane logowanie zostało usunięte z magazynu systemu.');
  } catch (e) { toast(errText(e), 'error'); }
  renderAll();
}

export async function stopGame() {
  const ok = await confirmDialog('Wymusić zamknięcie gry?',
    'Gra zostanie natychmiast zamknięta (jak „Kill” w innych launcherach). Niezapisany postęp może przepaść — jeśli możesz, wyjdź z gry normalnie.', 'Zamknij grę');
  if (!ok) return;
  try { await call('stop_game'); } catch (e) { toast(errText(e), 'error'); }
}

// ---------- profiles ----------

export async function selectProfile(id) {
  state.pick = null;
  if (state.settings?.selectedProfile === id) { renderAll(); return; }
  try {
    state.settings = inTauri ? await call('select_profile', { id }) : { ...state.settings, selectedProfile: id };
  } catch (e) { toast(errText(e), 'error'); }
  renderAll();
}

async function newProfile(versionId, loader) {
  const created = await openProfileDialog({ versionId: versionId || state.versions?.latestRelease, loader });
  if (!created) return;
  state.pick = null; // the new profile is active now
  await loadProfiles();
  state.settings = await call('get_settings');
  const modded = created.loader?.kind && created.loader.kind !== 'vanilla';
  toast(`Utworzono profil „${created.name}” i ustawiono go jako aktywny.`, 'info', 9000,
    modded ? { label: 'Dodaj mody', fn: () => openModsView(created) } : null);
  renderAll();
}

export async function editProfile(p) {
  if (state.preparing && state.preparingProfile === p.id) { toast('Poczekaj, aż launcher skończy przygotowywać ten profil.', 'warn'); return; }
  const updated = await openProfileDialog({ profile: p });
  if (!updated) return;
  await loadProfiles();
  toast(`Zapisano profil „${updated.name}”.`);
  renderAll();
}

export async function duplicateProfile(p) {
  if (state.preparing) return;
  try {
    const copy = await call('duplicate_profile', { id: p.id, name: `${p.name} (kopia)`.slice(0, 48) });
    toast(`Utworzono kopię „${copy.name}” (ze światami i modami).`, 'info', 9000, { label: 'Otwórz', fn: () => openProfileView(copy.id) });
    await loadProfiles();
  } catch (e) { toast(errText(e), 'error', 12000); }
  renderAll();
}

export async function deleteProfile(p) {
  if (state.preparing || state.gameRunning) { toast('Nie można usunąć profilu podczas działania gry.', 'warn'); return; }
  const ok = await confirmDialog(`Usunąć profil „${p.name}”?`,
    'Folder profilu (światy, mody, zrzuty ekranu, ustawienia gry) zostanie przeniesiony do kosza systemowego — możesz go stamtąd przywrócić. Wspólne pliki gry pozostaną.',
    'Przenieś do kosza');
  if (!ok) return;
  try {
    await call('delete_profile', { id: p.id });
    toast(`Profil „${p.name}” przeniesiono do kosza.`);
    if (state.view === 'profile' && profileViewId() === p.id) navigate('play');
    await loadProfiles();
    state.settings = await call('get_settings');
  } catch (e) { toast(errText(e), 'error', 12000); }
  renderAll();
}

export async function openFolder(target, profileId) {
  try {
    await call('open_folder', { target, profileId });
  } catch (e) { toast(errText(e), 'error'); }
}

const PROFILE_FOLDERS = [
  ['profile', 'Folder profilu'],
  ['backups', 'Kopie zapasowe światów'],
  null,
  ['mods', 'mods'],
  ['saves', 'saves (światy)'],
  ['resourcepacks', 'resourcepacks'],
  ['shaderpacks', 'shaderpacks'],
  ['config', 'config'],
  ['screenshots', 'screenshots'],
  ['logs', 'logs'],
  ['crash-reports', 'crash-reports'],
];

export function profileFolderMenu(button, p) {
  openMenu(button, PROFILE_FOLDERS.map((x) => (x ? { icon: x[0] === 'mods' ? 'mods' : 'folder', label: x[1], action: () => openFolder(x[0], p.id) } : null)));
}

$('btn-global-folders').addEventListener('click', (ev) => {
  const p = activeProfile();
  openMenu(ev.currentTarget, [
    p ? { icon: 'folder', label: `Profil „${p.name}”`, action: () => openFolder('profile', p.id) } : null,
    p ? { icon: 'mods', label: 'Jego mody', action: () => openFolder('mods', p.id) } : null,
    p ? { icon: 'globe', label: 'Jego światy', action: () => openFolder('saves', p.id) } : null,
    p ? null : undefined,
    { icon: 'folder', label: 'Wszystkie profile', action: () => openFolder('profiles') },
    { icon: 'folder', label: 'Dane gry (wersje, biblioteki, assety)', action: () => openFolder('data') },
    { icon: 'folder', label: 'Launcher (ustawienia, logi)', action: () => openFolder('launcher') },
  ].filter((x) => x !== undefined));
});

// ---------- long tasks ----------

/** Run a launcher task that downloads files (modpack import): blocks Play,
 *  shows progress in the log drawer and the status bar. */
export async function withPreparing(message, fn) {
  if (state.preparing || state.gameRunning) return undefined;
  state.preparing = true;
  state.preparingProfile = null;
  state.lastError = false;
  $('play-msg').textContent = message;
  showProgress({ label: 'Przygotowywanie…', filesDone: 0, filesTotal: 0, bytesDone: 0, bytesTotal: 0 });
  setLogOpen(true);
  renderAll();
  try {
    return await fn();
  } catch (e) {
    const cancelled = errKind(e) === 'cancelled';
    state.lastError = !cancelled;
    $('play-msg').textContent = cancelled ? 'Anulowano.' : errText(e);
    throw e;
  } finally {
    state.preparing = false;
    state.cancelling = false;
    hideProgress();
    renderAll();
  }
}

// ---------- play ----------

export async function play(profileId) {
  const msg = $('play-msg');
  const p = state.profiles.find((x) => x.id === profileId);
  if (!p || state.preparing || state.gameRunning) return;
  if (state.settings?.selectedProfile !== p.id) await selectProfile(p.id);

  if (!state.eula.accepted) {
    const ok = await askEula().then(afterEula);
    if (!ok) {
      toast('Bez akceptacji EULA gra nie zostanie pobrana ani uruchomiona.', 'warn');
      return;
    }
  }
  if (!state.account.signedIn) {
    // Logging in is the only thing left: open the guide on that step.
    openSetup();
    return;
  }

  state.preparing = true;
  state.preparingProfile = p.id;
  state.lastError = false;
  msg.textContent = `Przygotowywanie profilu „${p.name}”…`;
  logEl.replaceChildren();
  $('log-count').textContent = '';
  showProgress({ label: 'Przygotowywanie…', filesDone: 0, filesTotal: 0, bytesDone: 0, bytesTotal: 0 });
  renderAll();
  try {
    await call('play', { profileId: p.id });
    msg.textContent = `Uruchomiono „${p.name}” (${p.versionId}, ${loaderText(p)}).`;
    await loadProfiles();
    loadVersions(false);
  } catch (e) {
    const kind = errKind(e);
    if (kind === 'cancelled') {
      msg.textContent = 'Anulowano pobieranie.';
      toast('Anulowano pobieranie. Sprawdzone pliki zostają: przy następnym uruchomieniu launcher pobierze tylko resztę.', 'info', 9000);
      return;
    }
    state.lastError = true;
    msg.textContent = errText(e);
    toast(errText(e), 'error', 15000, { label: 'Pokaż log', fn: showLog });
    if (kind === 'eula') afterEula(false);
    if (kind === 'not_signed_in' || kind === 'session_expired' || kind === 'no_ownership') {
      state.account = await call('account_status').catch(() => ({ signedIn: false }));
    }
    setLogOpen(true);
  } finally {
    state.preparing = false;
    state.cancelling = false;
    state.preparingProfile = null;
    hideProgress();
    renderAll();
  }
}

// ---------- settings ----------

const SETTINGS_TABS = ['account', 'game', 'perf', 'data'];

function selectSettingsTab(name, focus = false) {
  for (const t of SETTINGS_TABS) {
    const on = t === name;
    $(`stab-${t}`).setAttribute('aria-selected', String(on));
    $(`stab-${t}`).tabIndex = on ? 0 : -1;
    $(`spanel-${t}`).hidden = !on;
  }
  $('settings-actions').hidden = name === 'data';
  if (focus) $(`stab-${name}`).focus();
}

export function openSettingsTab(name) {
  if (state.view !== 'settings') navigate('settings');
  selectSettingsTab(name);
}

for (const t of SETTINGS_TABS) {
  $(`stab-${t}`).addEventListener('click', () => selectSettingsTab(t));
  $(`stab-${t}`).addEventListener('keydown', (ev) => {
    const i = SETTINGS_TABS.indexOf(t);
    if (ev.key === 'ArrowRight') { ev.preventDefault(); selectSettingsTab(SETTINGS_TABS[(i + 1) % SETTINGS_TABS.length], true); }
    if (ev.key === 'ArrowLeft') { ev.preventDefault(); selectSettingsTab(SETTINGS_TABS[(i - 1 + SETTINGS_TABS.length) % SETTINGS_TABS.length], true); }
  });
}

function setDirty(dirty) {
  state.settingsDirty = dirty;
  const msg = $('settings-msg');
  $('btn-revert').hidden = !dirty;
  // The save bar only sticks to the bottom while there is something to save.
  $('settings-actions').classList.toggle('is-dirty', dirty);
  if (dirty) {
    msg.className = 'form-msg dirty';
    msg.textContent = 'Masz niezapisane zmiany.';
  }
}

function fillSettingsForm() {
  const s = state.settings;
  if (!s) return;
  state.draft.gameDir = s.gameDir;
  state.draft.javaPath = s.javaPath;
  $('in-mem-min').value = s.memoryMinMb;
  $('in-mem-max').value = s.memoryMaxMb;
  $('range-mem-max').value = Math.min(16384, s.memoryMaxMb);
  $('in-jvm').value = s.jvmArgs || '';
  $('settings-msg').textContent = '';
  for (const id of ['in-mem-min', 'in-mem-max', 'in-jvm']) $(id).removeAttribute('aria-invalid');
  renderDraftPaths();
  setDirty(false);
}

function renderDraftPaths() {
  const def = state.info?.defaultGameDir;
  $('in-game-dir').value = state.draft.gameDir || def || '';
  $('game-dir-hint').textContent = state.draft.gameDir
    ? 'Własny katalog danych.'
    : `Domyślna lokalizacja dla tego systemu${def ? '' : ' (nie udało się jej ustalić — wybierz katalog)'}.`;
  $('in-java').value = state.draft.javaPath || '';
  $('java-hint').textContent = state.draft.javaPath
    ? 'Używana będzie wskazana instalacja Javy. Upewnij się, że jej wersja odpowiada wymaganiom wersji gry profilu.'
    : state.info?.officialJavaAvailable
      ? 'Launcher pobierze oficjalną Javę od Mojang w wersji wymaganej przez wersję gry profilu. Zalecane.'
      : 'Mojang nie udostępnia Javy dla tej platformy — wskaż własną instalację.';
}

for (const id of ['in-mem-min', 'in-mem-max', 'in-jvm', 'range-mem-max']) {
  $(id).addEventListener('input', () => setDirty(true));
}
$('range-mem-max').addEventListener('input', (e) => { $('in-mem-max').value = e.target.value; });
$('in-mem-max').addEventListener('input', (e) => { $('range-mem-max').value = Math.min(16384, Number(e.target.value) || 0); });
$('btn-revert').addEventListener('click', () => fillSettingsForm());

$('btn-pick-dir').addEventListener('click', async () => {
  try {
    const p = await call('pick_game_dir');
    if (p) { state.draft.gameDir = p; renderDraftPaths(); setDirty(true); }
  } catch (e) { toast(errText(e), 'error'); }
});
$('btn-default-dir').addEventListener('click', () => { state.draft.gameDir = null; renderDraftPaths(); setDirty(true); });
$('btn-pick-java').addEventListener('click', async () => {
  try {
    const p = await call('pick_java_path');
    if (p) { state.draft.javaPath = p; renderDraftPaths(); setDirty(true); }
  } catch (e) { toast(errText(e), 'error'); }
});
$('btn-auto-java').addEventListener('click', () => { state.draft.javaPath = null; renderDraftPaths(); setDirty(true); });

$('settings-form').addEventListener('submit', async (ev) => {
  ev.preventDefault();
  const msg = $('settings-msg');
  const min = Number($('in-mem-min').value);
  const max = Number($('in-mem-max').value);
  $('in-mem-min').setAttribute('aria-invalid', String(!Number.isInteger(min)));
  $('in-mem-max').setAttribute('aria-invalid', String(!Number.isInteger(max)));
  try {
    await saveSettings({
      gameDir: state.draft.gameDir || null,
      javaPath: state.draft.javaPath || null,
      memoryMinMb: min,
      memoryMaxMb: max,
      jvmArgs: $('in-jvm').value,
    });
    setDirty(false);
    msg.className = 'form-msg ok-text';
    msg.textContent = 'Zapisano ustawienia.';
    for (const id of ['in-mem-min', 'in-mem-max', 'in-jvm']) $(id).removeAttribute('aria-invalid');
    loadVersions(false);
  } catch (e) {
    msg.className = 'form-msg err-text';
    const text = errText(e);
    msg.textContent = text;
    if (/JVM|argument/i.test(text)) { $('in-jvm').setAttribute('aria-invalid', 'true'); selectSettingsTab('perf'); }
    if (/pamię/i.test(text)) { $('in-mem-min').setAttribute('aria-invalid', 'true'); $('in-mem-max').setAttribute('aria-invalid', 'true'); selectSettingsTab('perf'); }
  }
  renderAll();
});

function showUpdateNotice(u) {
  if (u.kind === 'offer') {
    toast(u.text, 'info', 0, { label: 'Zaktualizuj teraz', fn: () => runUpdate(u.version) });
  } else if (u.kind === 'manual') {
    toast(u.text, 'info', 0, { label: 'Otwórz GitHub', fn: () => call('open_link', { kind: 'releases' }).catch(() => {}) });
  } else if (u.kind === 'failed' && u.text) {
    toast(u.text, 'error', 0, { label: 'Otwórz GitHub', fn: () => call('open_link', { kind: 'releases' }).catch(() => {}) });
  }
}

async function runUpdate(version) {
  if (state.preparing || state.gameRunning) { toast('Zamknij grę przed aktualizacją launchera.', 'warn'); return; }
  const err = await installUpdate(version);
  hideSplash();
  if (err) toast(err, 'error', 0);
}

$('chk-auto-update').addEventListener('change', async (e) => {
  try {
    await saveSettings({ autoUpdate: e.target.checked });
    toast(e.target.checked ? 'Zapisano: aktualizacje będą instalowane automatycznie przy starcie.' : 'Zapisano: launcher tylko powiadomi o nowej wersji.', 'info', 3500);
  } catch (err) {
    e.target.checked = !e.target.checked;
    toast(errText(err), 'error');
  }
});

$('btn-check-update').addEventListener('click', async (e) => {
  const btn = e.currentTarget;
  const msg = $('update-msg');
  btn.disabled = true;
  msg.textContent = 'Sprawdzanie…';
  try {
    const info = await call('check_update');
    if (!info.available) msg.textContent = `Masz najnowszą wersję (${info.current}).`;
    else if (!info.canInstall) { msg.textContent = `Dostępna wersja ${info.version}. ${info.reason || ''}`; }
    else { msg.textContent = `Dostępna wersja ${info.version}.`; showUpdateNotice({ kind: 'offer', version: info.version, text: `Dostępna jest nowa wersja Torchy ${info.version} (masz ${info.current}).` }); }
  } catch (err) {
    msg.textContent = errText(err);
  } finally {
    btn.disabled = false;
  }
});

$('chk-notifications').addEventListener('change', async (e) => {
  try {
    await saveSettings({ notifications: e.target.checked });
    toast(e.target.checked ? 'Zapisano: powiadomienia włączone.' : 'Zapisano: powiadomienia wyłączone.', 'info', 3000);
  } catch (err) {
    e.target.checked = !e.target.checked;
    toast(errText(err), 'error');
  }
});

/**
 * A small campfire along the bottom of the Tryb Torchy box: it burns (looping) for as long
 * as the mode is on and goes out when it is switched off. Built once; CSS does the motion.
 */
function buildTorchyFire() {
  const box = document.querySelector('.torchy-mode');
  if (!box || box.querySelector('.tm-fire')) return;
  const fire = el('span', { class: 'tm-fire', 'aria-hidden': 'true' });
  const rnd = (a, b) => a + Math.random() * (b - a);
  // Flame tongues: tallest under the switch on the left, lower towards the right.
  for (let x = 1; x < 97; x += rnd(4.5, 7)) {
    const near = Math.max(0, 1 - x / 70);
    const tongue = el('span', { class: `tm-tongue tm-tongue-${1 + Math.floor(Math.random() * 3)}` });
    tongue.style.setProperty('--x', `${x.toFixed(1)}%`);
    tongue.style.setProperty('--w', `${Math.round(rnd(7, 11))}px`);
    tongue.style.setProperty('--h', `${Math.round(8 + near * 11 + rnd(0, 6))}px`);
    tongue.style.setProperty('--dur', `${rnd(0.45, 0.9).toFixed(2)}s`);
    tongue.style.setProperty('--delay', `${(-rnd(0, 1)).toFixed(2)}s`);
    fire.append(tongue);
  }
  // A few sparks drifting up out of the flames.
  const colors = ['#fff1c4', '#ffd166', '#ffb347', '#ff7a2a'];
  for (let i = 0; i < 9; i++) {
    const ember = el('span', { class: 'tm-ember' });
    ember.style.setProperty('--x', `${rnd(3, 80).toFixed(1)}%`);
    ember.style.setProperty('--size', `${Math.round(rnd(2, 4))}px`);
    ember.style.setProperty('--rise', `${Math.round(rnd(28, 52))}px`);
    ember.style.setProperty('--drift', `${Math.round(rnd(-10, 10))}px`);
    ember.style.setProperty('--c', colors[i % colors.length]);
    ember.style.setProperty('--dur', `${rnd(1.4, 2.4).toFixed(2)}s`);
    ember.style.setProperty('--delay', `${(-rnd(0, 2.4)).toFixed(2)}s`);
    fire.append(ember);
  }
  box.prepend(fire);
}

/** Light or put out the Tryb Torchy fire; `ignite` adds the flare used when the user switches it on. */
function setTorchyLit(on, ignite = false) {
  const box = document.querySelector('.torchy-mode');
  if (!box) return;
  buildTorchyFire();
  box.classList.toggle('lit', on);
  if (on && ignite && !window.matchMedia('(prefers-reduced-motion: reduce)').matches) {
    box.classList.remove('igniting');
    void box.offsetWidth; // restart the flare when toggled quickly
    box.classList.add('igniting');
    clearTimeout(box.igniteTimer);
    box.igniteTimer = setTimeout(() => box.classList.remove('igniting'), 900);
  }
}

// Tryb Torchy: the launcher adds Torchy Client to Fabric profiles of the supported version before launch.
$('chk-torchy-mode').addEventListener('change', async (e) => {
  setTorchyLit(e.target.checked, e.target.checked);
  try {
    await saveSettings({ torchyMode: e.target.checked });
    const mc = state.info?.torchyMod?.minecraft || '';
    toast(e.target.checked
      ? `Tryb Torchy włączony. Torchy Client uruchomi się z profilami Fabric ${mc}.`
      : 'Tryb Torchy wyłączony. Przy następnym uruchomieniu launcher usunie Torchy Client z profilu.', 'info', 4500);
    renderAll();
  } catch (err) {
    e.target.checked = !e.target.checked;
    setTorchyLit(e.target.checked);
    toast(errText(err), 'error');
  }
});

$('chk-version-art').addEventListener('change', async (e) => {
  try {
    await saveSettings({ versionArt: e.target.checked });
    if (!e.target.checked) await call('clear_version_art').catch(() => {});
    toast(e.target.checked ? 'Zapisano: kafelki wersji pokażą grafiki z ogłoszeń Mojang.' : 'Zapisano: pobrane grafiki usunięto, launcher nie będzie ich pobierał.', 'info', 4000);
  } catch (err) { toast(errText(err), 'error'); }
  resetVersionArt();
  renderAll();
});

for (const [id, key] of [['chk-snapshots', 'showSnapshots'], ['chk-historical', 'showHistorical']]) {
  $(id).addEventListener('change', async (e) => {
    try {
      await saveSettings({ [key]: e.target.checked });
      toast(e.target.checked ? 'Zapisano: lista wersji pokaże więcej pozycji.' : 'Zapisano.', 'info', 3000);
    } catch (err) { toast(errText(err), 'error'); }
    renderAll();
  });
}

$('btn-reset').addEventListener('click', async () => {
  const ok = await confirmDialog('Przywrócić ustawienia domyślne?', 'Plik ustawień launchera zostanie usunięty. Profile, logowanie i zgoda na EULA pozostaną bez zmian.', 'Przywróć');
  if (!ok) return;
  try {
    state.settings = await call('reset_settings');
    state.info = await call('app_info');
    fillSettingsForm();
    toast('Przywrócono ustawienia domyślne.');
    loadVersions(false);
  } catch (e) { toast(errText(e), 'error'); }
  renderAll();
});

$('btn-delete-all').addEventListener('click', async () => {
  const ok = await confirmDialog('Usunąć wszystkie dane launchera?',
    'Zostaną usunięte: ustawienia, potwierdzenie EULA, zapamiętane logowanie i log uruchomienia. Profile i pliki gry pozostaną. Tej operacji nie można cofnąć.', 'Usuń dane');
  if (!ok) return;
  try {
    await call('delete_all_data');
    [state.settings, state.eula, state.account, state.info] = await Promise.all([
      call('get_settings'), call('eula_status'), call('account_status'), call('app_info'),
    ]);
    fillSettingsForm();
    logEl.replaceChildren();
    toast('Usunięto dane launchera.');
  } catch (e) { toast(errText(e), 'error'); }
  renderAll();
});

// ---------- view controls ----------

$('btn-new-profile').addEventListener('click', () => newProfile(state.pfVersion ? latestInGroup(state.pfVersion) : undefined));
$('btn-import-pack').addEventListener('click', () => importPack());
$('sb-log').addEventListener('click', () => setLogOpen($('log-drawer').hidden, true));
$('btn-close-log').addEventListener('click', () => setLogOpen(false, true));
$('btn-cancel-prepare').addEventListener('click', cancelPrepare);
$('btn-copy-log').addEventListener('click', async () => {
  try {
    await navigator.clipboard.writeText(logEl.textContent);
    toast('Skopiowano log (token dostępu jest w nim ukryty).');
  } catch {
    const range = document.createRange();
    range.selectNodeContents(logEl);
    const sel = window.getSelection();
    sel.removeAllRanges();
    sel.addRange(range);
    toast('Zaznaczono log — skopiuj go skrótem klawiszowym.', 'warn');
  }
});

// ---------- events from Rust ----------

on(EV.progress, showProgress);
on(EV.log, appendLog);
on(EV.account, (info) => { state.account = info; renderAll(); if (info.warning && !info.signedIn) toast(info.warning, 'warn', 12000); });
on(EV.game, (g) => {
  state.gameRunning = g.running;
  state.runningProfile = g.running ? g.profileId : null;
  if (!g.running) {
    const clean = g.exitCode === 0 || g.exitCode === null;
    state.lastError = !clean;
    $('play-msg').textContent = clean
      ? 'Gra została zamknięta.'
      : `Gra zakończyła się z kodem ${g.exitCode}. Szczegóły w logu i w folderze crash-reports profilu.`;
    if (!clean) toast(`Gra zakończyła się błędem (kod ${g.exitCode}).`, 'error', 15000, { label: 'Pokaż log', fn: showLog });
    // Play time was just saved by the launcher.
    loadProfiles().then(renderAll);
  }
  renderAll();
});

// ---------- start ----------

async function init() {
  setupWindowControls();
  setupSmoothScroll();
  setupNavInk();
  renderShortcutList($('shortcut-list'));
  setupShortcuts({
    canPlay: () => state.view === 'home' && !$('btn-home-play').disabled,
    play: homePlay,
    newProfile: () => { if (!state.preparing) newProfile(); },
    log: () => setLogOpen($('log-drawer').hidden, true),
    settings: () => go('settings'),
    home: () => go('home'),
    profiles: () => go('play'),
    cosmetics: () => go('cosmetics'),
  });
  if (!inTauri) {
    $('home-status').textContent = 'Podgląd bez Tauri';
    toast('To jest podgląd interfejsu poza aplikacją — funkcje launchera działają tylko w Torchy (Tauri).', 'warn', 0);
    state.settings = { showSnapshots: false, showHistorical: false, memoryMinMb: 512, memoryMaxMb: 2048, jvmArgs: '' };
    window.__torchyPreview = {
      setVersions(list) { state.versions = list; renderAll(); },
      setProfiles(list, selected) { state.profiles = list; state.settings.selectedProfile = selected; renderAll(); },
    };
    // #demo (and #demo/<section>): sample versions and profiles for screenshots of the UI outside Tauri.
    const demo = /^#demo(?:\/(\w+))?/.exec(location.hash);
    if (demo) {
      const vs = ['26.3', '26.2', '26.1', '1.21.11', '1.21.4', '1.20.1',
        ...Array.from({ length: 19 }, (_, i) => `1.${19 - i}`), '1.0']
        .map((id) => ({ id, kind: 'release', releaseTime: '2026-11-18T10:00:00Z' }));
      state.versions = { latestRelease: '26.3', latestSnapshot: '26.4-snapshot-1', versions: vs };
      state.profiles = [
        { id: 'a', name: 'Survival z ekipą', versionId: '26.3', loader: { kind: 'fabric' }, lastPlayed: Date.now() - 3600e3 },
        { id: 'b', name: 'PvP 1.8.9', versionId: '1.8.9', loader: { kind: 'vanilla' } },
      ];
      state.settings.selectedProfile = 'a';
      state.info = { version: '0.2.0', torchyMod: { available: true, version: '2.0.0', minecraft: '26.3' } };
      document.querySelectorAll('.toast').forEach((t) => t.remove());
      $('splash').hidden = true;
      document.body.classList.remove('splash-on');
      if (demo[1] === 'setup') openSetup();
      else if (demo[1] === 'newprofile') newProfile();
      else if (demo[1]) go(demo[1]);
    }
    renderAll();
    hideSplash();
    if (demo) document.getAnimations().forEach((an) => { try { an.finish(); } catch { /* infinite */ } });
    // #demo/ignite: the Tryb Torchy embers frozen mid-flight, for a screenshot.
    if (demo?.[1] === 'ignite') {
      setTorchyLit(true, true);
      document.getAnimations().forEach((an) => { an.pause(); an.currentTime = 1700; });
    }
    return;
  }
  try {
    [state.info, state.settings, state.eula, state.profiles] = await Promise.all([
      call('app_info'), call('get_settings'), call('eula_status'), call('list_profiles'),
    ]);
    for (const line of await call('get_log')) appendLog(line);
  } catch (e) {
    toast(errText(e), 'error', 0);
  }
  renderAll();
  const update = await startupUpdate(state.settings?.autoUpdate !== false);
  setSplash('Wczytuję profile i wersje…');
  hideSplash();
  if (update) showUpdateNotice(update);
  loadVersions(false);
  try {
    state.account = await call('restore_session');
    if (state.account.warning) toast(state.account.warning, 'warn', 12000);
  } catch (e) {
    toast(`Nie udało się przywrócić sesji: ${errText(e)}`, 'warn', 12000);
  }
  renderAll();
  // Show the guide once on the first start while something is missing.
  try {
    if (setupRemaining().length && !localStorage.getItem('torchy.setupSeen')) {
      localStorage.setItem('torchy.setupSeen', '1');
      openSetup();
    }
  } catch { /* storage unavailable: skip the automatic guide */ }
}

init();
