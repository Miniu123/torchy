// Mods of a profile: installed list (toggle, remove, update) and Modrinth
// browser with automatic required dependencies.

import { call, errText } from './api.js';
import { state, el, toast, navigate, loaderText } from './app.js';
import { confirmDialog, chooseInDialog } from './dialogs.js';
import { icon as svgIcon } from './icons.js';

const $ = (id) => document.getElementById(id);

const mv = {
  profile: null,
  installed: [],
  updates: new Map(), // projectId → update
  results: [],
  total: 0,
  query: '',
  sort: 'relevance',
  searched: false,
  busy: false,
};

function fmtCount(n) {
  if (n >= 1e6) return `${(n / 1e6).toFixed(1).replace('.0', '')} mln`;
  if (n >= 1e3) return `${Math.round(n / 1e3)} tys.`;
  return String(n);
}

function fmtSize(b) {
  return b >= 1048576 ? `${(b / 1048576).toFixed(1)} MB` : `${Math.max(1, Math.round(b / 1024))} KB`;
}

function icon(url, name) {
  if (url) return el('img', { class: 'mod-icon', src: url, alt: '', loading: 'lazy', referrerpolicy: 'no-referrer' });
  return el('span', { class: 'mod-icon', 'aria-hidden': 'true' }, (name || '?').slice(0, 1).toUpperCase());
}

function installedIds() {
  return new Set(mv.installed.filter((m) => m.info).map((m) => m.info.projectId));
}

export function modsProfileId() {
  return mv.profile?.id || null;
}

export async function openModsView(profile, returnTo = 'play') {
  state.modsReturn = returnTo;
  $('mods-back-label').textContent = returnTo === 'profile' ? profile.name : 'Profile';
  mv.profile = profile;
  mv.updates.clear();
  mv.results = [];
  mv.total = 0;
  mv.searched = false;
  $('mods-title').textContent = `Mody — ${profile.name}`;
  $('mods-sub').textContent = `Minecraft ${profile.versionId} · ${loaderText(profile)}. Mody trafiają do folderu mods tego profilu.`;
  $('updates-msg').textContent = '';
  $('search-msg').textContent = '';
  $('search-results').replaceChildren();
  $('btn-more').hidden = true;
  selectTab('installed', false);
  navigate('mods');
  await refreshInstalled();
}

function selectTab(which, focus = true) {
  for (const [tab, panel, name] of [['tab-installed', 'panel-installed', 'installed'], ['tab-browse', 'panel-browse', 'browse']]) {
    const on = name === which;
    $(tab).setAttribute('aria-selected', String(on));
    $(tab).tabIndex = on ? 0 : -1;
    $(panel).hidden = !on;
  }
  if (focus) $(which === 'installed' ? 'tab-installed' : 'tab-browse').focus();
  if (which === 'browse' && !mv.searched) runSearch(true);
}

async function refreshInstalled() {
  if (!mv.profile) return;
  try {
    mv.installed = await call('list_mods', { profileId: mv.profile.id });
  } catch (e) {
    toast(errText(e), 'error');
    mv.installed = [];
  }
  renderInstalled();
  renderResults();
}

function busyGuard() {
  if (state.gameRunning || state.preparing) {
    toast('Zamknij grę, zanim zmienisz mody.', 'warn');
    return true;
  }
  return false;
}

function renderInstalled() {
  const list = $('installed-list');
  $('installed-count').textContent = mv.installed.length ? `(${mv.installed.length})` : '';
  if (!mv.installed.length) {
    list.replaceChildren(el('li', { class: 'profiles-empty' },
      el('p', {}, 'Brak modów w tym profilu. Znajdź je w zakładce „Przeglądaj Modrinth” albo wrzuć pliki .jar do folderu mods.'),
      el('button', { class: 'btn btn-primary btn-small', onclick: () => selectTab('browse') }, 'Przeglądaj Modrinth')));
    return;
  }
  list.replaceChildren(...mv.installed.map((m) => {
    const info = m.info;
    const title = info ? info.title : m.filename;
    const upd = info ? mv.updates.get(info.projectId) : null;
    const toggleId = `mod-toggle-${m.filename.replace(/[^a-z0-9]/gi, '_')}`;
    return el('li', { class: `mod-row${m.enabled ? '' : ' is-disabled'}` },
      icon(info?.iconUrl, title),
      el('div', {},
        el('div', { class: 'mod-title' }, title, info ? el('small', {}, info.versionNumber) : null),
        el('div', { class: 'mod-meta' }, `${m.filename} · ${fmtSize(m.size)}`),
        el('div', { class: 'mod-badges' },
          !info ? el('span', { class: 'pill manual' }, 'dodany ręcznie') : null,
          info?.dependency ? el('span', { class: 'pill dep' }, 'zależność') : null,
          m.requiredBy.length ? el('span', { class: 'pill' }, `wymagany przez: ${m.requiredBy.join(', ')}`) : null,
          upd ? el('span', { class: 'pill update' }, `aktualizacja: ${upd.versionNumber}`) : null)),
      el('div', { class: 'mod-controls' },
        upd ? el('button', { class: 'btn btn-primary', onclick: () => installFlow(info.projectId, upd.versionId, `Aktualizacja: ${title}`) }, 'Aktualizuj') : null,
        el('label', { class: 'switch', for: toggleId },
          el('input', { type: 'checkbox', role: 'switch', id: toggleId, checked: m.enabled || undefined, onclick: (ev) => toggle(m, ev.currentTarget) }),
          el('span', { class: 'switch-track', 'aria-hidden': 'true' }),
          el('span', { class: 'switch-text' }, m.enabled ? 'Włączony' : 'Wyłączony')),
        el('button', { class: 'btn', 'aria-label': `Usuń ${title}`, onclick: () => removeMod(m, title) }, 'Usuń')));
  }));
}

async function toggle(m, box) {
  if (busyGuard()) { box.checked = m.enabled; return; }
  try {
    await call('set_mod_enabled', { profileId: mv.profile.id, filename: m.filename, enabled: box.checked });
  } catch (e) { toast(errText(e), 'error'); }
  await refreshInstalled();
}

async function removeMod(m, title) {
  if (busyGuard()) return;
  const warn = m.requiredBy.length ? ` Uwaga: wymagają go ${m.requiredBy.join(', ')} — bez niego mogą przestać działać.` : '';
  const ok = await confirmDialog(`Usunąć „${title}”?`, `Plik zostanie przeniesiony do kosza systemowego.${warn}`, 'Przenieś do kosza');
  if (!ok) return;
  try {
    await call('remove_mod', { profileId: mv.profile.id, filename: m.filename });
    toast(`Usunięto „${title}”.`);
  } catch (e) { toast(errText(e), 'error'); }
  await refreshInstalled();
}

async function checkUpdates() {
  const btn = $('btn-check-updates');
  btn.disabled = true;
  $('updates-msg').textContent = 'Sprawdzanie…';
  try {
    const list = await call('check_mod_updates', { profileId: mv.profile.id });
    mv.updates = new Map(list.map((u) => [u.projectId, u]));
    $('updates-msg').textContent = list.length ? `Dostępne aktualizacje: ${list.length} — kliknij „Aktualizuj” przy modzie.` : 'Wszystkie mody z Modrinth są aktualne.';
  } catch (e) {
    $('updates-msg').textContent = errText(e);
  } finally {
    btn.disabled = false;
  }
  renderInstalled();
}

// ---------- browse ----------

async function runSearch(reset) {
  if (!mv.profile || mv.busy) return;
  mv.busy = true;
  mv.searched = true;
  if (reset) { mv.results = []; mv.total = 0; }
  $('search-msg').textContent = 'Szukanie…';
  $('btn-more').hidden = true;
  try {
    const r = await call('search_mods', {
      profileId: mv.profile.id, query: mv.query, sort: mv.query ? mv.sort : (mv.sort === 'relevance' ? 'downloads' : mv.sort), offset: mv.results.length,
    });
    mv.results = mv.results.concat(r.hits);
    mv.total = r.totalHits;
    $('search-msg').textContent = mv.total
      ? `Znaleziono ${mv.total} modów zgodnych z ${mv.profile.versionId} / ${loaderText(mv.profile)}.`
      : 'Brak modów zgodnych z tą wersją gry i modloaderem.';
  } catch (e) {
    $('search-msg').textContent = errText(e);
  } finally {
    mv.busy = false;
  }
  renderResults();
}

function renderResults() {
  const ids = installedIds();
  $('search-results').replaceChildren(...mv.results.map((h) => {
    const has = ids.has(h.projectId);
    return el('li', { class: 'mod-row' },
      icon(h.iconUrl, h.title),
      el('div', {},
        el('div', { class: 'mod-title' }, h.title, h.author ? el('small', {}, `od ${h.author}`) : null),
        el('div', { class: 'mod-desc' }, h.description),
        el('div', { class: 'mod-meta' }, svgIcon('download'), ` ${fmtCount(h.downloads)}${h.clientSide === 'unsupported' ? ' · tylko serwer' : ''}`)),
      el('div', { class: 'mod-controls' },
        has
          ? el('span', { class: 'pill update' }, svgIcon('check'), ' zainstalowany')
          : el('button', { class: 'btn btn-primary', 'aria-label': `Zainstaluj ${h.title}`, onclick: (ev) => installFlow(h.projectId, null, h.title, ev.currentTarget) }, 'Zainstaluj')));
  }));
  $('btn-more').hidden = mv.results.length >= mv.total || !mv.results.length;
}

function planBody(plan) {
  const body = [];
  if (plan.items.length) {
    body.push(el('p', {}, 'Zostaną pobrane z Modrinth i sprawdzone sumami kontrolnymi:'));
    body.push(el('ul', { class: 'plan-list' }, plan.items.map((i) =>
      el('li', {},
        el('strong', {}, i.title), ` ${i.versionNumber}`, i.versionType !== 'release' ? el('span', { class: 'warn-text' }, ` (${i.versionType})`) : null,
        el('small', {}, `${i.reason} · ${fmtSize(i.size)}${i.replaces && i.replaces !== i.filename ? ` · zastąpi ${i.replaces}` : ''}`)))));
  }
  if (plan.alreadyInstalled.length) body.push(el('p', { class: 'muted' }, `Już zainstalowane: ${plan.alreadyInstalled.join(', ')}.`));
  for (const w of plan.warnings) body.push(el('p', { class: 'warn-text' }, w));
  return body;
}

async function installFlow(projectId, versionId, title, button) {
  if (busyGuard()) return;
  const label = button?.textContent;
  if (button) { button.disabled = true; button.textContent = 'Sprawdzanie…'; }
  try {
    const plan = await call('plan_mod_install', { profileId: mv.profile.id, projectId, versionId });
    if (!plan.items.length) {
      toast(`„${title}” jest już zainstalowany razem z zależnościami.`);
      return;
    }
    // A single mod without extra dependencies or warnings: install right away.
    const simple = plan.items.length === 1 && !plan.warnings.length && !plan.items[0].replaces;
    const ok = simple ? true : await confirmPlan(plan, title);
    if (!ok) return;
    if (button) button.textContent = 'Pobieranie…';
    const root = plan.items.find((i) => !i.isDependency)?.projectId || projectId;
    const done = await call('install_mods', { profileId: mv.profile.id, versionIds: plan.items.map((i) => i.versionId), rootProject: root });
    const deps = done.length - 1;
    toast(deps > 0 ? `Zainstalowano „${title}” i ${deps} ${deps === 1 ? 'wymagany mod' : 'wymagane mody'}.` : `Zainstalowano „${title}”.`);
    if (versionId) mv.updates.delete(projectId);
  } catch (e) {
    toast(errText(e), 'error', 12000);
  } finally {
    if (button) { button.disabled = false; button.textContent = label; }
  }
  await refreshInstalled();
}

function confirmPlan(plan, title) {
    const dlg = $('mod-plan-dialog');
    $('mp-plan-title').textContent = title;
    $('mp-plan-body').replaceChildren(...planBody(plan));
    $('mp-plan-ok').textContent = plan.items.length > 1 ? `Zainstaluj (${plan.items.length})` : 'Zainstaluj';
    const choice = chooseInDialog(dlg);
    $('mp-plan-ok').focus();
    return choice.then((v) => v === 'ok');
}

// ---------- wiring ----------

$('mods-back').addEventListener('click', () => navigate(state.modsReturn || 'play'));
$('mods-folder').addEventListener('click', () => {
  if (mv.profile) call('open_folder', { target: 'mods', profileId: mv.profile.id }).catch((e) => toast(errText(e), 'error'));
});
$('tab-installed').addEventListener('click', () => selectTab('installed'));
$('tab-browse').addEventListener('click', () => selectTab('browse'));
for (const id of ['tab-installed', 'tab-browse']) {
  $(id).addEventListener('keydown', (ev) => {
    if (ev.key === 'ArrowRight' || ev.key === 'ArrowLeft') {
      ev.preventDefault();
      selectTab(id === 'tab-installed' ? 'browse' : 'installed');
    }
  });
}
$('btn-check-updates').addEventListener('click', checkUpdates);
$('mod-search-form').addEventListener('submit', (ev) => {
  ev.preventDefault();
  mv.query = $('mod-query').value.trim();
  mv.sort = $('mod-sort').value;
  runSearch(true);
});
$('mod-sort').addEventListener('change', () => { mv.sort = $('mod-sort').value; runSearch(true); });
$('btn-more').addEventListener('click', () => runSearch(false));
