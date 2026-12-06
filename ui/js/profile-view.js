// One profile: banner with Play, overview (stats + launch settings + notes),
// worlds with backups, and a shortcut to the mods view.

import { call, errText, inTauri } from './api.js';
import {
  state, el, toast, navigate, LOADER_LABEL, loaderText, play, stopGame, editProfile, duplicateProfile,
  deleteProfile, profileFolderMenu, selectProfile, fmtDay, fmtBytes, fmtDuration, fmtAgo, profileTheme, plural, profileArt,
} from './app.js';
import { openMenu } from './menu.js';
import { confirmDialog } from './dialogs.js';
import { openModsView } from './mods-view.js';
import { icon, setIconText } from './icons.js';
import { customIcon, chooseIcon, iconMenuItems } from './profile-icons.js';

const $ = (id) => document.getElementById(id);
const TABS = ['overview', 'worlds', 'mods'];

const pv = {
  id: null,
  tab: 'overview',
  details: null, // from profile_details, for pv.id
  loading: false,
  busy: new Set(), // world folders / backup files with a running action
  shown: false, // details are refreshed each time the view is entered
};

export function profileViewId() {
  return pv.id;
}

export function openProfileView(id, tab = 'overview') {
  if (pv.id !== id) pv.details = null;
  pv.id = id;
  pv.tab = TABS.includes(tab) ? tab : 'overview';
  pv.shown = false;
  navigate('profile');
}

async function loadDetails() {
  const id = pv.id;
  if (!id || !inTauri) return;
  pv.loading = true;
  try {
    const d = await call('profile_details', { id });
    if (id === pv.id) pv.details = d;
  } catch (e) {
    if (id === pv.id) toast(errText(e), 'error');
  } finally {
    pv.loading = false;
    if (id === pv.id) renderProfileView();
  }
}

function current() {
  return state.profiles.find((p) => p.id === pv.id) || null;
}

function selectTab(name, focus = false) {
  pv.tab = name;
  for (const t of TABS) {
    const on = t === name;
    const tab = $(`ptab-${t}`);
    tab.setAttribute('aria-selected', String(on));
    tab.tabIndex = on ? 0 : -1;
    $(`ppanel-${t}`).hidden = !on;
    if (on && focus) tab.focus();
  }
}

for (const t of TABS) {
  $(`ptab-${t}`).addEventListener('click', () => selectTab(t));
  $(`ptab-${t}`).addEventListener('keydown', (ev) => {
    const i = TABS.indexOf(t);
    const next = { ArrowRight: i + 1, ArrowLeft: i - 1, Home: 0, End: TABS.length - 1 }[ev.key];
    if (next === undefined) return;
    ev.preventDefault();
    selectTab(TABS[(next + TABS.length) % TABS.length], true);
  });
}

function stat(label, value, small) {
  return el('div', {}, el('dt', {}, label), el('dd', {}, value, small ? el('small', {}, ` ${small}`) : null));
}

function row(label, value) {
  return [el('dt', {}, label), el('dd', {}, value)];
}

function renderBanner(p) {
  const banner = $('pv-banner');
  const theme = profileTheme(p);
  const key = `${p.id}|${theme}|${p.cover || ''}|${p.versionId}`;
  if (banner.dataset.key !== key) {
    banner.querySelector('.pv-cover')?.remove();
    banner.prepend(profileArt(p, 'banner', 'pv-cover', 160, 40));
    banner.dataset.key = key;
  }
  const iconKey = `${p.id}:${p.icon || ''}`;
  if (banner.dataset.icon !== iconKey) {
    $('pv-icon').replaceChildren(customIcon(p, 'own-icon') || icon('plus'));
    $('pv-icon').classList.toggle('empty', !p.icon);
    $('pv-icon').setAttribute('aria-label', p.icon ? `Zmień ikonę profilu ${p.name}` : `Dodaj własną ikonę profilu ${p.name}`);
    $('pv-icon').title = p.icon ? 'Zmień ikonę (z pliku)' : 'Dodaj własną ikonę z pliku';
    banner.dataset.icon = iconKey;
  }
  const active = p.id === state.settings?.selectedProfile;
  $('pv-kicker').textContent = [p.group ? p.group.toUpperCase() : 'PROFIL', active ? 'AKTYWNY' : ''].filter(Boolean).join(' · ');
  $('pv-meta').replaceChildren(el('i', { class: `lp-icon lp-${p.loader?.kind || 'vanilla'}`, 'aria-hidden': 'true' }), ` Minecraft ${p.versionId} · ${loaderText(p)}`);

  const running = state.gameRunning && state.runningProfile === p.id;
  const preparingThis = state.preparing && state.preparingProfile === p.id;
  const main = running
    ? el('button', { class: 'btn btn-danger', onclick: stopGame }, icon('stop'), ' ZATRZYMAJ')
    : el('button', {
      class: 'btn btn-primary',
      onclick: () => play(p.id),
      disabled: state.preparing || state.gameRunning || !state.versions || undefined,
    }, preparingThis ? 'PRZYGOTOWYWANIE…' : [icon('play'), ' GRAJ']);
  $('pv-actions').replaceChildren(...[main,
    active ? null : el('button', { class: 'btn btn-small', onclick: () => selectProfile(p.id) }, icon('star'), ' Ustaw jako aktywny')].filter(Boolean));
}

function renderOverview(p) {
  const d = pv.details;
  const wait = pv.loading && !d ? '…' : '—';
  const worlds = d ? d.worlds.length : null;
  $('pv-stats').replaceChildren(
    stat('Czas gry', fmtDuration(p.playTimeSecs)),
    stat('Ostatnio grano', p.lastPlayed ? fmtAgo(p.lastPlayed) : 'nigdy'),
    stat('Utworzono', fmtDay(p.createdAt)),
    stat('Na dysku', d ? fmtBytes(d.sizeBytes) : wait),
    stat('Mody', d ? String(d.modsEnabled) : wait, d && d.modsTotal !== d.modsEnabled ? `z ${d.modsTotal}` : ''),
    stat('Światy', worlds ?? wait),
    stat('Zrzuty ekranu', d ? String(d.screenshots) : wait),
    stat('Paczki zasobów', d ? String(d.resourcepacks) : wait, d && d.shaderpacks ? `+ ${d.shaderpacks} shader` : ''),
  );

  const s = state.settings || {};
  const memMin = p.memoryMinMb ?? s.memoryMinMb;
  const memMax = p.memoryMaxMb ?? s.memoryMaxMb;
  const own = p.memoryMinMb != null || p.memoryMaxMb != null;
  $('pv-settings').replaceChildren(
    ...row('Wersja gry', p.versionId),
    ...row('Modloader', loaderText(p)),
    ...row('Pamięć', `${memMin ?? '?'}–${memMax ?? '?'} MB${own ? '' : ' (z ustawień)'}`),
    ...row('Java', p.javaPath || 'z ustawień'),
    ...row('Okno gry', p.windowWidth && p.windowHeight ? `${p.windowWidth} × ${p.windowHeight}` : 'domyślne'),
    ...row('Argumenty JVM', p.jvmArgs || 'z ustawień'),
  );
  const notes = $('pv-notes');
  notes.textContent = p.notes || 'Brak notatek. Dodasz je przyciskiem „Edytuj”.';
  notes.classList.toggle('empty', !p.notes);
}

async function runBusy(key, fn) {
  if (pv.busy.has(key)) return;
  pv.busy.add(key);
  renderProfileView();
  try { await fn(); } catch (e) { toast(errText(e), 'error', 12000); }
  pv.busy.delete(key);
  await loadDetails();
}

function backupWorld(p, w) {
  return runBusy(`w:${w.folder}`, async () => {
    const b = await call('backup_world', { profileId: p.id, world: w.folder });
    toast(`Zapisano kopię świata „${w.folder}” (${fmtBytes(b.sizeBytes)}).`);
  });
}

async function trashWorld(p, w) {
  const ok = await confirmDialog(`Usunąć świat „${w.folder}”?`,
    'Folder świata zostanie przeniesiony do kosza systemowego — możesz go stamtąd przywrócić. Kopie zapasowe zostaną.',
    'Przenieś do kosza');
  if (!ok) return;
  await runBusy(`w:${w.folder}`, async () => {
    await call('trash_world', { profileId: p.id, world: w.folder });
    toast(`Świat „${w.folder}” przeniesiono do kosza.`);
  });
}

async function restoreBackup(p, b) {
  const ok = await confirmDialog(`Przywrócić kopię „${b.file}”?`,
    'Świat z kopii zostanie rozpakowany do nowego folderu w saves. Istniejący świat o tej nazwie nie zostanie zmieniony — przywrócona wersja dostanie wtedy dopisek z datą.',
    'Przywróć', { danger: false });
  if (!ok) return;
  await runBusy(`r:${b.file}`, async () => {
    const r = await call('restore_backup', { profileId: p.id, file: b.file });
    toast(`Przywrócono świat jako „${r.world}”. Znajdziesz go w grze w Singleplayer.`, 'info', 9000);
  });
}

async function trashBackup(p, b) {
  const ok = await confirmDialog(`Usunąć kopię „${b.file}”?`, 'Plik kopii zostanie przeniesiony do kosza systemowego.', 'Przenieś do kosza');
  if (!ok) return;
  await runBusy(`b:${b.file}`, async () => {
    await call('trash_backup', { profileId: p.id, file: b.file });
    toast('Kopię przeniesiono do kosza.');
  });
}

function renderWorlds(p) {
  const d = pv.details;
  const gameBusy = state.gameRunning || state.preparing;
  const worlds = d?.worlds || [];
  $('pv-world-count').textContent = d ? `(${worlds.length})` : '';
  $('pv-open-saves').dataset.profile = p.id;
  $('pv-open-backups').dataset.profile = p.id;
  $('pv-worlds').replaceChildren(...(worlds.length ? worlds.map((w) => {
    const busy = pv.busy.has(`w:${w.folder}`);
    return el('li', { class: 'pv-row' },
      w.icon ? el('img', { src: w.icon, alt: '' }) : el('span', { class: 'pv-noicon', 'aria-hidden': 'true' }),
      el('span', { class: 'pv-row-text' },
        el('span', { class: 'pv-row-name' }, w.folder),
        el('span', { class: 'pv-row-meta' }, [w.modified ? `zapisano ${fmtAgo(w.modified)}` : '', fmtBytes(w.sizeBytes)].filter(Boolean).join(' · '))),
      el('button', {
        class: 'btn', disabled: busy || gameBusy || undefined,
        title: gameBusy ? 'Zamknij grę, aby zrobić kopię' : '',
        'aria-label': `Kopia zapasowa świata ${w.folder}`,
        onclick: () => backupWorld(p, w),
      }, busy ? 'Zapisywanie…' : [icon('save'), ' Kopia zapasowa']),
      el('button', {
        class: 'btn btn-icon', disabled: busy || gameBusy || undefined,
        title: 'Usuń do kosza',
        'aria-label': `Usuń świat ${w.folder}`,
        onclick: () => trashWorld(p, w),
      }, icon('trash')));
  }) : [el('li', { class: 'pv-empty' }, pv.loading && !d ? 'Wczytywanie…' : 'Brak światów. Utwórz świat w grze (Singleplayer → Utwórz nowy świat).')]));

  const backups = d?.backups || [];
  $('pv-backups').replaceChildren(...(backups.length ? backups.map((b) => el('li', { class: 'pv-row' },
    el('span', { class: 'pv-row-text' },
      el('span', { class: 'pv-row-name' }, b.file),
      el('span', { class: 'pv-row-meta' }, [b.created ? fmtAgo(b.created) : '', fmtBytes(b.sizeBytes)].filter(Boolean).join(' · '))),
    el('button', {
      class: 'btn', disabled: pv.busy.has(`r:${b.file}`) || pv.busy.has(`b:${b.file}`) || gameBusy || undefined,
      title: gameBusy ? 'Zamknij grę, aby przywrócić kopię' : '',
      'aria-label': `Przywróć kopię ${b.file}`,
      onclick: () => restoreBackup(p, b),
    }, pv.busy.has(`r:${b.file}`) ? 'Przywracanie…' : [icon('restore'), ' Przywróć']),
    el('button', {
      class: 'btn btn-icon', disabled: pv.busy.has(`b:${b.file}`) || pv.busy.has(`r:${b.file}`) || undefined,
      title: 'Usuń do kosza',
      'aria-label': `Usuń kopię ${b.file}`,
      onclick: () => trashBackup(p, b),
    }, icon('trash')))) : [el('li', { class: 'pv-empty' }, 'Brak kopii zapasowych.')]));
}

function renderMods(p) {
  const d = pv.details;
  const modded = (p.loader?.kind || 'vanilla') !== 'vanilla';
  $('pv-mod-count').textContent = d && modded ? `(${d.modsTotal})` : '';
  const btn = $('pv-open-mods');
  if (!modded) {
    $('pv-mods-text').textContent = 'Ten profil nie ma modloadera, więc nie obsługuje modów. Edytuj profil i wybierz Fabric, Quilt, Forge lub NeoForge.';
    setIconText(btn, 'edit', ' Edytuj profil');
  } else {
    $('pv-mods-text').textContent = d
      ? `${d.modsEnabled} ${plural(d.modsEnabled, 'aktywny mod', 'aktywne mody', 'aktywnych modów')}${d.modsTotal !== d.modsEnabled ? ` (wyłączone: ${d.modsTotal - d.modsEnabled})` : ''}. Mody pobierasz z Modrinth zgodnie z wersją ${p.versionId} i ${LOADER_LABEL[p.loader.kind]}.`
      : 'Wczytywanie…';
    setIconText(btn, 'mods', ' Zarządzaj modami');
  }
}

export function renderProfileView() {
  if (state.view !== 'profile') {
    pv.shown = false;
    return;
  }
  const p = current();
  if (!p) {
    // Deleted or not loaded: go back to the list.
    setTimeout(() => { if (state.view === 'profile' && !current()) navigate('play'); }, 0);
    return;
  }
  $('pv-title').textContent = p.name;
  $('pv-edit').disabled = state.preparing && state.preparingProfile === p.id;
  renderBanner(p);
  renderOverview(p);
  renderWorlds(p);
  renderMods(p);
  selectTab(pv.tab);
  if (!pv.shown) {
    pv.shown = true;
    loadDetails();
  }
}

$('pv-edit').addEventListener('click', () => { const p = current(); if (p) editProfile(p); });
$('pv-folders').addEventListener('click', (ev) => { const p = current(); if (p) profileFolderMenu(ev.currentTarget, p); });
$('pv-more').addEventListener('click', (ev) => {
  const p = current();
  if (!p) return;
  openMenu(ev.currentTarget, [
    { icon: 'copy', label: 'Duplikuj (ze światami i modami)', action: () => duplicateProfile(p) },
    { icon: 'refresh', label: 'Odśwież informacje', action: loadDetails },
    ...iconMenuItems(p),
    null,
    { icon: 'trash', label: 'Usuń profil (do kosza)', danger: true, action: () => deleteProfile(p) },
  ]);
});
$('pv-icon').addEventListener('click', () => {
  const p = current();
  if (p) chooseIcon(p);
});
$('pv-open-mods').addEventListener('click', () => {
  const p = current();
  if (!p) return;
  if ((p.loader?.kind || 'vanilla') === 'vanilla') editProfile(p);
  else openModsView(p, 'profile');
});
