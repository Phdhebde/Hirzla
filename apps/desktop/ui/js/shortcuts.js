// @ts-check
// Keyboard shortcuts: how a combination is read, written and shown, and the ones the user
// chose. Kept in the web view's local storage, like the other display preferences: commands
// by their name, places and secrets by their identifiers. A title, a user name or an address
// is never written there.

import { t } from "./i18n.js";

const KEY = "hirzla.raccourcis";

/** Modifiers, in the order a combination is written. `Mod`: Command on macOS, Ctrl elsewhere. */
const MODIFIERS = ["Mod", "Ctrl", "Alt", "Shift"];

/** Combinations left to the system or to text editing. */
const RESERVED = [
  "Mod+A", "Mod+X", "Mod+V", "Mod+Z", "Mod+Shift+Z", "Mod+Y", "Mod+Q", "Mod+W", "Mod+R", "Mod+Shift+R", "Mod+P", "Mod+Tab", "Alt+Tab", "Alt+F4", "Alt+Space",
];
/** The same, on macOS only. */
const RESERVED_MAC = ["Mod+H", "Mod+M", "Mod+Alt+H", "Mod+Space", "Ctrl+Space"];

/** Keys that never make a combination by themselves. */
const MODIFIER_KEYS = ["Shift", "Control", "Alt", "Meta", "AltGraph", "OS", "CapsLock", "Dead"];

/** @returns {boolean} */
export function onMac() {
  return typeof navigator !== "undefined" && /Mac/.test(navigator.platform);
}

/** Letter of each physical key, learnt from what is typed outside password fields: with Alt,
 * macOS gives a symbol instead of the letter, and the physical key alone is wrong on an
 * AZERTY or QWERTZ keyboard.
 * @type {Map<string, string>} */
const layout = new Map();

/** @param {KeyboardEvent} e */
export function learnLayout(e) {
  if (e.altKey || e.ctrlKey || !/^Key[A-Z]$/.test(e.code) || !/^[a-z]$/i.test(e.key)) return;
  const el = /** @type {HTMLInputElement | null} */ (e.target instanceof Element ? e.target : null);
  if (el?.type === "password") return;
  layout.set(e.code, e.key.toUpperCase());
}

/** The letter a physical key (`KeyQ`) writes on this keyboard, as far as it was seen. @param {string} code */
export function letterOf(code) {
  return layout.get(code) ?? code.slice(3);
}

/**
 * Name of the key of an event, whatever the modifiers did to its character.
 * @param {{ key: string, code: string }} e
 * @returns {string}
 */
function keyName(e) {
  if (/^(Digit|Numpad)\d$/.test(e.code)) return e.code.slice(-1);
  if (/^[a-z]$/i.test(e.key)) return e.key.toUpperCase();
  if (/^Key[A-Z]$/.test(e.code)) return letterOf(e.code);
  if (e.key === " ") return "Space";
  return e.key;
}

/**
 * The combination of a key event (`Mod+Shift+K`), or null while only modifiers are held, or
 * when AltGr writes a character.
 * @param {KeyboardEvent} e
 * @param {boolean} [mac]
 * @returns {string | null}
 */
export function comboOf(e, mac = onMac()) {
  if (MODIFIER_KEYS.includes(e.key) && !(e.key === "Dead" && /^Key[A-Z]$/.test(e.code))) return null;
  if (!mac && e.getModifierState("AltGraph")) return null;
  const parts = heldModifiers(e, mac);
  return [...parts, keyName(e)].join("+");
}

/**
 * @param {KeyboardEvent} e
 * @param {boolean} [mac]
 * @returns {string[]}
 */
export function heldModifiers(e, mac = onMac()) {
  const parts = [];
  if (mac ? e.metaKey : e.ctrlKey) parts.push("Mod");
  if (mac && e.ctrlKey) parts.push("Ctrl");
  if (e.altKey) parts.push("Alt");
  if (e.shiftKey) parts.push("Shift");
  return parts;
}

/**
 * Why a combination cannot be a shortcut: `alone` (it would take a key used to type or to move),
 * `reserved` (the system or text editing uses it); null when it can.
 * @param {string} combo
 * @param {boolean} [mac]
 * @returns {"alone" | "reserved" | null}
 */
export function refusal(combo, mac = onMac()) {
  const parts = combo.split("+");
  const key = parts[parts.length - 1];
  const strong = parts.some((p) => p === "Mod" || p === "Ctrl" || p === "Alt");
  if (!strong && !/^F\d{1,2}$/.test(key)) return "alone";
  if (RESERVED.includes(combo) || (mac && RESERVED_MAC.includes(combo))) return "reserved";
  return null;
}

/** Symbols macOS writes on its keys; elsewhere the names come from the catalog. */
const MAC_MODIFIERS = /** @type {Record<string, string>} */ ({ Mod: "⌘", Ctrl: "⌃", Alt: "⌥", Shift: "⇧" });
const ARROWS = /** @type {Record<string, string>} */ ({ ArrowUp: "↑", ArrowDown: "↓", ArrowLeft: "←", ArrowRight: "→" });

/**
 * The keys of a combination, as written on the keyboard.
 * @param {string} combo
 * @param {boolean} [mac]
 * @returns {string[]}
 */
export function keyLabels(combo, mac = onMac()) {
  const parts = combo.split("+");
  // `Mod++`: the key itself is a plus sign.
  const key = combo.endsWith("+") ? "+" : (parts.pop() ?? "");
  const held = parts.filter((p) => MODIFIERS.includes(p));
  // macOS writes ⌃⌥⇧⌘, in this order.
  if (mac) held.sort((a, b) => ["Ctrl", "Alt", "Shift", "Mod"].indexOf(a) - ["Ctrl", "Alt", "Shift", "Mod"].indexOf(b));
  return [...held.map((m) => modifierLabel(m, mac)), keyLabel(key, mac)];
}

/** @param {string} m @param {boolean} [mac] */
export function modifierLabel(m, mac = onMac()) {
  if (mac) return MAC_MODIFIERS[m] ?? m;
  if (m === "Shift") return t("key.shift");
  return m === "Alt" ? "Alt" : t("key.ctrl");
}

/** @param {string} key @param {boolean} mac */
function keyLabel(key, mac) {
  if (ARROWS[key]) return ARROWS[key];
  if (key === "Enter") return t("key.enter");
  if (key === "Escape") return t("key.escape");
  if (key === "Space") return t("key.space");
  if (key === "Backspace") return mac ? "⌫" : t("key.backspace");
  if (key === "Delete") return t("key.delete");
  if (key === "Home") return t("key.home");
  if (key === "End") return t("key.end");
  return key;
}

/**
 * A combination in one string: « ⇧⌘K » or « Ctrl Maj K ».
 * @param {string} combo
 * @param {boolean} [mac]
 */
export function comboText(combo, mac = onMac()) {
  return combo ? keyLabels(combo, mac).join(mac ? "" : " ") : "";
}

/**
 * A place or a secret with its own shortcut. `folder` null: the locker itself; `secret` set:
 * that secret.
 * @typedef {{ vault: string, locker: string, folder: string | null, secret: string | null, combo: string }} Personal
 */

/**
 * The commands' shortcuts: the default ones, those the user changed, and the personal ones.
 */
export class Shortcuts {
  /**
   * @param {Record<string, string>} defaults  Default combination of each command, "" for none.
   * @param {Record<string, string[]>} [also]  Others that do the same, as long as the command keeps its default one.
   */
  constructor(defaults, also = {}) {
    this.defaults = defaults;
    this.also = also;
    /** @type {Record<string, string>} Chosen by the user; "" removes the default one. */
    this.chosen = {};
    /** @type {Personal[]} */
    this.personal = [];
    this.load();
  }

  load() {
    try {
      const raw = JSON.parse(localStorage.getItem(KEY) ?? "{}");
      for (const [id, combo] of Object.entries(raw.commands ?? {})) {
        if (id in this.defaults && typeof combo === "string") this.chosen[id] = combo;
      }
      for (const p of Array.isArray(raw.personal) ? raw.personal : []) {
        // The vault may be "": a single vault, not registered yet.
        if (typeof p.vault === "string" && [p.locker, p.combo].every((s) => typeof s === "string" && s)) {
          this.personal.push({
            vault: p.vault,
            locker: p.locker,
            folder: typeof p.folder === "string" ? p.folder : null,
            secret: typeof p.secret === "string" ? p.secret : null,
            combo: p.combo,
          });
        }
      }
    } catch {
      this.chosen = {};
      this.personal = [];
    }
    // A default combination that came after the user gave it to something else does not take it back.
    const taken = new Set([...Object.values(this.chosen), ...this.personal.map((p) => p.combo)]);
    for (const [id, combo] of Object.entries(this.defaults)) if (combo && !(id in this.chosen) && taken.has(combo)) this.chosen[id] = "";
  }

  save() {
    try {
      localStorage.setItem(KEY, JSON.stringify({ commands: this.chosen, personal: this.personal }));
    } catch {
      // Storage unavailable: the choice lasts for this session only.
    }
  }

  /** The combination of a command, "" for none. @param {string} id */
  of(id) {
    return this.chosen[id] ?? this.defaults[id] ?? "";
  }

  /** Whether the user changed the combination of a command. @param {string} id */
  changed(id) {
    return id in this.chosen && this.chosen[id] !== this.defaults[id];
  }

  /**
   * The commands a combination runs. Several may share one only when they never apply at the
   * same time; the first that applies runs.
   * @param {string} combo
   * @returns {string[]}
   */
  commandsFor(combo) {
    const own = this.ownersOf(combo);
    if (own.length || this.personal.some((p) => p.combo === combo)) return own;
    return Object.keys(this.also).filter((id) => !this.changed(id) && this.also[id].includes(combo));
  }

  /** The commands whose shown combination it is. @param {string} combo @returns {string[]} */
  ownersOf(combo) {
    return Object.keys(this.defaults).filter((id) => this.of(id) === combo);
  }

  /** @param {string} combo @param {string} vault @returns {Personal | undefined} */
  personalFor(combo, vault) {
    // The vault shown first: two vaults may use the same combination.
    return this.personal.find((p) => p.combo === combo && p.vault === vault) ?? this.personal.find((p) => p.combo === combo);
  }

  /** Takes a combination from everything that uses it. @param {string} combo */
  free(combo) {
    for (const id of this.ownersOf(combo)) this.chosen[id] = "";
    this.personal = this.personal.filter((p) => p.combo !== combo);
    this.save();
  }

  /** @param {string} id @param {string} combo  "" removes it. */
  set(id, combo) {
    if (combo === this.defaults[id]) delete this.chosen[id];
    else this.chosen[id] = combo;
    this.save();
  }

  /** Back to the default combination, taken from what had it meanwhile. @param {string} id */
  restore(id) {
    const combo = this.defaults[id];
    if (combo) this.free(combo);
    delete this.chosen[id];
    this.save();
  }

  /** Every command back to its default combination, except one a personal shortcut took: those stay. */
  restoreAll() {
    this.chosen = {};
    for (const p of this.personal) for (const id of this.ownersOf(p.combo)) this.chosen[id] = "";
    this.save();
  }

  /** @param {Omit<Personal, "combo">} target @returns {Personal | undefined} */
  findPersonal(target) {
    return this.personal.find(
      (p) => p.vault === target.vault && p.locker === target.locker && p.folder === target.folder && p.secret === target.secret,
    );
  }

  /** @param {Omit<Personal, "combo">} target @param {string} combo  "" removes it. */
  setPersonal(target, combo) {
    const known = this.findPersonal(target);
    this.personal = this.personal.filter((p) => p !== known);
    if (combo) this.personal.push({ vault: target.vault, locker: target.locker, folder: target.folder, secret: target.secret, combo });
    this.save();
  }

  /** Forgets the shortcuts of the vaults that are no longer registered. @param {string[]} vaults */
  keepVaults(vaults) {
    if (vaults.length === 0) return;
    const kept = this.personal.filter((p) => p.vault === "" || vaults.includes(p.vault));
    if (kept.length === this.personal.length) return;
    this.personal = kept;
    this.save();
  }
}
