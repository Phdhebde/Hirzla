// The popup: browser UI opened by the user (toolbar button or Alt+Shift+H) on the active tab.
// Opening it grants `activeTab` for that tab; every action below needs a further click, but
// for the shortcuts that name one (ADR 0110): "fill" and "generate".
// Texts are set with textContent only: nothing from a page, the host or the vault is ever
// parsed as HTML.

import {
  api,
  fieldKindForTab,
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
import { choices, entryRow, matches, moveWithArrows, unfoldWithArrows } from './lib/rows.js';
import { fillWith, formatList, localizePage, plural, t } from './lib/i18n.js';
import { hostOf } from './lib/origin.js';
import { loginsOf, messageFor, onlyEntry, proposedLogin } from './lib/decide.js';
import { createGuard } from './lib/guard.js';
import { disable, enable, markOffered, modeOn, permissionGranted, readState, reconcile, requestMode, signalSupported } from './lib/modes.js';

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
/** Whether each mode is on, as last read. */
const on = { passkeys: false, signal: false, capture: false };
/** Whether the permission of the modes is granted, as last read: a click cannot wait for it. */
let granted = false;
/** The signal opens this popup itself: not offered to browsers that do not let it. */
const signalPossible = signalSupported();
/** The rules of a popup opened by the signal of a page (ADR 0104 § 5). */
const guard = createGuard({ onChange: showHold });
/** The background script's answer; without a clear one in time, the rules apply. */
const opening = Promise.race([
  api.runtime.sendMessage({ popup: 'opened' }).catch(() => null),
  new Promise((resolve) => setTimeout(() => resolve(null), 1000)),
]).then((reply) => {
  guard.opened(reply);
  return reply;
});
/** The logins of the page, as last listed. */
let entries = [];
/** What the user name field of the page asks for: `email`, `tel` or null (ADR 0107 § 4). */
let fieldKind = null;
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
  signal: () => t('signal_heading'),
  capture: () => t('capture_heading'),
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
  show('passkeys-row', reachable || on.passkeys);
  show('signal-row', (signalPossible && reachable) || on.signal);
  // It opens this popup too.
  show('capture-row', (signalPossible && reachable) || on.capture);
}

/** The actions that confirm something show that they do nothing yet. */
function showHold() {
  const held = guard.held;
  document.body.classList.toggle('held', held);
  for (const b of document.querySelectorAll('.entry, #save-submit, #gen-use')) {
    if (held) b.setAttribute('aria-disabled', 'true');
    else b.removeAttribute('aria-disabled');
  }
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
  // The bar shows the site of the tab again, after an offer for another one.
  show('site', origin !== null);
  if (generated) {
    go('generator');
    $('gen-use').focus();
    return;
  }
  go('home');
  $({ save: 'propose', generator: 'open-generator', passkeys: 'open-passkeys', signal: 'open-signal', capture: 'open-capture' }[from])?.focus();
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

async function fill(entry, login) {
  if (filling || guard.blocked()) return;
  filling = true;
  const r = await fillForTab(tab, entry, login);
  filling = false;
  if (r.ok) window.close();
  else say(r.error);
}

/**
 * The login shown on the row of `entry`, the one a click fills: the one the page's field asks
 * for, or the one found by what is typed when nothing else on the row matches it.
 */
function shownLogin(entry, query) {
  const proposed = proposedLogin(entry, fieldKind);
  if (query === '' || matches(query, [entry.title, proposed, entry.alias])) return proposed;
  return loginsOf(entry).find((l) => matches(query, [entry.title, l.value, entry.alias]))?.value ?? proposed;
}

/** The logins that match what is typed; the first one is chosen. */
function renderEntries() {
  const query = $('search').value.trim();
  const found = entries.filter((e) => matches(query, [e.title, ...loginsOf(e).map((l) => l.value), e.alias]));
  $('entries').replaceChildren(
    ...found.map((e) => {
      // The site is known: the account is what tells two logins apart.
      const login = shownLogin(e, query);
      const lines = login ? [e.title] : [];
      // With several vaults, every login says which vault it comes from.
      if (e.alias && vaults.length > 1) lines.push(t('entry_vault', e.alias));
      const fills = { action: t('fill'), key: t('key_enter') };
      const others = loginsOf(e).filter((l) => l.value !== login);
      const items = others.map((l) => entryRow({ name: l.value, lines: l.label ? [l.label] : [], ...fills }, () => fill(e, l.value)));
      const more = items.length > 0 ? { label: plural('other_logins', items.length, items.length, e.title), items } : undefined;
      return entryRow({ name: login || e.title, lines, ...fills, more }, () => fill(e, login));
    }),
  );
  show('no-match', entries.length > 0 && found.length === 0);
  // Opened by the signal, no row is chosen until the user types or takes the arrows.
  choose(guard.guarded && query === '' ? null : $('entries').querySelector('button'));
  showHold();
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

/** "Not now", or Escape: an offer refused is forgotten, and nothing else was asked. */
function cancel() {
  const offered = pending?.offered === true;
  goBack();
  if (offered) window.close();
}

/**
 * The login the user just submitted in this tab, when Hirzla does not know it (ADR 0111). It
 * is for the site that was sent it, which may not be the one shown now.
 */
async function openOffer() {
  const offer = await api.runtime.sendMessage({ popup: 'offer', tabId: tab?.id }).catch(() => null);
  if (typeof offer?.password !== 'string' || typeof offer.origin !== 'string') return;
  openSaveForm({ ...offer, title: hostOf(offer.origin) }, { offered: true });
  show('site', offer.origin === origin);
}

/**
 * The save form. A login read from the page is saved as is; a generated password is saved
 * first, then filled into the page (`generated`): a click in the page closes the popup, and
 * a password filled but not saved would be lost. A login submitted in the page is `offered`.
 */
function openSaveForm(login, { generated = false, offered = false, slide = false } = {}) {
  pending = { origin: login.origin, password: login.password, generated, offered };
  const where = document.createElement('code');
  where.id = 'save-origin';
  where.textContent = login.origin;
  fillWith($('save-hint'), generated ? 'save_hint_generated' : offered ? 'save_hint_offered' : 'save_hint_read', where);
  $('save-cancel').textContent = t(offered ? 'save_not_now' : 'cancel');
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
  // Opened on its own, the form takes nothing of what is typed in the page.
  if (!guard.guarded) $(login.username ? 'save-title' : 'save-username').focus();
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
  if (pending?.offered) api.runtime.sendMessage({ popup: 'settled' }).catch(() => {});
  pending = null;
  destination = () => null;
  show('save-where', false);
  $('save').reset();
}

/**
 * Proposes the signal, once (ADR 0104 § 6): when the vault can be read, so that opening it
 * stays the only thing asked until then.
 */
async function offerSignal() {
  if (!signalPossible || on.signal || (await readState()).offered) return;
  show('offer');
  await markOffered();
}

function closeOffer() {
  show('offer', false);
}

async function refresh({ first = false } = {}) {
  const [r] = await Promise.all([listForTab(tab), first ? opening : null]);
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
  // Only a secret with several logins needs to know what the page asks for.
  fieldKind = entries.some((e) => e.logins) ? await fieldKindForTab(tab) : null;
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
  // Opened by the signal, nothing takes it: an Enter meant for the page fills nothing.
  if (!first || !guard.guarded) (some ? chosen : $('propose'))?.focus();
  if (!some) sayText(messageFor('not_found'));
}

/** The texts of each mode's screen, by state. */
const MODE_TEXTS = {
  passkeys: {
    state: () => t(on.passkeys ? 'passkeys_on' : 'passkeys_off'),
    short: () => t(on.passkeys ? 'passkeys_short_on' : 'passkeys_short_off'),
    failed: () => t('passkeys_failed'),
  },
  signal: {
    state: () => t(on.signal ? 'signal_on' : 'signal_off'),
    short: () => t(on.signal ? 'signal_short_on' : 'signal_short_off'),
    failed: () => t('signal_failed'),
  },
  capture: {
    state: () => t(on.capture ? 'capture_on' : 'capture_off'),
    short: () => t(on.capture ? 'signal_short_on' : 'signal_short_off'),
    failed: () => t('capture_failed'),
  },
};

function showMode(mode) {
  showTools();
  const toggle = $(`${mode}-toggle`);
  toggle.textContent = t(on[mode] ? 'passkeys_disable' : 'passkeys_enable');
  toggle.classList.toggle('primary', !on[mode]);
  $(`${mode}-state`).textContent = MODE_TEXTS[mode].state();
  $(`${mode}-short`).textContent = MODE_TEXTS[mode].short();
  show(`${mode}-help`, !on[mode]);
}

async function readModes() {
  granted = await permissionGranted();
  for (const mode of Object.keys(MODE_TEXTS)) {
    on[mode] = await modeOn(mode);
    showMode(mode);
  }
}

/**
 * Turns a mode on. The permission is asked first, in the click itself: browsers only show
 * their prompt for a user gesture. Refused, nothing changes.
 */
async function turnOn(mode, button) {
  const asked = requestMode(mode, granted);
  button.disabled = true;
  // The background script does the same as soon as the permission is granted, in case the
  // browser's prompt closed this popup.
  const accepted = await asked.catch(() => false);
  if (accepted) await enable(mode);
  await readModes();
  button.disabled = false;
  if (accepted && !on[mode]) sayText(MODE_TEXTS[mode].failed());
}

async function turnOff(mode, button) {
  button.disabled = true;
  await disable(mode);
  await readModes();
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

function openMode(mode, slide) {
  go(mode, slide);
  $(`${mode}-toggle`).focus();
}

/** The actions with a key of their own, with Alt; the letter is the one of the key cap. */
const SHORTCUTS = { KeyE: 'propose', KeyG: 'open-generator', KeyK: 'open-passkeys', KeyS: 'open-signal', KeyP: 'open-capture', KeyL: 'lock' };

function onKey(ev) {
  if (ev.isComposing) return;
  if (ev.key === 'Escape') {
    // On the home screen, without a search, Escape closes the popup: the browser's own.
    if (view() !== 'home') cancel();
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
  unfoldWithArrows(ev);
  // A letter typed on a row goes to the search field.
  if (ev.key.length === 1 && ev.key !== ' ' && !ev.ctrlKey && !ev.metaKey && !$('search-field').hidden) $('search').focus();
}

/**
 * Runs the shortcut that opened this popup, if one did, for the tab it was pressed on. Never
 * in a popup a page may have opened (ADR 0104 § 5). Tells whether one did.
 */
async function runShortcut() {
  const shortcut = (await opening)?.shortcut;
  if (!shortcut || guard.guarded || shortcut.tabId !== tab?.id) return false;
  if (shortcut.command === 'generate' && reachable) await openGenerator(false);
  if (shortcut.command === 'fill') {
    // Several logins, or some not shown: the first one has the focus, the user chooses.
    const entry = onlyEntry(entries, !$('truncated').hidden || !$('locked-vaults').hidden);
    if (entry) await fill(entry, proposedLogin(entry, fieldKind));
  }
  return true;
}

async function main() {
  localizePage(document);
  showHold();
  // Before every other listener: a press that began too early confirms nothing.
  for (const type of ['keydown', 'keyup', 'pointerdown', 'pointerup']) {
    window.addEventListener(type, (ev) => guard[type](ev), true);
  }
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
    if (!pending || guard.blocked()) return;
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
  $('save-cancel').addEventListener('click', cancel);

  $('open-generator').addEventListener('click', (ev) => openGenerator(ev.detail > 0));
  $('open-passkeys').addEventListener('click', (ev) => openMode('passkeys', ev.detail > 0));
  $('open-signal').addEventListener('click', (ev) => openMode('signal', ev.detail > 0));
  $('open-capture').addEventListener('click', (ev) => openMode('capture', ev.detail > 0));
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
    if (guard.blocked()) return;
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

  for (const mode of Object.keys(MODE_TEXTS)) {
    const toggle = $(`${mode}-toggle`);
    toggle.addEventListener('click', () => (on[mode] ? turnOff(mode, toggle) : turnOn(mode, toggle)));
  }
  $('offer-enable').addEventListener('click', async () => {
    await turnOn('signal', $('offer-enable'));
    if (on.signal) closeOffer();
  });
  $('offer-later').addEventListener('click', closeOffer);
  // A request once refused, or a permission taken back, leaves no state behind.
  await reconcile();
  await readModes();

  $('lock').addEventListener('click', async () => {
    const r = await lockVault();
    if (!r.ok) return say(r.error);
    await refresh();
  });

  await refresh({ first: true });
  // What a shortcut asks comes first; a login waiting to be saved stays under the badge.
  if (!(await runShortcut()) && reachable && !$('state').matches(':not([hidden]):not(.open)')) await openOffer();
  // Drawn: the delay of a popup opened by the signal, or on an offer, starts now.
  requestAnimationFrame(() => guard.shown());
  if (view() === 'home' && !$('propose-row').hidden) await offerSignal();
}

main().catch(() => say('inject'));
