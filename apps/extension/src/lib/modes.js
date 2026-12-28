// The modes that put a script in the pages: passkeys (ADR 0079 § 6), the sign-in signal
// (ADR 0104 § 6) and the offer to save (ADR 0111). They need the same host permission, so the
// permission alone says nothing: each mode has its own state, and the permission is given back
// when all are off.
//
// A mode works while its state is on, the permission granted and its scripts registered.
// Every function here is idempotent: the popup and the background script may both run them
// for the same click.

import { api } from './actions.js';
import { CONTENT_SCRIPTS, ORIGINS } from './passkey.js';

/** Everything the extension stores: four booleans (ADR 0104 § 6, ADR 0111 § 4), nothing about sites. */
export const STORED = ['signal', 'passkeys', 'capture', 'offered'];

/** The scripts of each mode: top frame of https pages only. */
export const MODES = {
  passkeys: CONTENT_SCRIPTS,
  signal: [
    {
      id: 'hirzla-signal',
      matches: ORIGINS,
      js: ['signal.js'],
      runAt: 'document_idle',
      allFrames: false,
    },
  ],
  capture: [
    {
      id: 'hirzla-capture',
      matches: ORIGINS,
      js: ['capture.js'],
      runAt: 'document_idle',
      allFrames: false,
    },
  ],
};

const idsOf = (mode) => MODES[mode].map((s) => s.id);
const ALL_OFF = Object.fromEntries(Object.keys(MODES).map((mode) => [mode, false]));

/**
 * Whether this browser lets an extension open its own popup from a click in a page: Chrome
 * 127 and later, Firefox 149 and later on a computer. Before, the signal is not offered.
 * @param {string} userAgent
 */
export function signalSupported(userAgent = navigator.userAgent) {
  if (/Android|Mobile/.test(userAgent)) return false;
  const firefox = /\bFirefox\/(\d+)/.exec(userAgent);
  if (firefox) return Number(firefox[1]) >= 149;
  const chrome = /Chrom(?:e|ium)\/(\d+)/.exec(userAgent);
  return chrome !== null && Number(chrome[1]) >= 127;
}

/** The stored values; anything else than `true` is off. */
export async function readState() {
  const s = await api.storage.local.get(STORED).catch(() => ({}));
  return Object.fromEntries(STORED.map((k) => [k, s[k] === true]));
}

/** The proposal of the signal was shown: it is not shown again. */
export async function markOffered() {
  await api.storage.local.set({ offered: true });
}

/** Whether the permission of the modes is granted. */
export async function permissionGranted() {
  try {
    return await api.permissions.contains({ origins: ORIGINS });
  } catch {
    return false;
  }
}

/** Whether the scripts of `mode` are registered: they are only while the mode is on. */
export async function scriptsRegistered(mode) {
  const ids = idsOf(mode);
  const registered = await api.scripting.getRegisteredContentScripts({ ids }).catch(() => []);
  return registered.length === ids.length;
}

/** Whether `mode` works: state on, permission granted, scripts registered. */
export async function modeOn(mode) {
  return (await readState())[mode] && (await permissionGranted()) && (await scriptsRegistered(mode));
}

async function unregister(mode) {
  await api.scripting.unregisterContentScripts({ ids: idsOf(mode) }).catch(() => {});
}

async function register(mode) {
  if (await scriptsRegistered(mode)) return;
  await unregister(mode);
  // Another caller may have registered them meanwhile: a duplicate id is not a failure.
  await api.scripting.registerContentScripts(MODES[mode]).catch(() => {});
}

/**
 * Brings the registered scripts in line with the state and the permission. Without the
 * permission every mode goes off, so that granting it again later turns nothing on by itself.
 */
export async function reconcile() {
  const granted = await permissionGranted();
  const state = await readState();
  if (!granted && Object.keys(MODES).some((mode) => state[mode])) await api.storage.local.set(ALL_OFF);
  for (const mode of Object.keys(MODES)) {
    if (granted && state[mode]) await register(mode);
    else await unregister(mode);
  }
}

/**
 * After an installation or an update. Before ADR 0104 there was no state and the permission
 * alone meant that the passkey mode was on: that mode is kept. The signal stays off.
 * @param {string | undefined} reason
 */
export async function installed(reason) {
  const { passkeys } = await api.storage.local.get(['passkeys']).catch(() => ({ passkeys: false }));
  if (passkeys === undefined) {
    await api.storage.local.set({ passkeys: reason === 'update' && (await permissionGranted()) });
  }
  await reconcile();
}

/**
 * Asks the browser for the permission and says which mode it is for. To be called in the
 * click itself, without waiting for anything before: browsers only show their prompt for a
 * user gesture. The state is written first, because the prompt often closes the popup: the
 * background script then finishes (`permissions.onAdded`).
 * @param {'signal' | 'passkeys' | 'capture'} mode
 * @param {boolean} granted whether the permission was already granted, as last read
 * @returns {Promise<boolean>}
 */
export function requestMode(mode, granted) {
  // Without the permission no mode is on: a request once refused leaves nothing behind.
  const written = api.storage.local.set(granted ? { [mode]: true } : { ...ALL_OFF, [mode]: true });
  const asked = api.permissions.request({ origins: ORIGINS }).catch(() => false);
  return Promise.all([asked, written]).then(async ([ok]) => {
    if (!ok) await api.storage.local.set({ [mode]: false });
    return ok;
  });
}

/** Turns `mode` on, permission granted: its scripts, and the tabs already open. */
export async function enable(mode) {
  await api.storage.local.set({ [mode]: true });
  await reconcile();
  if (await modeOn(mode)) await injectOpenTabs(mode);
}

/** Turns `mode` off, without touching the others. */
export async function disable(mode) {
  await api.storage.local.set({ [mode]: false });
  await unregister(mode);
  const state = await readState();
  if (!Object.keys(MODES).some((m) => state[m])) await api.permissions.remove({ origins: ORIGINS }).catch(() => {});
}

/** The permission was just granted: the mode it was asked for goes on, open tabs included. */
export async function permissionAdded() {
  await reconcile();
  for (const mode of Object.keys(MODES)) if (await modeOn(mode)) await injectOpenTabs(mode);
}

/**
 * Puts the scripts of `mode` into the https tabs already open, top frame only: a registered
 * script only reaches the pages loaded after its registration. The scripts refuse to run
 * twice in the same page.
 */
export async function injectOpenTabs(mode) {
  const tabs = await api.tabs.query({ url: ORIGINS }).catch(() => []);
  await Promise.all(
    tabs.map(async (tab) => {
      if (typeof tab.id !== 'number') return;
      const target = { tabId: tab.id, frameIds: [0] };
      try {
        for (const s of MODES[mode]) {
          await api.scripting.executeScript({ target, files: s.js, ...(s.world ? { world: s.world } : {}) });
        }
      } catch {
        // A tab the browser does not let extensions touch (store, error page): skipped.
      }
    }),
  );
}
