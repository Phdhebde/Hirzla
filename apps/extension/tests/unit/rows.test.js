// Unit tests of the rows of the popup: what is typed against what is shown (node --test).
import { test } from 'node:test';
import assert from 'node:assert/strict';

import { initials, matches } from '../../src/lib/rows.js';

test('the mark of a row takes one or two letters of its name', () => {
  assert.equal(initials('marie.durand'), 'MD');
  assert.equal(initials('Forge logicielle'), 'FL');
  assert.equal(initials('admin'), 'AD');
  assert.equal(initials('élodie@exemple.fr'), 'ÉE');
  assert.equal(initials('x'), 'X');
  assert.equal(initials('  '), '?');
  assert.equal(initials('—'), '?');
});

test('the search ignores case and accents, and wants every word', () => {
  const texts = ['Élodie.Durand', 'Forge logicielle', null, undefined];
  assert.ok(matches('', texts));
  assert.ok(matches('elodie', texts));
  assert.ok(matches('ÉLO forge', texts));
  assert.ok(!matches('elodie banque', texts));
  assert.ok(!matches('null', texts));
  assert.ok(!matches('.*', ['abc']));
});
