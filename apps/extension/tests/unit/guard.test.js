// Unit tests of the rules of a popup opened by the signal (ADR 0104 § 5; node --test).
import { test } from 'node:test';
import assert from 'node:assert/strict';

import { createGuard, HOLD_MS } from '../../src/lib/guard.js';

/** A guard whose timers run by hand. */
function setup() {
  const timers = [];
  const changes = [];
  const guard = createGuard({ onChange: (h) => changes.push(h), later: (fn, ms) => timers.push({ fn, ms }) });
  const run = () => timers.splice(0).forEach((x) => x.fn());
  return { guard, timers, changes, run };
}

function key(name, { repeat = false, target = { tagName: 'BUTTON' } } = {}) {
  const ev = { key: name, repeat, target, prevented: false, preventDefault: () => (ev.prevented = true), stopImmediatePropagation() {} };
  return ev;
}

test('without a clear answer the rules apply', () => {
  for (const reply of [null, undefined, {}, { bySignal: true }, { bySignal: 'false' }, { fallback: true }]) {
    const { guard } = setup();
    guard.opened(reply);
    assert.equal(guard.guarded, true, JSON.stringify(reply));
    assert.equal(guard.blocked(), true);
  }
});

test('opened by the icon or the shortcut: nothing is held', () => {
  const { guard, changes } = setup();
  guard.opened({ bySignal: false });
  assert.equal(guard.blocked(), false);
  assert.deepEqual(changes, [false]);
  const ev = key('Enter', { repeat: true });
  guard.keydown(ev);
  assert.equal(ev.prevented, false);
});

test('the delay starts once the content is shown, and only once', () => {
  const { guard, timers, run } = setup();
  assert.equal(timers.length, 0);
  guard.shown();
  guard.shown();
  assert.deepEqual(timers.map((x) => x.ms), [HOLD_MS]);
  assert.equal(guard.blocked(), true);
  run();
  assert.equal(guard.blocked(), false);
});

test('a key pressed too early, or repeated, does not confirm; pressed again it does', () => {
  for (const name of ['Enter', ' ']) {
    const { guard, run } = setup();
    guard.shown();
    const early = key(name);
    guard.keydown(early);
    assert.equal(early.prevented, true);
    run();
    assert.equal(guard.blocked(), true, 'still held down');
    const repeated = key(name, { repeat: true });
    guard.keydown(repeated);
    assert.equal(repeated.prevented, true);
    guard.keyup(key(name));
    assert.equal(guard.blocked(), true, 'a button reacts to the space bar after its release');
    run();
    const fresh = key(name);
    guard.keydown(fresh);
    assert.equal(fresh.prevented, false);
    assert.equal(guard.blocked(), false);
  }
});

test('a pointer pressed too early does not confirm when released later', () => {
  const { guard, run } = setup();
  guard.shown();
  guard.pointerdown();
  run();
  assert.equal(guard.blocked(), true);
  guard.pointerup();
  run();
  guard.pointerdown();
  assert.equal(guard.blocked(), false);
});

test('what is typed in a field is left alone', () => {
  const { guard } = setup();
  for (const ev of [key(' ', { target: { tagName: 'INPUT', type: 'search' } }), key('a'), key('ArrowDown')]) {
    guard.keydown(ev);
    assert.equal(ev.prevented, false, ev.key);
  }
});
