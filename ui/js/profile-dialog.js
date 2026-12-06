// Create / edit profile dialog: name, group, version (with a filter), mod
// loader + its version, cover, notes and optional launch overrides
// (memory, Java, window size, JVM arguments).

import { call, errText, inTauri } from './api.js';
import { state, el, fillVersionSelect, groupOf, LOADER_LABEL } from './app.js';
import { coverCanvas, drawCover, themeFor, THEME_LABELS } from './art.js';

const $ = (id) => document.getElementById(id);

const HINTS = {
  vanilla: 'Bez modloadera profil uruchamia czystą grę.',
  fabric: 'Mody pobierzesz z Modrinth w widoku „Mody”. Większość modów Fabric wymaga też moda Fabric API (launcher doda go sam). Pliki pochodzą z meta.fabricmc.net / maven.fabricmc.net.',
  quilt: 'Quilt uruchamia większość modów Fabric. Pliki pochodzą z meta.quiltmc.org / maven.quiltmc.org.',
  forge: 'Eksperymentalne. Przy pierwszym uruchomieniu launcher wykona narzędzia instalatora Forge (z oficjalnego maven.minecraftforge.net), które przygotowują grę — może to potrwać kilka minut.',
  neoforge: 'Eksperymentalne. Przy pierwszym uruchomieniu launcher wykona narzędzia instalatora NeoForge (z oficjalnego maven.neoforged.net), które przygotowują grę — może to potrwać kilka minut.',
};

function loaderKind() {
  return document.querySelector('input[name="pd-loader"]:checked')?.value || 'vanilla';
}

function coverValue() {
  return document.querySelector('input[name="pd-cover"]:checked')?.value || '';
}

function numOrNull(v) {
  const s = String(v).trim();
  if (!s) return null;
  const n = Number(s);
  return Number.isInteger(n) ? n : NaN;
}

function versionTheme(id) {
  const v = state.versions?.versions.find((x) => x.id === id);
  return themeFor(groupOf(v || { id, kind: 'release' }).key);
}

/** Radio buttons for the cover: "Auto" plus every theme. Built once. */
function buildCoverOptions() {
  const box = $('pd-covers');
  if (box.childElementCount) return;
  const opt = (value, label, visual) => el('label', { class: 'cover-opt', title: label },
    el('input', { type: 'radio', name: 'pd-cover', value, 'aria-label': label }), visual);
  box.append(
    opt('', 'Automatyczna (wg wersji)', el('span', { class: 'cover-auto', 'aria-hidden': 'true' }, 'AUTO')),
    ...Object.entries(THEME_LABELS).map(([k, label]) => opt(k, label, coverCanvas(`cover-${k}`, 24, 18, '', k))));
}

/**
 * @param {{ profile?: object, versionId?: string, loader?: string }} opts
 * @returns {Promise<object|null>} saved profile or null when cancelled
 */
export function openProfileDialog({ profile, versionId, loader } = {}) {
  const dlg = $('profile-dialog');
  const form = $('profile-form');
  const name = $('pd-name');
  const group = $('pd-group');
  const version = $('pd-version');
  const vsearch = $('pd-vsearch');
  const snaps = $('pd-snapshots');
  const hist = $('pd-historical');
  const loaderField = $('pd-loader-version-field');
  const loaderSel = $('pd-loader-version');
  const hint = $('pd-loader-hint');
  const save = $('pd-save');
  const errorEl = $('pd-error');
  const java = $('pd-java');
  const editing = Boolean(profile);

  $('pd-title').textContent = editing ? `Edytuj profil „${profile.name}”` : 'Nowy profil';
  save.textContent = editing ? 'Zapisz zmiany' : 'Utwórz profil';
  errorEl.textContent = '';

  // Groups already in use, as suggestions.
  const groups = [...new Set(state.profiles.map((p) => p.group).filter(Boolean))].sort((a, b) => a.localeCompare(b, 'pl'));
  $('pd-groups').replaceChildren(...groups.map((g) => el('option', { value: g })));
  group.value = profile?.group || '';

  // ----- versions with a text filter -----
  const startVersion = profile?.versionId || versionId || state.versions?.latestRelease || '';
  const startKind = state.versions?.versions.find((v) => v.id === startVersion)?.kind;
  snaps.checked = Boolean(state.settings?.showSnapshots) || startKind === 'snapshot';
  hist.checked = Boolean(state.settings?.showHistorical) || startKind === 'old_beta' || startKind === 'old_alpha';
  vsearch.value = '';

  const renderVersions = (selected) => {
    fillVersionSelect(version, selected, snaps.checked, hist.checked);
    if (!state.versions && selected) {
      version.replaceChildren(el('option', { value: selected }, selected));
      version.value = selected;
      version.disabled = false;
      return;
    }
    const q = vsearch.value.trim().toLowerCase();
    if (!q) return;
    for (const og of [...version.querySelectorAll('optgroup')]) {
      for (const o of [...og.children]) if (!o.value.toLowerCase().includes(q) && o.value !== selected) o.remove();
      if (!og.childElementCount) og.remove();
    }
    const first = version.querySelector('option');
    if (!first) version.append(el('option', { value: '', disabled: true }, 'Brak wersji pasujących do filtra'));
    else if (![...version.options].some((o) => o.value === selected)) version.value = first.value;
    else version.value = selected;
  };
  renderVersions(startVersion);

  // ----- name, loader, cover -----
  let nameTouched = editing;
  const autoName = () => {
    if (nameTouched) return;
    const k = loaderKind();
    name.value = `${version.value}${k === 'vanilla' ? '' : ` ${LOADER_LABEL[k]}`}`;
  };
  name.value = profile?.name || '';
  const kind0 = profile?.loader?.kind || loader || 'vanilla';
  for (const r of document.querySelectorAll('input[name="pd-loader"]')) r.checked = r.value === kind0;
  autoName();

  buildCoverOptions();
  const cover0 = profile?.cover || '';
  for (const r of document.querySelectorAll('input[name="pd-cover"]')) r.checked = r.value === cover0;

  const preview = $('pd-preview');
  const previewCanvas = preview.querySelector('canvas') || preview.insertBefore(Object.assign(document.createElement('canvas'), { width: 96, height: 54 }), preview.firstChild);
  const seed = profile?.id || 'new-profile';
  const renderPreview = () => {
    drawCover(previewCanvas, seed, coverValue() || versionTheme(version.value));
    $('pd-preview-name').textContent = name.value.trim() || 'Nowy profil';
    const k = loaderKind();
    $('pd-preview-meta').textContent = [group.value.trim(), `Minecraft ${version.value || '?'}`, k === 'vanilla' ? 'Vanilla' : LOADER_LABEL[k]].filter(Boolean).join(' · ');
  };
  renderPreview();

  // ----- notes and advanced -----
  $('pd-notes').value = profile?.notes || '';
  $('pd-mem-min').value = profile?.memoryMinMb ?? '';
  $('pd-mem-max').value = profile?.memoryMaxMb ?? '';
  $('pd-width').value = profile?.windowWidth ?? '';
  $('pd-height').value = profile?.windowHeight ?? '';
  $('pd-jvm').value = profile?.jvmArgs ?? '';
  java.value = profile?.javaPath || '';
  form.querySelector('details.advanced').open = Boolean(profile?.memoryMinMb || profile?.memoryMaxMb || profile?.jvmArgs
    || profile?.javaPath || profile?.windowWidth);

  let loaderOk = true;
  let token = 0;
  const loadLoaderVersions = async () => {
    const kind = loaderKind();
    hint.textContent = HINTS[kind];
    hint.className = 'hint';
    if (kind === 'vanilla') {
      loaderField.hidden = true;
      loaderOk = true;
      save.disabled = false;
      return;
    }
    loaderField.hidden = false;
    loaderSel.replaceChildren(el('option', { value: '' }, 'Ładowanie wersji…'));
    loaderSel.disabled = true;
    loaderOk = false;
    save.disabled = true;
    const my = ++token;
    try {
      if (!inTauri) throw { message: 'Lista wersji modloadera jest dostępna tylko w aplikacji.' };
      if (!version.value) throw { message: 'Najpierw wybierz wersję gry.' };
      const list = await call('list_loader_versions', { loader: kind, mcVersion: version.value });
      if (my !== token) return;
      const stableLabel = kind === 'forge' ? 'zalecana' : 'stabilna';
      loaderSel.replaceChildren(...list.map((v) => el('option', { value: v.version }, v.stable ? `${v.version} — ${stableLabel}` : v.version)));
      const keep = profile?.loader?.kind === kind && list.some((v) => v.version === profile.loader.version)
        ? profile.loader.version
        : (list.find((v) => v.stable) || list[0]).version;
      loaderSel.value = keep;
      loaderSel.disabled = false;
      loaderOk = true;
      save.disabled = false;
    } catch (e) {
      if (my !== token) return;
      loaderSel.replaceChildren(el('option', { value: '' }, 'Niedostępne'));
      hint.textContent = errText(e);
      hint.className = 'hint err-text';
    }
  };
  loadLoaderVersions();

  return new Promise((resolve) => {
    const onLoader = () => { autoName(); renderPreview(); loadLoaderVersions(); };
    const onVersion = () => { autoName(); renderPreview(); if (loaderKind() !== 'vanilla') loadLoaderVersions(); };
    const onFilter = () => {
      const before = version.value;
      renderVersions(before);
      if (version.value !== before) onVersion();
    };
    const onToggle = () => { renderVersions(version.value); onVersion(); };
    const onName = () => { nameTouched = true; renderPreview(); };
    const onCover = () => renderPreview();
    const onJavaPick = async () => {
      try {
        const picked = inTauri ? await call('pick_java_path') : null;
        if (picked) java.value = picked;
      } catch (e) { errorEl.textContent = errText(e); }
    };
    const onJavaClear = () => { java.value = ''; };
    const onSubmit = async (ev) => {
      ev.preventDefault();
      if (!loaderOk) return;
      errorEl.textContent = '';
      if (!version.value) {
        errorEl.textContent = 'Wybierz wersję gry (wyczyść filtr wersji, jeśli lista jest pusta).';
        return;
      }
      const nums = ['pd-mem-min', 'pd-mem-max', 'pd-width', 'pd-height'].map((id) => numOrNull($(id).value));
      if (nums.some(Number.isNaN)) {
        errorEl.textContent = 'Pamięć i rozmiar okna muszą być liczbami całkowitymi albo pustymi polami.';
        return;
      }
      const [memMin, memMax, width, height] = nums;
      if ((width === null) !== (height === null)) {
        errorEl.textContent = 'Rozmiar okna: wpisz szerokość i wysokość albo zostaw oba pola puste.';
        form.querySelector('details.advanced').open = true;
        return;
      }
      const kind = loaderKind();
      const input = {
        name: name.value,
        versionId: version.value,
        loader: { kind, version: kind === 'vanilla' ? null : loaderSel.value },
        memoryMinMb: memMin,
        memoryMaxMb: memMax,
        jvmArgs: $('pd-jvm').value.trim() || null,
        group: group.value.trim() || null,
        cover: coverValue() || null,
        notes: $('pd-notes').value.trim() || null,
        javaPath: java.value || null,
        windowWidth: width,
        windowHeight: height,
      };
      save.disabled = true;
      try {
        const saved = editing
          ? await call('update_profile', { id: profile.id, input })
          : await call('create_profile', { input });
        done(saved);
      } catch (e) {
        errorEl.textContent = errText(e);
        save.disabled = false;
      }
    };
    const onCancel = (ev) => { ev?.preventDefault?.(); done(null); };
    const radios = [...document.querySelectorAll('input[name="pd-loader"]')];
    const covers = [...document.querySelectorAll('input[name="pd-cover"]')];
    const listeners = [
      ...radios.map((r) => [r, 'change', onLoader]),
      ...covers.map((r) => [r, 'change', onCover]),
      [version, 'change', onVersion],
      [vsearch, 'input', onFilter],
      [snaps, 'change', onToggle],
      [hist, 'change', onToggle],
      [name, 'input', onName],
      [group, 'input', onCover],
      [$('pd-java-pick'), 'click', onJavaPick],
      [$('pd-java-clear'), 'click', onJavaClear],
      [form, 'submit', onSubmit],
      [$('pd-cancel'), 'click', onCancel],
      [dlg, 'cancel', onCancel],
    ];
    let settled = false;
    const done = (value) => {
      if (settled) return;
      settled = true;
      token++;
      for (const [t, e, f] of listeners) t.removeEventListener(e, f);
      if (dlg.open) dlg.close();
      resolve(value);
    };
    for (const [t, e, f] of listeners) t.addEventListener(e, f);
    dlg.showModal();
    name.focus();
    name.select();
  });
}
