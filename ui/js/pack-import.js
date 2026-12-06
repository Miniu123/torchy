// Import of a Modrinth modpack (.mrpack) into a new profile.
// The launcher picks and checks the file; this module shows what is inside,
// lets the user choose optional files and confirms the import.

import { call, errKind, errText } from './api.js';
import { state, el, toast, fmtBytes, plural, LOADER_LABEL, loadProfiles, renderAll, withPreparing } from './app.js';
import { chooseInDialog } from './dialogs.js';
import { openProfileView } from './profile-view.js';

const $ = (id) => document.getElementById(id);

function fact(label, value) {
  return [el('dt', {}, label), el('dd', {}, value)];
}

function fillDialog(p) {
  $('pack-title').textContent = p.packVersion ? `${p.name} ${p.packVersion}` : p.name;
  $('pack-summary').textContent = p.summary || '';
  $('pack-summary').hidden = !p.summary;
  const loader = p.loader.kind === 'vanilla' ? 'bez modloadera' : `${LOADER_LABEL[p.loader.kind]} ${p.loader.version || ''}`.trim();
  $('pack-facts').replaceChildren(
    ...fact('Minecraft', p.minecraft),
    ...fact('Modloader', loader),
    ...fact('Do pobrania', `${p.requiredFiles} ${plural(p.requiredFiles, 'plik', 'pliki', 'plików')} · ${fmtBytes(p.downloadBytes)}`),
    ...fact('Z archiwum', `${p.overrideFiles} ${plural(p.overrideFiles, 'plik', 'pliki', 'plików')} (konfiguracja, zasoby)`),
    ...(p.serverOnly ? fact('Pominięte', `${p.serverOnly} ${plural(p.serverOnly, 'plik', 'pliki', 'plików')} tylko dla serwera`) : []),
  );
  $('pack-name').value = p.name.slice(0, 48);
  $('pack-name').removeAttribute('aria-invalid');

  $('pack-optional-set').hidden = p.optional.length === 0;
  $('pack-optional').replaceChildren(...p.optional.map((f) => el('label', {},
    el('input', { type: 'checkbox', checked: true, 'data-path': f.path }),
    ` ${f.path.split('/').pop()} `,
    el('span', { class: 'muted' }, f.size ? `(${fmtBytes(f.size)})` : ''))));

  $('pack-warnings').replaceChildren(...p.warnings.map((w) => el('li', {}, w)));
  $('pack-warnings').hidden = p.warnings.length === 0;
  $('pack-blocked-details').hidden = p.blocked.length === 0;
  $('pack-blocked').replaceChildren(...p.blocked.map((b) => el('li', {}, b)));
  $('pack-ack-row').hidden = p.overrideJars.length === 0;
  $('pack-jars').replaceChildren(...p.overrideJars.map((j) => el('li', {}, j)));
  $('pack-ack').checked = false;
  $('pack-error').textContent = '';
}

/** Ask for the details; resolves to the import arguments or null. */
async function confirmImport(p) {
  const dlg = $('pack-dialog');
  fillDialog(p);
  for (;;) {
    const choice = chooseInDialog(dlg);
    $('pack-name').focus();
    if ((await choice) !== 'ok') return null;
    const name = $('pack-name').value.trim();
    let error = '';
    if (!name || name.length > 48) {
      error = 'Nazwa profilu musi mieć od 1 do 48 znaków.';
      $('pack-name').setAttribute('aria-invalid', 'true');
    } else if (p.overrideJars.length && !$('pack-ack').checked) {
      error = 'Zaznacz potwierdzenie dotyczące plików .jar z archiwum albo anuluj import.';
    }
    if (!error) {
      const skipOptional = [...$('pack-optional').querySelectorAll('input[type=checkbox]')]
        .filter((c) => !c.checked)
        .map((c) => c.dataset.path);
      return { name, skipOptional, acceptUnverifiedJars: $('pack-ack').checked };
    }
    $('pack-error').textContent = error;
  }
}

export async function importPack() {
  if (state.preparing || state.gameRunning) {
    toast('Poczekaj, aż gra się zamknie lub launcher skończy pobieranie.', 'warn');
    return;
  }
  let preview;
  try {
    preview = await call('pick_mrpack');
  } catch (e) {
    toast(errText(e), 'error', 12000);
    return;
  }
  if (!preview) return;
  const args = await confirmImport(preview);
  if (!args) return;
  try {
    const profile = await withPreparing(`Importowanie paczki „${preview.name}”…`, () => call('import_mrpack', args));
    if (!profile) return;
    await loadProfiles();
    state.settings = await call('get_settings').catch(() => state.settings);
    renderAll();
    $('play-msg').textContent = `Zaimportowano paczkę „${preview.name}”.`;
    toast(`Utworzono profil „${profile.name}” z paczki. Pliki gry pobiorą się przy pierwszym uruchomieniu.`, 'info', 10000,
      { label: 'Otwórz', fn: () => openProfileView(profile.id) });
  } catch (e) {
    if (errKind(e) === 'cancelled') toast('Import paczki anulowany. Nic nie zostało zapisane.', 'info');
    else toast(`Import nie powiódł się: ${errText(e)}`, 'error', 15000);
  }
}
