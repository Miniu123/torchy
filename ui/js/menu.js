// Small accessible popover menu (folder, profile and account menus).
import { icon } from './icons.js';
// Arrow keys move between items, Enter activates, Esc/Tab/outside click closes.

let current = null;

function close(refocus) {
  if (!current) return;
  const { menu, button, onDoc } = current;
  menu.remove();
  button.setAttribute('aria-expanded', 'false');
  document.removeEventListener('mousedown', onDoc, true);
  current = null;
  if (refocus) button.focus();
}

/** items: Array<{ label, action, icon?, danger?, checked? } | null>  (null = separator) */
export function openMenu(button, items) {
  const wasOpen = current && current.button === button;
  close(false);
  if (wasOpen) return;

  const menu = document.createElement('ul');
  menu.className = 'pop-menu';
  menu.setAttribute('role', 'menu');
  for (const item of items) {
    const li = document.createElement('li');
    if (!item) {
      li.className = 'pop-sep';
      li.setAttribute('role', 'separator');
    } else {
      li.setAttribute('role', 'none');
      const b = document.createElement('button');
      b.type = 'button';
      b.setAttribute('role', 'menuitem');
      if (item.danger) b.className = 'danger';
      if (item.checked !== undefined) b.setAttribute('aria-checked', String(!!item.checked));
      if (item.checked !== undefined) b.setAttribute('role', 'menuitemradio');
      b.append(item.icon ? icon(item.icon) : item.checked ? icon('check') : document.createElement('span'), document.createTextNode(item.label));
      b.addEventListener('click', () => { close(true); item.action(); });
      li.append(b);
    }
    menu.append(li);
  }
  document.body.append(menu);

  const r = button.getBoundingClientRect();
  const mw = menu.offsetWidth;
  const mh = menu.offsetHeight;
  let left = Math.min(r.left, window.innerWidth - mw - 8);
  let top = r.bottom + 6;
  if (top + mh > window.innerHeight - 8) top = Math.max(8, r.top - mh - 6);
  menu.style.left = `${Math.max(8, left)}px`;
  menu.style.top = `${top}px`;

  const buttons = () => [...menu.querySelectorAll('button')];
  menu.addEventListener('keydown', (ev) => {
    const list = buttons();
    const i = list.indexOf(document.activeElement);
    if (ev.key === 'ArrowDown') { ev.preventDefault(); list[(i + 1) % list.length].focus(); }
    else if (ev.key === 'ArrowUp') { ev.preventDefault(); list[(i - 1 + list.length) % list.length].focus(); }
    else if (ev.key === 'Home') { ev.preventDefault(); list[0].focus(); }
    else if (ev.key === 'End') { ev.preventDefault(); list[list.length - 1].focus(); }
    else if (ev.key === 'Escape') { ev.preventDefault(); ev.stopPropagation(); close(true); }
    else if (ev.key === 'Tab') { close(false); }
  });
  const onDoc = (ev) => { if (!menu.contains(ev.target) && ev.target !== button) close(false); };
  document.addEventListener('mousedown', onDoc, true);
  button.setAttribute('aria-expanded', 'true');
  current = { menu, button, onDoc };
  buttons()[0]?.focus();
}
