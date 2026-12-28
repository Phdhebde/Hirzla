// What the popup does, each step on an explicit click of the user in the popup (browser UI
// that a web page can neither draw over nor click). Nothing here runs on its own: the
// extension has no background script and no content script.
//
// Secrets only transit: a password received from the host is handed to the page and the
// reference dropped; nothing is written to extension storage (no storage permission).

import { checkInjection, sanitizeEntries, sanitizeTargets, sanitizeVaults, alreadySaved } from './decide.js';
import { originOfUrl, hostOf } from './origin.js';
import { pageAgent } from './page.js';

/** Name of the native messaging host (docs: apps/extension/README.md). */
export const HOST = 'hirzla.native_host';

/** WebExtension API: `browser` on Firefox, `chrome` on Chromium (both promise-based in MV3). */
export const api = globalThis.browser ?? globalThis.chrome;

/**
 * One message to the native host; the browser starts it for the message.
 * @param {object} message
 * @returns {Promise<{ok: boolean, error?: string, [k: string]: unknown}>}
 */
export async function ask(message) {
  let reply;
  try {
    reply = await api.runtime.sendNativeMessage(HOST, message);
  } catch {
    return { ok: false, error: 'host_unavailable' };
  }
  if (!reply || typeof reply !== 'object' || typeof reply.ok !== 'boolean') {
    return { ok: false, error: 'host_error' };
  }
  if (!reply.ok && typeof reply.error !== 'string') return { ok: false, error: 'host_error' };
  return reply;
}

/** The canonical https origin of a tab, from the browser, or null. */
export function tabOrigin(tab) {
  return tab && typeof tab.url === 'string' ? originOfUrl(tab.url) : null;
}

/**
 * Runs the page agent in the main frame (frame 0) of `tabId` only, after checking that the
 * tab still shows `origin`. The answer counts only if it comes from frame 0 and the page says
 * it is the top-level document of `origin`.
 */
async function runInMainFrame(tabId, origin, action, data) {
  let tab;
  try {
    tab = await api.tabs.get(tabId);
  } catch {
    return { ok: false, reason: 'navigated' };
  }
  if (tabOrigin(tab) !== origin) return { ok: false, reason: 'navigated' };
  let results;
  try {
    results = await api.scripting.executeScript({
      target: { tabId, frameIds: [0] },
      func: pageAgent,
      args: [action, origin, data ?? null],
    });
  } catch {
    // Firefox and Chromium refuse to inject when the activeTab grant does not cover the
    // document now in the tab (it navigated to another origin).
    return { ok: false, reason: 'navigated' };
  }
  return checkInjection(results, origin);
}

/**
 * The vault state, then the logins registered for the exact origin of `tab`. With several
 * vaults (ADR 0085): `vaults` names each one with its state, and each login carries its
 * vault; a locked vault is never asked.
 */
export async function listForTab(tab) {
  const origin = tabOrigin(tab);
  if (!origin) return { ok: false, error: 'unsupported_page' };
  const status = await ask({ type: 'status' });
  if (!status.ok) return status;
  // Without the vault registry the host names no vault, and the answers are those of before.
  const vaults = sanitizeVaults(status.vaults);
  const named = vaults.length > 0 ? { vaults } : {};
  if (status.state === 'absent') return { ok: false, error: 'no_vault', origin, ...named };
  if (status.state !== 'unlocked') return { ok: false, error: 'locked', origin, ...named };
  const found = await ask({ type: 'match', origin });
  if (!found.ok) return { ...found, origin, ...named };
  return { ok: true, origin, ...named, entries: sanitizeEntries(found.entries), truncated: found.truncated === true };
}

/** `message` for the vault of `where`, when it names one. */
function inVault(message, where) {
  return where && typeof where.vault === 'string' ? { ...message, vault: where.vault } : message;
}

/**
 * What the user name field of the page asks for, to propose the right login of a secret that
 * has several (ADR 0107 § 4). The page is neither changed nor scrolled, and nothing typed in
 * it is read.
 * @returns {Promise<'email' | 'tel' | null>}
 */
export async function fieldKindForTab(tab) {
  const origin = tabOrigin(tab);
  if (!origin) return null;
  const r = await runInMainFrame(tab.id, origin, 'field');
  return r.ok && ['email', 'tel'].includes(r.value.kind) ? r.value.kind : null;
}

/**
 * Fills `entry` into the page of `tab`: first checks that the main frame has a visible
 * password field, then asks the host for the login of the exact origin (the core refuses
 * any other), then fills it in the main frame only. `wanted` is one of the logins of the
 * entry, as shown to the user; the core refuses a value the secret does not hold.
 */
export async function fillForTab(tab, entry, wanted = null) {
  const origin = tabOrigin(tab);
  if (!origin) return { ok: false, error: 'unsupported_page' };
  const probe = await runInMainFrame(tab.id, origin, 'inspect');
  if (!probe.ok) return { ok: false, error: probe.reason };
  // The login is asked to the vault that proposed it, never to another one.
  const message = { type: 'fill', origin, locker: entry.locker, id: entry.id };
  // The main login is not named: a host of before only knows that one.
  if (typeof wanted === 'string' && wanted !== entry.username) message.login = wanted;
  const login = await ask(inVault(message, entry));
  if (!login.ok) return { ok: false, error: login.error };
  if (typeof login.password !== 'string') return { ok: false, error: 'host_error' };
  const done = await runInMainFrame(tab.id, origin, 'fill', {
    username: typeof login.username === 'string' ? login.username : null,
    password: login.password,
  });
  return done.ok ? { ok: true } : { ok: false, error: done.reason };
}

/** Reads the login typed in the page of `tab`, to propose saving it. */
export async function readLoginForTab(tab) {
  const origin = tabOrigin(tab);
  if (!origin) return { ok: false, error: 'unsupported_page' };
  const r = await runInMainFrame(tab.id, origin, 'read');
  if (!r.ok) return { ok: false, error: r.reason };
  return {
    ok: true,
    origin,
    title: hostOf(origin),
    username: typeof r.value.username === 'string' && r.value.username !== '' ? r.value.username : null,
    password: r.value.password,
  };
}

/**
 * Before a generated password is saved then used: checks that the page of `tab` has a
 * visible password field and reads the user name typed so far. Nothing is written.
 */
export async function prepareGeneratedForTab(tab) {
  const origin = tabOrigin(tab);
  if (!origin) return { ok: false, error: 'unsupported_page' };
  const r = await runInMainFrame(tab.id, origin, 'username');
  if (!r.ok) return { ok: false, error: r.reason };
  return {
    ok: true,
    origin,
    title: hostOf(origin),
    username: typeof r.value.username === 'string' && r.value.username !== '' ? r.value.username : null,
  };
}

/** Puts a generated password into the new-password fields of the page of `tab`. */
export async function useGeneratedForTab(tab, password) {
  const origin = tabOrigin(tab);
  if (!origin) return { ok: false, error: 'unsupported_page' };
  const r = await runInMainFrame(tab.id, origin, 'new_password', { password });
  if (!r.ok) return { ok: false, error: r.reason };
  return {
    ok: true,
    origin,
    title: hostOf(origin),
    username: typeof r.value.username === 'string' && r.value.username !== '' ? r.value.username : null,
  };
}

/**
 * The lockers a login may be saved in, with their folders (`api-locale.md` § 28), in the
 * vault of `where` or the destination vault. An older core answers `unsupported_version`.
 * @param {{vault: string} | null} [where]
 */
export async function saveTargets(where = null) {
  const r = await ask(inVault({ type: 'targets' }, where));
  if (!r.ok) return r;
  return { ok: true, lockers: sanitizeTargets(r.lockers) };
}

/**
 * Saves a new login for `origin`, unless one with the same user name already exists there.
 * With several vaults, `where` names the vault to save into: the check and the save are for
 * that vault only. `where.locker` and `where.folder` name the locker and the folder; without
 * them, the personal locker, at its root.
 * @param {string} origin
 * @param {{title?: string, username: string | null, password: string}} login
 * @param {{vault?: string, locker?: string, folder?: string} | null} [where]
 */
export async function saveLogin(origin, login, where = null) {
  if (!originOfUrl(origin)) return { ok: false, error: 'unsupported_page' };
  if (typeof login.password !== 'string' || login.password === '') return { ok: false, error: 'no_password' };
  const found = await ask(inVault({ type: 'match', origin }, where));
  if (!found.ok) return found;
  if (alreadySaved(sanitizeEntries(found.entries), login.username)) return { ok: false, error: 'exists' };
  const message = inVault({ type: 'save', origin, password: login.password }, where);
  if (where && typeof where.locker === 'string') {
    message.locker = where.locker;
    if (typeof where.folder === 'string') message.folder = where.folder;
  }
  if (login.title) message.title = login.title;
  if (login.username) message.username = login.username;
  return ask(message);
}

/** A password from the core's generator. */
export async function generate(length, symbols) {
  const r = await ask({ type: 'generate', length, symbols });
  if (r.ok && typeof r.password !== 'string') return { ok: false, error: 'host_error' };
  return r;
}

/** Asks the desktop application to bring its window to the front (ADR 0071). */
export function showApp() {
  return ask({ type: 'show' });
}

/** Locks the vault. */
export function lockVault() {
  return ask({ type: 'lock' });
}
