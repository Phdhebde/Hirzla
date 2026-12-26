// End-to-end tests: the real extension in Chromium (Playwright, new headless mode), the real
// native host started by the browser, a real hirzla-core and vault. Test pages are served
// by Playwright's router under fictitious https origins (*.test), so nothing leaves the
// machine.
//
// Prerequisites: `cargo build -p hirzla-core -p hirzla-cli -p hirzla-native-host` (binaries
// looked up in HIRZLA_BIN_DIR, default <repo>/target/debug) and Playwright's Chromium.
//
// The only difference with the shipped extension: the test copy gets host permissions on
// *.test, because a test cannot click the toolbar button that grants `activeTab`. The code
// paths are the same; the tab is found by URL instead of being the active one.

import { test, before, after } from 'node:test';
import assert from 'node:assert/strict';
import { spawn, spawnSync } from 'node:child_process';
import crypto, { createHash } from 'node:crypto';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { createRequire } from 'node:module';

const require = createRequire(import.meta.url);
const { chromium } = require('playwright');

const here = path.dirname(fileURLToPath(import.meta.url));
const extRoot = path.resolve(here, '..', '..');
const repo = path.resolve(extRoot, '..', '..');
const bin = process.env.HIRZLA_BIN_DIR ?? path.join(repo, 'target', 'debug');
const exe = (name) => path.join(bin, process.platform === 'win32' ? `${name}.exe` : name);

const MASTER = 'Maître-de-test-extension-7c4e';
const SECRET = 'Secret-Banque-Navigateur-3f9a1d';
const HOST_NAME = 'hirzla.native_host';

let tmp;
let core;
let context;
let extId;
let extPage;
let sock;

function pages(file) {
  return fs.readFileSync(path.join(extRoot, 'tests', 'pages', file), 'utf8');
}

/** URL → page served. Every other request is refused. */
function route(url) {
  const u = new URL(url);
  const key = `${u.protocol}//${u.host}${u.pathname}`;
  const login = pages('login.html');
  const table = {
    'https://bank.test/login': login,
    'https://bank-test.test/login': login,
    'https://banq.test/login': login,
    'https://xn--bnk-6cd.test/login': login, // bаnk.test, with a Cyrillic а
    'https://bank.test.evil.test/login': login,
    'https://login.bank.test/login': login,
    'https://test/login': login,
    'http://bank.test/login': login,
    'https://evil.test/login': login,
    'https://evil.test/': pages('evil-embeds-bank.html'),
    'https://bank.test/embed': pages('bank-embeds-evil.html'),
    'https://bank.test/decoy': pages('decoy.html'),
    'https://shop.test/signup': pages('signup.html'),
    'https://forge.test/passkey': pages('passkey.html'),
    'https://login.forge.test/passkey': pages('passkey.html'),
  };
  if (u.host === 'bank.test' && u.pathname.startsWith('/hidden/')) {
    return pages('hidden.html').replace('__VARIANT__', u.pathname.slice('/hidden/'.length));
  }
  return table[key] ?? null;
}

function hirzla(args, input) {
  const r = spawnSync(exe('hirzla'), ['--socket', sock, ...args], { input: input ?? '', encoding: 'utf8' });
  return r;
}

/** Chromium's identifier for an unpacked extension: derived from its absolute path. */
function extensionId(dir) {
  return [...createHash('sha256').update(dir).digest('hex').slice(0, 32)]
    .map((c) => String.fromCharCode(97 + Number.parseInt(c, 16)))
    .join('');
}

let counter = 0;
async function open(url) {
  const page = await context.newPage();
  await page.goto(url);
  // A unique marker in the fragment lets the extension page find this tab by URL; the
  // fragment is not part of the origin.
  const marked = `${url}#t${(counter += 1)}`;
  await page.evaluate((m) => history.replaceState(null, '', m), marked);
  return { page, url: page.url() };
}

/** Runs an action of the extension (src/lib/actions.js) on the tab showing `url`. */
function action(name, url, ...args) {
  return extPage.evaluate(
    async ({ name, url, args }) => {
      const a = await import('./lib/actions.js');
      const tabs = await chrome.tabs.query({});
      const tab = tabs.find((t) => t.url === url);
      if (!tab) return { ok: false, error: 'test: tab not found' };
      return a[name](tab, ...args);
    },
    { name, url, args },
  );
}

function ask(message) {
  return extPage.evaluate(async (m) => (await import('./lib/actions.js')).ask(m), message);
}

async function values(page, frameSelector) {
  const target = frameSelector ? page.frameLocator(frameSelector) : page;
  const read = async (sel) => ((await target.locator(sel).count()) ? target.locator(sel).inputValue() : null);
  return { user: await read('#user'), pass: await read('#pass') };
}

before(async () => {
  for (const name of ['hirzla-core', 'hirzla', 'hirzla-native-host']) {
    assert.ok(fs.existsSync(exe(name)), `${exe(name)} missing: run cargo build first`);
  }
  tmp = fs.realpathSync(fs.mkdtempSync(path.join(os.tmpdir(), 'hirzla-ext-')));
  fs.chmodSync(tmp, 0o700);
  sock = path.join(tmp, 'core.sock');

  // The core with its default allow lists: the native host next to it gets the browser
  // profile, the command line the full one.
  core = spawn(exe('hirzla-core'), ['--socket', sock, '--vault', path.join(tmp, 'coffre.hirzla'), '--log', path.join(tmp, 'core.log')], {
    stdio: 'ignore',
  });
  for (let i = 0; ; i += 1) {
    if (hirzla(['status']).status === 0) break;
    assert.ok(i < 200, 'the core did not start');
    await new Promise((r) => setTimeout(r, 100));
  }
  let r = hirzla(['init', '--kdf-memory', '65536', '--kdf-passes', '3'], MASTER);
  assert.equal(r.status, 0, r.stderr);
  r = hirzla(['set', 'Banque', '--identifiant', 'max', '--url', 'https://bank.test/login'], SECRET);
  assert.equal(r.status, 0, r.stderr);

  // Test copy of the extension, with host permissions on the test origins.
  const ext = path.join(tmp, 'extension');
  fs.cpSync(path.join(extRoot, 'src'), ext, { recursive: true });
  const manifest = JSON.parse(fs.readFileSync(path.join(ext, 'manifest.json'), 'utf8'));
  manifest.host_permissions = ['https://*.test/*', 'http://*.test/*', 'https://test/*'];
  fs.writeFileSync(path.join(ext, 'manifest.json'), JSON.stringify(manifest));
  extId = extensionId(ext);

  // Native host manifest, in the profile directory, where Chromium looks for user-level
  // hosts on Linux when it runs with --user-data-dir.
  const profile = path.join(tmp, 'profile');
  fs.mkdirSync(path.join(profile, 'NativeMessagingHosts'), { recursive: true });
  fs.writeFileSync(
    path.join(profile, 'NativeMessagingHosts', `${HOST_NAME}.json`),
    JSON.stringify({
      name: HOST_NAME,
      description: 'Hirzla',
      path: exe('hirzla-native-host'),
      type: 'stdio',
      allowed_origins: [`chrome-extension://${extId}/`],
    }),
  );

  context = await chromium.launchPersistentContext(profile, {
    channel: 'chromium',
    headless: true,
    // Texts are checked in French, the reference language (ADR 0096): the browser's language
    // picks the extension's catalog.
    env: { ...process.env, HIRZLA_SOCKET: sock, LANGUAGE: 'fr' },
    args: [`--disable-extensions-except=${ext}`, `--load-extension=${ext}`, '--lang=fr'],
  });
  await context.route(/^https?:\/\/([a-z0-9-]+\.)*test(\/|$)/, (r) => {
    const body = route(r.request().url());
    return body === null ? r.fulfill({ status: 404, body: '' }) : r.fulfill({ contentType: 'text/html; charset=utf-8', body });
  });
  extPage = await context.newPage();
  await extPage.goto(`chrome-extension://${extId}/popup.html`);
});

after(async () => {
  await context?.close();
  core?.kill();
  if (tmp) {
    const log = fs.existsSync(path.join(tmp, 'core.log')) ? fs.readFileSync(path.join(tmp, 'core.log'), 'utf8') : '';
    fs.rmSync(tmp, { recursive: true, force: true });
    // The core's log never holds the master password, the secret, or the sites visited.
    for (const s of [MASTER, SECRET, 'bank.test', 'max']) {
      assert.ok(!log.includes(s), `${s} in the core log`);
    }
  }
});

let bankEntry;

test('the popup loads under its CSP and reports an unsupported page', async () => {
  const page = await context.newPage();
  const problems = [];
  page.on('pageerror', (e) => problems.push(String(e)));
  page.on('console', (m) => m.type() === 'error' && problems.push(m.text()));
  await page.goto(`chrome-extension://${extId}/popup.html`);
  await page.locator('#message:not([hidden])').waitFor();
  // The active tab is the popup itself: not an https page.
  assert.equal(await page.locator('#message').textContent(), 'Hirzla ne remplit que les pages servies en https.');
  assert.deepEqual(problems, []);
  await page.close();
});

test('registered origin: listed, then filled on demand', async () => {
  const { page, url } = await open('https://bank.test/login');
  const list = await action('listForTab', url);
  assert.equal(list.ok, true, JSON.stringify(list));
  assert.equal(list.origin, 'https://bank.test');
  assert.equal(list.entries.length, 1);
  bankEntry = list.entries[0];
  assert.equal(bankEntry.title, 'Banque');
  assert.equal(bankEntry.username, 'max');
  assert.ok(!JSON.stringify(list).includes(SECRET), 'the listing carries no password');
  // Nothing is filled before the user picks an entry.
  assert.deepEqual(await values(page), { user: '', pass: '' });
  const r = await action('fillForTab', url, bankEntry);
  assert.deepEqual(r, { ok: true });
  assert.deepEqual(await values(page), { user: 'max', pass: SECRET });
  await page.close();
});

for (const [label, url] of [
  ['look-alike domain (hyphen)', 'https://bank-test.test/login'],
  ['look-alike domain (letter)', 'https://banq.test/login'],
  ['look-alike domain (homograph, IDN)', 'https://xn--bnk-6cd.test/login'],
  ['registered name as a subdomain of another', 'https://bank.test.evil.test/login'],
  ['subdomain of the registered domain', 'https://login.bank.test/login'],
  ['parent of the registered domain', 'https://test/login'],
]) {
  test(`refused: ${label}`, async () => {
    const { page, url: u } = await open(url);
    const list = await action('listForTab', u);
    assert.equal(list.ok, true, JSON.stringify(list));
    assert.deepEqual(list.entries, []);
    // Even when asked for the registered login by its identifiers, the core refuses.
    const r = await action('fillForTab', u, bankEntry);
    assert.deepEqual(r, { ok: false, error: 'not_found' });
    assert.deepEqual(await values(page), { user: '', pass: '' });
    await page.close();
  });
}

test('refused: the registered domain over http', async () => {
  const { page, url } = await open('http://bank.test/login');
  assert.deepEqual(await action('listForTab', url), { ok: false, error: 'unsupported_page' });
  assert.deepEqual(await action('fillForTab', url, bankEntry), { ok: false, error: 'unsupported_page' });
  // And the host refuses the origin by itself.
  assert.deepEqual(await ask({ type: 'fill', origin: 'http://bank.test', locker: bankEntry.locker, id: bankEntry.id }), {
    ok: false,
    error: 'invalid_origin',
  });
  assert.deepEqual(await values(page), { user: '', pass: '' });
  await page.close();
});

test('refused: third-party page framing the registered login page', async () => {
  const { page, url } = await open('https://evil.test/');
  await page.frameLocator('#frame').locator('#pass').waitFor();
  const list = await action('listForTab', url);
  assert.deepEqual(list.entries, []);
  assert.deepEqual(await action('fillForTab', url, bankEntry), { ok: false, error: 'no_field' });
  assert.deepEqual(await values(page, '#frame'), { user: '', pass: '' });
  await page.close();
});

test('refused: registered page whose password field is in a third-party frame', async () => {
  const { page, url } = await open('https://bank.test/embed');
  await page.frameLocator('#frame').locator('#pass').waitFor();
  assert.equal((await action('listForTab', url)).entries.length, 1);
  assert.deepEqual(await action('fillForTab', url, bankEntry), { ok: false, error: 'no_field' });
  assert.deepEqual(await values(page, '#frame'), { user: '', pass: '' });
  await page.close();
});

for (const variant of ['display', 'visibility', 'opacity', 'faint', 'offscreen', 'tiny', 'clip', 'parent', 'parent-opacity', 'covered']) {
  test(`refused: hidden password field (${variant})`, async () => {
    const { page, url } = await open(`https://bank.test/hidden/${variant}`);
    assert.deepEqual(await action('fillForTab', url, bankEntry), { ok: false, error: 'hidden' });
    assert.deepEqual(await values(page), { user: '', pass: '' });
    await page.close();
  });
}

test('hidden decoy fields around a visible form stay empty', async () => {
  const { page, url } = await open('https://bank.test/decoy');
  assert.deepEqual(await action('fillForTab', url, bankEntry), { ok: true });
  assert.deepEqual(await values(page), { user: 'max', pass: SECRET });
  for (const id of ['decoy-user-1', 'decoy-pass-1', 'decoy-user-2', 'decoy-pass-2']) {
    assert.equal(await page.locator(`#${id}`).inputValue(), '', id);
  }
  await page.close();
});

test('generator: saved for its exact origin first, then filled into the page', async () => {
  const { page, url } = await open('https://shop.test/signup');
  await page.fill('#user', 'max@shop.test');
  const gen = await extPage.evaluate(async () => (await import('./lib/actions.js')).generate(24, true));
  assert.equal(gen.ok, true);
  assert.equal([...gen.password].length, 24);
  // Before saving: the user name typed so far, and nothing written in the page.
  const ready = await action('prepareGeneratedForTab', url);
  assert.deepEqual(ready, { ok: true, origin: 'https://shop.test', title: 'shop.test', username: 'max@shop.test' });
  assert.equal(await page.locator('#pass').inputValue(), '');
  const save = (login) =>
    extPage.evaluate(
      async ({ origin, login }) => (await import('./lib/actions.js')).saveLogin(origin, login),
      { origin: ready.origin, login },
    );
  const login = { title: ready.title, username: ready.username, password: gen.password };
  assert.deepEqual(await save(login), { ok: true });
  // Saved once only.
  assert.deepEqual(await save(login), { ok: false, error: 'exists' });
  const used = await action('useGeneratedForTab', url, gen.password);
  assert.deepEqual(used, { ok: true, origin: 'https://shop.test', title: 'shop.test', username: 'max@shop.test' });
  assert.equal(await page.locator('#pass').inputValue(), gen.password);
  assert.equal(await page.locator('#pass2').inputValue(), gen.password);
  const list = await action('listForTab', url);
  assert.deepEqual(
    list.entries.map((e) => [e.title, e.username]),
    [['shop.test', 'max@shop.test']],
  );
  // Not offered anywhere else.
  assert.deepEqual((await action('listForTab', (await open('https://bank.test/login')).url)).entries.length, 1);
  await page.close();
});

test('destinations: a login saved into a chosen folder of the personal locker', async () => {
  let r = hirzla(['dossier', 'creer', 'Achats/Web']);
  assert.equal(r.status, 0, r.stderr);
  const targets = await extPage.evaluate(async () => (await import('./lib/actions.js')).saveTargets());
  assert.equal(targets.ok, true);
  const personal = targets.lockers.find((l) => l.personal);
  assert.ok(personal, JSON.stringify(targets));
  const web = personal.folders.find((f) => f.name === 'Web');
  assert.ok(web && web.parent === personal.folders.find((f) => f.name === 'Achats').folder);
  const saved = await extPage.evaluate(
    async ({ locker, folder }) =>
      (await import('./lib/actions.js')).saveLogin(
        'https://store.test',
        { title: 'Magasin', username: 'max', password: 'Mot-de-passe-range-9b1' },
        { locker, folder },
      ),
    { locker: personal.locker, folder: web.folder },
  );
  assert.deepEqual(saved, { ok: true });
  r = hirzla(['dossier', 'liste']);
  assert.equal(r.status, 0, r.stderr);
  // « Web » now holds one secret.
  assert.match(r.stdout, /Web[^\n]*1/, r.stdout);
  // A folder the core does not know: refused, nothing saved.
  const bad = await extPage.evaluate(
    async ({ locker }) =>
      (await import('./lib/actions.js')).saveLogin(
        'https://store.test',
        { title: 'Magasin', username: 'autre', password: 'x' },
        { locker, folder: 'ff'.repeat(16) },
      ),
    { locker: personal.locker },
  );
  assert.deepEqual(bad, { ok: false, error: 'invalid_input' });
});

test('the browser profile cannot list, read or unlock: only what the host exposes', async () => {
  for (const type of ['list', 'read', 'unlock', 'init', 'delete', 'update', 'shutdown']) {
    assert.deepEqual(await ask({ type }), { ok: false, error: 'bad_request' }, type);
  }
});

test('calling for the application window: the host starts nothing', async () => {
  assert.deepEqual(await ask({ type: 'show' }), { ok: false, error: 'no_app' });
  assert.deepEqual(await ask({ type: 'show', origin: 'https://bank.test' }), { ok: false, error: 'bad_request' });
});

// ---- Passkeys (ADR 0079) -----------------------------------------------------------------

/** Turns the passkey mode on, as the popup does, for the test origins only. */
async function passkeyModeOn() {
  await extPage.evaluate(async () => {
    const { CONTENT_SCRIPTS, SCRIPT_IDS } = await import('./lib/passkey.js');
    await chrome.scripting.unregisterContentScripts({ ids: SCRIPT_IDS }).catch(() => {});
    await chrome.scripting.registerContentScripts(
      CONTENT_SCRIPTS.map((s) => ({ ...s, matches: ['https://*.test/*'] })),
    );
  });
}

/** Runs `fn` in the page and, meanwhile, answers the consent window with `click`. */
async function withConsent(page, fn, click) {
  const consent = context.waitForEvent('page', (p) => p.url().includes('/passkey.html'));
  const result = page.evaluate(fn);
  const win = await consent;
  await win.waitForLoadState();
  await click(win);
  return result;
}

/** Clicks a button that closes the consent window. The window may be gone before Playwright
 * has finished the click, which it then reports as an error: only that error is accepted, and
 * the window must close. */
async function clickAndClose(win, selector) {
  await Promise.all([
    win.waitForEvent('close'),
    win.locator(selector).first().click().catch((e) => {
      if (!/has been closed/.test(e.message)) throw e;
    }),
  ]);
}

const fromB64u = (s) => Buffer.from(s, 'base64url');

/** Opens `url` once the registered scripts are in the page (the first navigation right
 * after a registration may come before it takes effect). */
async function openWrapped(url) {
  const opened = await open(url);
  for (let i = 0; i < 5; i += 1) {
    const wrapped = await opened.page.evaluate(() => !navigator.credentials.get.toString().includes('[native code]'));
    if (wrapped) return opened;
    await opened.page.reload();
  }
  assert.fail('the passkey scripts were not injected');
}

test('passkeys: off by default, no script in the page', async () => {
  const registered = await extPage.evaluate(async () => {
    const { SCRIPT_IDS } = await import('./lib/passkey.js');
    return (await chrome.scripting.getRegisteredContentScripts({ ids: SCRIPT_IDS })).length;
  });
  assert.equal(registered, 0);
  const { page } = await open('https://forge.test/passkey');
  // The browser's own function: not wrapped.
  assert.equal(await page.evaluate(() => navigator.credentials.get.toString().includes('[native code]')), true);
  await page.close();
});

let passkey;

test('passkeys: a site registers one after consent, then signs in with it', async () => {
  await passkeyModeOn();
  const { page } = await openWrapped('https://forge.test/passkey');
  const created = await withConsent(
    page,
    () => window.register(),
    async (win) => {
      // The window fills itself from the background script: wait for it.
      await win.locator('#use:not([hidden])').waitFor();
      assert.equal(await win.locator('#origin').textContent(), 'https://forge.test');
      assert.equal(await win.locator('#create-name').textContent(), 'Forge de test');
      assert.equal(await win.locator('#create-user').textContent(), 'max@forge.test');
      await clickAndClose(win, '#use');
    },
  );
  assert.equal(created.isCredential, true);
  assert.equal(created.type, 'public-key');
  assert.equal(created.id, created.rawId);
  assert.equal(created.alg, -7);
  assert.deepEqual(created.ext, { credProps: { rk: true } });
  assert.deepEqual(JSON.parse(created.clientData), {
    type: 'webauthn.create',
    challenge: Buffer.alloc(32, 0x42).toString('base64url'),
    origin: 'https://forge.test',
    crossOrigin: false,
  });
  const auth = fromB64u(created.authData);
  assert.deepEqual(auth.subarray(0, 32), createHash('sha256').update('forge.test').digest());
  assert.equal(auth[32] & 0x41, 0x41, 'UP and AT');
  assert.equal(created.json.response.publicKeyAlgorithm, -7);
  passkey = created;

  const signed = await withConsent(
    page,
    () => window.signIn(),
    async (win) => {
      await win.locator('#accounts button').first().waitFor();
      assert.equal(await win.locator('#accounts button').count(), 1);
      assert.match(await win.locator('#accounts').textContent(), /max@forge\.test/);
      await clickAndClose(win, '#accounts button');
    },
  );
  assert.equal(signed.isCredential, true);
  assert.equal(signed.id, created.id);
  assert.equal(signed.userHandle, 'BwcHBw');
  assert.equal(JSON.parse(signed.clientDataText).type, 'webauthn.get');
  // The site checks the signature with the public key it received at registration.
  const key = crypto.createPublicKey({ key: fromB64u(created.publicKey), format: 'der', type: 'spki' });
  const message = Buffer.concat([
    fromB64u(signed.authData),
    createHash('sha256').update(fromB64u(signed.clientData)).digest(),
  ]);
  assert.equal(crypto.verify('sha256', message, key, fromB64u(signed.signature)), true);
  await page.close();
});

test('passkeys: the consent window puts a new key into the chosen folder', async () => {
  const r = hirzla(['dossier', 'creer', 'Clés']);
  assert.equal(r.status, 0, r.stderr);
  const { page } = await openWrapped('https://forge.test/passkey');
  const created = await withConsent(
    page,
    () => window.register(),
    async (win) => {
      await win.locator('#use:not([hidden])').waitFor();
      await win.locator('#create-where:not([hidden])').waitFor();
      assert.equal(await win.locator('#create-locker option:checked').textContent(), 'Personnel');
      assert.deepEqual(await win.locator('#create-folder option').allTextContents(), [
        'Racine du casier',
        'Achats',
        'Achats / Web',
        'Clés',
      ]);
      await win.locator('#create-folder').selectOption({ label: 'Clés' });
      await clickAndClose(win, '#use');
    },
  );
  assert.equal(created.isCredential, true);
  const list = hirzla(['dossier', 'liste']);
  assert.match(list.stdout, /Clés[^\n]*1/, list.stdout);
  await page.close();
});

test('passkeys: closing the consent window refuses; a subdomain is offered the key', async () => {
  const { page } = await openWrapped('https://login.forge.test/passkey');
  const name = await withConsent(
    page,
    () => window.refused(),
    async (win) => {
      await win.locator('#accounts button').first().waitFor();
      await clickAndClose(win, '#cancel');
    },
  );
  assert.equal(name, 'NotAllowedError');
  await page.close();
});

test('passkeys: "use another device" hands over to a security key, consent window closed', async () => {
  const { page } = await openWrapped('https://forge.test/passkey');
  // A virtual USB security key, in place of the browser's own prompt.
  const cdp = await context.newCDPSession(page);
  await cdp.send('WebAuthn.enable');
  const { authenticatorId } = await cdp.send('WebAuthn.addVirtualAuthenticator', {
    options: {
      protocol: 'ctap2',
      transport: 'usb',
      hasResidentKey: true,
      hasUserVerification: true,
      isUserVerified: true,
      automaticPresenceSimulation: true,
    },
  });
  let consent;
  const other = async (win) => {
    consent = win;
    await win.locator('#origin:not(:empty)').waitFor();
    await clickAndClose(win, '#other');
  };
  const created = await withConsent(page, () => window.register(), other);
  assert.equal(created.isCredential, true);
  assert.equal(created.json.authenticatorAttachment, 'cross-platform');
  assert.equal(consent.isClosed(), true);
  const { credentials } = await cdp.send('WebAuthn.getCredentials', { authenticatorId });
  assert.equal(credentials.length, 1, 'the key is on the security key, not in the vault');
  // Signing in with it: same way.
  const signed = await withConsent(page, () => window.signIn(), other);
  assert.equal(signed.id, created.id);
  assert.equal(consent.isClosed(), true);
  await page.close();
});

test('passkeys: a tab opened before the mode is turned on gets the scripts, once', async () => {
  await extPage.evaluate(async () => (await import('./lib/passkey-mode.js')).unregisterScripts());
  const { page } = await open('https://login.forge.test/passkey');
  assert.equal(await page.evaluate(() => navigator.credentials.get.toString().includes('[native code]')), true);
  await passkeyModeOn();
  // The popup and the background script may both inject: the page is wrapped only once.
  for (let i = 0; i < 2; i += 1) {
    await extPage.evaluate(async () => (await import('./lib/passkey-mode.js')).injectOpenTabs());
  }
  assert.equal(await page.evaluate(() => navigator.credentials.get.toString().includes('[native code]')), false);
  let windows = 0;
  const count = (p) => {
    if (p.url().includes('/passkey.html')) windows += 1;
  };
  context.on('page', count);
  const name = await withConsent(
    page,
    () => window.refused(),
    async (win) => {
      await win.locator('#accounts button').first().waitFor();
      await clickAndClose(win, '#cancel');
    },
  );
  context.off('page', count);
  assert.equal(name, 'NotAllowedError');
  assert.equal(windows, 1);
  await page.close();
});

test('locking from the extension; nothing is filled while locked', async () => {
  assert.deepEqual(await ask({ type: 'lock' }), { ok: true });
  const { page, url } = await open('https://bank.test/login');
  assert.deepEqual(await action('listForTab', url), { ok: false, error: 'locked', origin: 'https://bank.test' });
  assert.deepEqual(await action('fillForTab', url, bankEntry), { ok: false, error: 'locked' });
  assert.deepEqual(await values(page), { user: '', pass: '' });
  await page.close();
});
