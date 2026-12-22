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
 * The tools under the logins. Without the core the generator is hidden, and the passkey
 * setting only stays when the mode is on, since turning it off needs no core.
 */
function showTools() {
  show('generator', reachable);
  show('passkeys', reachable || passkeysOn);
}

/**
 * While the save form is open it stands alone under the site (see `body.saving` in the
 * style sheet), so that its buttons stay in view; a refusal is still shown above it.
 */
function showSaving(on) {
  document.body.classList.toggle('saving', on);
}

function sayText(text) {
  const m = $('message');
  m.textContent = text;
  m.classList.remove('alert');
  m.hidden = false;
}

function renderEntries(entries) {
  const list = $('entries');
  list.replaceChildren();
  for (const e of entries) {
    const li = document.createElement('li');
    const b = document.createElement('button');
    b.type = 'button';
    b.className = 'entry';
    const badge = document.createElement('span');
    badge.className = 'badge';
    badge.setAttribute('aria-hidden', 'true');
    badge.textContent = (e.title.trim()[0] ?? '?').toUpperCase();
    const names = document.createElement('span');
    names.className = 'names';
    const title = document.createElement('span');
    title.className = 'title';
    title.textContent = e.title;
    names.append(title);
    if (e.username) {
      const u = document.createElement('span');
      u.className = 'user';
      u.textContent = e.username;
      names.append(u);
    }
    // With several vaults, every login says which vault it comes from.
    if (e.alias && vaults.length > 1) {
      const v = document.createElement('span');
      v.className = 'vault';
      v.textContent = t('entry_vault', e.alias);
      names.append(v);
    }
    const fill = document.createElement('span');
    fill.className = 'fill';
    fill.textContent = t('fill');
    b.append(badge, names, fill);
    b.addEventListener('click', async () => {
      b.disabled = true;
      const r = await fillForTab(tab, e);
      b.disabled = false;
      if (r.ok) {
        window.close();
      } else {
        say(r.error);
      }
    });
    li.append(b);
    list.append(li);
  }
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
function openSaveForm(login, generated = false) {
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
  show('save');
  show('actions', false);
  showSaving(true);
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
  show('save', false);
  show('actions', origin !== null);
  showSaving(false);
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
    if (pending) closeSaveForm();
    show('logins', false);
    show('actions', false);
    show('lock', r.error !== 'locked' && r.error !== 'no_vault' && origin !== null);
    // The application is where the vault is created and unlocked.
    show('open-app', ['locked', 'no_vault', 'unsupported_page'].includes(r.error));
    return;
  }
  say(null);
  show('open-app', locked.length > 0);
  show('lock');
  show('actions');
  renderEntries(r.entries);
  show('logins', r.entries.length > 0);
  show('truncated', r.truncated);
  // The first match takes the focus: Enter fills it, as a click would.
  $('entries').querySelector('button')?.focus();
  if (r.entries.length === 0) sayText(messageFor('not_found'));
}

function showPasskeys(on) {
  passkeysOn = on;
  showTools();
  $('passkeys-toggle').textContent = t(on ? 'passkeys_disable' : 'passkeys_enable');
  $('passkeys-toggle').dataset.on = String(on);
  $('passkeys-state').textContent = t(on ? 'passkeys_on' : 'passkeys_off');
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

async function main() {
  localizePage(document);
  const [active] = await api.tabs.query({ active: true, currentWindow: true });
  tab = active ?? null;

  $('propose').addEventListener('click', async () => {
    const r = await readLoginForTab(tab);
    if (!r.ok) return say(r.error);
    openSaveForm(r);
  });

  $('save').addEventListener('submit', async (ev) => {
    ev.preventDefault();
    if (!pending) return;
    const chosen = chosenVault();
    const { origin: to, password, generated } = pending;
    $('save-submit').disabled = true;
    const r = await saveLogin(
      to,
      {
        title: $('save-title').value.trim(),
        username: $('save-username').value.trim() || null,
        password,
      },
      { ...(chosen ? { vault: chosen } : {}), ...(destination() ?? {}) },
    );
    $('save-submit').disabled = false;
    // Refused (already saved, locked…): the form stays, nothing is filled.
    if (!r.ok) return say(r.error);
    closeSaveForm();
    if (generated) {
      const used = await useGeneratedForTab(tab, password);
      await refresh();
      if (!used.ok) return sayText(t('saved_not_filled', messageFor(used.error)));
      return sayText(t('saved_filled'));
    }
    await refresh();
    sayText(t('saved'));
  });
  $('save-cancel').addEventListener('click', closeSaveForm);

  $('gen').addEventListener('click', async () => {
    const length = Number.parseInt($('gen-length').value, 10);
    const r = await generate(Number.isInteger(length) ? length : 20, $('gen-symbols').checked);
    if (!r.ok) return say(r.error);
    $('gen-value').textContent = r.password;
    show('gen-output');
    show('gen-use', origin !== null);
  });

  $('gen-use').addEventListener('click', async () => {
    const password = $('gen-value').textContent;
    const r = await prepareGeneratedForTab(tab);
    if (!r.ok) return say(r.error);
    openSaveForm({ ...r, password }, true);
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
