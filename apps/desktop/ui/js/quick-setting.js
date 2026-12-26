// @ts-check
// The system shortcut of the quick search (ADR 0105): its line in the settings, and the window
// that offers it once. The combination is checked and registered by the application
// (quick.rs). « It works » is said only once the shortcut was really received: the system
// may accept a combination that another application takes first.

import { api } from "./api.js";
import { asApiError, byId, h, showError } from "./dom.js";
import { t } from "./i18n.js";
import { comboText, keyLabels, letterOf, onMac } from "./shortcuts.js";

/** @typedef {import("./api.js").LocalPreferences} LocalPreferences */

/** Letter written on the physical key of the combination, macOS only: known when it was chosen. */
const LETTER = "hirzla.recherche-rapide.touche";

/** @returns {{ code: string, letter: string } | null} */
function storedLetter() {
  try {
    const v = JSON.parse(localStorage.getItem(LETTER) ?? "null");
    return v && /^Key[A-Z]$/.test(v.code) && /^[A-Z]$/.test(v.letter) ? { code: v.code, letter: v.letter } : null;
  } catch {
    return null;
  }
}

/**
 * The combination of a key event, as `quick.rs` writes it; null while only modifiers are held.
 * macOS registers a physical key, Windows and X11 the letter it writes.
 * @param {KeyboardEvent} e
 * @param {boolean} [mac]
 * @returns {string | null}
 */
export function systemCombo(e, mac = onMac()) {
  if (["Shift", "Control", "Alt", "Meta", "AltGraph", "CapsLock"].includes(e.key)) return null;
  const letter = !mac && /^[a-z]$/i.test(e.key) ? `Key${e.key.toUpperCase()}` : e.code;
  return [e.ctrlKey ? "Ctrl" : "", e.altKey ? "Alt" : "", e.shiftKey ? "Shift" : "", e.metaKey ? "Meta" : "", letter].filter(Boolean).join("+");
}

/**
 * The same combination, as the shortcuts of the window are written and shown.
 * @param {string} combo
 * @param {boolean} [mac]
 */
export function shownCombo(combo, mac = onMac()) {
  const parts = combo.split("+");
  const code = parts.pop() ?? "";
  const stored = mac ? storedLetter() : null;
  const key = stored?.code === code ? stored.letter : mac && code.startsWith("Key") ? letterOf(code) : code.replace(/^(Key|Digit)/, "");
  const mods = parts.map((m) => (m === "Meta" || (m === "Ctrl" && !mac) ? "Mod" : m));
  // The order of shortcuts.js: Mod, Ctrl, Alt, Shift.
  return [...["Mod", "Ctrl", "Alt", "Shift"].filter((m) => mods.includes(m)), key].join("+");
}

/**
 * @typedef {object} QuickSettingHooks
 * @property {(target: import("./shortcuts-view.js").SystemTarget, label: string) => void} ask  Asks for a combination.
 */

export class QuickSetting {
  /** @param {QuickSettingHooks} hooks */
  constructor(hooks) {
    this.hooks = hooks;
    this.dialog = /** @type {HTMLDialogElement} */ (byId("dialogue-rapide"));
    this.box = /** @type {HTMLInputElement} */ (byId("reglage-rapide"));
    /** @type {LocalPreferences | null} */
    this.last = null;
    /** The shortcut was received since it was chosen or this page was loaded. */
    this.works = false;
    this.box.addEventListener("change", () => void this.toggle());
    byId("reglage-rapide-changer").addEventListener("click", () => this.change());
    byId("rapide-activer").addEventListener("click", () => void this.accept());
    // An answer, Escape included, and not a lock that closes everything.
    this.dialog.addEventListener("cancel", () => void this.offered());
    byId("rapide-refuser").addEventListener("click", () => void this.offered());
  }

  /** @param {LocalPreferences} p */
  render(p) {
    this.last = p;
    const q = p.quick_search;
    this.box.checked = q.combo !== null;
    this.box.disabled = !q.available;
    byId("reglage-rapide-aide").hidden = !q.available;
    byId("reglage-rapide-absente").hidden = q.available;
    byId("reglage-rapide-touche").hidden = q.combo === null || !q.available;
    // Without the icon, the application stops with its window: there is no moment for the small one.
    byId("reglage-rapide-zone").hidden = q.combo === null || !q.available || (p.keep_in_tray && p.tray_available);
    byId("reglage-rapide-combinaison").textContent = q.combo ? comboText(shownCombo(q.combo)) : "";
    this.renderState();
  }

  renderState() {
    const q = this.last?.quick_search;
    const state = byId("reglage-rapide-etat");
    const refused = !!q?.combo && !q.active;
    state.classList.toggle("avertissement", refused);
    state.replaceChildren(
      ...(refused ? [h("span", { class: "forme forme-triangle", "aria-hidden": "true" })] : []),
      refused ? t("quick.inactive") : this.works ? t("quick.works") : t("quick.tryIt"),
    );
    if (!this.dialog.open) return;
    byId("rapide-essai").textContent = !q?.combo ? t("quick.offerHelp") : this.works ? t("quick.works") : t("quick.tryIt");
  }

  /**
   * The shortcut was received, this window being shown. Returns whether it was for a check
   * under way here.
   */
  received() {
    const here = this.dialog.open || byId("reglage-rapide-touche").offsetParent !== null;
    this.works = true;
    this.renderState();
    return here;
  }

  /**
   * Stores a change; the settings show what the application kept.
   * @param {{ combo?: string, offered?: boolean }} change
   */
  async store(change) {
    const { keep_in_tray } = await api.getPreferences();
    if (change.combo !== undefined) this.works = false;
    this.render(await api.setPreferences(keep_in_tray, change));
  }

  async toggle() {
    const error = byId("reglages-poste-erreur");
    showError(error, null);
    const q = this.last?.quick_search;
    try {
      await this.store({ combo: this.box.checked ? (q?.default ?? "") : "", offered: true });
    } catch (e) {
      this.box.checked = q?.combo !== null;
      showError(error, asApiError(e).message);
    }
  }

  change() {
    const q = this.last?.quick_search;
    if (!q?.combo) return;
    this.hooks.ask(
      {
        current: shownCombo(q.combo),
        read: (e) => {
          const combo = systemCombo(e);
          if (!combo) return null;
          const code = combo.slice(combo.lastIndexOf("+") + 1);
          if (onMac() && /^Key[A-Z]$/.test(code)) this.letter = { code, letter: letterOf(code) };
          return { combo, shown: shownCombo(combo) };
        },
        store: async (combo) => {
          try {
            await this.store({ combo });
          } catch (e) {
            return asApiError(e).message;
          }
          try {
            if (this.letter && combo.endsWith(this.letter.code)) localStorage.setItem(LETTER, JSON.stringify(this.letter));
          } catch {
            // Without storage, the letter of an American keyboard is shown after a restart.
          }
          return null;
        },
      },
      t("quick.title"),
    );
  }

  /** @type {{ code: string, letter: string } | null} */
  letter = null;

  /** Offers the quick search, once: with the keys, and the way to try them. */
  async offer() {
    /** @type {LocalPreferences} */
    let p;
    try {
      p = await api.getPreferences();
    } catch {
      return;
    }
    const q = p.quick_search;
    if (!q.available || q.offered || q.combo !== null || !p.keep_in_tray || !p.tray_available) return;
    // The page of a window just closed, read again: nobody would see it.
    if (!document.hasFocus()) return;
    // Something else is being done already: next time.
    if (document.querySelector("dialog[open]") || /** @type {HTMLInputElement} */ (byId("recherche")).value) return;
    this.last = p;
    this.works = false;
    byId("rapide-touches").replaceChildren(...keyLabels(shownCombo(q.default)).map((k) => h("kbd", { class: "touche-grande", text: k })));
    byId("rapide-activer").hidden = false;
    byId("rapide-refuser").textContent = t("quick.no");
    showError(byId("rapide-offre-erreur"), null);
    this.dialog.showModal();
    // Not a button: what one was about to type in the search must not answer for one.
    byId("rapide-offre-titre").focus();
    this.renderState();
  }

  async accept() {
    const error = byId("rapide-offre-erreur");
    showError(error, null);
    try {
      await this.store({ combo: this.last?.quick_search.default ?? "", offered: true });
    } catch (e) {
      showError(error, asApiError(e).message);
      return;
    }
    byId("rapide-activer").hidden = true;
    byId("rapide-refuser").textContent = t("common.done");
    byId("rapide-refuser").focus();
  }

  /** Whatever was answered, it is not offered again. */
  async offered() {
    try {
      await this.store({ offered: true });
    } catch {
      // Not written: offered again at the next start.
    }
  }
}
