// Keyboard shortcuts: how a combination is read, refused, changed and kept.
import { beforeEach, test } from "node:test";
import assert from "node:assert/strict";

/** @type {Map<string, string>} */
const stored = new Map();
globalThis.localStorage = /** @type {any} */ ({
  getItem: (/** @type {string} */ k) => stored.get(k) ?? null,
  setItem: (/** @type {string} */ k, /** @type {string} */ v) => void stored.set(k, String(v)),
  removeItem: (/** @type {string} */ k) => void stored.delete(k),
});
const { comboOf, refusal, Shortcuts } = await import("../ui/js/shortcuts.js");

beforeEach(() => stored.clear());

/** @param {Partial<KeyboardEvent> & { key: string, altGraph?: boolean }} e */
const press = (e) =>
  /** @type {any} */ ({ code: "", ctrlKey: false, metaKey: false, altKey: false, shiftKey: false, getModifierState: (/** @type {string} */ m) => m === "AltGraph" && !!e.altGraph, ...e });

test("a combination is named the same way whatever the modifiers do to the character", () => {
  assert.equal(comboOf(press({ key: "k", code: "KeyK", ctrlKey: true }), false), "Mod+K");
  assert.equal(comboOf(press({ key: "K", code: "KeyK", metaKey: true, shiftKey: true }), true), "Mod+Shift+K");
  assert.equal(comboOf(press({ key: "k", code: "KeyK", ctrlKey: true }), true), "Ctrl+K");
  // macOS writes a symbol with Alt; a digit row gives other characters on AZERTY.
  assert.equal(comboOf(press({ key: "†", code: "KeyT", altKey: true }), true), "Alt+T");
  assert.equal(comboOf(press({ key: "&", code: "Digit1", altKey: true }), false), "Alt+1");
  assert.equal(comboOf(press({ key: "Shift", code: "ShiftLeft", shiftKey: true }), false), null);
  // AltGr writes a character: never a shortcut.
  assert.equal(comboOf(press({ key: "@", code: "Digit0", ctrlKey: true, altKey: true, altGraph: true }), false), null);
});

test("keys used to type, and those of the system, are refused", () => {
  assert.equal(refusal("K", false), "alone");
  assert.equal(refusal("Shift+K", false), "alone");
  assert.equal(refusal("F5", false), null);
  assert.equal(refusal("Alt+K", false), null);
  assert.equal(refusal("Mod+V", false), "reserved");
});

test("a changed shortcut frees its former keys and is kept", () => {
  const s = new Shortcuts({ search: "Mod+F", lock: "Mod+L" });
  s.set("search", "Mod+J");
  assert.equal(s.of("search"), "Mod+J");
  assert.ok(s.changed("search"));
  assert.deepEqual(s.commandsFor("Mod+F"), []);
  assert.deepEqual(new Shortcuts({ search: "Mod+F", lock: "Mod+L" }).commandsFor("Mod+J"), ["search"]);
  s.restore("search");
  assert.equal(s.of("search"), "Mod+F");
});

test("a combination given again is taken from what had it", () => {
  const s = new Shortcuts({ search: "Mod+F", lock: "Mod+L" });
  s.free("Mod+F");
  s.set("lock", "Mod+F");
  assert.deepEqual(s.commandsFor("Mod+F"), ["lock"]);
  const target = { vault: "a", locker: "l", folder: null, secret: "s" };
  s.free("Mod+F");
  s.setPersonal(target, "Mod+F");
  assert.deepEqual(s.commandsFor("Mod+F"), []);
  assert.equal(s.personalFor("Mod+F", "a")?.secret, "s");
  // Back to the default one: the personal shortcut gives it up.
  s.restore("search");
  assert.equal(s.of("search"), "Mod+F");
  assert.deepEqual(s.personal, []);
});

test("personal shortcuts hold identifiers only, and leave with their vault", () => {
  const s = new Shortcuts({});
  s.setPersonal({ vault: "a", locker: "l", folder: null, secret: "s" }, "Alt+1");
  s.setPersonal({ vault: "b", locker: "l", folder: "f", secret: null }, "Alt+2");
  for (const p of s.personal) assert.deepEqual(Object.keys(p).sort(), ["combo", "folder", "locker", "secret", "vault"]);
  s.keepVaults(["b"]);
  assert.deepEqual(s.personal.map((p) => p.vault), ["b"]);
});

test("a damaged storage gives the default shortcuts", () => {
  for (const bad of ["{", "[]", '{"commands":{"search":4},"personal":[{"combo":"Alt+1"}]}', "null"]) {
    for (const k of ["hirzla.raccourcis"]) stored.set(k, bad);
    const s = new Shortcuts({ search: "Mod+F" });
    assert.equal(s.of("search"), "Mod+F");
    assert.deepEqual(s.personal, []);
  }
});

test("the system shortcut is written as the application reads it", async () => {
  const { shownCombo, systemCombo } = await import("../ui/js/quick-setting.js");
  const key = (over) => ({ key: "", code: "", ctrlKey: false, altKey: false, shiftKey: false, metaKey: false, ...over });
  // macOS writes a no-break space with Option: the physical key says what it is.
  assert.equal(systemCombo(key({ key: "\u00a0", code: "Space", altKey: true, shiftKey: true }), true), "Alt+Shift+Space");
  // On an AZERTY keyboard, the key that writes A is where Q is on an American one.
  assert.equal(systemCombo(key({ key: "Æ", code: "KeyQ", altKey: true, shiftKey: true }), true), "Alt+Shift+KeyQ");
  assert.equal(systemCombo(key({ key: "A", code: "KeyQ", altKey: true, shiftKey: true }), false), "Alt+Shift+KeyA");
  assert.equal(systemCombo(key({ key: "&", code: "Digit1", ctrlKey: true, shiftKey: true }), false), "Ctrl+Shift+Digit1");
  assert.equal(systemCombo(key({ key: "Alt", code: "AltLeft", altKey: true }), true), null);
  assert.equal(shownCombo("Alt+Shift+Space", true), "Alt+Shift+Space");
  assert.equal(shownCombo("Ctrl+Shift+KeyK", false), "Mod+Shift+K");
  assert.equal(shownCombo("Ctrl+Shift+Meta+Digit4", true), "Mod+Ctrl+Shift+4");
});

test("a second combination works until the user changes the first, and never beats a choice", () => {
  const make = () => new Shortcuts({ newFolder: "Mod+Shift+N", lock: "Mod+L" }, { newFolder: ["Alt+D"] });
  let s = make();
  assert.deepEqual(s.commandsFor("Alt+D"), ["newFolder"]);
  // Given to something else, it leaves the first one alone.
  s.free("Alt+D");
  s.set("lock", "Alt+D");
  assert.deepEqual(s.commandsFor("Alt+D"), ["lock"]);
  assert.equal(s.of("newFolder"), "Mod+Shift+N");
  s.restoreAll();
  s.setPersonal({ vault: "a", locker: "l", folder: null, secret: null }, "Alt+D");
  assert.deepEqual(s.commandsFor("Alt+D"), []);
  stored.clear();
  s = make();
  s.set("newFolder", "Mod+J");
  assert.deepEqual(s.commandsFor("Alt+D"), []);
});

test("a new default combination does not take what the user chose already", () => {
  const target = { vault: "a", locker: "l", folder: null, secret: null };
  new Shortcuts({ newFolder: "Alt+D" }).setPersonal(target, "Mod+Shift+N");
  const s = new Shortcuts({ newFolder: "Mod+Shift+N" }, { newFolder: ["Alt+D"] });
  assert.deepEqual(s.commandsFor("Mod+Shift+N"), []);
  assert.equal(s.personalFor("Mod+Shift+N", "a")?.locker, "l");
});
