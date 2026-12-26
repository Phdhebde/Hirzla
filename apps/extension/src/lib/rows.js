// The rows of the popup and of the passkey consent window: one login, account or action per
// button, chosen with the arrow keys. Texts are set with textContent only.

/**
 * One or two letters that stand for a name.
 * @param {string} name
 */
export function initials(name) {
  const words = name.split(/[\s.\-–—_/@]+/).filter((w) => /[\p{L}\p{N}]/u.test(w));
  const letters = words.length > 1 ? [[...words[0]][0], [...words[1]][0]] : [...(words[0] ?? '?')].slice(0, 2);
  return letters.join('').toUpperCase();
}

/** `text` without case nor accents, to compare what is typed with what is shown. */
function folded(text) {
  return text.normalize('NFD').replace(/\p{M}/gu, '').toLowerCase();
}

/**
 * Whether every word of `query` appears in one of `texts`.
 * @param {string} query
 * @param {(string | null | undefined)[]} texts
 */
export function matches(query, texts) {
  const where = texts.filter((x) => typeof x === 'string').map(folded);
  return folded(query)
    .split(/\s+/)
    .every((word) => where.some((x) => x.includes(word)));
}

function span(className, text) {
  const s = document.createElement('span');
  s.className = className;
  s.textContent = text;
  return s;
}

/**
 * The list item of a login or an account: its mark, its name, the lines under it, then what
 * a click does. With `key`, the action is read by assistive technology only and the key that
 * runs it is shown on the row chosen. With `more`, a button beside the row unfolds other
 * rows under it: the other logins of the same secret.
 * @param {{ name: string, lines: string[], action: string, key?: string, more?: { label: string, items: HTMLLIElement[] } }} row
 * @param {(button: HTMLButtonElement) => void} choose
 */
export function entryRow({ name, lines, action, key, more }, choose) {
  const li = document.createElement('li');
  const b = document.createElement('button');
  b.type = 'button';
  b.className = 'choice entry';
  const mark = span('mark', initials(name));
  mark.setAttribute('aria-hidden', 'true');
  const names = document.createElement('span');
  names.className = 'names';
  names.append(span('title', name), ...lines.map((x) => span('line', x)));
  // A long name is cut on the row: the pointer shows all of it.
  names.title = [name, ...lines].join('\n');
  b.append(mark, names, span(key ? 'sr-only' : 'action', action));
  if (key) {
    const k = document.createElement('kbd');
    k.setAttribute('aria-hidden', 'true');
    k.textContent = key;
    b.append(k);
  }
  b.addEventListener('click', () => choose(b));
  li.append(b);
  if (more) {
    const toggle = document.createElement('button');
    toggle.type = 'button';
    toggle.className = 'more';
    toggle.textContent = `+${more.items.length}`;
    toggle.title = more.label;
    toggle.setAttribute('aria-label', more.label);
    const list = document.createElement('ul');
    list.setAttribute('aria-label', more.label);
    list.append(...more.items);
    li.classList.add('several');
    li.append(toggle, list);
    unfold(li, false);
    toggle.addEventListener('click', () => unfold(li, list.hidden));
  }
  return li;
}

/** Shows or hides the rows under `li`. */
function unfold(li, on) {
  li.querySelector(':scope > ul').hidden = !on;
  li.querySelector(':scope > .more').setAttribute('aria-expanded', String(on));
}

/**
 * Right unfolds the other logins of the row that has the focus; Left folds them and goes back
 * to that row.
 * @param {KeyboardEvent} ev
 */
export function unfoldWithArrows(ev) {
  if ((ev.key !== 'ArrowRight' && ev.key !== 'ArrowLeft') || ev.altKey || ev.ctrlKey || ev.metaKey) return;
  const li = ev.target instanceof HTMLButtonElement ? ev.target.closest('li.several') : null;
  if (!li) return;
  ev.preventDefault();
  unfold(li, ev.key === 'ArrowRight');
  if (ev.key === 'ArrowLeft') li.querySelector('button').focus();
}

/** The rows that can be chosen now, in their order on screen. */
export function choices() {
  return [...document.querySelectorAll('button.choice')].filter((b) => !b.closest('[hidden]'));
}

/**
 * Up and Down go from one row to the next, and stop at both ends.
 * @param {KeyboardEvent} ev
 * @param {Element | null} from the row chosen now
 */
export function moveWithArrows(ev, from) {
  if ((ev.key !== 'ArrowDown' && ev.key !== 'ArrowUp') || ev.altKey || ev.ctrlKey || ev.metaKey) return;
  // In a list or a field of numbers, the arrows change the value.
  if (ev.target instanceof HTMLSelectElement || (ev.target instanceof HTMLInputElement && ev.target.type !== 'search')) return;
  const rows = choices();
  if (rows.length === 0) return;
  ev.preventDefault();
  const at = rows.indexOf(from);
  const to = at < 0 ? 0 : at + (ev.key === 'ArrowDown' ? 1 : -1);
  const row = rows[Math.min(Math.max(to, 0), rows.length - 1)];
  row.focus();
  row.scrollIntoView({ block: 'nearest' });
}
