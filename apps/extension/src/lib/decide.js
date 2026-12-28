// Pure decisions of the extension, kept apart so that they can be tested without a browser.

import { t } from './i18n.js';

const HEX32 = /^[0-9a-f]{32}$/;

/**
 * Checks what `scripting.executeScript` returned for an injection into the main frame: one
 * result, from frame 0, whose page reports being the top-level document of `expectedOrigin`.
 * Anything else is a refusal, never a partial success.
 * @param {unknown} results
 * @param {string} expectedOrigin
 * @returns {{ok: true, value: object} | {ok: false, reason: string}}
 */
export function checkInjection(results, expectedOrigin) {
  if (!Array.isArray(results) || results.length !== 1) return { ok: false, reason: 'frame' };
  const [r] = results;
  if (!r || typeof r !== 'object' || r.frameId !== 0) return { ok: false, reason: 'frame' };
  const v = r.result;
  if (!v || typeof v !== 'object') return { ok: false, reason: 'inject' };
  if (v.top !== true) return { ok: false, reason: 'frame' };
  if (v.origin !== expectedOrigin) return { ok: false, reason: 'origin' };
  if (v.ok !== true) return { ok: false, reason: typeof v.reason === 'string' ? v.reason : 'inject' };
  return { ok: true, value: v };
}

/** Longest vault alias, in UTF-16 units (64 bytes at most in the registry). */
const MAX_ALIAS = 64;

/**
 * The vault an element of the host comes from (several vaults, ADR 0085): its identifier and
 * its alias, or null when the element names none. A malformed vault makes the element
 * unusable: `undefined`.
 * @param {{vault?: unknown, alias?: unknown}} e
 * @returns {{vault: string, alias: string} | null | undefined}
 */
function vaultOf(e) {
  if (e.vault === undefined && e.alias === undefined) return null;
  if (typeof e.vault !== 'string' || !HEX32.test(e.vault)) return undefined;
  if (typeof e.alias !== 'string' || e.alias === '' || e.alias.length > MAX_ALIAS) return undefined;
  return { vault: e.vault, alias: e.alias };
}

/** Most other logins read for one secret, and the longest one (the core's own limits). */
const MAX_LOGINS = 64;
const MAX_LOGIN = 1024;

/**
 * The other logins of a secret (ADR 0107), well-formed and each value once; an older host
 * gives none.
 * @param {unknown} logins
 * @param {string | null} main
 * @returns {{value: string, label: string | null}[]}
 */
function sanitizeLogins(logins, main) {
  if (!Array.isArray(logins)) return [];
  const seen = new Set([main]);
  const out = [];
  for (const l of logins.slice(0, MAX_LOGINS)) {
    if (!l || typeof l !== 'object') continue;
    if (typeof l.value !== 'string' || l.value === '' || l.value.length > MAX_LOGIN || seen.has(l.value)) continue;
    seen.add(l.value);
    out.push({ value: l.value, label: typeof l.label === 'string' && l.label !== '' ? l.label : null });
  }
  return out;
}

/**
 * Every login of an entry, the main one first.
 * @param {{username: string | null, logins?: {value: string, label: string | null}[]}} entry
 * @returns {{value: string, label: string | null}[]}
 */
export function loginsOf(entry) {
  const main = entry.username ? [{ value: entry.username, label: null }] : [];
  return [...main, ...(entry.logins ?? [])];
}

/** Whether `text` reads as a phone number: digits and the signs between them, 6 digits. */
function isPhone(text) {
  return /^[\d\s+.()-]+$/.test(text) && (text.match(/\d/g) ?? []).length >= 6;
}

/**
 * The login proposed for the field of the page (ADR 0107 § 4): the first one that looks like
 * what the field asks for, else the main one. The page only sways the choice among the
 * logins of one account, and the user sees it before the click.
 * @param {{username: string | null, logins?: {value: string, label: string | null}[]}} entry
 * @param {'email' | 'tel' | null} kind
 * @returns {string | null}
 */
export function proposedLogin(entry, kind) {
  const all = loginsOf(entry).map((l) => l.value);
  const fits = { email: (v) => v.includes('@'), tel: isPhone }[kind];
  return (fits && all.find(fits)) || (all[0] ?? null);
}

/**
 * What the "fill" shortcut fills without asking (ADR 0110): the entry of the site when it is
 * the only one and has one login at most. Otherwise null: the user chooses.
 * @template {{username: string | null, logins?: {value: string, label: string | null}[]}} E
 * @param {E[]} entries
 * @param {boolean} more whether there is more than what is listed: logins cut, vaults locked
 * @returns {E | null}
 */
export function onlyEntry(entries, more) {
  return !more && entries.length === 1 && loginsOf(entries[0]).length <= 1 ? entries[0] : null;
}

/**
 * Keeps only well-formed entries from the host's answer to `match`. With several vaults each
 * entry also carries the identifier and the alias of its vault; `logins` are its other logins.
 * @param {unknown} entries
 * @returns {{locker: string, id: string, title: string, username: string | null, logins?: {value: string, label: string | null}[], vault?: string, alias?: string}[]}
 */
export function sanitizeEntries(entries) {
  if (!Array.isArray(entries)) return [];
  const out = [];
  for (const e of entries) {
    if (!e || typeof e !== 'object') continue;
    if (typeof e.locker !== 'string' || !HEX32.test(e.locker)) continue;
    if (typeof e.id !== 'string' || !HEX32.test(e.id)) continue;
    if (typeof e.title !== 'string') continue;
    const where = vaultOf(e);
    if (where === undefined) continue;
    const username = typeof e.username === 'string' ? e.username : null;
    const logins = sanitizeLogins(e.logins, username);
    out.push({ locker: e.locker, id: e.id, title: e.title, username, ...(logins.length > 0 ? { logins } : {}), ...(where ?? {}) });
  }
  return out;
}

const VAULT_STATES = ['absent', 'locked', 'unlocked', 'unavailable'];

/**
 * Keeps only well-formed vaults from the host's answer to `status` (several vaults,
 * ADR 0085). Without the vault registry the host names none: an empty list.
 * @param {unknown} vaults
 * @returns {{vault: string, alias: string, state: string, isDefault: boolean, target: boolean}[]}
 */
export function sanitizeVaults(vaults) {
  if (!Array.isArray(vaults)) return [];
  const out = [];
  for (const v of vaults) {
    if (!v || typeof v !== 'object') continue;
    const where = vaultOf(v);
    if (!where) continue;
    if (!VAULT_STATES.includes(v.state)) continue;
    out.push({ ...where, state: v.state, isDefault: v.default === true, target: v.target === true });
  }
  return out;
}

/** Longest locker or folder name shown, in UTF-16 units. */
const MAX_NAME = 512;
/** Deepest folder path shown (the core allows 32 levels). */
const MAX_DEPTH = 32;

/**
 * Keeps only well-formed lockers from the host's answer to `targets` (`api-locale.md` § 28):
 * where a login or a passkey may be saved, each with its folders.
 * @param {unknown} lockers
 * @returns {{locker: string, name: string, personal: boolean, folders: {folder: string, name: string, parent: string | null}[]}[]}
 */
export function sanitizeTargets(lockers) {
  if (!Array.isArray(lockers)) return [];
  const out = [];
  for (const l of lockers) {
    if (!l || typeof l !== 'object') continue;
    if (typeof l.locker !== 'string' || !HEX32.test(l.locker)) continue;
    if (typeof l.name !== 'string' || l.name === '' || l.name.length > MAX_NAME) continue;
    if (out.some((o) => o.locker === l.locker)) continue;
    const folders = [];
    for (const f of Array.isArray(l.folders) ? l.folders : []) {
      if (!f || typeof f !== 'object') continue;
      if (typeof f.folder !== 'string' || !HEX32.test(f.folder)) continue;
      if (typeof f.name !== 'string' || f.name === '' || f.name.length > MAX_NAME) continue;
      // No parent (absent, or null once sanitized): at the root of the locker.
      const root = f.parent === undefined || f.parent === null;
      if (!root && (typeof f.parent !== 'string' || !HEX32.test(f.parent))) continue;
      if (folders.some((o) => o.folder === f.folder)) continue;
      folders.push({ folder: f.folder, name: f.name, parent: f.parent ?? null });
    }
    out.push({ locker: l.locker, name: l.name, personal: l.personal === true, folders });
  }
  return out;
}

/**
 * The folders of a locker in the order of its tree (each folder followed by its
 * sub-folders, siblings in the core's order), with their path for display:
 * « Banques / Pro ». A folder whose parent is unknown is shown at the root.
 * @param {{folder: string, name: string, parent: string | null}[]} folders
 * @returns {{folder: string, label: string, depth: number}[]}
 */
export function folderPaths(folders) {
  const known = new Set(folders.map((f) => f.folder));
  const parentOf = (f) => (f.parent !== null && known.has(f.parent) && f.parent !== f.folder ? f.parent : null);
  const out = [];
  const seen = new Set();
  const walk = (parent, prefix, depth) => {
    if (depth >= MAX_DEPTH) return;
    for (const f of folders) {
      if (seen.has(f.folder) || parentOf(f) !== parent) continue;
      seen.add(f.folder);
      const label = prefix === '' ? f.name : `${prefix} / ${f.name}`;
      out.push({ folder: f.folder, label, depth });
      walk(f.folder, label, depth + 1);
    }
  };
  walk(null, '', 0);
  // Folders in a cycle, or too deep: still offered, at the root.
  for (const f of folders) {
    if (!seen.has(f.folder)) out.push({ folder: f.folder, label: f.name, depth: 0 });
  }
  return out;
}

/**
 * Whether a login with this user name already exists among `entries`, as the main login or
 * another one of a secret (the extension does not replace a saved password: that is done in
 * the application).
 * @param {{username: string | null, logins?: {value: string}[]}[]} entries
 * @param {string | null} username
 */
export function alreadySaved(entries, username) {
  const u = username ?? null;
  return entries.some((e) => (e.username ?? null) === u || (e.logins ?? []).some((l) => l.value === u));
}

/**
 * The catalog key (`_locales`) of the message for each error code of the host, the core or
 * the extension. The codes themselves are never translated nor shown.
 */
export const ERROR_MESSAGES = Object.freeze({
  unsupported_page: 'error_unsupported_page',
  host_unavailable: 'error_host_unavailable',
  host_error: 'error_host_error',
  core_not_running: 'error_core_not_running',
  untrusted_core: 'error_untrusted_core',
  core_error: 'error_core_error',
  no_vault: 'error_no_vault',
  locked: 'error_locked',
  no_app: 'error_no_app',
  not_found: 'error_not_found',
  unauthorized: 'error_unauthorized',
  invalid_origin: 'error_invalid_origin',
  invalid_input: 'error_invalid_input',
  bad_request: 'error_bad_request',
  throttled: 'error_throttled',
  busy: 'error_busy',
  navigated: 'error_navigated',
  frame: 'error_frame',
  origin: 'error_origin',
  inject: 'error_inject',
  no_field: 'error_no_field',
  hidden: 'error_hidden',
  no_password: 'error_no_password',
  exists: 'error_exists',
  too_large: 'error_too_large',
  unknown_vault: 'error_unknown_vault',
  unsupported_version: 'error_unsupported_version',
});

/**
 * A message for the user, in the language of the browser, for an error code of the host, the
 * core or the extension. Unknown codes get a generic message: the code itself is never shown
 * raw.
 * @param {string} code
 */
export function messageFor(code) {
  return t(Object.prototype.hasOwnProperty.call(ERROR_MESSAGES, code) ? ERROR_MESSAGES[code] : 'error_generic');
}
