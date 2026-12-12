// @ts-check
// Generator, settings (display, vault, master password, unlock methods, recovery kit) and import.

import { api } from "./api.js";
import { announce, byId, h, icon, showError } from "./dom.js";
import { LOCALES, NATIVE_NAMES, locale, parseLocale, systemLocale, t, tp } from "./i18n.js";
import { applyTheme, savePrefs } from "./prefs.js";
import { confirmDialog } from "./vault.js";

/** @typedef {import("./prefs.js").Prefs} Prefs */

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

/** Seconds the first confirmation of an erasure is held back (ADR 0091). */
const ERASE_DELAY_S = 5;

/** Unlock methods that have a name in the catalog (`method.name.<kind>`, ADR 0075). */
const METHOD_NAMES = ["password", "hello", "touchid", "fido2", "recovery", "tpm", "bound"];

/**
 * Name of an unlock method.
 * @param {string} kind
 * @returns {string}
 */
function methodName(kind) {
  // i18n-keys: method.name.
  return t(METHOD_NAMES.includes(kind) ? `method.name.${kind}` : "method.name.unknown");
}

/**
 * Several names in one phrase, as the language writes a list (« A et B »).
 * @param {string[]} names
 */
function listOf(names) {
  return new Intl.ListFormat(locale(), { type: "conjunction" }).format(names);
}

/** Icon of each method in the list of the settings. */
/** @type {Record<string, string>} */
const METHOD_ICONS = {
  password: "secret",
  hello: "empreinte",
  touchid: "empreinte",
  fido2: "cle",
  recovery: "fichier",
  tpm: "serveur",
  bound: "cle",
};

/** Methods whose gesture the catalog describes (`method.gesture.<kind>`): what the system asks for. */
const METHOD_GESTURES = ["hello", "touchid", "fido2"];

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
        const err = /** @type {import("./api.js").ApiError} */ (e);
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
      const err = /** @type {import("./api.js").ApiError} */ (e);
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
    try {
      const s = await api.copyGeneratedAt(index);
      announce(t("generator.copied", { s }));
    } catch (e) {
      const err = /** @type {import("./api.js").ApiError} */ (e);
      if (!this.onError(err)) showError(this.error, err.message);
    }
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

/** States of a hardening measure that have a name in the catalog (`hardening.<state>`). */
const HARDENING = ["applied", "partial", "unsupported", "failed", "not_attempted"];

/**
 * What the process says of a hardening measure.
 * @param {string | undefined} state
 */
function hardening(state) {
  // i18n-keys: hardening.
  return state && HARDENING.includes(state) ? t(`hardening.${state}`) : "?";
}

export class SettingsView {
  /**
   * @param {Prefs} prefs
   * @param {(e: import("./api.js").ApiError) => boolean} onError
   * @param {() => void} onImported
   * @param {() => void} onErased  The erasure dialog closed: the active vault may be erased or locked.
   * @param {() => void} onLanguage  Another language was chosen and stored: the window is drawn again.
   */
  constructor(prefs, onError, onImported, onErased, onLanguage) {
    this.prefs = prefs;
    this.onError = onError;
    this.onImported = onImported;
    this.onErased = onErased;
    this.onLanguage = onLanguage;
    // « Système », then each language by its own name, marked with its language for screen readers.
    const language = /** @type {HTMLSelectElement} */ (byId("reglage-langue"));
    language.append(...LOCALES.map((l) => h("option", { value: l, lang: l, text: NATIVE_NAMES[l] })));
    language.addEventListener("change", () => void this.saveLanguage());
    /** The language stored in the preferences, as the select shows it ("" for the system's). */
    this.language = "";
    /** @type {number | undefined} */
    this.eraseCountdown = undefined;
    byId("suppression-ouvrir").addEventListener("click", () => void this.openErase());
    byId("suppression-confirmer").addEventListener("click", () => this.askEraseProof());
    byId("form-suppression").addEventListener("submit", (e) => {
      e.preventDefault();
      void this.erase(null);
    });
    byId("dialogue-suppression").addEventListener("close", () => {
      this.wipeErase();
      // The vault the confirmation may have locked is shown as such.
      this.onErased();
    });
    for (const r of document.querySelectorAll('input[name="theme"]')) {
      const radio = /** @type {HTMLInputElement} */ (r);
      radio.checked = radio.value === prefs.theme;
      radio.addEventListener("change", () => {
        if (!radio.checked) return;
        prefs.theme = /** @type {Prefs["theme"]} */ (radio.value);
        applyTheme(prefs.theme);
        savePrefs(prefs);
      });
    }
    const reveal = /** @type {HTMLSelectElement} */ (byId("reglage-revelation"));
    reveal.value = String(prefs.reveal_s);
    reveal.addEventListener("change", () => {
      prefs.reveal_s = Number(reveal.value);
      savePrefs(prefs);
    });
    byId("import-csv").addEventListener("click", () => void this.importCsv());
    byId("import-kdbx").addEventListener("click", () => this.openKdbx());
    byId("kdbx-choisir").addEventListener("click", () => void this.chooseKdbx());
    byId("kdbx-cle-choisir").addEventListener("click", () => void this.chooseKdbxKey());
    byId("kdbx-cle-retirer").addEventListener("click", () => void this.clearKdbxKey());
    byId("form-kdbx").addEventListener("submit", (e) => {
      e.preventDefault();
      void this.importKdbx();
    });
    byId("dialogue-kdbx").addEventListener("close", () => {
      /** @type {HTMLInputElement} */ (byId("kdbx-mdp")).value = "";
    });
    for (const r of document.querySelectorAll('input[name="export-mode"]')) {
      r.addEventListener("change", () => {
        byId("export-choisi").hidden = !this.exportChosen();
      });
    }
    byId("form-export").addEventListener("submit", (e) => {
      e.preventDefault();
      void this.exportLocker();
    });
    byId("export-copier").addEventListener("click", () => void this.copyExportPassword());
    byId("import-export").addEventListener("click", () => this.openImportExport());
    byId("import-export-choisir").addEventListener("click", () => void this.chooseExportFile());
    byId("form-import-export").addEventListener("submit", (e) => {
      e.preventDefault();
      void this.importLocker();
    });
    byId("dialogue-import-export").addEventListener("close", () => {
      /** @type {HTMLInputElement} */ (byId("import-export-mdp")).value = "";
    });
    byId("reglage-zone").addEventListener("change", () => void this.saveTray());
    byId("reglage-saisie-tout").addEventListener("click", () => void this.forgetTrusted(null));
    byId("form-reglages-coffre").addEventListener("submit", (e) => {
      e.preventDefault();
      void this.saveVaultSettings();
    });
    byId("form-mdp").addEventListener("submit", (e) => {
      e.preventDefault();
      void this.changePassword();
    });
    byId("form-recouvrement").addEventListener("submit", (e) => {
      e.preventDefault();
      void this.createKit();
    });
    byId("recouvrement-retirer").addEventListener("click", () => void this.removeKit());
    /** @type {import("./api.js").RecoveryKit | null} */
    this.kit = null;
    byId("form-methode").addEventListener("submit", (e) => {
      e.preventDefault();
      void this.addMethod();
    });
    byId("dialogue-methode").addEventListener("close", () => this.wipeMethodDialog());
    /** @type {import("./api.js").MethodKind | null} */
    this.adding = null;
    // Windows Hello and Touch ID: off until the user accepts their risk (ADR 0075 § 4).
    this.classicalAllowed = false;
    /** @type {import("./api.js").UnlockMethods | null} */
    this.lastMethods = null;
    byId("reglage-classiques").addEventListener("change", () => void this.toggleClassical());
    byId("classiques-compris").addEventListener("change", () => {
      /** @type {HTMLButtonElement} */ (byId("classiques-autoriser")).disabled =
        !(/** @type {HTMLInputElement} */ (byId("classiques-compris")).checked);
    });
    byId("form-classiques").addEventListener("submit", (e) => {
      e.preventDefault();
      void this.allowClassical();
    });
    byId("dialogue-classiques").addEventListener("close", () => {
      /** @type {HTMLInputElement} */ (byId("classiques-compris")).checked = false;
      /** @type {HTMLButtonElement} */ (byId("classiques-autoriser")).disabled = true;
      /** @type {HTMLInputElement} */ (byId("reglage-classiques")).checked = this.classicalAllowed;
    });
  }

  /** Reads the unlock methods of the vault. */
  async loadMethods() {
    showError(byId("methodes-erreur"), null);
    try {
      const [methods, allowed] = await Promise.all([api.unlockMethods(), api.classicalUnlock()]);
      this.classicalAllowed = allowed;
      this.renderMethods(methods);
    } catch (e) {
      const err = /** @type {import("./api.js").ApiError} */ (e);
      if (!this.onError(err)) showError(byId("methodes-erreur"), err.message);
    }
  }

  /** @param {import("./api.js").UnlockMethods} m */
  renderMethods(m) {
    this.lastMethods = m;
    const last = m.methods[m.methods.length - 1];
    const classical = (/** @type {string} */ k) => k === "hello" || k === "touchid";
    const hardware = (/** @type {string} */ k) => k === "hello" || k === "touchid" || k === "fido2";
    // Each method says plainly whether it opens the vault on this workstation.
    byId("methodes-liste").replaceChildren(
      ...m.methods.map((method) => {
        const ready = hardware(method.kind) && method.usable;
        const state = method.kind === "password"
          ? h("span", { class: "methode-etat", text: t("method.alwaysValid") })
          : !hardware(method.kind)
            ? h("span", { class: "methode-etat", text: t("method.active") })
            : ready
              ? h("span", { class: "methode-etat methode-prete" }, [
                  icon("coche"),
                  method.needs_pin ? t("method.readyPin") : t("method.ready"),
                ])
              : h("span", { class: "methode-etat methode-indisponible" }, [
                  h("span", { class: "forme forme-triangle", "aria-hidden": "true" }),
                  t("method.unavailable"),
                ]);
        const row = h("li", { class: `methode${ready ? " prete" : ""}` }, [
          h("span", { class: "vignette", "aria-hidden": "true" }, [icon(METHOD_ICONS[method.kind] ?? "secret")]),
          h("span", { class: "methode-texte" }, [h("strong", { text: methodName(method.kind) }), state]),
        ]);
        if (hardware(method.kind) && method === last) {
          const remove = h("button", { class: "bouton bouton-secondaire bouton-petit bouton-danger", type: "button", text: t("common.remove") });
          remove.addEventListener("click", () => void this.removeMethod(method));
          row.append(remove);
        }
        return row;
      }),
    );
    const quick = m.methods.filter((x) => hardware(x.kind) && x.usable).map((x) => methodName(x.kind));
    byId("methodes-resume").textContent = quick.length
      ? tp("method.summary", quick.length, { methods: listOf(quick) })
      : t("method.onlyPassword");
    byId("methodes-resume").classList.toggle("actif", quick.length > 0);
    // The toggle shows where Windows Hello or Touch ID can be added, or once turned on.
    byId("methodes-classiques").hidden = !this.classicalAllowed && !m.enrollable.some(classical);
    /** @type {HTMLInputElement} */ (byId("reglage-classiques")).checked = this.classicalAllowed;
    // Windows Hello and Touch ID are one per workstation: once added, no « Ajouter » for them.
    const offered = m.enrollable.filter(
      (k) => (this.classicalAllowed || !classical(k)) && !(classical(k) && m.methods.some((x) => x.kind === k)),
    );
    byId("methodes-ajouter").replaceChildren(
      ...offered.map((kind) => {
        const b = h("button", { class: "bouton bouton-secondaire", type: "button", text: t("method.addMore", { method: methodName(kind) }) });
        b.addEventListener("click", () => this.openMethodDialog(kind));
        return b;
      }),
    );
    byId("methodes-aucune").hidden = m.enrollable.length > 0;
  }

  /** Turning on asks for the warning first; turning off needs nothing. */
  async toggleClassical() {
    const toggle = /** @type {HTMLInputElement} */ (byId("reglage-classiques"));
    if (toggle.checked) {
      toggle.checked = false;
      showError(byId("classiques-erreur"), null);
      /** @type {HTMLDialogElement} */ (byId("dialogue-classiques")).showModal();
      byId("classiques-compris").focus();
      return;
    }
    await this.saveClassical(false, byId("methodes-erreur"));
  }

  async allowClassical() {
    if (!(/** @type {HTMLInputElement} */ (byId("classiques-compris")).checked)) return;
    if (await this.saveClassical(true, byId("classiques-erreur"))) {
      /** @type {HTMLDialogElement} */ (byId("dialogue-classiques")).close();
      announce(t("classical.allowed"), 6000);
    }
  }

  /**
   * @param {boolean} allowed
   * @param {HTMLElement} error
   * @returns {Promise<boolean>}
   */
  async saveClassical(allowed, error) {
    try {
      this.classicalAllowed = await api.setClassicalUnlock(allowed);
      if (this.lastMethods) this.renderMethods(this.lastMethods);
      return true;
    } catch (e) {
      const err = /** @type {import("./api.js").ApiError} */ (e);
      if (!this.onError(err)) showError(error, err.message);
      /** @type {HTMLInputElement} */ (byId("reglage-classiques")).checked = this.classicalAllowed;
      return false;
    }
  }

  /** @param {import("./api.js").MethodKind} kind */
  openMethodDialog(kind) {
    this.adding = kind;
    this.wipeMethodDialog();
    byId("methode-titre").textContent = t("method.addTitle", { method: methodName(kind) });
    // i18n-keys: method.gesture.
    byId("methode-texte").textContent = METHOD_GESTURES.includes(kind) ? t(`method.gesture.${kind}`) : "";
    showError(byId("methode-erreur"), null);
    /** @type {HTMLDialogElement} */ (byId("dialogue-methode")).showModal();
    byId("methode-mdp").focus();
  }

  wipeMethodDialog() {
    /** @type {HTMLInputElement} */ (byId("methode-mdp")).value = "";
    /** @type {HTMLInputElement} */ (byId("methode-pin")).value = "";
    byId("methode-pin-champ").hidden = true;
  }

  async addMethod() {
    const kind = this.adding;
    if (!kind) return;
    const pw = /** @type {HTMLInputElement} */ (byId("methode-mdp"));
    const pin = /** @type {HTMLInputElement} */ (byId("methode-pin"));
    const error = byId("methode-erreur");
    const button = /** @type {HTMLButtonElement} */ (byId("methode-ajouter"));
    if (!pw.value) {
      showError(error, t("password.enterMaster"));
      pw.focus();
      return;
    }
    button.disabled = true;
    button.textContent = t("method.followSystem");
    showError(error, null);
    try {
      await api.enrollMethod(kind, pw.value, pin.value || null);
      /** @type {HTMLDialogElement} */ (byId("dialogue-methode")).close();
      announce(t("method.added", { method: methodName(kind) }), 6000);
      await this.loadMethods();
    } catch (e) {
      const err = /** @type {import("./api.js").ApiError} */ (e);
      if (err.code === "pin_required") {
        byId("methode-pin-champ").hidden = false;
        showError(error, err.message);
        pin.value = "";
        pin.focus();
      } else if (!this.onError(err)) {
        showError(error, err.message);
      }
    } finally {
      button.disabled = false;
      button.textContent = t("common.add");
    }
  }

  /** Erasing the active vault (ADR 0091): the warning, a button held back 5 seconds. */
  async openErase() {
    this.wipeErase();
    const dialog = /** @type {HTMLDialogElement} */ (byId("dialogue-suppression"));
    /** @type {import("./api.js").UnlockMethod[]} */
    let methods = [];
    try {
      const [vaults, server, m] = await Promise.all([
        api.listVaults(),
        api.serverStatus().catch(() => null),
        api.unlockMethods().catch(() => null),
      ]);
      const alias = vaults.find((v) => v.active)?.alias;
      byId("suppression-titre").textContent = alias ? t("erase.titleAlias", { alias }) : t("common.deleteVault");
      byId("suppression-serveur").hidden = !server?.joined;
      const hardware = (/** @type {string} */ k) => k === "hello" || k === "touchid" || k === "fido2";
      methods = (m?.methods ?? []).filter((x) => hardware(x.kind) && x.usable);
    } catch (e) {
      const err = /** @type {import("./api.js").ApiError} */ (e);
      if (!this.onError(err)) announce(err.message, 6000);
      return;
    }
    byId("suppression-methodes").replaceChildren(
      ...methods.map((method) => {
        const b = h("button", {
          class: "bouton bouton-secondaire bouton-danger",
          type: "button",
          text: t("erase.withMethod", { method: methodName(method.kind) }),
        });
        b.addEventListener("click", () => void this.erase(method));
        return b;
      }),
    );
    byId("suppression-champ-pin").hidden = !methods.some((x) => x.needs_pin);
    const confirm = /** @type {HTMLButtonElement} */ (byId("suppression-confirmer"));
    let left = ERASE_DELAY_S;
    confirm.disabled = true;
    confirm.textContent = t("erase.countdown", { n: left });
    this.eraseCountdown = window.setInterval(() => {
      left -= 1;
      if (left > 0) {
        confirm.textContent = t("erase.countdown", { n: left });
        return;
      }
      clearInterval(this.eraseCountdown);
      confirm.textContent = t("common.delete");
      confirm.disabled = false;
    }, 1000);
    dialog.showModal();
  }

  /** The second confirmation: the master password or a hardware method. */
  askEraseProof() {
    byId("suppression-confirmer").hidden = true;
    byId("suppression-preuve").hidden = false;
    byId("suppression-valider").hidden = false;
    byId("suppression-mdp").focus();
  }

  /** @param {import("./api.js").UnlockMethod | null} method */
  async erase(method) {
    const password = /** @type {HTMLInputElement} */ (byId("suppression-mdp"));
    const pin = /** @type {HTMLInputElement} */ (byId("suppression-pin"));
    const error = byId("suppression-erreur");
    if (!method && !password.value) {
      showError(error, t("erase.enterPassword"));
      password.focus();
      return;
    }
    showError(error, null);
    const buttons = byId("dialogue-suppression").querySelectorAll("button");
    buttons.forEach((b) => (/** @type {HTMLButtonElement} */ (b).disabled = true));
    try {
      await api.eraseVault(
        method ? null : password.value,
        method ? method.rank : null,
        method?.needs_pin ? pin.value : null,
      );
      /** @type {HTMLDialogElement} */ (byId("dialogue-suppression")).close();
      // Closing the dialog shows the default vault, or the creation screen.
      announce(t("erase.done"));
    } catch (e) {
      const err = /** @type {import("./api.js").ApiError} */ (e);
      // The vault was locked by the second confirmation: the refusal is said here, the
      // dialog stays to try again.
      showError(error, t("erase.failed", { error: err.message }));
    } finally {
      password.value = "";
      pin.value = "";
      buttons.forEach((b) => (/** @type {HTMLButtonElement} */ (b).disabled = false));
    }
  }

  wipeErase() {
    clearInterval(this.eraseCountdown);
    /** @type {HTMLInputElement} */ (byId("suppression-mdp")).value = "";
    /** @type {HTMLInputElement} */ (byId("suppression-pin")).value = "";
    byId("suppression-confirmer").hidden = false;
    byId("suppression-preuve").hidden = true;
    byId("suppression-valider").hidden = true;
    showError(byId("suppression-erreur"), null);
  }

  /** @param {import("./api.js").UnlockMethod} method */
  async removeMethod(method) {
    const ok = await confirmDialog(
      t("method.removeTitle", { method: methodName(method.kind) }),
      t("method.removeText"),
      t("common.remove"),
    );
    if (!ok) return;
    try {
      await api.removeMethod(method.rank);
      announce(t("method.removed", { method: methodName(method.kind) }));
      await this.loadMethods();
    } catch (e) {
      const err = /** @type {import("./api.js").ApiError} */ (e);
      if (!this.onError(err)) showError(byId("methodes-erreur"), err.message);
    }
  }

  /** @param {import("./api.js").LocalPreferences} p */
  renderTray(p) {
    this.language = parseLocale(p.language) ?? "";
    /** @type {HTMLSelectElement} */ (byId("reglage-langue")).value = this.language;
    const box = /** @type {HTMLInputElement} */ (byId("reglage-zone"));
    box.checked = p.keep_in_tray && p.tray_available;
    box.disabled = !p.tray_available;
    byId("reglage-zone-aide").hidden = !p.tray_available;
    byId("reglage-zone-absente").hidden = p.tray_available;
  }

  /**
   * The applications into which a value is typed without the warning (ADR 0072).
   * @param {string[]} paths
   */
  renderTrusted(paths) {
    byId("reglage-saisie-vide").hidden = paths.length > 0;
    byId("reglage-saisie-tout").hidden = paths.length === 0;
    byId("reglage-saisie-liste").replaceChildren(
      ...paths.map((path) => {
        const remove = h("button", { class: "bouton bouton-secondaire bouton-petit", type: "button", text: t("settings.warnAgain") });
        remove.addEventListener("click", () => void this.forgetTrusted(path));
        return h("li", { class: "ligne-application" }, [h("span", { class: "mono", text: path }), remove]);
      }),
    );
  }

  /** @param {string | null} path */
  async forgetTrusted(path) {
    const error = byId("reglages-poste-erreur");
    showError(error, null);
    try {
      this.renderTrusted(await api.autoTypeForget(path));
      announce(t("settings.warnAgainDone"));
    } catch (e) {
      showError(error, /** @type {import("./api.js").ApiError} */ (e).message);
    }
  }

  /**
   * The language applies to this workstation (ADR 0096): stored by the application, which also
   * sets the language of its own messages, then the window is drawn again in it.
   */
  async saveLanguage() {
    const select = /** @type {HTMLSelectElement} */ (byId("reglage-langue"));
    const error = byId("reglages-affichage-erreur");
    showError(error, null);
    const chosen = parseLocale(select.value);
    try {
      await api.setLanguage(chosen, chosen ?? systemLocale());
    } catch (e) {
      select.value = this.language;
      showError(error, /** @type {import("./api.js").ApiError} */ (e).message);
      return;
    }
    this.onLanguage();
  }

  /** The notification area preference applies at once: it belongs to this workstation. */
  async saveTray() {
    const error = byId("reglages-poste-erreur");
    const box = /** @type {HTMLInputElement} */ (byId("reglage-zone"));
    showError(error, null);
    try {
      this.renderTray(await api.setPreferences(box.checked));
      announce(box.checked ? t("settings.trayOn") : t("settings.trayOff"));
    } catch (e) {
      box.checked = !box.checked;
      showError(error, /** @type {import("./api.js").ApiError} */ (e).message);
    }
  }

  /** Reads the vault's settings and recovery kit: when the settings view opens. */
  async load() {
    showError(byId("reglages-coffre-erreur"), null);
    showError(byId("recouvrement-erreur"), null);
    showError(byId("reglages-poste-erreur"), null);
    try {
      this.renderTray(await api.getPreferences());
      this.renderTrusted(await api.autoTypeTrusted());
      const s = await api.getSettings();
      this.choose("reglage-auto", s.auto_lock_s);
      this.choose("reglage-pp", s.clipboard_clear_s);
      /** @type {HTMLInputElement} */ (byId("reglage-veille")).checked = s.lock_on_sleep;
      /** @type {HTMLInputElement} */ (byId("reglage-session")).checked = s.lock_on_session_lock;
      this.renderKit(await api.recoveryStatus());
      await this.loadMethods();
      this.renderLockers((await api.list("", false)).lockers);
    } catch (e) {
      const err = /** @type {import("./api.js").ApiError} */ (e);
      if (!this.onError(err)) showError(byId("reglages-coffre-erreur"), err.message);
    }
  }

  /**
   * The lockers of the vault, for the export.
   * @param {import("./api.js").Locker[]} lockers
   */
  renderLockers(lockers) {
    const select = /** @type {HTMLSelectElement} */ (byId("export-casier"));
    const kept = select.value;
    select.replaceChildren(...lockers.map((l) => h("option", { value: l.id, text: l.name })));
    if (lockers.some((l) => l.id === kept)) select.value = kept;
    /** @type {HTMLButtonElement} */ (byId("export-lancer")).disabled = lockers.length === 0;
  }

  /** @returns {boolean} The user chooses the password of the export. */
  exportChosen() {
    const r = /** @type {HTMLInputElement | null} */ (document.querySelector('input[name="export-mode"]:checked'));
    return r?.value === "choisi";
  }

  /** Hides the result of the last export, and its passphrase. */
  clearExportResult() {
    byId("export-phrase").textContent = "";
    byId("export-phrase-bloc").hidden = true;
    byId("export-compte").textContent = "";
    byId("export-resultat").hidden = true;
  }

  async exportLocker() {
    const select = /** @type {HTMLSelectElement} */ (byId("export-casier"));
    const pw = /** @type {HTMLInputElement} */ (byId("export-mdp"));
    const confirmation = /** @type {HTMLInputElement} */ (byId("export-confirmation"));
    const button = /** @type {HTMLButtonElement} */ (byId("export-lancer"));
    const error = byId("export-erreur");
    showError(error, null);
    this.clearExportResult();
    if (!select.value) return;
    /** @type {string | null} */
    let password = null;
    if (this.exportChosen()) {
      if (pw.value !== confirmation.value) {
        showError(error, t("password.exportMismatch"));
        return;
      }
      password = pw.value;
    }
    const name = select.selectedOptions[0]?.textContent ?? "";
    button.disabled = true;
    button.textContent = t("settings.encrypting");
    try {
      const r = await api.exportLocker(select.value, name, password);
      pw.value = "";
      confirmation.value = "";
      /** @type {string[]} */
      const parts = [
        t("export.written", { file: r.file }),
        t("export.contents", { secrets: tp("count.secrets", r.secrets), attachments: tp("count.attachments", r.attachments) }),
      ];
      if (r.trashed) parts.push(tp("export.trashed", r.trashed));
      if (r.links_dropped) parts.push(tp("export.linksDropped", r.links_dropped));
      byId("export-compte").textContent = parts.join(" ");
      if (r.password) {
        byId("export-phrase").textContent = r.password;
        byId("export-phrase-bloc").hidden = false;
      }
      byId("export-resultat").hidden = false;
      announce(t("export.done"));
    } catch (e) {
      const err = /** @type {import("./api.js").ApiError} */ (e);
      if (err.code === "cancelled") return;
      if (!this.onError(err)) showError(error, err.message);
    } finally {
      button.disabled = false;
      button.textContent = t("settings.exportRun");
    }
  }

  async copyExportPassword() {
    try {
      const s = await api.copyExportPassword();
      announce(t("export.passphraseCopied", { s }));
    } catch (e) {
      const err = /** @type {import("./api.js").ApiError} */ (e);
      if (!this.onError(err)) showError(byId("export-erreur"), err.message);
    }
  }

  openImportExport() {
    showError(byId("import-export-erreur"), null);
    byId("import-export-fichier").textContent = "";
    /** @type {HTMLInputElement} */ (byId("import-export-nom")).value = "";
    /** @type {HTMLButtonElement} */ (byId("import-export-importer")).disabled = true;
    /** @type {HTMLDialogElement} */ (byId("dialogue-import-export")).showModal();
    byId("import-export-choisir").focus();
  }

  async chooseExportFile() {
    showError(byId("import-export-erreur"), null);
    try {
      byId("import-export-fichier").textContent = await api.chooseExportFile();
      /** @type {HTMLButtonElement} */ (byId("import-export-importer")).disabled = false;
      byId("import-export-mdp").focus();
    } catch (e) {
      const err = /** @type {import("./api.js").ApiError} */ (e);
      if (err.code === "cancelled") return;
      if (!this.onError(err)) showError(byId("import-export-erreur"), err.message);
    }
  }

  async importLocker() {
    const pw = /** @type {HTMLInputElement} */ (byId("import-export-mdp"));
    const name = /** @type {HTMLInputElement} */ (byId("import-export-nom"));
    const button = /** @type {HTMLButtonElement} */ (byId("import-export-importer"));
    const error = byId("import-export-erreur");
    showError(error, null);
    button.disabled = true;
    button.textContent = t("import.running");
    try {
      const r = await api.importLocker(pw.value, name.value.trim() || null);
      pw.value = "";
      /** @type {HTMLDialogElement} */ (byId("dialogue-import-export")).close();
      /** @type {string[]} */
      const lines = [t("import.lockerCreated", { secrets: tp("count.secrets", r.secrets), attachments: tp("count.attachments", r.attachments) })];
      if (r.folders) lines.push(tp("import.foldersRecreated", r.folders));
      if (r.refused) lines.push(tp("import.itemsRefused", r.refused));
      const box = byId("import-resultat");
      box.replaceChildren(...lines.map((t) => h("p", { text: t })));
      box.hidden = false;
      this.onImported();
      this.renderLockers((await api.list("", false)).lockers);
    } catch (e) {
      const err = /** @type {import("./api.js").ApiError} */ (e);
      pw.value = "";
      if (!this.onError(err)) {
        showError(error, err.message);
        pw.focus();
      }
    } finally {
      button.disabled = !byId("import-export-fichier").textContent;
      button.textContent = t("common.import");
    }
  }

  /** Forgets what the settings view holds: called when the vault locks. */
  wipe() {
    for (const id of [
      "mdp-actuel",
      "mdp-nouveau",
      "mdp-confirmation",
      "kdbx-mdp",
      "export-mdp",
      "export-confirmation",
      "import-export-mdp",
      "import-export-nom",
    ]) {
      /** @type {HTMLInputElement} */ (byId(id)).value = "";
    }
    this.clearExportResult();
    byId("import-export-fichier").textContent = "";
    /** @type {HTMLButtonElement} */ (byId("import-export-importer")).disabled = true;
    byId("recouvrement-resultat").hidden = true;
    this.wipeMethodDialog();
    byId("kdbx-fichier").textContent = "";
    /** @type {HTMLButtonElement} */ (byId("kdbx-importer")).disabled = true;
  }

  /**
   * Selects a delay in a list of durations. A value set elsewhere (CLI, older version) that
   * the list does not offer is added as is, so saving the form never changes it silently.
   * @param {string} id
   * @param {number} seconds
   */
  choose(id, seconds) {
    const select = /** @type {HTMLSelectElement} */ (byId(id));
    const value = String(seconds);
    if (![...select.options].some((o) => o.value === value)) {
      const option = document.createElement("option");
      option.value = value;
      option.textContent = seconds === 0 ? t("settings.coreDefault") : t("settings.seconds", { n: seconds });
      select.append(option);
    }
    select.value = value;
  }

  /** @param {string} id */
  number(id) {
    return Number(/** @type {HTMLInputElement} */ (byId(id)).value);
  }

  async saveVaultSettings() {
    const error = byId("reglages-coffre-erreur");
    showError(error, null);
    const settings = {
      auto_lock_s: this.number("reglage-auto"),
      clipboard_clear_s: this.number("reglage-pp"),
      lock_on_sleep: /** @type {HTMLInputElement} */ (byId("reglage-veille")).checked,
      lock_on_session_lock: /** @type {HTMLInputElement} */ (byId("reglage-session")).checked,
    };
    try {
      await api.setSettings(settings);
      announce(t("settings.saved"));
    } catch (e) {
      const err = /** @type {import("./api.js").ApiError} */ (e);
      if (!this.onError(err)) showError(error, err.message);
    }
  }

  async changePassword() {
    const current = /** @type {HTMLInputElement} */ (byId("mdp-actuel"));
    const next = /** @type {HTMLInputElement} */ (byId("mdp-nouveau"));
    const confirm = /** @type {HTMLInputElement} */ (byId("mdp-confirmation"));
    const error = byId("mdp-erreur");
    const button = /** @type {HTMLButtonElement} */ (byId("form-mdp").querySelector("button[type=submit]"));
    showError(error, null);
    if (!current.value) {
      showError(error, t("password.enterCurrent"));
      current.focus();
      return;
    }
    if ([...next.value].length < 12) {
      showError(error, t("password.tooShort"));
      next.focus();
      return;
    }
    if (next.value !== confirm.value) {
      showError(error, t("password.mismatch"));
      confirm.focus();
      return;
    }
    button.disabled = true;
    button.textContent = t("settings.changing");
    try {
      await api.changePassword(current.value, next.value, confirm.value);
      announce(t("settings.passwordChanged"));
    } catch (e) {
      const err = /** @type {import("./api.js").ApiError} */ (e);
      if (!this.onError(err)) showError(error, err.message);
    } finally {
      current.value = "";
      next.value = "";
      confirm.value = "";
      button.disabled = false;
      button.textContent = t("settings.changePassword");
    }
  }

  /** @param {import("./api.js").RecoveryKit | null} kit */
  renderKit(kit) {
    this.kit = kit;
    byId("recouvrement-etat").textContent = kit
      ? t("kit.inPlace", { kit: kit.kit, threshold: kit.threshold, count: kit.count })
      : t("kit.none");
    byId("recouvrement-retirer").hidden = !kit;
    byId("recouvrement-creer").textContent = kit ? t("kit.replaceMore") : t("settings.kitCreate");
  }

  async createKit() {
    const error = byId("recouvrement-erreur");
    const box = byId("recouvrement-resultat");
    showError(error, null);
    box.hidden = true;
    const count = this.number("recouvrement-parts");
    const threshold = this.number("recouvrement-seuil");
    if (!Number.isInteger(count) || !Number.isInteger(threshold) || threshold < 2 || threshold > count || count > 16) {
      showError(error, t("kit.badNumbers"));
      return;
    }
    if (this.kit) {
      const ok = await confirmDialog(
        t("kit.replaceTitle"),
        t("kit.oldShares", { kit: this.kit.kit }),
        t("kit.replace"),
      );
      if (!ok) return;
    }
    try {
      const made = await api.createRecoveryKit(threshold, count);
      box.replaceChildren(
        h("p", { text: t("kit.created", { kit: made.kit, threshold: made.threshold, count: made.count }) }),
        h("p", { text: t("kit.writtenTo", { folder: made.folder }) }),
        h("ul", { class: "liste-puces mono" }, made.files.map((f) => h("li", { text: f }))),
        h("p", {
          text: t("kit.handOut"),
        }),
      );
      box.hidden = false;
      this.renderKit({ kit: made.kit, threshold: made.threshold, count: made.count });
    } catch (e) {
      const err = /** @type {import("./api.js").ApiError} */ (e);
      if (err.code === "cancelled") return;
      if (!this.onError(err)) showError(error, err.message);
      // A kit may have been made before a share failed to be written.
      try {
        this.renderKit(await api.recoveryStatus());
      } catch {
        // Already reported.
      }
    }
  }

  async removeKit() {
    if (!this.kit) return;
    const ok = await confirmDialog(
      t("kit.removeTitle"),
      t("kit.oldShares", { kit: this.kit.kit }),
      t("settings.kitRemove"),
    );
    if (!ok) return;
    try {
      await api.removeRecoveryKit();
      byId("recouvrement-resultat").hidden = true;
      this.renderKit(null);
      announce(t("kit.removed"));
    } catch (e) {
      const err = /** @type {import("./api.js").ApiError} */ (e);
      if (!this.onError(err)) showError(byId("recouvrement-erreur"), err.message);
    }
  }

  openKdbx() {
    showError(byId("kdbx-erreur"), null);
    byId("kdbx-fichier").textContent = "";
    this.showKdbxKey("");
    /** @type {HTMLButtonElement} */ (byId("kdbx-importer")).disabled = true;
    /** @type {HTMLDialogElement} */ (byId("dialogue-kdbx")).showModal();
    byId("kdbx-choisir").focus();
  }

  async chooseKdbx() {
    showError(byId("kdbx-erreur"), null);
    try {
      const name = await api.chooseKdbxFile();
      byId("kdbx-fichier").textContent = name;
      // The core forgets the key file of another database.
      this.showKdbxKey("");
      /** @type {HTMLButtonElement} */ (byId("kdbx-importer")).disabled = false;
      byId("kdbx-mdp").focus();
    } catch (e) {
      const err = /** @type {import("./api.js").ApiError} */ (e);
      if (err.code === "cancelled") return;
      if (!this.onError(err)) showError(byId("kdbx-erreur"), err.message);
    }
  }

  /** @param {string} name */
  showKdbxKey(name) {
    byId("kdbx-cle").textContent = name;
    byId("kdbx-cle-retirer").hidden = !name;
  }

  async chooseKdbxKey() {
    showError(byId("kdbx-erreur"), null);
    try {
      this.showKdbxKey(await api.chooseKdbxKeyFile());
      byId("kdbx-mdp").focus();
    } catch (e) {
      const err = /** @type {import("./api.js").ApiError} */ (e);
      if (err.code === "cancelled") return;
      if (!this.onError(err)) showError(byId("kdbx-erreur"), err.message);
    }
  }

  async clearKdbxKey() {
    try {
      await api.clearKdbxKeyFile();
      this.showKdbxKey("");
    } catch (e) {
      const err = /** @type {import("./api.js").ApiError} */ (e);
      if (!this.onError(err)) showError(byId("kdbx-erreur"), err.message);
    }
  }

  async importKdbx() {
    const pw = /** @type {HTMLInputElement} */ (byId("kdbx-mdp"));
    const button = /** @type {HTMLButtonElement} */ (byId("kdbx-importer"));
    const error = byId("kdbx-erreur");
    showError(error, null);
    button.disabled = true;
    button.textContent = t("import.running");
    try {
      const r = await api.importKdbx(pw.value);
      pw.value = "";
      /** @type {HTMLDialogElement} */ (byId("dialogue-kdbx")).close();
      /** @type {string[]} */
      const lines = [r.imported === 0 ? t("import.none") : tp("import.imported", r.imported)];
      /** @type {[number, string][]} */
      const notes = [
        [r.empty, "import.kdbxEmpty"],
        [r.recycled, "import.kdbxRecycled"],
        [r.refused, "import.kdbxRefused"],
        [r.attachments, "import.kdbxAttachments"],
        [r.history, "import.kdbxHistory"],
        [r.custom_skipped, "import.kdbxCustom"],
        [r.totp, "import.kdbxTotp"],
      ];
      // i18n-keys: import.kdbx
      for (const [n, key] of notes) if (n) lines.push(tp(key, n));
      const box = byId("import-resultat");
      box.replaceChildren(...lines.map((t) => h("p", { text: t })));
      box.hidden = false;
      this.onImported();
    } catch (e) {
      const err = /** @type {import("./api.js").ApiError} */ (e);
      pw.value = "";
      if (!this.onError(err)) {
        showError(error, err.message);
        pw.focus();
      }
    } finally {
      button.disabled = !byId("kdbx-fichier").textContent;
      button.textContent = t("common.import");
    }
  }

  /** @param {import("./api.js").Status} s */
  render(s) {
    byId("reglage-version").textContent = s.core_version;
    byId("reglage-version-app").textContent = s.app_version;
    /** @type {[string, keyof import("./api.js").Hardening][]} */
    const rows = [
      [t("hardening.memoryLocked"), "memory_locked"],
      [t("hardening.dumpsDisabled"), "dumps_disabled"],
      [t("hardening.tracingBlocked"), "tracing_blocked"],
    ];
    byId("reglage-durcissement").replaceChildren(
      ...rows.map(([label, key]) =>
        h("tr", {}, [
          h("th", { scope: "row", text: label }),
          h("td", { text: hardening(s.core_hardening[key]) }),
          h("td", { text: s.app_hardening ? hardening(s.app_hardening[key]) : t("hardening.notYet") }),
        ]),
      ),
    );
  }

  async importCsv() {
    const box = byId("import-resultat");
    box.hidden = true;
    const button = /** @type {HTMLButtonElement} */ (byId("import-csv"));
    button.disabled = true;
    try {
      const r = await api.importCsv();
      /** @type {string[]} */
      const lines = [r.imported === 0 ? t("import.none") : tp("import.imported", r.imported)];
      if (r.empty) lines.push(tp("import.csvEmpty", r.empty));
      if (r.refused_lines.length) {
        const shown = r.refused_lines.slice(0, 20).join(", ");
        const more = r.refused_lines.length > 20 ? "…" : "";
        lines.push(t("import.csvRefused", { lines: `${shown}${more}` }));
      }
      if (r.totp_skipped) lines.push(tp("import.csvTotp", r.totp_skipped));
      lines.push(t("import.csvDelete"));
      box.replaceChildren(...lines.map((t) => h("p", { text: t })));
      box.hidden = false;
      this.onImported();
    } catch (e) {
      const err = /** @type {import("./api.js").ApiError} */ (e);
      if (err.code === "cancelled") return;
      if (!this.onError(err)) {
        box.replaceChildren(h("p", { text: err.message }));
        box.hidden = false;
      }
    } finally {
      button.disabled = false;
    }
  }
}
