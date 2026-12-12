// Tests of the TypeScript port of the generator. Deterministic assertions are ported from
// crates/hirzla-core/src/generator/tests.rs; profile entropies come from ADR 0068 § 5.

import { test } from 'node:test';
import assert from 'node:assert/strict';

import {
  AMBIGUOUS,
  CLASSES,
  CONSONANTS,
  DEFAULT_SYMBOLS,
  Draw,
  GeneratorError,
  PROFILES,
  RULES,
  VOWELS,
  charactersAcceptance,
  charactersSpec,
  estimate,
  families,
  generate,
  hasSequence,
  pinCount,
  profileById,
  quantumBits,
  repeats,
  templateAcceptance,
} from '../../src/lib/generator.ts';
import type { Quad, Slot, Spec } from '../../src/lib/generator.ts';
import { WORDS_FR } from '../../src/lib/words-fr.ts';

function chars(length: number, classes: number, minimums: Quad, rules: number): Spec {
  return { mode: 'characters', length, classes, minimums, symbols: null, excluded: '', rules };
}

function bits(spec: Spec): number {
  return estimate(spec).entropyMillibits / 1000;
}

function refused(spec: Spec): void {
  const isInvalid = (e: unknown): boolean =>
    e instanceof GeneratorError && e.code === 'invalid-input' && e.message.length > 0;
  assert.throws(() => generate(spec), isInvalid, JSON.stringify(spec));
  assert.throws(() => estimate(spec), isInvalid, JSON.stringify(spec));
}

function familyOf(c: string): number {
  if (c >= 'a' && c <= 'z') return 0;
  if (c >= 'A' && c <= 'Z') return 1;
  if (c >= '0' && c <= '9') return 2;
  return 3;
}

const close = (got: number, want: number, eps: number): void =>
  assert.ok(Math.abs(got - want) < eps, `${got} != ${want}`);

// --- Profiles (ADR 0068 § 5) ------------------------------------------------------------

test('profile entropies match the ADR table', () => {
  const want: Record<string, number> = {
    defaut: 145.1,
    'longue-duree': 259.6,
    'site-capricieux': 94.6,
    wifi: 116.0,
    'compte-de-service': 194.7,
  };
  assert.deepEqual(
    PROFILES.map((p) => p.id),
    ['defaut', 'longue-duree', 'site-capricieux', 'wifi', 'compte-de-service'],
  );
  for (const p of PROFILES) {
    const e = estimate(p.spec);
    // The ADR rounds down to a tenth (145.134 -> 145.1, 259.661 -> 259.6).
    assert.equal(Math.floor(e.entropyMillibits / 100) / 10, want[p.id], p.id);
  }
});

test('profiles reach their target', () => {
  for (const p of PROFILES) {
    assert.equal(profileById(p.id), p);
    const g = generate(p.spec);
    assert.ok(g.entropyMillibits >= p.targetBits * 1000, `${p.id}: ${g.entropyMillibits}`);
    assert.equal(g.value.length, p.spec.length);
  }
  assert.equal(profileById('inconnu'), undefined);
  const long = estimate(PROFILES[1]!.spec);
  assert.ok(long.entropyMillibits >= 256_000 && long.entropyMillibits < 262_000);
  assert.ok(quantumBits(long.entropyBits) >= 128);
  assert.equal(quantumBits(259.6), 129.8);
});

test('profile values satisfy their rules', () => {
  const def = profileById('defaut')!;
  for (let n = 0; n < 50; n++) {
    const v = generate(def.spec).value;
    assert.equal(v.length, 24);
    assert.match(v, /^[A-Za-z]/);
    assert.ok(![...v].some((c) => AMBIGUOUS.includes(c)), v);
    assert.ok(!repeats(v), v);
    const counts = [0, 0, 0, 0];
    for (const c of v) counts[familyOf(c)]! += 1;
    assert.ok(counts.every((k) => k >= 2), v);
    assert.ok([...v].every((c) => familyOf(c) < 3 || '!#$%&*+-=?@^_'.includes(c)), v);
  }
  const wifi = profileById('wifi')!;
  for (let n = 0; n < 50; n++) {
    const v = generate(wifi.spec).value;
    assert.match(v, /^[A-Za-z0-9]{20}$/);
    assert.ok(![...v].some((c) => AMBIGUOUS.includes(c)), v);
  }
});

// --- Operation `Generate` ------------------------------------------------------------------

test('length and classes are respected', () => {
  for (let mask = 1; mask <= CLASSES.ALL; mask++) {
    const p = generate(charactersSpec(16, mask)).value;
    assert.equal(p.length, 16);
    const sets = families(mask, null, '', 0);
    assert.ok([...p].every((c) => sets.some((s) => s.includes(c))));
    assert.ok(sets.filter((s) => s.length > 0).every((s) => [...p].some((c) => s.includes(c))));
  }
});

test('two draws differ', () => {
  assert.notEqual(generate(charactersSpec(24, CLASSES.ALL)).value, generate(charactersSpec(24, CLASSES.ALL)).value);
});

test('characters are roughly uniform', () => {
  const counts = new Array<number>(10).fill(0);
  for (let n = 0; n < 200; n++) {
    for (const c of generate(charactersSpec(100, CLASSES.DIGITS)).value) counts[Number(c)]! += 1;
  }
  const expected = (200 * 100) / 10;
  assert.ok(counts.every((c) => c > expected / 2 && c < expected * 2));
});

test('uniform integers stay below their bound', () => {
  const draw = new Draw();
  for (const n of [1, 2, 3, 10, 94, 2048, 65535, 65536]) {
    let seenHigh = false;
    for (let i = 0; i < 2000; i++) {
      const v = draw.below(n);
      assert.ok(v >= 0 && v < n && Number.isInteger(v));
      seenHigh ||= v >= Math.floor(n / 2);
    }
    assert.ok(seenHigh);
  }
  const isInternal = (e: unknown): boolean => e instanceof GeneratorError && e.code === 'internal';
  assert.throws(() => draw.below(0), isInternal);
  assert.throws(() => draw.below(65537), isInternal);
});

// --- Characters ----------------------------------------------------------------------------

test('minimums are respected', () => {
  for (let n = 0; n < 50; n++) {
    const v = generate(chars(12, CLASSES.ALL, [3, 3, 3, 3], 0)).value;
    const counts = [0, 0, 0, 0];
    for (const c of v) counts[familyOf(c)]! += 1;
    assert.deepEqual(counts, [3, 3, 3, 3]);
  }
  let withDigit = 0;
  for (let n = 0; n < 200; n++) {
    const v = generate(chars(8, CLASSES.LOWER | CLASSES.DIGITS, [0, 0, 0, 0], 0)).value;
    if (/[0-9]/.test(v)) withDigit += 1;
  }
  assert.ok(withDigit > 0 && withDigit < 200);
});

test('symbols and exclusions are the caller’s', () => {
  const spec: Spec = {
    mode: 'characters',
    length: 64,
    classes: CLASSES.LOWER | CLASSES.SYMBOLS,
    minimums: [1, 0, 0, 1],
    symbols: '+=',
    excluded: 'abc+',
    rules: 0,
  };
  for (let n = 0; n < 20; n++) {
    const g = generate(spec);
    assert.match(g.value, /^[d-z=]+$/);
    assert.equal(g.setSize, 24);
  }
  const withS = (symbols: string | null, excluded: string, mask: number): Spec => ({
    mode: 'characters',
    length: 16,
    classes: mask,
    minimums: [0, 0, 0, 0],
    symbols,
    excluded,
    rules: 0,
  });
  refused(withS('a', '', CLASSES.ALL));
  refused(withS('é', '', CLASSES.ALL));
  refused(withS('++', '', CLASSES.ALL));
  refused(withS('', '', CLASSES.ALL));
  refused(withS(' ', '', CLASSES.ALL));
  refused(withS('+', '', CLASSES.LOWER));
  refused(withS(null, 'é', CLASSES.ALL));
  refused(withS(null, 'aa', CLASSES.ALL));
  refused(withS(null, ' ', CLASSES.ALL));
  refused(withS(null, '0123456789', CLASSES.ALL));
});

test('rules filter characters', () => {
  const all = RULES.NO_AMBIGUOUS | RULES.NO_REPEAT | RULES.START_LETTER;
  for (let n = 0; n < 50; n++) {
    const v = generate(chars(40, CLASSES.ALL, [1, 1, 1, 1], all)).value;
    assert.equal(v.length, 40);
    assert.match(v, /^[A-Za-z]/);
    assert.ok(![...v].some((c) => AMBIGUOUS.includes(c)));
    assert.ok(!repeats(v));
  }
  const letters = CLASSES.LOWER | CLASSES.UPPER;
  const g = generate(chars(200, letters, [1, 1, 0, 0], RULES.SAME_KEYS));
  assert.equal(g.setSize, 42);
  assert.match(g.value, /^[b-pr-vxyB-PR-VXY]+$/);
  refused(chars(16, CLASSES.ALL, [0, 0, 0, 0], RULES.SAME_KEYS));
  refused(chars(16, CLASSES.DIGITS, [0, 0, 0, 0], RULES.START_LETTER));
  refused(chars(16, CLASSES.ALL, [0, 0, 0, 0], RULES.NO_SEQUENCE));
  refused(chars(16, CLASSES.ALL, [0, 0, 0, 0], 32));
});

test('contradictory or starved settings are refused', () => {
  refused(chars(7, CLASSES.ALL, [0, 0, 0, 0], 0));
  refused(chars(257, CLASSES.ALL, [0, 0, 0, 0], 0));
  refused(chars(16, 0, [0, 0, 0, 0], 0));
  refused(chars(16, 16, [0, 0, 0, 0], 0));
  refused(chars(16, CLASSES.ALL, [10, 0, 0, 0], 0));
  refused(chars(16, CLASSES.LOWER, [0, 1, 0, 0], 0));
  refused(chars(8, CLASSES.ALL, [3, 3, 3, 0], 0));
  refused(chars(16.5, CLASSES.ALL, [0, 0, 0, 0], 0));
  // Rules that would keep less than one candidate in 1024.
  refused(chars(256, CLASSES.DIGITS, [0, 0, 0, 0], RULES.NO_REPEAT));
  refused(chars(36, CLASSES.ALL, [9, 9, 9, 9], 0));
  assert.equal(generate(chars(256, CLASSES.ALL, [9, 9, 9, 9], RULES.NO_REPEAT)).value.length, 256);
});

test('entropy without rules is length times log2 of the alphabet', () => {
  const e = estimate(chars(24, CLASSES.LOWER, [0, 0, 0, 0], 0));
  assert.equal(e.setSize, 26);
  assert.equal(e.entropyMillibits, Math.floor(24 * Math.log2(26) * 1000));
  const free = bits(chars(12, CLASSES.ALL, [0, 0, 0, 0], 0));
  const one = bits(chars(12, CLASSES.ALL, [1, 1, 1, 1], 0));
  const three = bits(chars(12, CLASSES.ALL, [3, 3, 3, 3], 0));
  assert.ok(free > one && one > three && three > free - 10);
  const b = bits(chars(10, CLASSES.LOWER, [0, 0, 0, 0], RULES.NO_REPEAT));
  close(b, Math.log2(26) + 9 * Math.log2(25), 0.002);
});

test('characters acceptance matches enumeration', () => {
  const sizes: Quad = [2, 1, 2, 1];
  const family = [0, 0, 1, 2, 2, 3];
  const cases: [number, Quad, boolean, boolean][] = [
    [5, [1, 1, 1, 1], false, false],
    [5, [1, 1, 1, 1], true, false],
    [6, [2, 0, 2, 1], true, true],
    [4, [0, 0, 0, 0], true, true],
    [6, [0, 2, 0, 3], false, true],
    [3, [0, 0, 0, 0], false, false],
  ];
  for (const [length, minimums, noRepeat, startLetter] of cases) {
    let kept = 0;
    let all = 0;
    for (let n0 = 0; n0 < 6 ** length; n0++) {
      let n = n0;
      const s: number[] = [];
      for (let i = 0; i < length; i++) {
        s.push(n % 6);
        n = Math.floor(n / 6);
      }
      if (startLetter && family[s[0]!]! > 1) continue;
      all += 1;
      const enough = [0, 1, 2, 3].every(
        (f) => s.filter((c) => family[c] === f).length >= minimums[f]!,
      );
      const repeated = s.some((c, i) => i > 0 && s[i - 1] === c);
      if (enough && !(noRepeat && repeated)) kept += 1;
    }
    close(charactersAcceptance(length, sizes, minimums, noRepeat, startLetter), kept / all, 1e-12);
  }
});

// --- Passphrase ----------------------------------------------------------------------------

test('word list is 2048 distinct plain words', () => {
  assert.equal(WORDS_FR.length, 2048);
  assert.ok(WORDS_FR.every((w, i) => i === 0 || WORDS_FR[i - 1]! < w));
  assert.ok(WORDS_FR.every((w) => /^[a-z]{5,8}$/.test(w)));
});

test('passphrase is made of listed words', () => {
  const g = generate({ mode: 'passphrase', words: 6, separator: '-', capitalize: false, digits: 0 });
  const parts = g.value.split('-');
  assert.equal(parts.length, 6);
  assert.ok(parts.every((w) => WORDS_FR.includes(w)));
  assert.equal(g.entropyMillibits, 66_000);
  assert.equal(g.setSize, 2048);

  const spec: Spec = { mode: 'passphrase', words: 4, separator: ' ', capitalize: true, digits: 2 };
  const positions = [false, false, false, false, false];
  for (let n = 0; n < 200; n++) {
    const parts2: string[] = generate(spec).value.split(' ');
    assert.equal(parts2.length, 5);
    const at = parts2.findIndex((p) => /^[0-9]+$/.test(p));
    assert.ok(at >= 0);
    assert.equal(parts2[at]!.length, 2);
    positions[at] = true;
    parts2.forEach((p, i) => {
      if (i !== at) {
        assert.match(p, /^[A-Z]/);
        assert.ok(WORDS_FR.includes(p.toLowerCase()));
      }
    });
  }
  assert.deepEqual(positions, [true, true, true, true, true]);
  close(bits(spec), 44 + 2 * Math.log2(10) + Math.log2(5), 0.002);
});

test('passphrase bounds are refused; 24 words give 264 bits', () => {
  const p = (words: number, separator: string, digits: number): Spec => ({
    mode: 'passphrase',
    words,
    separator,
    capitalize: false,
    digits,
  });
  refused(p(2, '-', 0));
  refused(p(33, '-', 0));
  refused(p(6, 'a', 0));
  refused(p(6, '1', 0));
  refused(p(6, 'é', 0));
  refused(p(6, '\n', 0));
  refused(p(6, '--', 0));
  refused(p(6, '-', 5));
  const e = estimate(p(24, '-', 0));
  assert.equal(e.entropyMillibits, 264_000);
  assert.equal(e.entropyBits, 264);
  assert.equal(generate(p(24, '-', 0)).value.split('-').length, 24);
});

// --- Pronounceable -------------------------------------------------------------------------

test('pronounceable alternates consonants and vowels', () => {
  const spec: Spec = { mode: 'pronounceable', syllables: 7, capitalize: true, digits: 2, rules: RULES.NO_AMBIGUOUS };
  for (let n = 0; n < 50; n++) {
    const g = generate(spec);
    const blocks = g.value.split('-');
    assert.deepEqual(blocks.map((b) => b.length), [6, 6, 2, 2]);
    const letters = blocks.slice(0, 3).join('');
    assert.match(letters, /^[A-Z]/);
    [...letters].forEach((ch, i) => {
      const c = ch.toLowerCase();
      const set = i % 2 === 0 ? CONSONANTS : VOWELS;
      assert.ok(set.includes(c) && c !== 'l' && c !== 'o');
    });
    assert.match(blocks[3]!, /^[2-9]+$/);
    assert.equal(g.setSize, 16 * 4);
  }
  close(bits(spec), 7 * 6 + 2 * 3, 0.002);
  const p = (syllables: number, digits: number, rules: number): Spec => ({
    mode: 'pronounceable',
    syllables,
    capitalize: false,
    digits,
    rules,
  });
  close(bits(p(8, 0, 0)), 8 * Math.log2(85), 0.002);
  refused(p(3, 0, 0));
  refused(p(129, 0, 0));
  refused(p(8, 5, 0));
  refused(p(8, 0, RULES.NO_REPEAT));
});

// --- PIN -----------------------------------------------------------------------------------

test('pin rules filter', () => {
  const both = RULES.NO_REPEAT | RULES.NO_SEQUENCE;
  for (let n = 0; n < 500; n++) {
    const v = generate({ mode: 'pin', length: 6, rules: both }).value;
    assert.match(v, /^[0-9]{6}$/);
    assert.ok(!repeats(v) && !hasSequence(v));
  }
  assert.ok(hasSequence('0123') && hasSequence('4987') && hasSequence('5210'));
  assert.ok(!hasSequence('1324') && !hasSequence('1223') && !hasSequence('9013'));
  const pin = (length: number, rules: number): Spec => ({ mode: 'pin', length, rules });
  assert.equal(estimate(pin(4, 0)).entropyMillibits, 13_287);
  assert.equal(estimate(pin(4, 0)).setSize, 10);
  assert.ok(bits(pin(4, both)) < bits(pin(4, 0)));
  refused(pin(3, 0));
  refused(pin(13, 0));
  refused(pin(6, RULES.NO_AMBIGUOUS));
});

test('pin count matches enumeration', () => {
  for (let length = 1; length <= 6; length++) {
    for (const [noRepeat, noSequence] of [
      [false, false],
      [true, false],
      [false, true],
      [true, true],
    ] as const) {
      let kept = 0;
      for (let n = 0; n < 10 ** length; n++) {
        const s = String(n).padStart(length, '0');
        if (!((noRepeat && repeats(s)) || (noSequence && hasSequence(s)))) kept += 1;
      }
      assert.equal(pinCount(length, noRepeat, noSequence), kept, `${length} ${noRepeat} ${noSequence}`);
    }
  }
});

// --- Template ------------------------------------------------------------------------------

const template = (t: string, rules: number): Spec => ({ mode: 'template', template: t, symbols: null, excluded: '', rules });

test('template draws each position from its set', () => {
  const t = String.raw`Aa-9999-aaa-AA#\a\\ *`;
  for (let n = 0; n < 50; n++) {
    const g = generate(template(t, 0));
    const v = g.value;
    assert.equal(v.length, 19);
    [...'Aa-9999-aaa-AA#'].forEach((kind, i) => {
      const c = v[i]!;
      if (kind === 'A') assert.match(c, /[A-Z]/);
      else if (kind === 'a') assert.match(c, /[a-z]/);
      else if (kind === '9') assert.match(c, /[0-9]/);
      else if (kind === '#') assert.ok(DEFAULT_SYMBOLS.includes(c));
      else assert.equal(c, '-');
    });
    assert.equal(v.slice(15, 18), 'a\\ ');
    assert.ok(v.charCodeAt(18) >= 0x21 && v.charCodeAt(18) <= 0x7e);
    assert.equal(g.setSize, undefined);
  }
  const want = 7 * Math.log2(26) + 4 * Math.log2(10) + Math.log2(28) + Math.log2(90);
  close(bits(template(t, 0)), want, 0.002);
  const g = generate(template('a'.repeat(200), RULES.SAME_KEYS));
  assert.ok(![...g.value].some((c) => 'aqzwm'.includes(c)));
  for (let n = 0; n < 50; n++) {
    assert.ok(!repeats(generate(template('99-99aa', RULES.NO_REPEAT)).value));
  }
});

test('template refusals', () => {
  refused(template('', 0));
  refused(template('----', 0));
  refused(template(String.raw`\a\b`, 0));
  refused(template('abc', 0));
  refused(template('A1', 0));
  refused(template('aé', 0));
  refused(template('a\\', 0));
  refused(template('a\n', 0));
  refused(template('a'.repeat(257), 0));
  refused(template('aa', RULES.START_LETTER));
  refused(template('a9', RULES.SAME_KEYS));
  refused(template('a--a', RULES.NO_REPEAT));
  assert.equal(generate(template('*'.repeat(256), 0)).value.length, 256);
});

test('template acceptance matches enumeration', () => {
  const slots: Slot[] = [
    { kind: 'drawn', set: 'ab' },
    { kind: 'drawn', set: 'abc' },
    { kind: 'literal', char: 'c' },
    { kind: 'drawn', set: 'cd' },
    { kind: 'drawn', set: 'd' },
    { kind: 'drawn', set: 'abcd' },
  ];
  const sets = slots.map((s) => (s.kind === 'literal' ? s.char : s.set));
  let kept = 0;
  let all = 0;
  const walk = (prefix: string, i: number): void => {
    if (i === sets.length) {
      all += 1;
      if (!repeats(prefix)) kept += 1;
      return;
    }
    for (const c of sets[i]!) walk(prefix + c, i + 1);
  };
  walk('', 0);
  close(templateAcceptance(slots), kept / all, 1e-12);
});

// --- Errors --------------------------------------------------------------------------------

test('invalid specs throw a typed French error', () => {
  try {
    estimate(chars(8, CLASSES.ALL, [3, 3, 3, 0], 0));
    assert.fail('expected a refusal');
  } catch (e) {
    if (!(e instanceof GeneratorError)) throw e;
    assert.equal(e.name, 'GeneratorError');
    assert.equal(e.code, 'invalid-input');
    assert.equal(e.message, 'La somme des minimums dépasse la longueur.');
  }
  const bogus = { mode: 'autre' } as unknown as Spec;
  refused(bogus);
});
