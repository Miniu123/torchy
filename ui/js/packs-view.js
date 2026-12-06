// Resource packs and shader packs of a profile: installed list (remove) and a
// Modrinth browser. Only the version made for the profile's Minecraft version
// is installed; the backend checks SHA-1 and SHA-512 of every file.

import { call, errText } from './api.js';
import { state, el, toast, navigate, loaderText } from './app.js';
import { confirmDialog } from './dialogs.js';
import { icon as svgIcon } from './icons.js';

const $ = (id) => document.getElementById(id);

const KINDS = {
  resourcepack: {
    title: 'Paczki zasobów', one: 'paczkę', folder: 'resourcepacks', folderLabel: 'Folder resourcepacks',
    empty: 'Brak paczek zasobów. Znajdź je w zakładce „Przeglądaj Modrinth” albo wrzuć pliki .zip do folderu resourcepacks.',
    after: 'Włączysz ją w grze: Opcje → Paczki zasobów.',
  },
  shader: {
    title: 'Shadery', one: 'shader', folder: 'shaderpacks', folderLabel: 'Folder shaderpacks',
    empty: 'Brak shaderów. Znajdź je w zakładce „Przeglądaj Modrinth” albo wrzuć pliki .zip do folderu shaderpacks.',
    after: 'Włączysz go w grze: Opcje → Ustawienia grafiki → Paczki shaderów.',
  },
};

const kv = {
  profile: null,
  kind: 'resourcepack',
  installed: [],
  results: [],
  total: 0,
  query: '',
  sort: 'relevance',
  searched: false,
  busy: false,
  installing: new Set(),
};

function fmtCount(n) {
  if (n >= 1e6) return `${(n / 1e6).toFixed(1).replace('.0', '')} mln`;
  if (n >= 1e3) return `${Math.round(n / 1e3)} tys.`;
  return String(n);
}

function fmtSize(b) {
  return b >= 1048576 ? `${(b / 1048576).toFixed(1)} MB` : `${Math.max(1, Math.round(b / 1024))} KB`;
}

function packIcon(url, name) {
  if (url) return el('img', { class: 'mod-icon', src: url, alt: '', loading: 'lazy', referrerpolicy: 'no-referrer' });
  return el('span', { class: 'mod-icon', 'aria-hidden': 'true' }, (name || '?').slice(0, 1).toUpperCase());
}

/** Shader packs need Iris (Fabric/Quilt) or Oculus (Forge/NeoForge); say so plainly. */
async function shaderNote(p) {
  const kind = p.loader?.kind || 'vanilla';
  const loaderMod = kind === 'forge' || kind === 'neoforge' ? 'Oculus' : 'Iris';
  if (kind === 'vanilla') {
    return 'Shadery wymagają moda Iris (Fabric/Quilt) lub Oculus (Forge/NeoForge). Ten profil nie ma modloadera — edytuj go i wybierz np. Fabric, potem zainstaluj Iris w zakładce Mody.';
  }
  try {
    const mods = await call('list_mods', { profileId: p.id });
    const has = mods.some((m) => /^(iris|oculus)/i.test(m.info?.title || m.filename));
    if (has) return null;
  } catch { /* the note is only a hint */ }
  return `Shadery wymagają moda ${loaderMod}. Nie widzę go w modach tego profilu — zainstaluj go w zakładce Mody (Modrinth).`;
}

export async function openPacksView(profile, kind) {
  kv.profile = profile;
  kv.kind = KINDS[kind] ? kind : 'resourcepack';
  kv.results = [];
  kv.total = 0;
  kv.searched = false;
  kv.query = '';
  const k = KINDS[kv.kind];
  $('packs-back-label').textContent = profile.name;
  $('packs-title').textContent = `${k.title} — ${profile.name}`;
  $('packs-sub').textContent = `Minecraft ${profile.versionId} · ${loaderText(profile)}. Pliki trafiają do folderu ${k.folder} tego profilu.`;
  $('packs-folder-label').textContent = k.folderLabel;
  $('packs-query').value = '';
  $('packs-query').placeholder = kv.kind === 'shader' ? 'Szukaj shaderów na Modrinth…' : 'Szukaj paczek zasobów na Modrinth…';
  $('packs-msg').textContent = '';
  $('packs-results').replaceChildren();
  $('packs-more').hidden = true;
  const note = $('packs-shader-note');
  note.hidden = true;
  if (kv.kind === 'shader') {
    shaderNote(profile).then((text) => {
      if (kv.profile !== profile || kv.kind !== 'shader') return;
      note.textContent = text || '';
      note.hidden = !text;
    });
  }
  selectTab('installed', false);
  navigate('packs');
  await refreshInstalled();
}

function selectTab(which, focus = true) {
  for (const name of ['installed', 'browse']) {
    const on = name === which;
    $(`ktab-${name}`).setAttribute('aria-selected', String(on));
    $(`ktab-${name}`).tabIndex = on ? 0 : -1;
    $(`kpanel-${name}`).hidden = !on;
    if (on && focus) $(`ktab-${name}`).focus();
  }
  if (which === 'browse' && !kv.searched) runSearch(true);
}

async function refreshInstalled() {
  if (!kv.profile) return;
  try {
    kv.installed = await call('list_packs', { profileId: kv.profile.id, kind: kv.kind });
  } catch (e) {
    toast(errText(e), 'error');
    kv.installed = [];
  }
  renderInstalled();
  renderResults();
}

function renderInstalled() {
  const list = $('packs-installed');
  const k = KINDS[kv.kind];
  $('packs-count').textContent = kv.installed.length ? `(${kv.installed.length})` : '';
  if (!kv.installed.length) {
    list.replaceChildren(el('li', { class: 'profiles-empty' },
      el('p', {}, k.empty),
      el('button', { class: 'btn btn-primary btn-small', onclick: () => selectTab('browse') }, 'Przeglądaj Modrinth')));
    return;
  }
  list.replaceChildren(...kv.installed.map((p) => {
    const info = p.info;
    const title = info ? info.title : p.filename;
    return el('li', { class: 'mod-row' },
      packIcon(info?.iconUrl, title),
      el('div', {},
        el('div', { class: 'mod-title' }, title, info ? el('small', {}, info.versionNumber) : null),
        el('div', { class: 'mod-meta' }, `${p.filename} · ${fmtSize(p.size)}`),
        el('div', { class: 'mod-badges' }, !info ? el('span', { class: 'pill manual' }, 'dodana ręcznie') : null)),
      el('div', { class: 'mod-controls' },
        el('button', { class: 'btn', 'aria-label': `Usuń ${title}`, onclick: () => removePack(p, title) }, 'Usuń')));
  }));
}

async function removePack(p, title) {
  const ok = await confirmDialog(`Usunąć „${title}”?`, 'Plik zostanie przeniesiony do kosza systemowego.', 'Przenieś do kosza');
  if (!ok) return;
  try {
    await call('remove_pack', { profileId: kv.profile.id, kind: kv.kind, filename: p.filename });
    toast(`Usunięto „${title}”.`);
  } catch (e) { toast(errText(e), 'error'); }
  await refreshInstalled();
}

async function runSearch(reset) {
  if (!kv.profile || kv.busy) return;
  kv.busy = true;
  kv.searched = true;
  if (reset) { kv.results = []; kv.total = 0; }
  $('packs-msg').textContent = 'Szukanie…';
  $('packs-more').hidden = true;
  try {
    const r = await call('search_packs', {
      profileId: kv.profile.id,
      kind: kv.kind,
      query: kv.query,
      sort: kv.query ? kv.sort : (kv.sort === 'relevance' ? 'downloads' : kv.sort),
      offset: kv.results.length,
    });
    kv.results = kv.results.concat(r.hits);
    kv.total = r.totalHits;
    const what = kv.kind === 'shader' ? 'shaderów' : 'paczek zasobów';
    $('packs-msg').textContent = kv.total
      ? `Znaleziono ${kv.total} ${what} dla Minecraft ${kv.profile.versionId}.`
      : `Brak ${what} dla Minecraft ${kv.profile.versionId}.`;
  } catch (e) {
    $('packs-msg').textContent = errText(e);
  } finally {
    kv.busy = false;
  }
  renderResults();
}

function renderResults() {
  const ids = new Set(kv.installed.filter((p) => p.info).map((p) => p.info.projectId));
  $('packs-results').replaceChildren(...kv.results.map((h) => {
    const has = ids.has(h.projectId);
    const busy = kv.installing.has(h.projectId);
    return el('li', { class: 'mod-row' },
      packIcon(h.iconUrl, h.title),
      el('div', {},
        el('div', { class: 'mod-title' }, h.title, h.author ? el('small', {}, `od ${h.author}`) : null),
        el('div', { class: 'mod-desc' }, h.description),
        el('div', { class: 'mod-meta' }, svgIcon('download'), ` ${fmtCount(h.downloads)}`)),
      el('div', { class: 'mod-controls' },
        has
          ? el('span', { class: 'pill update' }, svgIcon('check'), ' zainstalowana')
          : el('button', {
            class: 'btn btn-primary', disabled: busy || undefined,
            'aria-label': `Zainstaluj ${h.title}`,
            onclick: () => install(h),
          }, busy ? 'Pobieranie…' : 'Zainstaluj')));
  }));
  $('packs-more').hidden = kv.results.length >= kv.total || !kv.results.length;
}

async function install(h) {
  if (kv.installing.has(h.projectId)) return;
  const profile = kv.profile;
  const kind = kv.kind;
  kv.installing.add(h.projectId);
  renderResults();
  try {
    const entry = await call('install_pack', { profileId: profile.id, kind, projectId: h.projectId });
    toast(`Zainstalowano „${entry.title}” ${entry.versionNumber}. ${KINDS[kind].after}`, 'info', 7000);
  } catch (e) {
    toast(errText(e), 'error', 12000);
  } finally {
    kv.installing.delete(h.projectId);
  }
  if (kv.profile === profile && kv.kind === kind) await refreshInstalled();
}

// ---------- wiring ----------

$('packs-back').addEventListener('click', () => navigate('profile'));
$('packs-folder').addEventListener('click', () => {
  if (kv.profile) call('open_folder', { target: KINDS[kv.kind].folder, profileId: kv.profile.id }).catch((e) => toast(errText(e), 'error'));
});
for (const name of ['installed', 'browse']) {
  $(`ktab-${name}`).addEventListener('click', () => selectTab(name));
  $(`ktab-${name}`).addEventListener('keydown', (ev) => {
    if (ev.key === 'ArrowRight' || ev.key === 'ArrowLeft') {
      ev.preventDefault();
      selectTab(name === 'installed' ? 'browse' : 'installed');
    }
  });
}
$('packs-search-form').addEventListener('submit', (ev) => {
  ev.preventDefault();
  kv.query = $('packs-query').value.trim();
  kv.sort = $('packs-sort').value;
  runSearch(true);
});
$('packs-sort').addEventListener('change', () => { kv.sort = $('packs-sort').value; runSearch(true); });
$('packs-more').addEventListener('click', () => runSearch(false));
