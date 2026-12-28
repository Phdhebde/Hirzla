// Unit tests of the offer to save a typed login (ADR 0111; node --test).
import { test } from 'node:test';
import assert from 'node:assert/strict';

import { capturedLogin, worthOffering } from '../../src/lib/capture.js';

const list = (entries, more = {}) => ({ ok: true, entries, truncated: false, ...more });
const MAX = { username: 'max', logins: [{ value: 'Max@Bank.test', label: null }] };

test('only a well-formed login is taken from a page', () => {
  assert.deepEqual(capturedLogin({ username: ' max ', password: ' p ' }), { username: 'max', password: ' p ' });
  assert.deepEqual(capturedLogin({ username: '', password: 'p' }), { username: null, password: 'p' });
  for (const m of [{}, { username: 'max' }, { username: 'max', password: '' }, { username: 3, password: 'p' }, { username: 'max', password: ['p'] }, { username: 'max', password: 'p'.repeat(5000) }, { username: 'm'.repeat(2000), password: 'p' }]) {
    assert.equal(capturedLogin(m), null, JSON.stringify(m).slice(0, 60));
  }
});

test('a login is offered only when the vault surely does not know it', () => {
  assert.equal(worthOffering(list([]), 'max'), true);
  assert.equal(worthOffering(list([MAX]), 'paul'), true);
  assert.equal(worthOffering(list([MAX]), 'max'), false);
  assert.equal(worthOffering(list([MAX]), 'max@bank.test'), false, 'another login of the secret, whatever the case');
  assert.equal(worthOffering({ ok: false, error: 'locked' }, 'max'), false);
  assert.equal(worthOffering(list([MAX], { truncated: true }), 'paul'), false);
});

test('a password without a user name is offered only for a site without any login', () => {
  assert.equal(worthOffering(list([]), null), true);
  assert.equal(worthOffering(list([MAX]), null), false);
});
