// Background script. It serves the modes that put a script in the pages, passkeys (ADR 0079
// § 6), the sign-in signal (ADR 0104) and the offer to save (ADR 0111): with all of them off, no content script is
// registered and no page can reach it. It also receives the keyboard shortcuts of the browser
// (ADR 0110), which open the popup.
//
// The signal only makes it open the popup: nothing is asked to the vault, nothing is noted
// about the page.
//
// With the passkey mode on, it receives the
// `navigator.credentials` requests relayed from the top frame of https pages, takes the
// page's origin from the browser (the message's sender, never the message), asks the user in
// a window of the extension, then asks the core through the native host. The core checks the
// relying party against that origin and holds every key.
//
// Nothing is stored: a pending request lives in memory until the user answers or closes the
// window; a login offered to be saved, two minutes at most.

import { ask, api, listForTab, saveTargets } from './lib/actions.js';
import { KEEP_MS, capturedLogin, worthOffering } from './lib/capture.js';
import { installed, permissionAdded, reconcile, scriptsRegistered } from './lib/modes.js';
import {
  ORIGINS,
  createMessage,
  domErrorFor,
  effectiveRpId,
  revive,
  senderOrigin,
  serializeCreate,
  serializeGet,
} from './lib/passkey.js';

/** Requests waiting for the user, by id. */
const pending = new Map();
let nextId = 1;

const CONSENT_PAGE = 'passkey.html';

function isConsentPage(sender) {
  return (
    sender?.id === api.runtime.id &&
    typeof sender.url === 'string' &&
    sender.url.startsWith(api.runtime.getURL(CONSENT_PAGE))
  );
}

/** Asks the core for the credentials of the request's site. */
async function candidatesFor(p) {
  const m = { type: 'passkey_candidates', origin: p.origin, rpId: p.rpId };
  if (p.request.allow) m.allow = p.request.allow;
  return ask(m);
}

/** What the consent window shows: the site, and for `get` the vault's state and accounts. */
async function details(p) {
  const base = { kind: p.kind, origin: p.origin, rpId: p.rpId };
  if (p.kind === 'create') {
    const status = await ask({ type: 'status' });
    const error = !status.ok ? status.error : status.state === 'unlocked' ? null : status.state === 'absent' ? 'no_vault' : 'locked';
    // Where the key may go (`api-locale.md` § 28); an older core: the personal locker.
    const targets = error ? null : await saveTargets();
    p.targets = targets?.ok ? targets.lockers : [];
    return {
      ...base,
      rpName: p.request.rpName,
      userName: p.request.userName,
      displayName: p.request.displayName,
      targets: p.targets,
      error,
    };
  }
  const found = await candidatesFor(p);
  if (!found.ok) return { ...base, error: found.error, candidates: [] };
  p.candidates = found.candidates;
  return {
    ...base,
    error: null,
    candidates: found.candidates.map((c, index) => ({
      index,
      title: c.title,
      userName: c.userName ?? null,
      displayName: c.displayName ?? null,
      // With several vaults (ADR 0085): the vault this account comes from.
      alias: typeof c.alias === 'string' ? c.alias : null,
    })),
  };
}

function settle(p, result) {
  pending.delete(p.id);
  p.resolve(result);
}

/**
 * Hands the request to the browser's own authenticator, once the page has the focus again:
 * browsers refuse a WebAuthn request from a page outside the active window, and that is the
 * consent window until it is closed. The page script waits for the focus itself (`refocus`):
 * it reaches the page after these calls return.
 */
async function handBack(p) {
  // First, so that closing the window below is not taken for a refusal.
  pending.delete(p.id);
  if (p.windowId !== null) await api.windows.remove(p.windowId).catch(() => {});
  if (typeof p.pageWindowId === 'number') {
    await api.windows.update(p.pageWindowId, { focused: true }).catch(() => {});
  }
  p.resolve({ fallback: true, refocus: true });
}

/**
 * The locker and folder the consent window chose, if they are among those offered: never a
 * destination the core did not propose.
 */
function chosenDestination(p, where) {
  if (!where || typeof where !== 'object' || typeof where.locker !== 'string') return null;
  const t = (p.targets ?? []).find((x) => x.locker === where.locker);
  if (!t) return null;
  if (typeof where.folder !== 'string') return { locker: t.locker };
  return t.folders.some((f) => f.folder === where.folder) ? { locker: t.locker, folder: where.folder } : null;
}

/** The user's choice in the consent window: does the work, returns what the window shows. */
async function answer(p, choice, index, where) {
  if (choice === 'cancel') {
    settle(p, { error: 'NotAllowedError' });
    return { done: true };
  }
  if (choice === 'other') {
    await handBack(p);
    return { done: true };
  }
  if (choice !== 'use') return { done: false, error: 'bad_request' };
  let reply;
  if (p.kind === 'create') {
    const m = createMessage(p.origin, p.request);
    const dest = chosenDestination(p, where);
    // The personal locker at its root is the default: no destination, any core takes it.
    const personal = (p.targets ?? []).find((t) => t.personal);
    if (dest && !(dest.locker === personal?.locker && dest.folder === undefined)) Object.assign(m, dest);
    reply = await ask(m);
  } else {
    const c = p.candidates?.[index];
    if (!c) return { done: false, error: 'bad_request' };
    const message = {
      type: 'passkey_assert',
      origin: p.origin,
      rpId: p.rpId,
      challenge: p.request.challenge,
      locker: c.locker,
      id: c.id,
      uv: p.request.uv,
    };
    // The assertion is asked to the vault that proposed the account, never to another one.
    if (typeof c.vault === 'string') message.vault = c.vault;
    reply = await ask(message);
  }
  if (!reply.ok) {
    // Excluded or unsupported: the page learns it now. Locked, verification: the window
    // says what to do and offers to try again.
    if (['credential_excluded', 'algorithm_unsupported', 'invalid_input', 'invalid_origin'].includes(reply.error)) {
      settle(p, { error: domErrorFor(reply.error) });
      return { done: true, error: reply.error };
    }
    return { done: false, error: reply.error };
  }
  const { ok: _ok, ...result } = reply;
  settle(p, { ok: true, ...result });
  return { done: true };
}

/** A request relayed from a page. Resolves with what the page script expects. */
async function fromPage(message, sender) {
  // A page loaded while the mode was on keeps its scripts after the mode is turned off:
  // its requests go to the browser's own authenticator.
  if (!(await scriptsRegistered('passkeys'))) return { fallback: true };
  const origin = senderOrigin(sender);
  if (!origin) return { fallback: true };
  const publicKey = revive(message.publicKey);
  const request = message.passkey === 'create' ? serializeCreate(publicKey) : serializeGet(publicKey);
  if (!request) return { fallback: true };
  const p = {
    id: nextId++,
    kind: message.passkey,
    origin,
    rpId: effectiveRpId(request.rpId, origin),
    request,
    windowId: null,
    pageWindowId: sender.tab.windowId,
    candidates: null,
  };
  if (p.kind === 'get') {
    // Nothing of Hirzla for this site: the browser's own authenticator, without a window.
    const status = await ask({ type: 'status' });
    if (!status.ok || status.state === 'absent') return { fallback: true };
    if (status.state === 'unlocked') {
      const found = await candidatesFor(p);
      if (!found.ok || found.candidates.length === 0) return { fallback: true };
    }
  }
  const done = new Promise((resolve) => {
    p.resolve = resolve;
  });
  pending.set(p.id, p);
  try {
    const win = await api.windows.create({
      url: api.runtime.getURL(`${CONSENT_PAGE}?r=${p.id}`),
      type: 'popup',
      width: 440,
      height: 560,
      focused: true,
    });
    p.windowId = win?.id ?? null;
  } catch {
    settle(p, { fallback: true });
  }
  return done;
}

// ---- Signal in sign-in pages (ADR 0104) ---------------------------------------------------

const POPUP_PAGE = 'popup.html';
/**
 * How long after a click on the signal a popup is taken as opened by it. Wide on purpose: a
 * popup slow to load must not pass for one opened from the icon. An icon clicked meanwhile
 * only waits half a second.
 */
const SIGNAL_WINDOW_MS = 10_000;
/** The last time a popup was opened without the user asking the browser for it. */
let lastSignal = Number.NEGATIVE_INFINITY;

function isPopup(sender) {
  return (
    sender?.id === api.runtime.id &&
    typeof sender.url === 'string' &&
    sender.url.split(/[?#]/)[0] === api.runtime.getURL(POPUP_PAGE)
  );
}

/** The label is about to be shown: whether the mode is still on, and the shortcut to name. */
async function signalLabel(sender) {
  if (!senderOrigin(sender) || !(await scriptsRegistered('signal'))) return { on: false };
  const commands = await api.commands.getAll().catch(() => []);
  return { on: true, shortcut: commands.find((c) => c.name === '_execute_action')?.shortcut ?? '' };
}

/** The signal was clicked: opens the popup, only over the active tab it comes from. */
async function signalOpen(sender) {
  if (!senderOrigin(sender) || sender.tab.active !== true) return { opened: false };
  if (!(await scriptsRegistered('signal'))) return { opened: false };
  lastSignal = performance.now();
  try {
    await api.action.openPopup({ windowId: sender.tab.windowId });
    return { opened: true };
  } catch {
    return { opened: false };
  }
}

// ---- Keyboard shortcuts (ADR 0110) --------------------------------------------------------

const COMMANDS = ['fill', 'generate'];
/** How long a shortcut waits for its popup: past that, a popup opened later runs nothing. */
const COMMAND_WINDOW_MS = 3_000;
/** The shortcut just pressed, and the tab it was pressed on; taken once. */
let pressed = null;

/** What the popup that just opened has to do, or null. */
function takeCommand() {
  const p = pressed;
  pressed = null;
  return p && performance.now() - p.at < COMMAND_WINDOW_MS ? { command: p.command, tabId: p.tabId } : null;
}

// Only the browser fires this event, for a key the user pressed: no page can. The popup is
// opened at once, without waiting for anything: older versions of Firefox require it.
api.commands.onCommand.addListener((command, tab) => {
  if (!COMMANDS.includes(command) || typeof tab?.id !== 'number') return;
  const mine = { command, tabId: tab.id, at: performance.now() };
  pressed = mine;
  // This opening is the user's own, whatever the signal did before; a click on the signal
  // that comes after puts its rules back (ADR 0104 § 5).
  lastSignal = Number.NEGATIVE_INFINITY;
  const forget = () => {
    if (pressed === mine) pressed = null;
  };
  try {
    api.action.openPopup({ windowId: tab.windowId }).catch(forget);
  } catch {
    // A browser that does not let an extension open its popup.
    forget();
  }
});

// ---- Offer to save a typed login (ADR 0111) -----------------------------------------------

/** How long a page that does not load another one is given before the offer. */
const SETTLE_MS = 1_000;
/** The login waiting for the user's answer: one at most, in memory only. */
let held = null;
/** Counts the forms submitted, so that a late answer of the vault never replaces a newer one. */
let captures = 0;

function badge(tabId, text) {
  // The tab may be gone.
  api.action.setBadgeText({ tabId, text }).catch(() => {});
}

function drop() {
  if (!held) return;
  clearTimeout(held.timer);
  badge(held.tabId, '');
  held = null;
}

/** Whether the page of `sender` may hand a login over: the mode on, never in private windows. */
async function captureOn(sender) {
  return senderOrigin(sender) !== null && sender.tab.incognito !== true && (await scriptsRegistered('capture'));
}

/** A sign-in form was submitted: kept only when the vault does not know this login. */
async function captured(message, sender) {
  captures += 1;
  const mine = captures;
  drop();
  const origin = senderOrigin(sender);
  const login = capturedLogin(message);
  if (!login || !(await captureOn(sender))) return;
  const list = await listForTab({ url: origin });
  if (mine !== captures || !worthOffering(list, login.username)) return;
  const h = { origin, ...login, tabId: sender.tab.id, proposed: false, timer: setTimeout(drop, KEEP_MS) };
  held = h;
  // The next page is waited for (`tabs.onUpdated`); this is for the sites that load none.
  setTimeout(() => propose(h), SETTLE_MS);
}

/** Opens the popup on the offer, once; the badge stays for later, or for want of a popup. */
async function propose(h) {
  const tab = await api.tabs.get(h.tabId).catch(() => null);
  if (held !== h || h.proposed || !tab || tab.status === 'loading') return;
  h.proposed = true;
  badge(h.tabId, '+');
  if (!tab.active) return;
  // The user did not ask for this popup: it follows the rules of the signal.
  lastSignal = performance.now();
  await api.action.openPopup({ windowId: tab.windowId }).catch(() => {});
}

/** What the popup opened on `tabId` offers to save, or null. */
async function offerFor(tabId) {
  if (!held || held.tabId !== tabId) return null;
  if (!(await scriptsRegistered('capture'))) drop();
  if (!held || held.tabId !== tabId) return null;
  held.proposed = true;
  const { origin, username, password } = held;
  return { origin, username, password };
}

api.tabs.onUpdated.addListener((tabId, change) => {
  if (held?.tabId !== tabId || change.status !== 'complete') return;
  // Browsers clear the badge of a tab that loads another page.
  if (held.proposed) badge(tabId, '+');
  else propose(held);
});
api.tabs.onRemoved.addListener((tabId) => {
  if (held?.tabId === tabId) drop();
});

api.runtime.onMessage.addListener((message, sender, sendResponse) => {
  if (!message || typeof message !== 'object') return false;
  let work = null;
  if ((message.passkey === 'create' || message.passkey === 'get') && sender?.tab) {
    work = fromPage(message, sender);
  } else if (message.signal === 'label' && sender?.tab) {
    work = signalLabel(sender);
  } else if (message.signal === 'open' && sender?.tab) {
    work = signalOpen(sender);
  } else if (message.popup === 'opened' && isPopup(sender)) {
    work = Promise.resolve({ bySignal: performance.now() - lastSignal < SIGNAL_WINDOW_MS, shortcut: takeCommand() });
  } else if (message.capture === 'on' && sender?.tab) {
    work = captureOn(sender).then((on) => ({ on }));
  } else if (message.capture === 'login' && sender?.tab) {
    work = captured(message, sender).then(() => ({}));
  } else if (message.popup === 'offer' && isPopup(sender)) {
    work = offerFor(message.tabId);
  } else if (message.popup === 'settled' && isPopup(sender)) {
    drop();
    work = Promise.resolve({});
  } else if (typeof message.consent === 'string' && isConsentPage(sender)) {
    const p = pending.get(Number(message.request));
    if (!p) {
      work = Promise.resolve({ done: true, gone: true });
    } else if (message.consent === 'details') {
      work = details(p);
    } else if (message.consent === 'answer') {
      work = answer(p, message.choice, Number(message.index), message.where);
    } else if (message.consent === 'ping') {
      // Keeps the background script alive while the window is open.
      work = Promise.resolve({ done: false });
    }
  }
  if (!work) return false;
  work.then(sendResponse, () => sendResponse({ fallback: true }));
  return true;
});

// Closing the consent window is a refusal.
api.windows.onRemoved.addListener((windowId) => {
  for (const p of pending.values()) {
    if (p.windowId === windowId) settle(p, { error: 'NotAllowedError' });
  }
});

// The user can take the permission back in the browser's settings: every mode goes off.
api.permissions.onRemoved?.addListener(() => {
  drop();
  reconcile();
});
// The permission is granted from the popup, for one mode: the browser's prompt often closes
// the popup before it can finish. That mode goes on, in the tabs already open too.
api.permissions.onAdded?.addListener((granted) => {
  if (granted?.origins?.some((o) => ORIGINS.includes(o))) permissionAdded();
});
api.runtime.onStartup?.addListener(() => {
  reconcile();
});
api.runtime.onInstalled?.addListener((details) => {
  installed(details?.reason);
});
