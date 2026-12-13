// Port of crates/hirzla-core/src/generator.rs (ADR 0068). Keep in sync.
//
// Password generator. One mechanism for every mode: each unit (character, digit, word,
// syllable) is drawn uniformly from its set by rejection sampling on bytes from
// `crypto.getRandomValues`, and a whole candidate that breaks a rule is thrown away and
// drawn again. Rules only ever filter: the result is uniform over the candidates that
// satisfy them, and the entropy reported is the base-2 logarithm of their number.
//
// Strings stand in for the byte sets of the Rust code: every set is ASCII, so one UTF-16
// code unit is one byte. JavaScript cannot erase strings; the random pool is wiped after use
// as a best effort only.

import { WORDS_FR } from './words-fr.ts';

// -----------------------------------------------------------------------------------------
// Constants
// -----------------------------------------------------------------------------------------

const LOWER = 'abcdefghijklmnopqrstuvwxyz';
const UPPER = 'ABCDEFGHIJKLMNOPQRSTUVWXYZ';
const DIGITS = '0123456789';
/** Default symbols: printable ASCII without space, quotes, backslash and backtick. */
export const DEFAULT_SYMBOLS = '!#$%&()*+,-./:;<=>?@[]^_{|}~';
/** Characters easily mistaken for one another when read or dictated. */
export const AMBIGUOUS = '0Oo1lI';
/** Letters that sit on different keys of the French AZERTY and US QWERTY layouts. */
const MOVED_LETTERS = 'aqzwm';
/** Consonants and vowels of the pronounceable mode. */
export const CONSONANTS = 'bcdfghjklmnprstvz';
export const VOWELS = 'aeiou';
/** Syllables per block of the pronounceable mode. */
const BLOCK_SYLLABLES = 3;

/** Character families, as a bit mask (`proto::classes`). */
export const CLASSES = {
  LOWER: 1,
  UPPER: 2,
  DIGITS: 4,
  SYMBOLS: 8,
  ALL: 15,
} as const;

/** Rules of the generator, as a bit mask. A rule only filters candidates. */
export const RULES = {
  /** Leave out the characters that look alike: `0 O o 1 l I`. */
  NO_AMBIGUOUS: 1,
  /** Keep only the letters typed with the same keys in AZERTY and QWERTY. */
  SAME_KEYS: 2,
  /** No character twice in a row. */
  NO_REPEAT: 4,
  /** First character is a letter. */
  START_LETTER: 8,
  /** PIN only: no three digits in a row going up or down by one. */
  NO_SEQUENCE: 16,
  /** Every rule. */
  ALL: 31,
} as const;

/** Bounds, inclusive. */
export const CHARACTERS_LENGTH = { min: 8, max: 256 } as const;
export const MAX_MINIMUM = 9;
export const PASSPHRASE_WORDS = { min: 3, max: 32 } as const;
export const SYLLABLES = { min: 4, max: 128 } as const;
export const PIN_LENGTH = { min: 4, max: 12 } as const;
export const MAX_DIGITS = 4;
export const MAX_TEMPLATE = 256;

/** Smallest share of the candidates that the rules may keep. */
const MIN_ACCEPTANCE = 1 / 1024;
/** Whole candidates drawn before giving up. */
const MAX_DRAWS = 100_000;

const FAMILY_BITS = [CLASSES.LOWER, CLASSES.UPPER, CLASSES.DIGITS, CLASSES.SYMBOLS] as const;
const FAMILY_NAMES = ['minuscules', 'majuscules', 'chiffres', 'symboles'] as const;

// -----------------------------------------------------------------------------------------
// Public types
// -----------------------------------------------------------------------------------------

export type Quad = readonly [number, number, number, number];

export interface CharactersSpec {
  readonly mode: 'characters';
  /** Length, in characters (8 to 256). */
  readonly length: number;
  /** Families, see `CLASSES`. */
  readonly classes: number;
  /** Fewest characters of each family: lower, upper, digits, symbols (0 to 9). */
  readonly minimums: Quad;
  /** Symbols allowed, instead of the default set. `null`/absent: default set. */
  readonly symbols?: string | null;
  /** Characters left out of every family (printable ASCII). */
  readonly excluded?: string;
  /** Rules, see `RULES`: every rule but `NO_SEQUENCE`. */
  readonly rules?: number;
}

export interface PassphraseSpec {
  readonly mode: 'passphrase';
  /** Number of words (3 to 32). */
  readonly words: number;
  /** One ASCII punctuation character or a space. */
  readonly separator: string;
  /** Upper-case first letter for each word. */
  readonly capitalize: boolean;
  /** Digits of one number placed at a random position among the words (0 to 4). */
  readonly digits: number;
}

export interface PronounceableSpec {
  readonly mode: 'pronounceable';
  /** Number of syllables (4 to 128). */
  readonly syllables: number;
  /** Upper-case first letter. */
  readonly capitalize: boolean;
  /** Digits of a last block (0 to 4). */
  readonly digits: number;
  /** Rules: `NO_AMBIGUOUS` only. */
  readonly rules?: number;
}

export interface PinSpec {
  readonly mode: 'pin';
  /** Number of digits (4 to 12). */
  readonly length: number;
  /** Rules: `NO_REPEAT` and `NO_SEQUENCE`. */
  readonly rules?: number;
}

export interface TemplateSpec {
  readonly mode: 'template';
  /** `a` lower, `A` upper, `9` digit, `#` symbol, `*` any; `\x` literal; punctuation and space literal. */
  readonly template: string;
  readonly symbols?: string | null;
  readonly excluded?: string;
  /** Rules: `NO_AMBIGUOUS`, `SAME_KEYS`, `NO_REPEAT`. */
  readonly rules?: number;
}

export type Spec = CharactersSpec | PassphraseSpec | PronounceableSpec | PinSpec | TemplateSpec;
export type Mode = Spec['mode'];

export interface Estimate {
  /** Entropy after the rules have filtered, in thousandths of a bit, rounded down. */
  readonly entropyMillibits: number;
  /** `entropyMillibits / 1000`. Against a quantum search (Grover), half of it is useful. */
  readonly entropyBits: number;
  /** Size of the set each unit is drawn from; absent for a template. */
  readonly setSize?: number;
}

export interface Generated extends Estimate {
  readonly value: string;
}

export type GeneratorErrorCode = 'invalid-input' | 'internal';

/** Refused settings (`invalid-input`) or a failure of the random source (`internal`). */
export class GeneratorError extends Error {
  readonly code: GeneratorErrorCode;

  constructor(code: GeneratorErrorCode, message: string) {
    super(message);
    this.name = 'GeneratorError';
    this.code = code;
  }
}

function invalid(message: string): never {
  throw new GeneratorError('invalid-input', message);
}

function internal(message: string): never {
  throw new GeneratorError('internal', message);
}

// -----------------------------------------------------------------------------------------
// Profiles
// -----------------------------------------------------------------------------------------

export type ProfileId = 'defaut' | 'longue-duree' | 'site-capricieux' | 'wifi' | 'compte-de-service';

export interface Profile {
  readonly id: ProfileId;
  /** Entropy the profile aims at, in bits. */
  readonly targetBits: number;
  readonly spec: CharactersSpec;
}

function profile(
  id: ProfileId,
  targetBits: number,
  length: number,
  classes: number,
  minimums: Quad,
  symbols: string | null,
  rules: number,
): Profile {
  const spec: CharactersSpec = Object.freeze({
    mode: 'characters',
    length,
    classes,
    minimums: Object.freeze([...minimums]) as unknown as Quad,
    symbols,
    excluded: '',
    rules,
  });
  return Object.freeze({ id, targetBits, spec });
}

/** Built-in profiles, in display order (`generator::Profile`). */
export const PROFILES: readonly Profile[] = Object.freeze([
  profile(
    'defaut',
    128,
    24,
    CLASSES.ALL,
    [2, 2, 2, 2],
    '!#$%&*+-=?@^_',
    RULES.NO_AMBIGUOUS | RULES.NO_REPEAT | RULES.START_LETTER,
  ),
  profile('longue-duree', 256, 40, CLASSES.ALL, [1, 1, 1, 1], null, 0),
  profile(
    'site-capricieux',
    80,
    16,
    CLASSES.ALL,
    [1, 1, 1, 1],
    '-_!',
    RULES.NO_REPEAT | RULES.START_LETTER,
  ),
  profile(
    'wifi',
    80,
    20,
    CLASSES.LOWER | CLASSES.UPPER | CLASSES.DIGITS,
    [1, 1, 1, 0],
    null,
    RULES.NO_AMBIGUOUS,
  ),
  profile('compte-de-service', 128, 32, CLASSES.ALL, [1, 1, 1, 1], '-_.+=^~', RULES.NO_REPEAT),
]);

/** The profile from its identifier. */
export function profileById(id: string): Profile | undefined {
  return PROFILES.find((p) => p.id === id);
}

/** The settings of the historical `Generate` operation: each chosen family at least once. */
export function charactersSpec(length: number, mask: number): CharactersSpec {
  const m = (bit: number): number => ((mask & bit) !== 0 ? 1 : 0);
  return {
    mode: 'characters',
    length,
    classes: mask,
    minimums: [m(CLASSES.LOWER), m(CLASSES.UPPER), m(CLASSES.DIGITS), m(CLASSES.SYMBOLS)],
    symbols: null,
    excluded: '',
    rules: 0,
  };
}

/** Bits left against a quantum search (Grover): half of the classical entropy (ADR 0068 § 4). */
export function quantumBits(bits: number): number {
  return bits / 2;
}

// -----------------------------------------------------------------------------------------
// Public operations
// -----------------------------------------------------------------------------------------

/**
 * Generates a value from `spec` (operation `GenerateWith`).
 * Throws `GeneratorError` (`invalid-input`) for settings out of bounds, contradictory, or so
 * constrained that the rules would keep less than one candidate in 1024.
 */
export function generate(spec: Spec): Generated {
  const plan = makePlan(spec);
  const est = planEstimate(plan);
  const draw = new Draw();
  try {
    for (let i = 0; i < MAX_DRAWS; i++) {
      const value = candidate(plan, draw);
      if (value !== null) {
        return { value, ...est };
      }
    }
  } finally {
    draw.wipe();
  }
  return internal('Aucun candidat conforme après 100 000 tirages.');
}

/** Checks `spec` and tells what it would yield, without drawing. */
export function estimate(spec: Spec): Estimate {
  return planEstimate(makePlan(spec));
}

// -----------------------------------------------------------------------------------------
// Uniform draws
// -----------------------------------------------------------------------------------------

/** Uniform integers from `crypto.getRandomValues`, by rejection sampling. */
export class Draw {
  private readonly pool = new Uint8Array(64);
  private next = 64;

  private byte(): number {
    if (this.next >= this.pool.length) {
      try {
        globalThis.crypto.getRandomValues(this.pool);
      } catch {
        internal('Le générateur aléatoire du système a échoué.');
      }
      this.next = 0;
    }
    const b = this.pool[this.next] ?? 0;
    this.next += 1;
    return b;
  }

  /**
   * A uniform integer below `n` (1 to 65536): 16 random bits, drawn again when they fall at
   * or beyond the largest multiple of `n`.
   */
  below(n: number): number {
    const SPAN = 1 << 16;
    if (!Number.isInteger(n) || n <= 0 || n > SPAN) {
      return internal('Borne de tirage hors limites.');
    }
    const limit = SPAN - (SPAN % n);
    // A draw is rejected with probability below one half.
    for (let i = 0; i < 256; i++) {
      const hi = this.byte();
      const lo = this.byte();
      const v = (hi << 8) | lo;
      if (v < limit) {
        return v % n;
      }
    }
    return internal('Le générateur aléatoire du système a échoué.');
  }

  pick(set: string): string {
    return set.charAt(this.below(set.length));
  }

  /** Best-effort erasure of the random pool. */
  wipe(): void {
    this.pool.fill(0);
    this.next = this.pool.length;
  }
}

// -----------------------------------------------------------------------------------------
// Checked settings
// -----------------------------------------------------------------------------------------

/** One position of a template. */
export type Slot =
  | { readonly kind: 'literal'; readonly char: string }
  | { readonly kind: 'drawn'; readonly set: string };

type Families = readonly [string, string, string, string];

type Plan =
  | {
      readonly mode: 'characters';
      readonly length: number;
      readonly families: Families;
      readonly minimums: Quad;
      readonly alphabet: string;
      readonly letters: string;
      readonly noRepeat: boolean;
      readonly startLetter: boolean;
    }
  | {
      readonly mode: 'passphrase';
      readonly list: readonly string[];
      readonly words: number;
      readonly separator: string;
      readonly capitalize: boolean;
      readonly digits: number;
    }
  | {
      readonly mode: 'pronounceable';
      readonly consonants: string;
      readonly vowels: string;
      readonly digitSet: string;
      readonly syllables: number;
      readonly capitalize: boolean;
      readonly digits: number;
    }
  | {
      readonly mode: 'pin';
      readonly length: number;
      readonly noRepeat: boolean;
      readonly noSequence: boolean;
    }
  | {
      readonly mode: 'template';
      readonly slots: readonly Slot[];
      readonly noRepeat: boolean;
    };

function inRange(n: number, min: number, max: number, message: string): number {
  if (!Number.isInteger(n) || n < min || n > max) {
    invalid(message);
  }
  return n;
}

/** A bit mask: a non-negative safe integer. */
function checkMask(mask: number, message: string): number {
  if (!Number.isSafeInteger(mask) || mask < 0) {
    invalid(message);
  }
  return mask;
}

/** True when `mask` has a bit outside `allowed` (`allowed` fits in 31 bits). */
function bitsOutside(mask: number, allowed: number): boolean {
  return mask > 0x7fffffff || (mask & ~allowed) !== 0;
}

function isAsciiPunctuation(c: number): boolean {
  return (
    (c >= 0x21 && c <= 0x2f) ||
    (c >= 0x3a && c <= 0x40) ||
    (c >= 0x5b && c <= 0x60) ||
    (c >= 0x7b && c <= 0x7e)
  );
}

function isAsciiGraphic(c: number): boolean {
  return c >= 0x21 && c <= 0x7e;
}

function isAsciiAlphabetic(c: number): boolean {
  return (c >= 0x41 && c <= 0x5a) || (c >= 0x61 && c <= 0x7a);
}

function codes(s: string): number[] {
  const out: number[] = [];
  for (let i = 0; i < s.length; i++) {
    out.push(s.charCodeAt(i));
  }
  return out;
}

function distinct(s: string): boolean {
  return new Set(s).size === s.length;
}

function sameKeys(ch: string): boolean {
  return isAsciiAlphabetic(ch.charCodeAt(0)) && !MOVED_LETTERS.includes(ch.toLowerCase());
}

function rulesWithin(ruleMask: number, allowed: number): void {
  if (bitsOutside(ruleMask, allowed)) {
    invalid("Une règle demandée ne s'applique pas à ce mode.");
  }
}

function filter(set: string, keep: (ch: string) => boolean): string {
  let out = '';
  for (const ch of set) {
    if (keep(ch)) {
      out += ch;
    }
  }
  return out;
}

/**
 * The four families (lower, upper, digits, symbols) after the caller's symbols, the
 * exclusions and the rules that remove characters. A family outside `mask` is empty.
 */
export function families(
  mask: number,
  symbols: string | null | undefined,
  excluded: string,
  ruleMask: number,
): Families {
  if (mask === 0) {
    invalid('Choisissez au moins une famille de caractères.');
  }
  if (bitsOutside(mask, CLASSES.ALL)) {
    invalid('Famille de caractères inconnue.');
  }
  let symbolSet = DEFAULT_SYMBOLS;
  if (symbols !== null && symbols !== undefined) {
    if (symbols.length === 0 || !codes(symbols).every(isAsciiPunctuation) || !distinct(symbols)) {
      invalid('Les symboles doivent être des signes de ponctuation ASCII, chacun une seule fois.');
    }
    symbolSet = symbols;
  }
  if (!codes(excluded).every(isAsciiGraphic) || !distinct(excluded)) {
    invalid(
      'Les caractères exclus doivent être des caractères ASCII imprimables, chacun une seule fois.',
    );
  }
  const keep = (ch: string): boolean =>
    !excluded.includes(ch) &&
    ((ruleMask & RULES.NO_AMBIGUOUS) === 0 || !AMBIGUOUS.includes(ch)) &&
    ((ruleMask & RULES.SAME_KEYS) === 0 || sameKeys(ch));
  const sets = [LOWER, UPPER, DIGITS, symbolSet] as const;
  const fam = (i: 0 | 1 | 2 | 3): string =>
    (mask & FAMILY_BITS[i]) === 0 ? '' : filter(sets[i], keep);
  return [fam(0), fam(1), fam(2), fam(3)];
}

function templateSlots(
  template: string,
  symbols: string | null | undefined,
  excluded: string,
  ruleMask: number,
): Slot[] {
  // Bytes in UTF-8, as in Rust.
  if (new TextEncoder().encode(template).length > MAX_TEMPLATE) {
    invalid(`Le modèle dépasse ${MAX_TEMPLATE} octets.`);
  }
  const sets = families(CLASSES.ALL, symbols, excluded, ruleMask);
  const any = sets.join('');
  const slots: Slot[] = [];
  for (let i = 0; i < template.length; i++) {
    const ch = template.charAt(i);
    const b = template.charCodeAt(i);
    let set: string;
    switch (ch) {
      case 'a':
        set = sets[0];
        break;
      case 'A':
        set = sets[1];
        break;
      case '9':
        set = sets[2];
        break;
      case '#':
        set = sets[3];
        break;
      case '*':
        set = any;
        break;
      case '\\': {
        i += 1;
        const c = template.charCodeAt(i);
        if (i < template.length && (isAsciiGraphic(c) || c === 0x20)) {
          slots.push({ kind: 'literal', char: template.charAt(i) });
          continue;
        }
        return invalid('Dans le modèle, « \\ » doit être suivi d\'un caractère ASCII imprimable.');
      }
      case ' ':
        slots.push({ kind: 'literal', char: ch });
        continue;
      default:
        if (isAsciiPunctuation(b)) {
          slots.push({ kind: 'literal', char: ch });
          continue;
        }
        return invalid(
          'Le modèle ne peut contenir que a, A, 9, #, *, de la ponctuation, des espaces et des « \\x ».',
        );
    }
    if (set.length === 0) {
      invalid(
        "Une position du modèle n'a plus aucun caractère à tirer après les règles et les exclusions.",
      );
    }
    slots.push({ kind: 'drawn', set });
  }
  if (!slots.some((s) => s.kind === 'drawn')) {
    invalid('Le modèle doit contenir au moins une position tirée.');
  }
  return slots;
}

function makePlan(spec: Spec): Plan {
  switch (spec.mode) {
    case 'characters': {
      const length = inRange(
        spec.length,
        CHARACTERS_LENGTH.min,
        CHARACTERS_LENGTH.max,
        'La longueur doit être comprise entre 8 et 256 caractères.',
      );
      const ruleMask = checkMask(spec.rules ?? 0, 'Règles inconnues.');
      const mask = checkMask(spec.classes, 'Famille de caractères inconnue.');
      rulesWithin(ruleMask, RULES.ALL & ~RULES.NO_SEQUENCE);
      const symbols = spec.symbols ?? null;
      if (symbols !== null && (mask & CLASSES.SYMBOLS) === 0) {
        invalid("Des symboles sont précisés alors que la famille des symboles n'est pas choisie.");
      }
      const fams = families(mask, symbols, spec.excluded ?? '', ruleMask);
      if (!Array.isArray(spec.minimums) || spec.minimums.length !== 4) {
        invalid('Indiquez un minimum pour chacune des quatre familles.');
      }
      for (let i = 0; i < 4; i++) {
        const chosen = (mask & (FAMILY_BITS[i] ?? 0)) !== 0;
        const min = spec.minimums[i] ?? 0;
        const name = FAMILY_NAMES[i] ?? '';
        if (!Number.isInteger(min) || min < 0 || min > MAX_MINIMUM) {
          invalid(`Le minimum par famille est compris entre 0 et ${MAX_MINIMUM}.`);
        }
        // A chosen family the rules emptied, or a minimum for a family that is not chosen:
        // contradictory settings.
        if (chosen && (fams[i] ?? '').length === 0) {
          invalid(`Les règles et les exclusions vident la famille des ${name}.`);
        }
        if (!chosen && min !== 0) {
          invalid(`Un minimum porte sur la famille des ${name}, qui n'est pas choisie.`);
        }
      }
      const minimums: Quad = [spec.minimums[0], spec.minimums[1], spec.minimums[2], spec.minimums[3]];
      if (minimums[0] + minimums[1] + minimums[2] + minimums[3] > length) {
        invalid('La somme des minimums dépasse la longueur.');
      }
      const alphabet = fams.join('');
      const letters = fams[0] + fams[1];
      const startLetter = (ruleMask & RULES.START_LETTER) !== 0;
      if (startLetter && letters.length === 0) {
        invalid('La règle « commence par une lettre » demande des lettres.');
      }
      return {
        mode: 'characters',
        length,
        families: fams,
        minimums,
        alphabet,
        letters,
        noRepeat: (ruleMask & RULES.NO_REPEAT) !== 0,
        startLetter,
      };
    }
    case 'passphrase': {
      const words = inRange(
        spec.words,
        PASSPHRASE_WORDS.min,
        PASSPHRASE_WORDS.max,
        'Une phrase de passe compte de 3 à 32 mots.',
      );
      const digits = inRange(spec.digits, 0, MAX_DIGITS, 'Le nombre de chiffres est compris entre 0 et 4.');
      const sep = spec.separator;
      if (
        typeof sep !== 'string' ||
        sep.length !== 1 ||
        !(isAsciiPunctuation(sep.charCodeAt(0)) || sep === ' ')
      ) {
        invalid('Le séparateur est un signe de ponctuation ASCII ou une espace.');
      }
      if (WORDS_FR.length === 0) {
        internal('La liste de mots est vide.');
      }
      return {
        mode: 'passphrase',
        list: WORDS_FR,
        words,
        separator: sep,
        capitalize: spec.capitalize === true,
        digits,
      };
    }
    case 'pronounceable': {
      const syllables = inRange(
        spec.syllables,
        SYLLABLES.min,
        SYLLABLES.max,
        'Un mot de passe prononçable compte de 4 à 128 syllabes.',
      );
      const digits = inRange(spec.digits, 0, MAX_DIGITS, 'Le nombre de chiffres est compris entre 0 et 4.');
      const ruleMask = checkMask(spec.rules ?? 0, 'Règles inconnues.');
      rulesWithin(ruleMask, RULES.NO_AMBIGUOUS);
      const keep = (ch: string): boolean =>
        (ruleMask & RULES.NO_AMBIGUOUS) === 0 || !AMBIGUOUS.includes(ch);
      return {
        mode: 'pronounceable',
        consonants: filter(CONSONANTS, keep),
        vowels: filter(VOWELS, keep),
        digitSet: filter(DIGITS, keep),
        syllables,
        capitalize: spec.capitalize === true,
        digits,
      };
    }
    case 'pin': {
      const length = inRange(spec.length, PIN_LENGTH.min, PIN_LENGTH.max, 'Un code PIN compte de 4 à 12 chiffres.');
      const ruleMask = checkMask(spec.rules ?? 0, 'Règles inconnues.');
      rulesWithin(ruleMask, RULES.NO_REPEAT | RULES.NO_SEQUENCE);
      return {
        mode: 'pin',
        length,
        noRepeat: (ruleMask & RULES.NO_REPEAT) !== 0,
        noSequence: (ruleMask & RULES.NO_SEQUENCE) !== 0,
      };
    }
    case 'template': {
      const ruleMask = checkMask(spec.rules ?? 0, 'Règles inconnues.');
      rulesWithin(ruleMask, RULES.NO_AMBIGUOUS | RULES.SAME_KEYS | RULES.NO_REPEAT);
      if (typeof spec.template !== 'string') {
        invalid('Le modèle doit être un texte.');
      }
      return {
        mode: 'template',
        slots: templateSlots(spec.template, spec.symbols ?? null, spec.excluded ?? '', ruleMask),
        noRepeat: (ruleMask & RULES.NO_REPEAT) !== 0,
      };
    }
    default: {
      const unknown: never = spec;
      void unknown;
      return invalid('Mode de génération inconnu.');
    }
  }
}

// -----------------------------------------------------------------------------------------
// Estimate
// -----------------------------------------------------------------------------------------

/** Entropy and set size; refuses settings whose rules keep too few candidates. */
function planEstimate(plan: Plan): Estimate {
  // `bits` is the entropy of an unfiltered candidate, `acceptance` the share of the
  // candidates the rules keep.
  let bits: number;
  let acceptance: number;
  let pool: number;
  switch (plan.mode) {
    case 'characters': {
      const first = plan.startLetter ? plan.letters : plan.alphabet;
      bits = Math.log2(first.length) + (plan.length - 1) * Math.log2(plan.alphabet.length);
      const f = plan.families;
      const sizes: Quad = [f[0].length, f[1].length, f[2].length, f[3].length];
      acceptance = charactersAcceptance(plan.length, sizes, plan.minimums, plan.noRepeat, plan.startLetter);
      pool = plan.alphabet.length;
      break;
    }
    case 'passphrase': {
      bits = plan.words * Math.log2(plan.list.length);
      if (plan.digits > 0) {
        bits += plan.digits * Math.log2(10) + Math.log2(plan.words + 1);
      }
      acceptance = 1;
      pool = plan.list.length;
      break;
    }
    case 'pronounceable': {
      pool = plan.consonants.length * plan.vowels.length;
      bits = plan.syllables * Math.log2(pool) + plan.digits * Math.log2(plan.digitSet.length);
      acceptance = 1;
      break;
    }
    case 'pin': {
      const kept = pinCount(plan.length, plan.noRepeat, plan.noSequence);
      const all = 10 ** plan.length;
      bits = Math.log2(all);
      acceptance = kept / all;
      pool = 10;
      break;
    }
    case 'template': {
      bits = 0;
      for (const s of plan.slots) {
        bits += s.kind === 'literal' ? 0 : Math.log2(s.set.length);
      }
      acceptance = plan.noRepeat ? templateAcceptance(plan.slots) : 1;
      pool = 0;
      break;
    }
  }
  if (Number.isNaN(acceptance) || acceptance < MIN_ACCEPTANCE) {
    invalid(
      'Ces réglages sont trop contraints : les règles écarteraient plus de 1 023 candidats sur 1 024.',
    );
  }
  const total = Math.max(bits + Math.log2(Math.min(acceptance, 1)), 0);
  if (!Number.isFinite(total)) {
    internal("Le calcul d'entropie a échoué.");
  }
  const entropyMillibits = Math.floor(total * 1000);
  const est: Estimate = { entropyMillibits, entropyBits: entropyMillibits / 1000 };
  return pool === 0 ? est : { ...est, setSize: pool };
}

// -----------------------------------------------------------------------------------------
// Candidates
// -----------------------------------------------------------------------------------------

/** Draws one candidate; `null` when it breaks a rule. */
function candidate(plan: Plan, draw: Draw): string | null {
  switch (plan.mode) {
    case 'characters': {
      let out = '';
      for (let i = 0; i < plan.length; i++) {
        out += draw.pick(i === 0 && plan.startLetter ? plan.letters : plan.alphabet);
      }
      for (let f = 0; f < 4; f++) {
        const set = plan.families[f] ?? '';
        let count = 0;
        for (const ch of out) {
          if (set.includes(ch)) {
            count += 1;
          }
        }
        if (count < (plan.minimums[f] ?? 0)) {
          return null;
        }
      }
      if (plan.noRepeat && repeats(out)) {
        return null;
      }
      return out;
    }
    case 'passphrase': {
      let out = '';
      const numberAt = plan.digits > 0 ? draw.below(plan.words + 1) : -1;
      for (let i = 0; i <= plan.words; i++) {
        if (numberAt === i) {
          if (out.length > 0) {
            out += plan.separator;
          }
          for (let d = 0; d < plan.digits; d++) {
            out += draw.pick(DIGITS);
          }
        }
        if (i === plan.words) {
          break;
        }
        if (out.length > 0) {
          out += plan.separator;
        }
        const word = plan.list[draw.below(plan.list.length)] ?? '';
        out += plan.capitalize ? word.charAt(0).toUpperCase() + word.slice(1) : word;
      }
      return out;
    }
    case 'pronounceable': {
      let out = '';
      for (let i = 0; i < plan.syllables; i++) {
        if (i > 0 && i % BLOCK_SYLLABLES === 0) {
          out += '-';
        }
        const c = draw.pick(plan.consonants);
        out += i === 0 && plan.capitalize ? c.toUpperCase() : c;
        out += draw.pick(plan.vowels);
      }
      if (plan.digits > 0) {
        out += '-';
        for (let d = 0; d < plan.digits; d++) {
          out += draw.pick(plan.digitSet);
        }
      }
      return out;
    }
    case 'pin': {
      let out = '';
      for (let i = 0; i < plan.length; i++) {
        out += draw.pick(DIGITS);
      }
      if ((plan.noRepeat && repeats(out)) || (plan.noSequence && hasSequence(out))) {
        return null;
      }
      return out;
    }
    case 'template': {
      let out = '';
      for (const slot of plan.slots) {
        out += slot.kind === 'literal' ? slot.char : draw.pick(slot.set);
      }
      if (plan.noRepeat && repeats(out)) {
        return null;
      }
      return out;
    }
  }
}

/** Some character twice in a row. */
export function repeats(s: string): boolean {
  for (let i = 1; i < s.length; i++) {
    if (s.charCodeAt(i) === s.charCodeAt(i - 1)) {
      return true;
    }
  }
  return false;
}

/** Three digits in a row going up by one, or down by one. */
export function hasSequence(s: string): boolean {
  for (let i = 2; i < s.length; i++) {
    const a = s.charCodeAt(i - 2);
    const b = s.charCodeAt(i - 1);
    const c = s.charCodeAt(i);
    if ((b === a + 1 && c === b + 1) || (a === b + 1 && b === c + 1)) {
      return true;
    }
  }
  return false;
}

// -----------------------------------------------------------------------------------------
// Counting the candidates the rules keep
// -----------------------------------------------------------------------------------------

/**
 * Share of the candidates of the characters mode that pass the minimums and, when asked,
 * have no character twice in a row. Exact up to rounding: a walk over the positions whose
 * state is the count of each family, capped at its minimum, and the family of the last
 * character.
 */
export function charactersAcceptance(
  length: number,
  sizes: Quad,
  minimums: Quad,
  noRepeat: boolean,
  startLetter: boolean,
): number {
  const dims: Quad = [minimums[0] + 1, minimums[1] + 1, minimums[2] + 1, minimums[3] + 1];
  const lasts = noRepeat ? 4 : 1;
  const states = dims[0] * dims[1] * dims[2] * dims[3] * lasts;
  const index = (c: Quad, last: number): number =>
    (((c[0] * dims[1] + c[1]) * dims[2] + c[2]) * dims[3] + c[3]) * lasts + last;
  const total = sizes[0] + sizes[1] + sizes[2] + sizes[3];
  const firstTotal = startLetter ? sizes[0] + sizes[1] : total;
  if (total === 0 || firstTotal === 0) {
    return 0;
  }

  let now = new Float64Array(states);
  for (let f = 0; f < 4; f++) {
    const size = sizes[f] ?? 0;
    if (size === 0 || (startLetter && f > 1)) {
      continue;
    }
    const counts: [number, number, number, number] = [0, 0, 0, 0];
    counts[f] = Math.min(minimums[f] ?? 0, 1);
    const at = index(counts, noRepeat ? f : 0);
    now[at] = (now[at] ?? 0) + size / firstTotal;
  }
  let next = new Float64Array(states);
  for (let pos = 1; pos < length; pos++) {
    next.fill(0);
    for (let state = 0; state < states; state++) {
      const p = now[state] ?? 0;
      if (p === 0) {
        continue;
      }
      const last = state % lasts;
      let rest = Math.floor(state / lasts);
      const counts: [number, number, number, number] = [0, 0, 0, 0];
      for (let f = 3; f >= 0; f--) {
        const dim = dims[f] ?? 1;
        counts[f] = rest % dim;
        rest = Math.floor(rest / dim);
      }
      for (let f = 0; f < 4; f++) {
        const size = sizes[f] ?? 0;
        // After a character of family `f`, one character of `f` is forbidden.
        const choices = noRepeat && f === last ? Math.max(size - 1, 0) : size;
        if (choices === 0) {
          continue;
        }
        const to: [number, number, number, number] = [counts[0], counts[1], counts[2], counts[3]];
        to[f] = Math.min((to[f] ?? 0) + 1, minimums[f] ?? 0);
        const at = index(to, noRepeat ? f : 0);
        next[at] = (next[at] ?? 0) + (p * choices) / total;
      }
    }
    const swap = now;
    now = next;
    next = swap;
  }
  let sum = 0;
  for (let last = 0; last < lasts; last++) {
    sum += now[index(minimums, last)] ?? 0;
  }
  return sum;
}

/**
 * Number of PINs of `length` digits that pass the rules, exactly: a walk whose state is the
 * last digit and whether the last step went up by one, down by one, or neither. At most
 * 10^12, exact in a double.
 */
export function pinCount(length: number, noRepeat: boolean, noSequence: boolean): number {
  // now[digit * 3 + step]: step 0 neither, 1 up, 2 down.
  let now = new Array<number>(30).fill(0);
  for (let d = 0; d < 10; d++) {
    now[d * 3] = 1;
  }
  for (let pos = 1; pos < length; pos++) {
    const next = new Array<number>(30).fill(0);
    for (let last = 0; last < 10; last++) {
      for (let step = 0; step < 3; step++) {
        const n = now[last * 3 + step] ?? 0;
        for (let d = 0; d < 10; d++) {
          const to = d === last + 1 ? 1 : d + 1 === last ? 2 : 0;
          if ((noRepeat && d === last) || (noSequence && to !== 0 && to === step)) {
            continue;
          }
          next[d * 3 + to] = (next[d * 3 + to] ?? 0) + n;
        }
      }
    }
    now = next;
  }
  return now.reduce((a, b) => a + b, 0);
}

/**
 * Share of the candidates of a template with no character twice in a row: a walk whose
 * state is the last character.
 */
export function templateAcceptance(slots: readonly Slot[]): number {
  // now[c]: probability that the candidate is still accepted and ends with `c`.
  let now = new Float64Array(128);
  let total = 1;
  slots.forEach((slot, i) => {
    const next = new Float64Array(128);
    const set = slot.kind === 'literal' ? slot.char : slot.set;
    for (let k = 0; k < set.length; k++) {
      const c = set.charCodeAt(k);
      const before = i === 0 ? total : total - (now[c] ?? 0);
      next[c] = before / set.length;
    }
    now = next;
    total = 0;
    for (let c = 0; c < 128; c++) {
      total += now[c] ?? 0;
    }
  });
  return total;
}
