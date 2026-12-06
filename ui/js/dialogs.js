// Modal dialogs built on native <dialog> (focus containment, Esc, inert background).

import { call, errText } from './api.js';

const $ = (id) => document.getElementById(id);

/** Show the EULA dialog. Resolves to true if the user accepted. */
export function askEula() {
  const dlg = $('eula-dialog');
  const check = $('eula-check');
  const accept = $('eula-accept');
  const decline = $('eula-decline');
  check.checked = false;
  accept.disabled = true;

  return new Promise((resolve) => {
    let settled = false;
    const done = (value) => {
      if (settled) return;
      settled = true;
      cleanup();
      if (dlg.open) dlg.close();
      resolve(value);
    };
    const onCheck = () => { accept.disabled = !check.checked; };
    const onAccept = async () => {
      if (!check.checked) return;
      accept.disabled = true;
      try {
        await call('eula_accept', { confirmed: true });
        done(true);
      } catch (e) {
        accept.disabled = false;
        alertInDialog(dlg, errText(e));
      }
    };
    const onDecline = () => done(false);
    const onCancel = (ev) => { ev.preventDefault(); done(false); };
    const cleanup = () => {
      check.removeEventListener('change', onCheck);
      accept.removeEventListener('click', onAccept);
      decline.removeEventListener('click', onDecline);
      dlg.removeEventListener('cancel', onCancel);
    };
    check.addEventListener('change', onCheck);
    accept.addEventListener('click', onAccept);
    decline.addEventListener('click', onDecline);
    dlg.addEventListener('cancel', onCancel);
    dlg.showModal();
    check.focus();
  });
}

function alertInDialog(dlg, text) {
  let p = dlg.querySelector('.dialog-error');
  if (!p) {
    p = document.createElement('p');
    p.className = 'dialog-error err-text';
    p.setAttribute('role', 'alert');
    dlg.querySelector('.dialog-actions').before(p);
  }
  p.textContent = text;
}

/** Generic confirmation. Resolves to true on confirm. */
/**
 * Show a <dialog> whose buttons carry `value`s and resolve with the clicked
 * value ('cancel' for Esc). Does not rely on the `close` event alone, which
 * some WebViews deliver late or not at all.
 */
export function chooseInDialog(dlg) {
  return new Promise((resolve) => {
    let settled = false;
    const finish = (value) => {
      if (settled) return;
      settled = true;
      dlg.removeEventListener('click', onClick);
      dlg.removeEventListener('cancel', onCancel);
      dlg.removeEventListener('close', onClose);
      if (dlg.open) dlg.close(value);
      resolve(value);
    };
    const onClick = (ev) => {
      const b = ev.target.closest('button[value]');
      if (b && dlg.contains(b)) { ev.preventDefault(); finish(b.value); }
    };
    const onCancel = (ev) => { ev.preventDefault(); finish('cancel'); };
    // A late `close` from an earlier round can arrive after the dialog was
    // shown again: only a dialog that is really closed counts.
    const onClose = () => { if (!dlg.open) finish(dlg.returnValue || 'cancel'); };
    dlg.addEventListener('click', onClick);
    dlg.addEventListener('cancel', onCancel);
    dlg.addEventListener('close', onClose);
    dlg.returnValue = '';
    dlg.showModal();
  });
}

export function confirmDialog(title, text, okLabel = 'Potwierdź', { danger = true } = {}) {
  const dlg = $('confirm-dialog');
  $('confirm-title').textContent = title;
  $('confirm-text').textContent = text;
  $('confirm-ok').textContent = okLabel;
  $('confirm-ok').className = `btn btn-small ${danger ? 'btn-danger' : 'btn-primary'}`;
  const choice = chooseInDialog(dlg);
  dlg.querySelector('button[value="cancel"]').focus();
  return choice.then((v) => v === 'ok');
}

/** Sign-in waiting dialog; returns a handle to close it. */
export function signInDialog(onCancel) {
  const dlg = $('signin-dialog');
  const cancel = $('signin-cancel');
  $('signin-status').textContent = 'Czekam na zakończenie logowania w przeglądarce…';
  const handler = () => onCancel();
  const onEsc = (ev) => { ev.preventDefault(); onCancel(); };
  cancel.addEventListener('click', handler);
  dlg.addEventListener('cancel', onEsc);
  dlg.showModal();
  cancel.focus();
  return {
    status(text) { $('signin-status').textContent = text; },
    close() {
      cancel.removeEventListener('click', handler);
      dlg.removeEventListener('cancel', onEsc);
      if (dlg.open) dlg.close();
    },
  };
}
