// The popup: browser UI opened by the user (toolbar button or Alt+Shift+H) on the active tab.
// Opening it grants `activeTab` for that tab; every action below needs a further click.
// Texts are set with textContent only: nothing from a page, the host or the vault is ever
// parsed as HTML.

import {
  api,
  fillForTab,
  generate,
  listForTab,
  lockVault,
  prepareGeneratedForTab,
  showApp,
  readLoginForTab,
  saveLogin,
  saveTargets,
  useGeneratedForTab,
} from './lib/actions.js';
import { bindDestination } from './lib/destination.js';
import { choices, entryRow, matches, moveWithArrows } from './lib/rows.js';
import { fillWith, formatList, localizePage, plural, t } from './lib/i18n.js';
import { messageFor } from './lib/decide.js';
import { ORIGINS } from './lib/passkey.js';
import { injectOpenTabs, passkeyModeOn, registerScripts, unregisterScripts } from './lib/passkey-mode.js';

const $ = (id) => document.getElementById(id);

let tab = null;
let origin = null;
/** The vaults of this workstation, when several are registered (ADR 0085); else empty. */
let vaults = [];
/** Login waiting for the user's confirmation; dropped on save or cancel. */
let pending = null;
/** The locker and folder chosen in the save form, or null when none is offered. */
let destination = () => null;
/** Whether the host and the core answer; without them the generator has nothing to call. */
let reachable = true;
/** Whether the passkey mode is on, as last read. */
let passkeysOn = false;
/** The logins of the page, as last listed. */
let entries = [];
/** Whether the login is being filled: a second Enter does not ask for it twice. */
let filling = false;
/** The row chosen: the one with the focus, or the first match while one types. */
let chosen = null;
/** Counts the passwords asked, so that a late answer never replaces a newer one. */
let draws = 0;

/** The screens beside the home one: their element and their title. */
const VIEWS = {
  save: () => t('save_heading'),
  generator: () => t('generator_heading'),
  passkeys: () => t('passkeys_heading'),
};

/** Refusals that say nothing wrong happened: the vault only waits to be created or opened. */
const EXPECTED = ['locked', 'no_vault'];
/** Refusals that mean the host or the core cannot be reached at all. */
const UNREACHABLE = ['host_unavailable', 'host_error', 'core_not_running', 'untrusted_core', 'core_error'];

function show(id, on = true) {
  $(id).hidden = !on;
}

function say(code, alert = true) {
  const m = $('message');
  m.textContent = code === null ? '' : messageFor(code);
  m.classList.toggle('alert', alert);
  m.hidden = code === null;
}

/**
 * The actions under the logins. Without the core the generator is hidden, and the passkey
 * setting only stays when the mode is on, since turning it off needs no core.
 */
function showTools() {
  show('generator-row', reachable);
  show('passkeys-row', reachable || passkeysOn);
}

/** The screen shown now. */
function view() {
  return document.body.dataset.view;
}

/**
 * Shows one screen: `home`, or one of `VIEWS` under a bar that leads back. A password drawn
 * is dropped when one goes home. The screen only slides in after a click: from the keyboard
 * it is there at once.
 * @param {string} name
 * @param {boolean} [slide]
 */
function go(name, slide = false) {
  const home = name === 'home';
  document.body.dataset.view = name;
  document.body.classList.toggle('slide', slide && !home);
  show('home-bar', home);
  show('view-bar', !home);
  show('view-home', home);
  for (const id of Object.keys(VIEWS)) show(id, id === name);
  $('view-title').textContent = home ? '' : VIEWS[name]();
  say(null);
  if (home) {
    draws += 1;
    $('gen-value').replaceChildren();
    show('gen-use', false);
  }
  showKeys();
}

/** Back from a screen: a generated password not yet saved is still there to use. */
function goBack() {
  const from = view();
  const generated = pending?.generated === true;
  if (from === 'save') closeSaveForm();
  if (generated) {
    go('generator');
    $('gen-use').focus();
    return;
  }
  go('home');
  $({ save: 'propose', generator: 'open-generator', passkeys: 'open-passkeys' }[from])?.focus();
}

function sayText(text) {
  const m = $('message');
  m.textContent = text;
  m.classList.remove('alert');
  m.hidden = false;
}

/** Marks the row that Enter runs. */
function choose(row) {
  chosen?.classList.remove('chosen');
  chosen = row ?? null;
  chosen?.classList.add('chosen');
}

function showKeys() {
  show('keys', view() === 'home' && !$('logins').hidden);
}

async function fill(entry) {
  if (filling) return;
  filling = true;
  const r = await fillForTab(tab, entry);
  filling = false;
  if (r.ok) window.close();
  else say(r.error);
}

/** The logins that match what is typed; the first one is chosen. */
function renderEntries() {
  const query = $('search').value.trim();
  const found = entries.filter((e) => matches(query, [e.title, e.username, e.alias]));
  $('entries').replaceChildren(
    ...found.map((e) => {
      // The site is known: the account is what tells two logins apart.
      const lines = e.username ? [e.title] : [];
      // With several vaults, every login says which vault it comes from.
      if (e.alias && vaults.length > 1) lines.push(t('entry_vault', e.alias));
      return entryRow({ name: e.username || e.title, lines, action: t('fill'), key: t('key_enter') }, () => fill(e));
    }),
  );
  show('no-match', entries.length > 0 && found.length === 0);
  choose($('entries').querySelector('button'));
}

/** The vault's state as the popup knows it: `null` when the core did not answer. */
function showState(open) {
  show('state', open !== null);
  $('state').classList.toggle('open', open === true);
  $('state-text').textContent = t(open ? 'state_open' : 'state_locked');
}

/** The open vaults a login may be saved into; the destination vault of the host first. */
function openVaults() {
  return vaults.filter((v) => v.state === 'unlocked').sort((a, b) => Number(b.target) - Number(a.target));
}

/**
 * The save form. A login read from the page is saved as is; a generated password is saved
 * first, then filled into the page (`generated`): a click in the page closes the popup, and
 * a password filled but not saved would be lost.
 */
function openSaveForm(login, { generated = false, slide = false } = {}) {
  pending = { origin: login.origin, password: login.password, generated };
  const where = document.createElement('code');
  where.id = 'save-origin';
  where.textContent = login.origin;
  fillWith($('save-hint'), generated ? 'save_hint_generated' : 'save_hint_read', where);
  $('save-submit').textContent = t(generated ? 'save_and_fill' : 'save');
  $('save-title').value = login.title ?? '';
  $('save-username').value = login.username ?? '';
  // With several vaults the user sees, and may change, where the login goes.
  const choices = vaults.length > 1 ? openVaults() : [];
  $('save-vault').replaceChildren(
    ...choices.map((v) => {
      const o = document.createElement('option');
      o.value = v.vault;
      o.textContent = v.alias;
      return o;
    }),
  );
  show('save-vault-field', choices.length > 0);
  $('save-vault').onchange = () => loadDestinations();
  loadDestinations();
  go('save', slide);
  $(login.username ? 'save-title' : 'save-username').focus();
}

/** The vault chosen in the save form, or '' when no choice is offered. */
function chosenVault() {
  return $('save-vault-field').hidden ? '' : $('save-vault').value;
}

/**
 * The lockers and folders of the vault chosen in the save form. Without them (older core,
 * refusal), no list: the login goes to the personal locker, as before.
 */
async function loadDestinations() {
  destination = () => null;
  show('save-where', false);
  const vault = chosenVault();
  const r = await saveTargets(vault ? { vault } : null);
  // The form may have been closed, or another vault chosen, meanwhile.
  if (!pending || chosenVault() !== vault || !r.ok || r.lockers.length === 0) return;
  destination = bindDestination($('save-locker'), $('save-folder'), r.lockers);
  show('save-where');
}

function closeSaveForm() {
  pending = null;
  destination = () => null;
  show('save-where', false);
  $('save').reset();
}

async function refresh() {
  const r = await listForTab(tab);
  origin = r.origin ?? null;
  vaults = r.vaults ?? [];
  // A locked vault is never asked: it is named, and opened in the application.
  const locked = vaults.length > 1 ? vaults.filter((v) => v.state === 'locked').map((v) => v.alias) : [];
  $('locked-vaults').textContent = locked.length === 0 ? '' : plural('locked_vaults', locked.length, formatList(locked));
  show('locked-vaults', r.ok && locked.length > 0);
  show('site', origin !== null);
  $('origin').textContent = origin ?? '';
  $('site').classList.toggle('verified', r.ok);
  $('site-note').textContent = r.ok ? t('site_verified') : '';
  showState(r.ok ? true : r.error === 'locked' ? false : null);
  reachable = r.ok || !UNREACHABLE.includes(r.error);
  showTools();
  // "Open Hirzla" is the main action only when the vault cannot be read at all.
  $('open-app').classList.toggle('primary', !r.ok);
  if (!r.ok) {
    // A vault to create or to open is a state, not an alert.
    say(r.error, !EXPECTED.includes(r.error));
    // A login waiting in the save form is dropped with the vault it was meant for.
    if (pending) {
      closeSaveForm();
      go('home');
      say(r.error, !EXPECTED.includes(r.error));
    }
    entries = [];
    $('search').value = '';
    renderEntries();
    show('logins', false);
    show('search-field', false);
    show('brand');
    show('propose-row', false);
    showKeys();
    show('lock', r.error !== 'locked' && r.error !== 'no_vault' && origin !== null);
    // The application is where the vault is created and unlocked.
    show('open-app', ['locked', 'no_vault', 'unsupported_page'].includes(r.error));
    return;
  }
  say(null);
  show('open-app', locked.length > 0);
  show('lock');
  show('propose-row');
  entries = r.entries;
  const some = entries.length > 0;
  // With logins, the search field takes the place of the name and of the state.
  show('search-field', some);
  show('brand', !some);
  show('state', !some);
  show('logins', some);
  show('truncated', r.truncated);
  renderEntries();
  showKeys();
  // The first match takes the focus: Enter fills it, as a click would. Typing goes to the
  // search field (see `onKey`).
  (some ? chosen : $('propose'))?.focus();
  if (!some) sayText(messageFor('not_found'));
}

function showPasskeys(on) {
  passkeysOn = on;
  showTools();
  $('passkeys-toggle').textContent = t(on ? 'passkeys_disable' : 'passkeys_enable');
  $('passkeys-toggle').dataset.on = String(on);
  $('passkeys-toggle').classList.toggle('primary', !on);
  $('passkeys-state').textContent = t(on ? 'passkeys_on' : 'passkeys_off');
  $('passkeys-short').textContent = t(on ? 'passkeys_short_on' : 'passkeys_short_off');
  show('passkeys-help', !on);
}

async function togglePasskeys() {
  const button = $('passkeys-toggle');
  button.disabled = true;
  const wasOn = await passkeyModeOn();
  if (wasOn) {
    await unregisterScripts();
    await api.permissions.remove({ origins: ORIGINS }).catch(() => {});
  } else {
    // The background script does the same as soon as the permission is granted, in case
    // the browser's prompt closed this popup.
    await registerScripts();
    await injectOpenTabs();
  }
  const on = await passkeyModeOn();
  showPasskeys(on);
  if (!wasOn && !on) sayText(t('passkeys_failed'));
  button.disabled = false;
}

/** Shows a password with its digits and symbols set apart, so that it can be read aloud. */
function renderPassword(password) {
  $('gen-value').replaceChildren(
    ...(password.match(/\d+|\p{L}+|[^\d\p{L}]+/gu) ?? []).map((part) => {
      const s = document.createElement('span');
      s.className = /^\d/.test(part) ? 'digit' : /^\p{L}/u.test(part) ? '' : 'symbol-char';
      s.textContent = part;
      return s;
    }),
  );
}

async function draw() {
  draws += 1;
  const mine = draws;
  const r = await generate(Number.parseInt($('gen-length').value, 10), $('gen-symbols').checked);
  if (mine !== draws) return;
  if (!r.ok) return say(r.error);
  say(null);
  renderPassword(r.password);
  show('gen-use', origin !== null);
}

async function openGenerator(slide) {
  go('generator', slide);
  $('gen').focus();
  await draw();
}

function openPasskeys(slide) {
  go('passkeys', slide);
  $('passkeys-toggle').focus();
}

/** The actions with a key of their own, with Alt; the letter is the one of the key cap. */
const SHORTCUTS = { KeyE: 'propose', KeyG: 'open-generator', KeyK: 'open-passkeys', KeyL: 'lock' };

function onKey(ev) {
  if (ev.isComposing) return;
  if (ev.key === 'Escape') {
    // On the home screen, without a search, Escape closes the popup: the browser's own.
    if (view() !== 'home') goBack();
    else if ($('search').value !== '') {
      $('search').value = '';
      renderEntries();
      $('search').focus();
    } else return;
    ev.preventDefault();
    return;
  }
  if (view() !== 'home') return;
  if (ev.altKey && !ev.ctrlKey && !ev.metaKey) {
    const button = $(SHORTCUTS[ev.code] ?? '');
    if (!button || button.closest('[hidden]')) return;
    ev.preventDefault();
    if (!ev.repeat) button.click();
    return;
  }
  if (ev.key === 'Enter' && ev.target === $('search')) {
    ev.preventDefault();
    if (!ev.repeat) chosen?.click();
    return;
  }
  moveWithArrows(ev, chosen);
  // A letter typed on a row goes to the search field.
  if (ev.key.length === 1 && ev.key !== ' ' && !ev.ctrlKey && !ev.metaKey && !$('search-field').hidden) $('search').focus();
}

async function main() {
  localizePage(document);
  const mac = /mac/i.test(navigator.platform);
  for (const k of document.querySelectorAll('kbd[data-key]')) k.textContent = `${mac ? '⌥' : 'Alt '}${k.dataset.key}`;
  document.addEventListener('keydown', onKey);
  document.addEventListener('focusin', (ev) => {
    if (choices().includes(ev.target)) choose(ev.target);
    else if (ev.target === $('search')) choose($('entries').querySelector('button'));
  });
  $('search').addEventListener('input', renderEntries);
  $('back').addEventListener('click', goBack);
  const [active] = await api.tabs.query({ active: true, currentWindow: true });
  tab = active ?? null;

  $('propose').addEventListener('click', async (ev) => {
    const r = await readLoginForTab(tab);
    if (!r.ok) return say(r.error);
    openSaveForm(r, { slide: ev.detail > 0 });
  });

  $('save').addEventListener('submit', async (ev) => {
    ev.preventDefault();
    if (!pending) return;
    const vault = chosenVault();
    const { origin: to, password, generated } = pending;
    $('save-submit').disabled = true;
    const r = await saveLogin(
      to,
      {
        title: $('save-title').value.trim(),
        username: $('save-username').value.trim() || null,
        password,
      },
      { ...(vault ? { vault } : {}), ...(destination() ?? {}) },
    );
    $('save-submit').disabled = false;
    // Refused (already saved, locked…): the form stays, nothing is filled.
    if (!r.ok) return say(r.error);
    closeSaveForm();
    go('home');
    if (generated) {
      const used = await useGeneratedForTab(tab, password);
      await refresh();
      if (!used.ok) return sayText(t('saved_not_filled', messageFor(used.error)));
      return sayText(t('saved_filled'));
    }
    await refresh();
    sayText(t('saved'));
  });
  $('save-cancel').addEventListener('click', goBack);

  $('open-generator').addEventListener('click', (ev) => openGenerator(ev.detail > 0));
  $('open-passkeys').addEventListener('click', (ev) => openPasskeys(ev.detail > 0));
  $('gen').addEventListener('click', draw);
  $('gen-symbols').addEventListener('change', draw);
  // The length follows the cursor; a password is only asked when it stops.
  const count = () => {
    $('gen-count').textContent = $('gen-length').value;
  };
  count();
  $('gen-length').addEventListener('input', count);
  let wait;
  $('gen-length').addEventListener('change', () => {
    clearTimeout(wait);
    wait = setTimeout(() => view() === 'generator' && draw(), 150);
  });

  $('gen-use').addEventListener('click', async (ev) => {
    const password = $('gen-value').textContent;
    const r = await prepareGeneratedForTab(tab);
    if (!r.ok) return say(r.error);
    openSaveForm({ ...r, password }, { generated: true, slide: ev.detail > 0 });
  });

  $('open-app').addEventListener('click', async () => {
    const r = await showApp();
    if (!r.ok) return say(r.error);
    // The window of the application takes the focus; nothing more to do here.
    window.close();
  });

  $('passkeys-toggle').addEventListener('click', () => {
    // The permission is asked first, in the click itself: browsers only show their prompt
    // for a user gesture.
    if ($('passkeys-toggle').dataset.on !== 'true') {
      api.permissions
        .request({ origins: ORIGINS })
        .then((granted) => (granted ? togglePasskeys() : showPasskeys(false)))
        .catch(() => showPasskeys(false));
    } else {
      togglePasskeys();
    }
  });
  showPasskeys(await passkeyModeOn());

  $('lock').addEventListener('click', async () => {
    const r = await lockVault();
    if (!r.ok) return say(r.error);
    await refresh();
  });

  await refresh();
}

main().catch(() => say('inject'));
