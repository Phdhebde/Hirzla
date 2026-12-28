// Pure decisions of the offer to save a typed login (ADR 0111).

import { loginsOf } from './decide.js';

/** How long a login waits for the user's answer, in memory only. */
export const KEEP_MS = 120_000;

/** The longest values taken from a page: those of the save form. */
const MAX_USERNAME = 1024;
const MAX_PASSWORD = 4096;

/**
 * The login a page script sent, or null when it is malformed.
 * @param {{username?: unknown, password?: unknown}} message
 * @returns {{username: string | null, password: string} | null}
 */
export function capturedLogin({ username, password }) {
  if (typeof password !== 'string' || password === '' || password.length > MAX_PASSWORD) return null;
  if (typeof username !== 'string' || username.length > MAX_USERNAME) return null;
  return { username: username.trim() || null, password };
}

/**
 * Whether saving `username` is worth offering, given what the vault answered for the exact
 * origin (`listForTab`). In doubt, no: an offer at each sign-in would be worse than none.
 * @param {{ok: boolean, entries?: {username: string | null, logins?: {value: string, label: string | null}[]}[], truncated?: boolean}} list
 * @param {string | null} username
 */
export function worthOffering(list, username) {
  if (!list.ok || list.truncated) return false;
  // The second step of a sign-in does not say which account it is for.
  if (username === null) return list.entries.length === 0;
  const same = username.toLowerCase();
  return !list.entries.some((e) => loginsOf(e).some((l) => l.value.trim().toLowerCase() === same));
}
