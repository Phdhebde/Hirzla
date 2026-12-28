// Unit tests of the extension's pure decisions (node --test).
import { test } from 'node:test';
import assert from 'node:assert/strict';

import {
  alreadySaved,
  checkInjection,
  folderPaths,
  messageFor,
  onlyEntry,
  proposedLogin,
  sanitizeEntries,
  sanitizeTargets,
  sanitizeVaults,
} from '../../src/lib/decide.js';
import { useLanguage } from './catalog.js';

// Messages are compared in French, the reference language.
useLanguage('fr');

const O = 'https://bank.example';

test('an injection counts only from the main frame of the expected origin', () => {
  const good = [{ frameId: 0, result: { origin: O, top: true, ok: true } }];
  assert.deepEqual(checkInjection(good, O), { ok: true, value: good[0].result });

  const cases = [
    [undefined, 'frame'],
    [[], 'frame'],
    [[good[0], good[0]], 'frame'],
    [[{ frameId: 3, result: { origin: O, top: true, ok: true } }], 'frame'],
    [[{ frameId: 0, result: { origin: O, top: false, ok: true } }], 'frame'],
    [[{ frameId: 0, result: { origin: 'https://evil.example', top: true, ok: true } }], 'origin'],
    [[{ frameId: 0, result: { origin: 'https://login.bank.example', top: true, ok: true } }], 'origin'],
    [[{ frameId: 0, result: null }], 'inject'],
    [[{ frameId: 0, result: { origin: O, top: true, ok: false, reason: 'hidden' } }], 'hidden'],
    [[{ frameId: 0, result: { origin: O, top: true, ok: false } }], 'inject'],
    [[{ frameId: 0, result: { origin: O, top: true, ok: 'yes' } }], 'inject'],
  ];
  for (const [results, reason] of cases) {
    assert.deepEqual(checkInjection(results, O), { ok: false, reason }, JSON.stringify(results));
  }
});

test('entries from the host are filtered', () => {
  const hex = 'a'.repeat(32);
  assert.deepEqual(
    sanitizeEntries([
      { locker: hex, id: hex, title: 'Banque', username: 'max' },
      { locker: hex, id: hex, title: 'Sans identifiant' },
      { locker: 'x', id: hex, title: 'bad' },
      { locker: hex, id: hex.toUpperCase(), title: 'bad' },
      { locker: hex, id: hex, title: 3 },
      null,
      'x',
    ]),
    [
      { locker: hex, id: hex, title: 'Banque', username: 'max' },
      { locker: hex, id: hex, title: 'Sans identifiant', username: null },
    ],
  );
  assert.deepEqual(sanitizeEntries(undefined), []);
});

test('with several vaults, an entry keeps its vault or is dropped', () => {
  const hex = 'a'.repeat(32);
  const vault = 'b'.repeat(32);
  const base = { locker: hex, id: hex, title: 'Banque' };
  assert.deepEqual(
    sanitizeEntries([
      { ...base, vault, alias: 'Client X' },
      // A vault without alias, an alias without vault, a malformed identifier, an alias too
      // long or empty: the entry could be asked to the wrong vault, it is dropped.
      { ...base, vault },
      { ...base, alias: 'Client X' },
      { ...base, vault: 'B'.repeat(32), alias: 'Client X' },
      { ...base, vault, alias: 'x'.repeat(65) },
      { ...base, vault, alias: '' },
      { ...base, vault, alias: 7 },
    ]),
    [{ ...base, username: null, vault, alias: 'Client X' }],
  );
});

test('vaults from the host are filtered', () => {
  const a = 'a'.repeat(32);
  const b = 'b'.repeat(32);
  assert.deepEqual(
    sanitizeVaults([
      { vault: a, alias: 'Personnel', state: 'unlocked', default: true, target: true },
      { vault: b, alias: 'Client X', state: 'locked' },
      { vault: b, alias: 'Client X', state: 'open' },
      { vault: 'x', alias: 'Client X', state: 'locked' },
      { alias: 'Sans identifiant', state: 'locked' },
      { state: 'locked' },
      null,
    ]),
    [
      { vault: a, alias: 'Personnel', state: 'unlocked', isDefault: true, target: true },
      { vault: b, alias: 'Client X', state: 'locked', isDefault: false, target: false },
    ],
  );
  // Without the vault registry the host names no vault.
  assert.deepEqual(sanitizeVaults(undefined), []);
});

test('a login is not saved twice for the same user name', () => {
  const entries = [{ username: 'max' }, { username: null }];
  assert.equal(alreadySaved(entries, 'max'), true);
  assert.equal(alreadySaved(entries, null), true);
  assert.equal(alreadySaved(entries, 'other'), false);
  assert.equal(alreadySaved([], 'max'), false);
});

test('every error has a French message, unknown codes a generic one', () => {
  for (const code of ['locked', 'no_app', 'not_found', 'hidden', 'frame', 'origin', 'host_unavailable']) {
    assert.ok(messageFor(code).length > 10, code);
  }
  assert.equal(messageFor('__proto__'), 'Opération impossible.');
  assert.equal(messageFor('<script>'), 'Opération impossible.');
});

const L1 = '01'.repeat(16);
const L2 = '02'.repeat(16);
const F1 = 'a1'.repeat(16);
const F2 = 'a2'.repeat(16);
const F3 = 'a3'.repeat(16);

test('save destinations: only well-formed lockers and folders are kept', () => {
  const got = sanitizeTargets([
    {
      locker: L1,
      name: 'Personnel',
      personal: true,
      folders: [
        { folder: F1, name: 'Banques' },
        { folder: F2, name: 'Pro', parent: F1 },
        { folder: 'zz', name: 'Mal formé' },
        { folder: F3, name: '' },
        { folder: F1, name: 'Doublon' },
        { folder: F3, name: 'Parent faux', parent: 7 },
      ],
    },
    { locker: L2, name: 'Équipe', folders: 'non' },
    { locker: L1, name: 'Doublon', folders: [] },
    { locker: 'L2', name: 'x' },
    { locker: L2, name: '' },
    null,
  ]);
  assert.deepEqual(got, [
    {
      locker: L1,
      name: 'Personnel',
      personal: true,
      folders: [
        { folder: F1, name: 'Banques', parent: null },
        { folder: F2, name: 'Pro', parent: F1 },
      ],
    },
    { locker: L2, name: 'Équipe', personal: false, folders: [] },
  ]);
  assert.deepEqual(sanitizeTargets('x'), []);
  // Sanitizing again keeps the same lockers (the consent window gets them sanitized).
  assert.deepEqual(sanitizeTargets(got), got);
});

test('folder paths follow the tree; an unknown parent or a cycle shows at the root', () => {
  assert.deepEqual(
    folderPaths([
      { folder: F2, name: 'Pro', parent: F1 },
      { folder: F1, name: 'Banques', parent: null },
      { folder: F3, name: 'Seul', parent: '0f'.repeat(16) },
    ]),
    [
      { folder: F1, label: 'Banques', depth: 0 },
      { folder: F2, label: 'Banques / Pro', depth: 1 },
      { folder: F3, label: 'Seul', depth: 0 },
    ],
  );
  const cycle = folderPaths([
    { folder: F1, name: 'A', parent: F2 },
    { folder: F2, name: 'B', parent: F1 },
  ]);
  assert.deepEqual(cycle.map((f) => f.folder).sort(), [F1, F2].sort());
});

test('an older core is named', () => {
  assert.match(messageFor('unsupported_version'), /trop ancien/);
});

test('error messages follow the language of the browser', () => {
  useLanguage('en');
  assert.equal(messageFor('unsupported_page'), 'Hirzla only fills pages served over https.');
  assert.equal(messageFor('__proto__'), 'Operation not possible.');
  useLanguage('de');
  assert.match(messageFor('locked'), /Tresor ist gesperrt/);
  useLanguage('fr');
});

const ENTRY = { locker: 'a'.repeat(32), id: 'b'.repeat(32), title: 'Banque' };
const PHONE = { value: '+33 (0)6 12-34.56 78', label: 'téléphone' };
const MAIL = { value: 'max@bank.example', label: null };

test('the other logins of an entry are read, each value once', () => {
  const raw = { ...ENTRY, username: 'max' };
  const read = (logins) => sanitizeEntries([{ ...raw, logins }])[0].logins;
  assert.deepEqual(read([{ value: PHONE.value, label: PHONE.label }, { value: MAIL.value }]), [PHONE, MAIL]);
  assert.deepEqual(read([{ value: 'max' }, { value: MAIL.value }, { value: MAIL.value, label: 'x' }]), [MAIL]);
  assert.deepEqual(read([null, 'a', {}, { value: '' }, { value: 1 }, { value: 'a'.repeat(1025) }, { value: 'b', label: 3 }]), [
    { value: 'b', label: null },
  ]);
  for (const none of [undefined, null, 'max', {}, []]) assert.equal(read(none), undefined);
  assert.equal(read(Array.from({ length: 100 }, (_, i) => ({ value: `u${i}` }))).length, 64);
});

test('the login proposed is the one the field asks for, else the main one', () => {
  const e = { username: 'max', logins: [PHONE, MAIL] };
  assert.equal(proposedLogin(e, 'email'), MAIL.value);
  assert.equal(proposedLogin(e, 'tel'), PHONE.value);
  assert.equal(proposedLogin(e, null), 'max');
  // The main login comes first when it fits too.
  assert.equal(proposedLogin({ username: 'a@b.example', logins: [MAIL] }, 'email'), 'a@b.example');
  // Nothing fits: the main one; 5 digits or a letter are not a phone number.
  assert.equal(proposedLogin({ username: 'max', logins: [{ value: '12345', label: null }, { value: 'c123456', label: null }] }, 'tel'), 'max');
  assert.equal(proposedLogin({ username: 'max' }, 'email'), 'max');
  // Without a main login, the first other one; without any, none.
  assert.equal(proposedLogin({ username: null, logins: [PHONE] }, null), PHONE.value);
  assert.equal(proposedLogin({ username: null }, 'email'), null);
});

test('a login typed that a secret already holds is not saved twice', () => {
  const entries = [{ username: 'max', logins: [PHONE, MAIL] }];
  for (const u of ['max', PHONE.value, MAIL.value]) assert.equal(alreadySaved(entries, u), true);
  assert.equal(alreadySaved(entries, 'MAX'), false);
  assert.equal(alreadySaved(entries, null), false);
});

test('the fill shortcut fills alone only when there is nothing to choose', () => {
  const one = { username: 'max' };
  assert.equal(onlyEntry([one], false), one);
  const none = { username: null };
  assert.equal(onlyEntry([none], false), none, 'a password without a login');
  assert.equal(onlyEntry([], false), null);
  assert.equal(onlyEntry([one, { username: 'paul' }], false), null);
  assert.equal(onlyEntry([{ username: 'max', logins: [{ value: 'm@x.test', label: null }] }], false), null);
  assert.equal(onlyEntry([one], true), null, 'more logins than those listed');
});
