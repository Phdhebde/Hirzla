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
    'https://bank.test/signal': pages('signal.html'),
    'http://bank.test/signal': pages('signal.html'),
    'https://shop.test/signal': pages('signal.html'),
    'https://shop.test/signup': pages('signup.html'),
    'https://new.test/login': login,
    'https://new.test/change': pages('signup.html'),
    'http://new.test/login': login,
    // A page that submits a filled form on its own, once.
    'https://new.test/auto': login
      .replace('id="user"', 'id="user" value="robot"')
      .replace('id="pass"', 'id="pass" value="robot"')
      .replace('</body>', "<script>if (!location.search) setTimeout(() => document.forms[0].requestSubmit(), 500)</script></body>"),
    // The same form, whose user name field asks for something else.
    'https://multi.test/text': login,
    'https://multi.test/email': login.replace('type="text" autocomplete="username"', 'type="email"'),
    'https://multi.test/tel': login.replace('autocomplete="username"', 'autocomplete="section-a TEL"'),
    // Far below the fold: proposing a login must not scroll the page.
    'https://multi.test/below': login.replace('type="text" autocomplete="username"', 'type="email"').replace('<form', '<div style="height:3000px"></div><form'),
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

  // Test copy of the extension: host permissions given beforehand, since nobody can answer
  // the browser's prompt here.
  const ext = path.join(tmp, 'extension');
  fs.cpSync(path.join(extRoot, 'src'), ext, { recursive: true });
  const manifest = JSON.parse(fs.readFileSync(path.join(ext, 'manifest.json'), 'utf8'));
  manifest.host_permissions = ['https://*/*', 'http://*.test/*'];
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
    for (const s of [MASTER, SECRET, TYPED, MULTI.secret, MULTI.phone, 'bank.test', 'new.test', 'max']) {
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

const MULTI = { main: 'max', phone: '+33 6 12 34 56 78', mail: 'max@multi.test', secret: 'Secret-Multi-58d1c2' };

/** The popup itself, on the tab showing `url`: only the choice of the active tab is replaced. */
async function popupOn(url) {
  const popup = await context.newPage();
  await popup.setViewportSize({ width: 380, height: 600 });
  await popup.addInitScript((u) => {
    const query = chrome.tabs.query.bind(chrome.tabs);
    chrome.tabs.query = async (q) => (q.active ? (await query({})).filter((t) => t.url === u) : query(q));
    window.close = () => {
      document.body.dataset.closed = 'yes';
    };
  }, url);
  await popup.goto(`chrome-extension://${extId}/popup.html`);
  await popup.locator('#entries button.entry').first().waitFor();
  if (process.env.HIRZLA_SHOTS) await popup.screenshot({ path: path.join(process.env.HIRZLA_SHOTS, `${new URL(url).pathname.slice(1)}.png`) });
  return popup;
}

test('several logins: the one the field asks for is shown, then filled', async () => {
  let set = hirzla(['set', 'Multi', '--identifiant', MULTI.main, '--url', 'https://multi.test/text'], MULTI.secret);
  assert.equal(set.status, 0, set.stderr);
  set = hirzla(['set', 'Multi', '--autre-identifiant', MULTI.phone, '--autre-identifiant', MULTI.mail]);
  assert.equal(set.status, 0, set.stderr);
  for (const [name, login] of [['text', MULTI.main], ['email', MULTI.mail], ['tel', MULTI.phone], ['below', MULTI.mail]]) {
    const { page, url } = await open(`https://multi.test/${name}`);
    const popup = await popupOn(url);
    assert.equal(await popup.locator('#entries > li > .entry .title').textContent(), login, name);
    // Looking at the field moved nothing and filled nothing.
    assert.equal(await page.evaluate(() => window.scrollY), 0, name);
    assert.deepEqual(await values(page), { user: '', pass: '' }, name);
    await popup.locator('#entries > li > .entry').click();
    await popup.locator('body[data-closed]').waitFor();
    assert.deepEqual(await values(page), { user: login, pass: MULTI.secret }, name);
    await popup.close();
    await page.close();
  }
});

test('several logins: another one is chosen, by click, keys or search', async () => {
  const { page, url } = await open('https://multi.test/email');
  let popup = await popupOn(url);
  const more = popup.locator('#entries .more');
  const others = popup.locator('#entries li ul .entry .title');
  assert.match(await more.getAttribute('aria-label'), /^2 .* Multi$/);
  assert.equal(await others.first().isVisible(), false);
  await more.click();
  assert.equal(await more.getAttribute('aria-expanded'), 'true');
  assert.deepEqual(await others.allTextContents(), [MULTI.main, MULTI.phone]);
  if (process.env.HIRZLA_SHOTS) await popup.screenshot({ path: path.join(process.env.HIRZLA_SHOTS, 'unfolded.png') });
  await others.nth(1).click();
  await popup.locator('body[data-closed]').waitFor();
  assert.deepEqual(await values(page), { user: MULTI.phone, pass: MULTI.secret });
  await popup.close();

  // Keys: Right unfolds, Down goes to the first other login, Left folds, Enter fills.
  popup = await popupOn(url);
  await popup.keyboard.press('ArrowRight');
  await popup.keyboard.press('ArrowDown');
  await popup.keyboard.press('ArrowLeft');
  assert.equal(await popup.locator('#entries .more').getAttribute('aria-expanded'), 'false');
  await popup.keyboard.press('ArrowRight');
  await popup.keyboard.press('ArrowDown');
  await popup.keyboard.press('Enter');
  await popup.locator('body[data-closed]').waitFor();
  assert.deepEqual(await values(page), { user: MULTI.main, pass: MULTI.secret });
  await popup.close();

  // The search finds a login that was not proposed, and shows it.
  popup = await popupOn(url);
  await popup.locator('#search').fill('12 34');
  assert.equal(await popup.locator('#entries > li > .entry .title').textContent(), MULTI.phone);
  await popup.close();
  await page.close();
});

test('several logins: no value the secret does not hold, no duplicate saved', async () => {
  const { page, url } = await open('https://multi.test/text');
  const [entry] = (await action('listForTab', url)).entries;
  for (const wanted of ['max@evil.test', 'MAX', '']) {
    const r = await action('fillForTab', url, entry, wanted);
    assert.deepEqual(r, { ok: false, error: wanted === '' ? 'invalid_input' : 'not_found' }, wanted);
  }
  assert.deepEqual(await values(page), { user: '', pass: '' });
  for (const username of [MULTI.main, MULTI.phone, MULTI.mail]) {
    const saved = await extPage.evaluate(
      async (username) => (await import('./lib/actions.js')).saveLogin('https://multi.test', { username, password: 'x' }),
      username,
    );
    assert.deepEqual(saved, { ok: false, error: 'exists' }, username);
  }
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

/** Turns the passkey mode on, as the popup does. */
async function passkeyModeOn() {
  await extPage.evaluate(async () => (await import('./lib/modes.js')).enable('passkeys'));
}

/** Runs `fn` in the page and, meanwhile, answers the consent window with `click`. */
async function withConsent(page, fn, click) {
  const consent = context.waitForEvent('page', (p) => p.url().includes('/passkey.html'));
  const result = page.evaluate(fn);
  const win = await consent;
  await win.waitForLoadState();
  // The answer closes the window, at times before the click is reported as done.
  await click(win).catch((e) => {
    if (!win.isClosed()) throw e;
  });
  return result;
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
      await win.locator('#use').click();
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
      await win.locator('#accounts button').first().click();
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
      await win.locator('#use').click();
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
      await win.locator('#cancel').click();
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
    await win.locator('#other').click();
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
  await extPage.evaluate(async () => (await import('./lib/modes.js')).disable('passkeys'));
  const { page } = await open('https://login.forge.test/passkey');
  assert.equal(await page.evaluate(() => navigator.credentials.get.toString().includes('[native code]')), true);
  await passkeyModeOn();
  // The popup and the background script may both inject: the page is wrapped only once.
  for (let i = 0; i < 2; i += 1) {
    await extPage.evaluate(async () => (await import('./lib/modes.js')).injectOpenTabs('passkeys'));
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
      await win.locator('#cancel').click();
    },
  );
  context.off('page', count);
  assert.equal(name, 'NotAllowedError');
  assert.equal(windows, 1);
  await page.close();
});

// ---- Signal in sign-in pages (ADR 0104) ---------------------------------------------------

const signalMode = (on) =>
  extPage.evaluate(async (x) => (await import('./lib/modes.js'))[x ? 'enable' : 'disable']('signal'), on);

const SIGNAL_HOST = 'div[popover]';

/** What the label shows, read through the closed shadow root as only a debugger can. */
async function signalText(page) {
  const cdp = await context.newCDPSession(page);
  const { root } = await cdp.send('DOM.getDocument', { depth: -1, pierce: true });
  await cdp.detach();
  const hosts = [];
  const find = (n) => {
    if (n.nodeName === 'DIV' && n.attributes?.includes('popover')) hosts.push(n);
    for (const c of [...(n.children ?? []), ...(n.shadowRoots ?? [])]) find(c);
  };
  find(root);
  if (hosts.length === 0) return null;
  assert.equal(hosts.length, 1);
  assert.equal(hosts[0].shadowRoots[0].shadowRootType, 'closed');
  const text = (n) => (n.nodeType === 3 ? n.nodeValue : (n.children ?? []).map(text).filter(Boolean).join('|'));
  return hosts[0].shadowRoots[0].children.map(text).join('|');
}

/** Focuses `selector` and tells whether the label appears. */
async function signals(page, selector) {
  await page.bringToFront();
  await page.evaluate(() => document.activeElement?.blur());
  await page.locator(selector).evaluate((e) => e.focus());
  return page
    .locator(SIGNAL_HOST)
    .waitFor({ timeout: 700 })
    .then(() => true, () => false);
}

/** What the popup the browser shows now looks like; null without one. */
const realPopup = () =>
  extPage.evaluate(() => {
    const w = chrome.extension.getViews({ type: 'popup' })[0];
    if (!w) return null;
    const { document: d } = w;
    if (d.readyState !== 'complete') return null;
    return {
      entries: d.querySelectorAll('.entry').length,
      locked: !d.querySelector('#open-app').hidden,
      held: d.body.classList.contains('held'),
      focus: d.activeElement === d.body,
    };
  });

/** Clicks on the label for real, then waits for the popup of the browser to be as `ready`. */
async function clickSignal(page, ready) {
  const box = await page.locator(SIGNAL_HOST).boundingBox();
  await page.mouse.click(box.x + 30, box.y + box.height / 2);
  for (let i = 0; i < 100; i += 1) {
    const seen = await realPopup();
    if (seen && ready(seen)) return seen;
    await new Promise((r) => setTimeout(r, 30));
  }
  return assert.fail(`the popup did not open as expected: ${JSON.stringify(await realPopup())}`);
}

/**
 * The popup in a tab of its own, while `page` stays the active one: Playwright gives no
 * hold on the popup of the browser, and here keys and clicks are real.
 */
async function popupFor(page) {
  await extPage.evaluate(() => chrome.extension.getViews({ type: 'popup' }).forEach((w) => w.close()));
  const popup = await context.newPage();
  await page.bringToFront();
  await popup.goto(`chrome-extension://${extId}/popup.html`);
  return popup;
}

/** Opens `url` once the script of the signal is in its pages. */
async function openSignalled(url, selector) {
  const opened = await open(url);
  for (let i = 0; i < 5; i += 1) {
    if (await signals(opened.page, selector)) return opened;
    await opened.page.reload();
  }
  assert.fail('no signal');
}

test('signal: off by default, nothing in the page', async () => {
  const { page } = await open('https://bank.test/login');
  assert.equal(await signals(page, '#pass'), false);
  await page.close();
});

test('signal: turned on, it comes beside sign-in fields only, without the passkey scripts', async () => {
  await extPage.evaluate(async () => (await import('./lib/modes.js')).disable('passkeys'));
  await signalMode(true);
  const { page } = await openSignalled('https://bank.test/signal', '#pass');
  for (const [selector, expected] of [
    ['#user', true],
    ['#pass', true],
    ['#tagged', true],
    ['#after', false],
    ['#search', false],
    ['#mail', false],
    ['#loose', false],
  ]) {
    assert.equal(await signals(page, selector), expected, selector);
  }
  assert.equal(await page.evaluate(() => navigator.credentials.get.toString().includes('[native code]')), true);
  // In a modal dialog too, where the rest of the page can no longer be clicked.
  await page.evaluate(() => document.querySelector('#modal').showModal());
  assert.equal(await signals(page, '#modal-pass'), true);
  const box = await page.locator(SIGNAL_HOST).boundingBox();
  await page.mouse.click(box.x + box.width - 14, box.y + box.height / 2);
  await page.locator(SIGNAL_HOST).waitFor({ state: 'detached' });
  await page.close();
});

test('signal: never over the field, and it follows it', async () => {
  const { page } = await openSignalled('https://bank.test/signal', '#pass');
  for (const [width, height] of [[1200, 800], [360, 640], [240, 400]]) {
    await page.setViewportSize({ width, height });
    await page.waitForTimeout(100);
    const s = await page.locator(SIGNAL_HOST).boundingBox();
    const f = await page.locator('#pass').boundingBox();
    const apart = s.x >= f.x + f.width || s.x + s.width <= f.x || s.y >= f.y + f.height || s.y + s.height <= f.y;
    assert.ok(apart, `${width}: ${JSON.stringify({ s, f })}`);
    assert.ok(s.x >= 0 && s.x + s.width <= width, `${width}: ${JSON.stringify(s)}`);
  }
  await page.locator('#pass').evaluate((e) => e.blur());
  await page.locator(SIGNAL_HOST).waitFor({ state: 'detached', timeout: 1000 });
  await page.close();
});

for (const variant of ['display', 'visibility', 'opacity', 'faint', 'offscreen', 'tiny', 'clip', 'parent', 'parent-opacity', 'covered']) {
  test(`signal: not on a hidden field (${variant})`, async () => {
    const { page } = await open(`https://bank.test/hidden/${variant}`);
    assert.equal(await signals(page, '#pass'), false);
    await page.close();
  });
}

test('signal: neither over http nor in a frame', async () => {
  const plain = await open('http://bank.test/signal');
  assert.equal(await signals(plain.page, '#pass'), false);
  await plain.page.close();
  const { page } = await open('https://evil.test/');
  await page.bringToFront();
  await page.frameLocator('#frame').locator('#pass').focus();
  await page.waitForTimeout(500);
  assert.equal(await page.frameLocator('#frame').locator(SIGNAL_HOST).count(), 0);
  assert.equal(await page.locator(SIGNAL_HOST).count(), 0);
  await page.close();
});

test('signal: hidden by the user until the page is loaded again', async () => {
  const { page } = await openSignalled('https://bank.test/signal', '#pass');
  const box = await page.locator(SIGNAL_HOST).boundingBox();
  await page.mouse.click(box.x + box.width - 14, box.y + box.height / 2);
  assert.equal(await signals(page, '#pass'), false);
  assert.equal(await signals(page, '#user'), false);
  await page.reload();
  assert.equal(await signals(page, '#pass'), true);
  await page.close();
});

test('signal: a click made by the page opens nothing', async () => {
  const { page } = await openSignalled('https://bank.test/signal', '#pass');
  let opened = 0;
  const count = () => (opened += 1);
  context.on('page', count);
  await page.evaluate((sel) => {
    const host = document.querySelector(sel);
    const r = host.getBoundingClientRect();
    const at = { bubbles: true, composed: true, clientX: r.x + 30, clientY: r.y + r.height / 2 };
    host.click();
    for (const type of ['pointerdown', 'mousedown', 'pointerup', 'mouseup', 'click']) {
      host.dispatchEvent(new MouseEvent(type, at));
      document.elementFromPoint(at.clientX, at.clientY).dispatchEvent(new MouseEvent(type, at));
    }
  }, SIGNAL_HOST);
  await page.waitForTimeout(800);
  context.off('page', count);
  assert.equal(opened, 0);
  assert.equal(await page.evaluate((sel) => document.querySelector(sel).shadowRoot, SIGNAL_HOST), null);
  await page.close();
});

let signalSeen;

test('signal: a click opens the popup, where nothing has the focus; the choice made later fills', async () => {
  const { page } = await openSignalled('https://bank.test/login', '#pass');
  signalSeen = await signalText(page);
  const label = await extPage.evaluate(() => chrome.i18n.getMessage('signal_use'));
  // The label, the shortcut if there is one, and nothing else.
  assert.ok(signalSeen === label || (signalSeen.startsWith(`${label}|`) && signalSeen.split('|').length === 2), signalSeen);
  // The same where Hirzla knows no login.
  const elsewhere = await openSignalled('https://shop.test/signal', '#pass');
  assert.equal(await signalText(elsewhere.page), signalSeen);
  await elsewhere.page.close();
  await signals(page, '#pass');
  assert.equal((await clickSignal(page, (p) => p.entries === 1)).focus, true);
  const popup = await popupFor(page);
  await popup.locator('.entry').first().waitFor();
  assert.equal(await popup.evaluate(() => document.activeElement === document.body), true);
  assert.deepEqual(await values(page), { user: '', pass: '' });
  await popup.waitForFunction(() => !document.body.classList.contains('held'));
  await popup.locator('.entry').first().click().catch(() => {});
  await page.waitForFunction(() => document.querySelector('#pass').value !== '');
  assert.deepEqual(await values(page), { user: 'max', pass: SECRET });
  await page.close();
});

test('signal: a second click, or Enter held or repeated, fills nothing', async () => {
  const { page } = await openSignalled('https://bank.test/login', '#pass');
  await clickSignal(page, () => true);
  const popup = await popupFor(page);
  // The moment the login is there: before the end of the delay.
  const early = await popup.evaluate(async () => {
    while (!document.querySelector('.entry')) await new Promise((r) => requestAnimationFrame(r));
    const entry = document.querySelector('.entry');
    const state = { held: document.body.classList.contains('held'), told: entry.getAttribute('aria-disabled') };
    entry.click();
    entry.click();
    entry.focus();
    return state;
  });
  assert.deepEqual(early, { held: true, told: 'true' });
  await popup.keyboard.down('Enter');
  await popup.waitForFunction(() => !document.body.classList.contains('held'));
  // Playwright marks the next presses of a key already down as repetitions.
  await popup.keyboard.down('Enter');
  await popup.keyboard.down('Enter');
  await popup.waitForTimeout(300);
  assert.deepEqual(await values(page), { user: '', pass: '' });
  await popup.keyboard.up('Enter');
  await popup.keyboard.press('Enter').catch(() => {});
  await page.waitForFunction(() => document.querySelector('#pass').value !== '');
  await page.close();
});

test('signal: only the popup of the extension learns how it was opened', async () => {
  // Another page of the extension gets no answer, hence no way around the rules.
  const other = await context.newPage();
  await other.goto(`chrome-extension://${extId}/popup.css`);
  assert.equal(await other.evaluate(() => chrome.runtime.sendMessage({ popup: 'opened' }).catch(() => null)) ?? null, null);
  // And a message that says "open" without coming from a page of a tab opens nothing.
  assert.equal(await other.evaluate(async () => (await chrome.runtime.sendMessage({ signal: 'open' }).catch(() => null))?.opened === true), false);
  await other.close();
});

test('signal: proposed once, above the logins', async () => {
  await signalMode(false);
  const page = await context.newPage();
  const store = (fn) => extPage.evaluate(fn);
  await store(() => chrome.storage.local.remove('offered'));
  // The popup in a tab: its own page is not a site, so nothing is proposed yet.
  await page.goto(`chrome-extension://${extId}/popup.html`);
  await page.locator('#message:not([hidden])').waitFor();
  assert.equal(await page.locator('#offer').isVisible(), false);
  assert.equal((await store(() => chrome.storage.local.get())).offered, undefined);
  await page.close();

  const site = (await open('https://bank.test/login')).page;
  const first = await popupFor(site);
  await first.locator('#offer:not([hidden])').waitFor();
  await first.close();
  // Shown is enough: it does not come back, and it stays in the settings.
  const second = await popupFor(site);
  await second.locator('.entry').first().waitFor();
  await second.waitForTimeout(200);
  assert.equal(await second.locator('#offer').isVisible(), false);
  await second.locator('#open-signal').click();
  await second.locator('#signal-toggle').click();
  await second.locator('#signal-help').waitFor({ state: 'hidden' });
  assert.equal(await signals(site, '#pass'), true, 'in the tab already open');
  assert.deepEqual(await store(() => chrome.storage.local.get()), { signal: true, passkeys: false, offered: true });
  await second.close();
  await site.close();
});

test('signal: turned off, a page already open shows nothing more', async () => {
  await signalMode(true);
  const { page } = await openSignalled('https://bank.test/login', '#pass');
  await signalMode(false);
  assert.equal(await signals(page, '#pass'), false);
  await signalMode(true);
  assert.equal(await signals(page, '#pass'), true, 'back on without loading the page again');
  await page.close();
});

// ---- Keyboard shortcuts (ADR 0110) --------------------------------------------------------

/**
 * Presses a shortcut of the browser on `page`: headless Chromium has no key for them, so the
 * event is fired in the background script, as the browser does. The popup is the real one.
 */
async function pressShortcut(page, command) {
  await page.bringToFront();
  const [worker] = context.serviceWorkers();
  await worker.evaluate(
    async ({ command, url }) => {
      const tab = (await chrome.tabs.query({ active: true })).find((t) => t.url === url);
      if (!tab) throw new Error('test: tab not found');
      chrome.commands.onCommand.dispatch(command, tab);
    },
    { command, url: page.url() },
  );
}

/** Waits for the real popup to be on the screen `view`; gives what it shows. */
async function popupView(view) {
  for (let i = 0; i < 100; i += 1) {
    const seen = await extPage.evaluate(() => {
      const w = chrome.extension.getViews({ type: 'popup' })[0];
      if (!w) return null;
      const d = w.document;
      return { view: d.body?.dataset.view, entries: d.querySelectorAll('.entry').length, password: d.querySelector('#gen-value')?.textContent ?? '' };
    });
    if (seen?.view === view && (view === 'home' ? seen.entries > 0 : seen.password !== '')) return seen;
    await new Promise((r) => setTimeout(r, 30));
  }
  return assert.fail(`no popup on ${view}`);
}

const closePopup = () => extPage.evaluate(() => chrome.extension.getViews({ type: 'popup' }).forEach((w) => w.close()));

test('shortcuts: the three of them are declared, without a conflict', async () => {
  const all = await extPage.evaluate(() => chrome.commands.getAll());
  assert.deepEqual(all.map((c) => c.name).sort(), ['_execute_action', 'fill', 'generate']);
  assert.equal(new Set(all.map((c) => c.shortcut)).size, 3, JSON.stringify(all));
});

test('shortcuts: "fill" fills the only login of the site', async () => {
  const { page } = await open('https://bank.test/login');
  await pressShortcut(page, 'fill');
  await page.waitForFunction(() => document.querySelector('#pass').value !== '');
  assert.deepEqual(await values(page), { user: 'max', pass: SECRET });
  await page.close();
});

test('shortcuts: "fill" leaves the choice when there are several logins', async () => {
  const { page } = await open('https://multi.test/text');
  await pressShortcut(page, 'fill');
  await popupView('home');
  await page.waitForTimeout(400);
  assert.deepEqual(await values(page), { user: '', pass: '' });
  await closePopup();
  await page.close();
});

test('shortcuts: "generate" opens the generator and writes nothing in the page', async () => {
  const { page } = await open('https://shop.test/signup');
  await pressShortcut(page, 'generate');
  assert.equal([...(await popupView('generator')).password].length, 20);
  assert.equal(await page.locator('#pass').inputValue(), '');
  await closePopup();
  await page.close();
});

test('shortcuts: used once, and only for the tab it was pressed on', async () => {
  const { page } = await open('https://bank.test/login');
  await pressShortcut(page, 'fill');
  await page.waitForFunction(() => document.querySelector('#pass').value !== '');
  await page.reload();
  // The popup opened next, by the icon, does nothing on its own.
  const next = await popupFor(page);
  await next.locator('.entry').first().waitFor();
  await next.waitForTimeout(300);
  assert.deepEqual(await values(page), { user: '', pass: '' });
  await next.close();
  // Pressed on another tab, with a browser that did not open the popup.
  const [worker] = context.serviceWorkers();
  await worker.evaluate(() => {
    const open = chrome.action.openPopup;
    chrome.action.openPopup = () => new Promise(() => {});
    chrome.commands.onCommand.dispatch('fill', { id: 999999, windowId: 1 });
    chrome.action.openPopup = open;
  });
  const elsewhere = await popupFor(page);
  await elsewhere.locator('.entry').first().waitFor();
  await elsewhere.waitForTimeout(300);
  assert.deepEqual(await values(page), { user: '', pass: '' });
  await elsewhere.close();
  await page.close();
});

// ---- Offer to save a typed login (ADR 0111) -----------------------------------------------

const captureMode = (on) =>
  extPage.evaluate(async (x) => (await import('./lib/modes.js'))[x ? 'enable' : 'disable']('capture'), on);

const TYPED = 'Mot-de-passe-tape-91b';

/** Types a login and sends it with Enter, a real key: the label of the signal may cover the button. */
async function submitLogin(page, user, password = TYPED) {
  await page.bringToFront();
  await page.locator('#user').fill(user);
  await page.locator('#pass').focus();
  await page.waitForTimeout(150);
  await page.locator('#pass').fill(password);
  await page.keyboard.press('Enter');
}

/** The offer in the real popup, or null when none came in time. */
async function offered(ms = 8000) {
  for (const end = Date.now() + ms; Date.now() < end; ) {
    const seen = await extPage.evaluate(() => {
      const d = chrome.extension.getViews({ type: 'popup' })[0]?.document;
      if (d?.body?.dataset.view !== 'save') return null;
      return {
        origin: d.querySelector('#save-origin').textContent,
        user: d.querySelector('#save-username').value,
        focus: d.activeElement === d.body,
        shown: d.documentElement.outerHTML,
      };
    });
    if (seen) return seen;
    await new Promise((r) => setTimeout(r, 30));
  }
  return null;
}

/** Clicks in the real popup, once the half second of its rules is over. */
async function clickOffer(id) {
  await extPage.evaluate(async (i) => {
    const w = chrome.extension.getViews({ type: 'popup' })[0];
    while (w.document.body.classList.contains('held')) await new Promise((r) => setTimeout(r, 20));
    w.document.getElementById(i).click();
  }, id);
}

const badgeOf = (page) =>
  extPage.evaluate(async (url) => {
    const tab = (await chrome.tabs.query({})).find((t) => t.url === url);
    return chrome.action.getBadgeText({ tabId: tab.id });
  }, page.url());

const loginsAt = async (page) => (await action('listForTab', page.url())).entries.map((e) => e.username);

test('offer: off by default, nothing is read nor offered', async () => {
  const { page } = await open('https://new.test/login');
  await submitLogin(page, 'off');
  assert.equal(await offered(1800), null);
  await page.close();
});

test('offer: a login unknown to the vault is offered, and saved only by a click', async () => {
  await captureMode(true);
  const { page } = await open('https://new.test/login');
  await submitLogin(page, 'lea');
  const seen = await offered();
  assert.ok(seen, 'no offer');
  assert.equal(seen.origin, 'https://new.test');
  assert.equal(seen.user, 'lea');
  assert.equal(seen.focus, true, 'the popup takes nothing typed for the page');
  assert.ok(!seen.shown.includes(TYPED), 'the password is not shown');
  assert.equal(await badgeOf(page), '+');
  // Before the end of the delay, a click saves nothing.
  assert.deepEqual(await loginsAt(page), []);
  const stored = await extPage.evaluate(async () => ({ ...(await chrome.storage.local.get()), ...(await chrome.storage.session.get()) }));
  assert.ok(Object.values(stored).every((v) => typeof v === 'boolean'), 'nothing but the settings is stored');
  await clickOffer('save-submit');
  for (let i = 0; i < 100 && (await loginsAt(page)).length === 0; i += 1) await page.waitForTimeout(30);
  assert.deepEqual(await loginsAt(page), ['lea']);
  assert.equal(await badgeOf(page), '');
  await closePopup();
  // What was saved is what was typed.
  const filled = await open('https://new.test/login');
  const [entry] = (await action('listForTab', filled.url)).entries;
  assert.deepEqual(await action('fillForTab', filled.url, entry), { ok: true });
  assert.deepEqual(await values(filled.page), { user: 'lea', pass: TYPED });
  await filled.page.close();
  await page.close();
});

test('offer: a user name under the label of the signal is still read', async () => {
  await signalMode(true);
  const { page } = await openSignalled('https://new.test/login', '#pass');
  // The label drawn over the user name, as on a narrow page.
  await page.locator('#user').evaluate((user) => {
    const pass = document.querySelector('#pass');
    for (const [el, top] of [[user, 60], [pass, 100]]) el.style.cssText = `position:fixed;left:0;top:${top}px;width:98vw;height:30px`;
  });
  await signals(page, '#pass');
  await page.waitForTimeout(100);
  const covered = await page.locator('#user').evaluate((user) => {
    const r = user.getBoundingClientRect();
    const label = document.querySelector('div[popover]').getBoundingClientRect();
    // The centre of the field is where it is looked at.
    user.style.width = `${2 * (label.left + label.width / 2)}px`;
    return document.elementFromPoint(label.left + label.width / 2, r.top + r.height / 2)?.matches('div[popover]');
  });
  assert.equal(covered, true);
  await page.locator('#user').evaluate((e) => (e.value = 'under'));
  await page.locator('#pass').evaluate((e, v) => (e.value = v), TYPED);
  await page.keyboard.press('Enter');
  assert.equal((await offered())?.user, 'under');
  await clickOffer('save-cancel');
  await signalMode(false);
  await page.close();
});

test('offer: a click too early saves nothing', async () => {
  const { page } = await open('https://new.test/login');
  await submitLogin(page, 'tom');
  // Watched from the inside: the delay is short.
  const early = await extPage.evaluate(async () => {
    for (const end = Date.now() + 8000; Date.now() < end; await new Promise((r) => setTimeout(r, 10))) {
      const d = chrome.extension.getViews({ type: 'popup' })[0]?.document;
      if (d?.body?.dataset.view !== 'save') continue;
      const held = d.body.classList.contains('held');
      d.getElementById('save-submit').click();
      return held;
    }
    return null;
  });
  assert.equal(early, true, `badge: ${await badgeOf(page)}`);
  await page.waitForTimeout(300);
  assert.ok(!(await loginsAt(page)).includes('tom'));
  await clickOffer('save-cancel');
  await page.close();
});

test('offer: refused, the login is forgotten; closed otherwise, it waits under the badge', async () => {
  const { page } = await open('https://new.test/login');
  await submitLogin(page, 'zoe');
  assert.ok(await offered());
  await closePopup();
  assert.equal(await badgeOf(page), '+');
  const again = await popupFor(page);
  await again.locator('body[data-view=save]').waitFor();
  assert.equal(await again.locator('#save-username').inputValue(), 'zoe');
  if (process.env.HIRZLA_SHOTS) {
    await again.setViewportSize({ width: 380, height: 600 });
    await again.screenshot({ path: path.join(process.env.HIRZLA_SHOTS, 'offer.png') });
  }
  await again.locator('#save-cancel').click().catch(() => {});
  await page.waitForTimeout(200);
  assert.equal(await badgeOf(page), '');
  const last = await popupFor(page);
  await last.locator('.entry').first().waitFor();
  await last.waitForTimeout(200);
  assert.equal(await last.evaluate(() => document.body.dataset.view), 'home');
  if (process.env.HIRZLA_SHOTS) {
    await last.setViewportSize({ width: 380, height: 600 });
    await last.screenshot({ path: path.join(process.env.HIRZLA_SHOTS, 'home.png') });
    await last.locator('#open-capture').click();
    await last.waitForTimeout(300);
    await last.screenshot({ path: path.join(process.env.HIRZLA_SHOTS, 'mode.png') });
  }
  await last.close();
  await page.close();
});

test('offer: nothing for a known login, a page that submits alone, a change of password, or http', async () => {
  const known = await open('https://bank.test/login');
  await submitLogin(known.page, 'MAX');
  assert.equal(await offered(1800), null, 'known login');
  await known.page.close();

  // Opened without `open`: a script run by the test would count as a gesture of the user.
  const auto = await context.newPage();
  await auto.goto('https://new.test/auto');
  await auto.waitForURL(/user=robot/);
  assert.equal(await offered(1800), null, 'submitted by the page');
  await auto.close();

  const change = await open('https://new.test/change');
  await change.page.locator('#pass2').fill('another');
  await submitLogin(change.page, 'lou');
  assert.equal(await offered(1800), null, 'two different passwords');
  await change.page.close();

  const plain = await open('http://new.test/login');
  await submitLogin(plain.page, 'lou');
  assert.equal(await offered(1800), null, 'http');
  await plain.page.close();
});

test('locking from the extension; nothing is filled while locked', async () => {
  assert.deepEqual(await ask({ type: 'lock' }), { ok: true });
  const { page, url } = await open('https://bank.test/login');
  assert.deepEqual(await action('listForTab', url), { ok: false, error: 'locked', origin: 'https://bank.test' });
  assert.deepEqual(await action('fillForTab', url, bankEntry), { ok: false, error: 'locked' });
  assert.deepEqual(await values(page), { user: '', pass: '' });
  await page.close();
});

test('offer: nothing while the vault is locked, nor once the mode is off', async () => {
  const { page } = await open('https://new.test/login');
  await submitLogin(page, 'ana');
  assert.equal(await offered(1800), null);
  await captureMode(false);
  await page.close();
});

test('signal: the same while the vault is locked', async () => {
  await signalMode(true);
  const { page } = await openSignalled('https://bank.test/login', '#pass');
  assert.equal(await signalText(page), signalSeen);
  assert.equal((await clickSignal(page, (p) => p.locked)).entries, 0);
  await page.close();
});
