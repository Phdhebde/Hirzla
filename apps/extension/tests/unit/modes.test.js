// Unit tests of the modes that put a script in the pages (ADR 0104 § 6, ADR 0111; node --test):
// each has its own state, the permission is shared, and four booleans are all that is stored.
import { beforeEach, test } from 'node:test';
import assert from 'node:assert/strict';

const ORIGIN = 'https://*/*';
let stored;
let written;
let granted;
let answer;
let scripts;
let injected;

globalThis.chrome = {
  storage: {
    local: {
      get: async (keys) => Object.fromEntries(keys.filter((k) => k in stored).map((k) => [k, stored[k]])),
      set: async (values) => {
        for (const k of Object.keys(values)) written.add(k);
        Object.assign(stored, values);
      },
    },
  },
  permissions: {
    contains: async () => granted,
    request: async ({ origins }) => {
      assert.deepEqual(origins, [ORIGIN]);
      granted ||= answer;
      return granted;
    },
    remove: async () => {
      granted = false;
      return true;
    },
  },
  scripting: {
    getRegisteredContentScripts: async ({ ids }) => [...scripts.values()].filter((s) => ids.includes(s.id)),
    registerContentScripts: async (list) => {
      if (list.some((s) => scripts.has(s.id))) throw new Error('duplicate');
      for (const s of list) scripts.set(s.id, s);
    },
    unregisterContentScripts: async ({ ids }) => {
      if (ids.some((id) => !scripts.has(id))) throw new Error('unknown');
      for (const id of ids) scripts.delete(id);
    },
    executeScript: async ({ target, files }) => injected.push([target.tabId, ...files]),
  },
  tabs: { query: async () => [{ id: 7 }] },
};

const m = await import('../../src/lib/modes.js');

const SIGNAL = ['hirzla-signal'];
const PASSKEYS = ['hirzla-passkey-page', 'hirzla-passkey-relay'];
const registered = () => [...scripts.keys()].sort();

beforeEach(() => {
  stored = {};
  written = new Set();
  granted = false;
  answer = true;
  scripts = new Map();
  injected = [];
});

/** What the popup does for a click on "Turn on". */
async function turnOn(mode) {
  if (await m.requestMode(mode, granted)) await m.enable(mode);
}

for (const [mode, ids, otherIds] of [
  ['signal', SIGNAL, PASSKEYS],
  ['passkeys', PASSKEYS, SIGNAL],
  ['capture', ['hirzla-capture'], SIGNAL],
]) {
  test(`${mode}: goes on and off without the other mode`, async () => {
    const second = mode === 'signal' ? 'passkeys' : 'signal';
    await turnOn(mode);
    assert.deepEqual(registered(), ids);
    assert.equal(await m.modeOn(mode), true);
    assert.equal(await m.modeOn(second), false);
    assert.deepEqual(injected.map((x) => x[1]), ids.map((id) => m.MODES[mode].find((s) => s.id === id).js[0]));

    await turnOn(second);
    assert.deepEqual(registered(), [...ids, ...otherIds].sort());
    await m.disable(mode);
    assert.deepEqual(registered(), otherIds);
    assert.equal(granted, true, 'the other mode still needs the permission');
    assert.equal(await m.modeOn(second), true);
    await m.disable(second);
    assert.deepEqual(registered(), []);
    assert.equal(granted, false, 'given back once both are off');
  });

  test(`${mode}: the background script finishes when the prompt closed the popup`, async () => {
    await m.requestMode(mode, false);
    await m.permissionAdded();
    assert.deepEqual(registered(), ids);
  });

  test(`${mode}: a refusal leaves nothing behind for the other mode`, async () => {
    answer = false;
    await turnOn(mode);
    assert.deepEqual(registered(), []);
    answer = true;
    await turnOn(mode === 'signal' ? 'passkeys' : 'signal');
    assert.deepEqual(registered(), otherIds);
  });

  test(`${mode}: a request the popup did not see end leaves nothing behind either`, async () => {
    answer = false;
    // The popup was closed by the prompt: the state written with the request stays.
    stored = { [mode]: true };
    await turnOn(mode === 'signal' ? 'passkeys' : 'signal');
    answer = true;
    await turnOn(mode === 'signal' ? 'passkeys' : 'signal');
    assert.deepEqual(registered(), otherIds);
  });
}

test('the permission taken back turns both off; given again, it turns nothing on', async () => {
  await turnOn('signal');
  await turnOn('passkeys');
  granted = false;
  await m.reconcile();
  assert.deepEqual(registered(), []);
  granted = true;
  await m.permissionAdded();
  assert.deepEqual(registered(), []);
});

test('update from a version without state: the passkey mode is kept, the signal stays off', async () => {
  granted = true;
  await m.installed('update');
  assert.deepEqual(registered(), PASSKEYS);
  assert.deepEqual(stored, { passkeys: true });
});

test('update without the permission, and first installation: both stay off', async () => {
  await m.installed('update');
  assert.deepEqual(registered(), []);
  stored = {};
  granted = true;
  await m.installed('install');
  assert.deepEqual(registered(), []);
});

test('update with the signal only: the passkey mode does not appear', async () => {
  await m.installed('install');
  await turnOn('signal');
  // Browsers forget the registered scripts at an update.
  scripts.clear();
  await m.installed('update');
  assert.deepEqual(registered(), SIGNAL);
});

test('four booleans are all that is ever stored', async () => {
  await m.installed('install');
  await turnOn('signal');
  await turnOn('passkeys');
  await turnOn('capture');
  await m.markOffered();
  await m.disable('signal');
  granted = false;
  await m.reconcile();
  assert.deepEqual([...written].sort(), ['capture', 'offered', 'passkeys', 'signal']);
  assert.deepEqual([...m.STORED].sort(), ['capture', 'offered', 'passkeys', 'signal']);
  for (const v of Object.values(stored)) assert.equal(typeof v, 'boolean');
});

test('the scripts only run in the top frame of https pages, the signal and the offer in the isolated world', () => {
  for (const s of Object.values(m.MODES).flat()) {
    assert.deepEqual(s.matches, [ORIGIN]);
    assert.equal(s.allFrames, false);
  }
  assert.equal(m.MODES.signal[0].world, undefined);
  assert.equal(m.MODES.capture[0].world, undefined);
});

test('the signal is offered from Chrome 127 and Firefox 149, on a computer', () => {
  const chrome = (v) => `Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/${v}.0.0.0 Safari/537.36`;
  const firefox = (v) => `Mozilla/5.0 (X11; Linux x86_64; rv:${v}.0) Gecko/20100101 Firefox/${v}.0`;
  assert.equal(m.signalSupported(chrome(126)), false);
  assert.equal(m.signalSupported(chrome(127)), true);
  assert.equal(m.signalSupported(`${chrome(156)} Edg/156.0.0.0`), true);
  assert.equal(m.signalSupported(firefox(148)), false);
  assert.equal(m.signalSupported(firefox(149)), true);
  assert.equal(m.signalSupported('Mozilla/5.0 (Android 15; Mobile; rv:152.0) Gecko/152.0 Firefox/152.0'), false);
  assert.equal(m.signalSupported('something else'), false);
});
