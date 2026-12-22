// @ts-check
// The password generator (ADR 0068): profiles, settings by mode, strength gauge.

import { api } from "./api.js";
import { announce, asApiError, busy, byId, h, icon, showError } from "./dom.js";
import { t } from "./i18n.js";

/** @typedef {import("./api.js").GeneratorSpec} GeneratorSpec */
/** @typedef {GeneratorSpec["mode"]} GeneratorMode */

/** Catalog keys of the names of the built-in profiles, by identifier of the core. */
/** @type {Record<string, string>} */
const PROFILE_KEYS = {
  defaut: "profile.default",
  "longue-duree": "profile.longTerm",
  "site-capricieux": "profile.picky",
  wifi: "profile.wifi",
  "compte-de-service": "profile.service",
};

/**
 * Name of a built-in profile; a profile the interface does not know keeps its identifier.
 * @param {string} id
 * @returns {string}
 */
export function profileName(id) {
  // i18n-keys: profile.
  const key = PROFILE_KEYS[id];
  return key ? t(key) : id;
}

/** Entropy aimed at when no profile is selected, and upper end of the gauge, in bits. */
const DEFAULT_TARGET = 128;
const GAUGE_MAX = 256;

const FAMILIES = /** @type {const} */ (["minuscules", "majuscules", "chiffres", "symboles"]);

/** @param {number} millibits */
function bits(millibits) {
  return Math.floor(millibits / 1000);
}

export class GeneratorView {
  /**
   * @param {(e: import("./api.js").ApiError) => boolean} onError  True when handled globally.
   * @param {(value: string) => void} onCreate  Opens a new secret with this password.
   */
  constructor(onError, onCreate) {
    this.onError = onError;
    this.output = byId("generateur-resultat");
    this.copyButton = /** @type {HTMLButtonElement} */ (byId("generateur-copier"));
    this.createButton = /** @type {HTMLButtonElement} */ (byId("generateur-creer"));
    this.batch = byId("generateur-lot-liste");
    this.error = byId("generateur-erreur");
    /** @type {GeneratorMode} */
    this.mode = "characters";
    /** @type {import("./api.js").GeneratorProfile[] | null} */
    this.profiles = null;
    /** @type {string | null} */
    this.profile = null;
    this.target = DEFAULT_TARGET;
    /** Last single value: shown already, kept to prefill a new secret. */
    this.value = "";

    const form = byId("form-generateur");
    form.addEventListener("submit", (e) => {
      e.preventDefault();
      void this.generate(1);
    });
    // Any setting changed by hand leaves the profile and draws again.
    form.addEventListener("change", (e) => {
      if (!(e.target instanceof HTMLInputElement || e.target instanceof HTMLSelectElement)) return;
      this.syncLength(e.target);
      this.selectProfile(null);
      void this.generate(1);
    });
    form.addEventListener("input", (e) => {
      if (e.target instanceof HTMLInputElement) this.syncLength(e.target);
    });
    for (const b of byId("generateur-modes").querySelectorAll("button")) {
      b.addEventListener("click", () => {
        this.setMode(/** @type {GeneratorMode} */ (b.dataset.mode));
        this.selectProfile(null);
        void this.generate(1);
      });
    }
    this.copyButton.addEventListener("click", () => void this.copy(0));
    this.createButton.addEventListener("click", () => {
      if (this.value) onCreate(this.value);
    });
    byId("generateur-lot").addEventListener("click", () => void this.generate(10));
  }

  /** Keeps the length slider and its number field together. @param {HTMLElement} source */
  syncLength(source) {
    const range = this.input("generateur-longueur");
    const number = this.input("generateur-longueur-nombre");
    if (source === range) number.value = range.value;
    if (source === number) range.value = number.value;
  }

  /** @param {string} id */
  input(id) {
    return /** @type {HTMLInputElement} */ (byId(id));
  }

  /** @param {string} id */
  checked(id) {
    return this.input(id).checked;
  }

  /** @param {string} id */
  number(id) {
    return Number(this.input(id).value);
  }

  /** @param {GeneratorMode} mode */
  setMode(mode) {
    this.mode = mode;
    for (const b of byId("generateur-modes").querySelectorAll("button")) {
      b.setAttribute("aria-pressed", String(b.dataset.mode === mode));
    }
    for (const panel of document.querySelectorAll("[data-mode-panneau]")) {
      /** @type {HTMLElement} */ (panel).hidden = panel.getAttribute("data-mode-panneau") !== mode;
    }
  }

  /** @param {string | null} id */
  selectProfile(id) {
    this.profile = id;
    this.target = this.profiles?.find((p) => p.id === id)?.target_bits ?? DEFAULT_TARGET;
    for (const b of byId("generateur-profils").querySelectorAll("button")) {
      b.setAttribute("aria-pressed", String(b.dataset.profil === id));
    }
  }

  /** The settings of the form, as the application expects them. @returns {GeneratorSpec} */
  spec() {
    switch (this.mode) {
      case "passphrase":
        return {
          mode: "passphrase",
          words: this.number("generateur-mots"),
          separator: /** @type {HTMLSelectElement} */ (byId("generateur-separateur")).value,
          capitalize: this.checked("generateur-mots-majuscule"),
          digits: this.number("generateur-mots-chiffres"),
        };
      case "pronounceable":
        return {
          mode: "pronounceable",
          syllables: this.number("generateur-syllabes"),
          capitalize: this.checked("generateur-syllabes-majuscule"),
          digits: this.number("generateur-syllabes-chiffres"),
          no_ambiguous: this.checked("generateur-syllabes-sans-ambigus"),
        };
      case "pin":
        return {
          mode: "pin",
          length: this.number("generateur-pin"),
          no_repeat: this.checked("generateur-pin-sans-repetition"),
          no_sequence: this.checked("generateur-pin-sans-suite"),
        };
      case "template":
        return {
          mode: "template",
          template: this.input("generateur-modele").value,
          symbol_set: this.input("generateur-modele-jeu").value || null,
          excluded: this.input("generateur-modele-exclus").value,
          no_ambiguous: this.checked("generateur-modele-sans-ambigus"),
          same_keys: this.checked("generateur-modele-memes-touches"),
          no_repeat: this.checked("generateur-modele-sans-repetition"),
        };
      default: {
        const on = FAMILIES.map((f) => this.checked(`generateur-${f}`));
        return {
          mode: "characters",
          length: this.number("generateur-longueur-nombre"),
          lower: on[0],
          upper: on[1],
          digits: on[2],
          symbols: on[3],
          // A family left out asks for nothing, whatever its field still shows.
          minimums: /** @type {[number, number, number, number]} */ (
            FAMILIES.map((f, i) => (on[i] ? this.number(`generateur-${f}-min`) : 0))
          ),
          symbol_set: this.input("generateur-jeu").value || null,
          excluded: this.input("generateur-exclus").value,
          no_ambiguous: this.checked("generateur-sans-ambigus"),
          same_keys: this.checked("generateur-memes-touches"),
          no_repeat: this.checked("generateur-sans-repetition"),
          start_letter: this.checked("generateur-debut-lettre"),
        };
      }
    }
  }

  /** Copies a profile's settings into the form. @param {GeneratorSpec} spec */
  fill(spec) {
    this.setMode(spec.mode);
    if (spec.mode !== "characters") return;
    this.input("generateur-longueur").value = String(spec.length);
    this.input("generateur-longueur-nombre").value = String(spec.length);
    const on = [spec.lower, spec.upper, spec.digits, spec.symbols];
    FAMILIES.forEach((f, i) => {
      this.input(`generateur-${f}`).checked = on[i];
      this.input(`generateur-${f}-min`).value = String(spec.minimums[i]);
    });
    this.input("generateur-jeu").value = spec.symbol_set ?? "";
    this.input("generateur-exclus").value = spec.excluded;
    this.input("generateur-sans-ambigus").checked = spec.no_ambiguous;
    this.input("generateur-memes-touches").checked = spec.same_keys;
    this.input("generateur-sans-repetition").checked = spec.no_repeat;
    this.input("generateur-debut-lettre").checked = spec.start_letter;
  }

  /** Loads the profiles once, then draws: when the view opens. */
  async open() {
    if (!this.profiles) {
      try {
        this.profiles = await api.generatorProfiles();
      } catch (e) {
        const err = asApiError(e);
        if (!this.onError(err)) showError(this.error, err.message);
        return;
      }
      byId("generateur-profils").replaceChildren(
        ...this.profiles.map((p) => {
          const b = h("button", {
            class: "pastille",
            type: "button",
            "data-profil": p.id,
            "aria-pressed": "false",
            text: profileName(p.id),
          });
          b.addEventListener("click", () => {
            this.fill(p.spec);
            this.selectProfile(p.id);
            void this.generate(1);
          });
          return b;
        }),
      );
      const first = this.profiles[0];
      if (first) {
        this.fill(first.spec);
        this.selectProfile(first.id);
      }
    }
    await this.generate(1);
  }

  /** A value with its digits and symbols told apart by more than their shape. @param {string} value */
  colored(value) {
    return [...value].map((c) => {
      const cls = /[0-9]/.test(c) ? "car-chiffre" : /[\p{L}\s]/u.test(c) ? "" : "car-symbole";
      return cls ? h("span", { class: cls, text: c }) : document.createTextNode(c);
    });
  }

  /** @param {number} count  1, or a batch. */
  async generate(count) {
    showError(this.error, null);
    try {
      const r = await api.generateWith(this.spec(), count);
      this.value = r.values[0] ?? "";
      this.output.replaceChildren(...this.colored(this.value));
      this.copyButton.disabled = false;
      this.createButton.disabled = false;
      this.batch.hidden = count === 1;
      this.batch.replaceChildren(
        ...(count === 1
          ? []
          : r.values.map((v, i) => {
              const copy = h("button", { class: "bouton bouton-icone bouton-discret", type: "button", "aria-label": t("generator.copyValue", { n: i + 1 }) }, [
                icon("copier"),
              ]);
              copy.addEventListener("click", () => void this.copy(i));
              return h("li", {}, [h("span", { class: "valeur-secrete" }, this.colored(v)), copy]);
            })),
      );
      this.showStrength(r.strength);
    } catch (e) {
      const err = asApiError(e);
      this.wipe();
      if (!this.onError(err)) showError(this.error, err.message);
    }
  }

  /** @param {{ entropy_millibits: number, pool: number }} s */
  showStrength(s) {
    const n = bits(s.entropy_millibits);
    const gauge = /** @type {HTMLProgressElement} */ (byId("generateur-jauge"));
    gauge.value = Math.min(n, GAUGE_MAX);
    gauge.classList.toggle("jauge-faible", n < this.target);
    byId("generateur-cible").style.setProperty("left", `${(Math.min(this.target, GAUGE_MAX) / GAUGE_MAX) * 100}%`);
    byId("generateur-cible-texte").textContent = this.profile
      ? t("generator.profileTarget", { n: this.target })
      : t("generator.mark", { n: this.target });
    byId("generateur-bits").textContent = t("generator.bits", { n });
    byId("generateur-classique").textContent = t("generator.bits", { n });
    byId("generateur-quantique").textContent = t("generator.aboutBits", { n: Math.floor(n / 2) });
    const spec = this.spec();
    /** @type {string} */
    let draw;
    switch (spec.mode) {
      case "characters":
        draw = t("generator.drawCharacters", { pool: s.pool, n: spec.length });
        break;
      case "passphrase":
        draw = t("generator.drawWords", { pool: s.pool, n: spec.words });
        break;
      case "pronounceable":
        draw = t("generator.drawSyllables", { pool: s.pool, n: spec.syllables });
        break;
      case "pin":
        draw = t("generator.drawDigits", { pool: s.pool, n: spec.length });
        break;
      default:
        draw = t("generator.drawPattern");
    }
    byId("generateur-tirage").textContent = draw;
  }

  /** @param {number} index */
  async copy(index) {
    await busy({ onError: this.onError, errorBox: this.error }, async () => {
      const s = await api.copyGeneratedAt(index);
      announce(t("generator.copied", { s }));
    });
  }

  /** Forgets every generated value shown: called when the view closes or the vault locks. */
  wipe() {
    this.value = "";
    this.output.replaceChildren();
    this.batch.replaceChildren();
    this.batch.hidden = true;
    this.copyButton.disabled = true;
    this.createButton.disabled = true;
    for (const id of ["generateur-bits", "generateur-classique", "generateur-quantique", "generateur-tirage"]) {
      byId(id).textContent = "";
    }
    /** @type {HTMLProgressElement} */ (byId("generateur-jauge")).value = 0;
  }
}
