// @ts-check
// The versions of a secret, the current one first: their list on the left, the version chosen
// on the right, with what it changed. A value is read from the core only when it is revealed.

import { api } from "./api.js";
import { announce, asApiError, byId, confirmCopy, confirmDialog, h, icon, iconButton, mask, setIconButton } from "./dom.js";
import { formatDate, t } from "./i18n.js";
import { Sections } from "./sections.js";
import { inline } from "./vault.js";

/** @typedef {import("./api.js").Version} Version */
/** @typedef {import("./api.js").Entry} Entry */
/** @typedef {import("./api.js").FieldName} FieldName */

/** Fields a version may name as changed (catalog keys `field.<name>`, lower case). */
const FIELD_LABELS = ["title", "username", "password", "notes", "favorite", "totp", "ssh_private_key", "ssh_public_key", "ssh_passphrase", "passkey", "profile", "other"];

/** Secret fields of a version that may be revealed or copied, with the catalog keys of their labels. */
const VERSION_SECRETS = /** @type {[FieldName, string][]} */ ([
  ["password", "common.password"],
  ["notes", "common.notes"],
  ["ssh_passphrase", "record.passphrase"],
]);

/**
 * @typedef {object} HistoryHooks
 * @property {(e: import("./api.js").ApiError) => void} onError
 * @property {() => number} revealSeconds  How long a revealed value stays visible.
 * @property {() => void} onOpen  The versions were read: the page can be shown.
 * @property {(ref: import("./api.js").SecretRef) => Promise<Entry | undefined>} onRestored  Reads
 *   the vault again; the secret as it is now.
 */

export class HistoryView {
  /** @param {HistoryHooks} hooks */
  constructor(hooks) {
    this.hooks = hooks;
    /** @type {Entry | null} */
    this.entry = null;
    /** @type {Version[]} */
    this.versions = [];
    /** @type {Set<() => void>} Clears revealed values and their timers. */
    this.hiders = new Set();
    /** Counts the openings: an answer that comes back after another one, or a wipe, is dropped. */
    this.turn = 0;
    this.sections = new Sections(byId("vue-historique"), { onShow: () => this.render() });
  }

  /** The name of the page. */
  title() {
    return this.entry ? t("history.title", { title: this.entry.title }) : "";
  }

  /** Reads the versions of a secret and shows them. @param {Entry} entry */
  async open(entry) {
    const turn = ++this.turn;
    /** @type {Version[]} */
    let versions;
    try {
      versions = await api.history({ locker: entry.locker, id: entry.id });
    } catch (e) {
      if (turn === this.turn) this.hooks.onError(asApiError(e));
      return;
    }
    if (turn !== this.turn) return;
    this.hideAll();
    this.entry = entry;
    this.versions = versions;
    byId("historique-titre").textContent = this.title();
    // Numbered like `hirzla history`: 1 is the current version.
    byId("historique-liste").replaceChildren(
      ...versions.map((v, i) =>
        h("button", {
          id: `version-${i + 1}`,
          class: "rubrique rubrique-version",
          type: "button",
          role: "tab",
          "data-rubrique": String(i + 1),
          "aria-controls": "historique-version",
        }, [
          h("span", { class: "rubrique-nom", text: name(i) }),
          h("span", { class: "rubrique-date", text: moment(v) }),
        ]),
      ),
    );
    this.sections.current = "";
    this.hooks.onOpen();
  }

  /** Forgets everything shown: the page is left, or the vault locks. */
  wipe() {
    this.turn += 1;
    this.hideAll();
    this.entry = null;
    this.versions = [];
    this.sections.current = "";
    byId("historique-titre").textContent = "";
    byId("historique-liste").replaceChildren();
    byId("historique-version").replaceChildren();
  }

  hideAll() {
    for (const hide of [...this.hiders]) hide();
    this.hiders.clear();
  }

  /** Draws the version chosen. */
  render() {
    this.hideAll();
    const at = Number(this.sections.current) - 1;
    const v = this.versions[at];
    const entry = this.entry;
    if (!v || !entry) return;
    const older = /** @type {Version | undefined} */ (this.versions[at + 1]);
    const state = v.state === "trash" ? t("history.inTrash") : v.state === "purged" ? t("history.purged") : "";
    // i18n-keys: field.
    const changed = v.changed.length ? v.changed.map((f) => (FIELD_LABELS.includes(f) ? t(`field.${f === "other" ? "another" : f}`) : f)).join(", ") : t("history.state");
    /** @type {HTMLElement[]} */
    const fields = [this.plain(t("form.title"), "title", v.title, older?.title, v, older)];
    if (v.username || older?.username) fields.push(this.plain(t("common.username"), "username", v.username, older?.username, v, older));
    for (const [field, labelKey] of VERSION_SECRETS) {
      if (v.fields.includes(field)) fields.push(this.secret(v, older, field, t(labelKey)));
    }
    /** @type {HTMLElement | null} */
    let restore = null;
    if (at > 0 && v.state !== "purged") {
      const b = h("button", { class: "bouton bouton-principal", type: "button" }, [icon("historique"), t("history.restoreThis")]);
      b.addEventListener("click", () => void this.restore(v, at + 1));
      restore = h("div", { class: "ligne-actions" }, [b]);
    }
    byId("historique-version").replaceChildren(
      ...[
        h("h2", { class: "titre-carte", text: name(at) }),
        h("p", { class: "texte-secondaire", text: [moment(v), state, t("history.changed", { fields: changed })].filter(Boolean).join(" · ") }),
        h("div", { class: "version-champs" }, fields),
        restore,
        h("p", { class: "aide", text: t("history.text") }),
      ].filter((n) => n !== null),
    );
  }

  /**
   * A field in clear: its value, and the one before when this version changed it.
   * @param {string} label @param {string} field
   * @param {string | null} value @param {string | null | undefined} before
   * @param {Version} v @param {Version | undefined} older
   */
  plain(label, field, value, before, v, older) {
    const changed = !!older && v.changed.includes(field);
    return h("div", { class: changed ? "version-champ change" : "version-champ" }, [
      h("div", { class: "version-texte" }, [
        h("span", { class: "version-libelle", text: changed ? t("history.fieldChanged", { label }) : label }),
        h("span", { text: value || t("history.empty") }),
        changed ? h("span", { class: "version-libelle", text: t("history.before", { value: before || t("history.empty") }) }) : null,
      ]),
    ]);
  }

  /**
   * A sealed field, to reveal or to copy.
   * @param {Version} v @param {Version | undefined} older @param {FieldName} field @param {string} label
   */
  secret(v, older, field, label) {
    const changed = !!older && v.changed.includes(field);
    const value = h("span", { class: "valeur-secrete valeur-masquee", text: mask() });
    const reveal = iconButton("oeil", t("record.revealField", { label: inline(label) }));
    const copy = iconButton("copier", t("record.copyField", { label: inline(label) }));
    reveal.addEventListener("click", () => void this.reveal(v, field, label, value, reveal));
    copy.addEventListener("click", () => void this.copy(v, field, label, copy));
    return h("div", { class: changed ? "version-champ change" : "version-champ" }, [
      h("div", { class: "version-texte" }, [
        h("span", { class: "version-libelle", text: changed ? t("history.fieldChanged", { label }) : label }),
        value,
      ]),
      reveal,
      copy,
    ]);
  }

  /**
   * Shows a value for a while; pressed again, seals it.
   * @param {Version} v @param {FieldName} field @param {string} label
   * @param {HTMLElement} out @param {HTMLButtonElement} button
   */
  async reveal(v, field, label, out, button) {
    const shown = !out.classList.contains("valeur-masquee");
    this.hideAll();
    const entry = this.entry;
    if (shown || !entry) return;
    let text;
    try {
      text = await api.revealVersion({ locker: entry.locker, id: entry.id }, v.version, field);
    } catch (e) {
      this.refused(e, label);
      return;
    }
    // Another version, or the lock, came first: the value goes nowhere.
    if (!out.isConnected || this.entry !== entry) return;
    out.textContent = text;
    text = "";
    out.classList.remove("valeur-masquee");
    setIconButton(button, "oeil-barre", t("record.hideField", { label: inline(label) }));
    const hide = () => {
      clearTimeout(timer);
      out.textContent = mask();
      out.classList.add("valeur-masquee");
      setIconButton(button, "oeil", t("record.revealField", { label: inline(label) }));
      this.hiders.delete(hide);
    };
    const timer = window.setTimeout(hide, this.hooks.revealSeconds() * 1000);
    this.hiders.add(hide);
  }

  /** @param {Version} v @param {FieldName} field @param {string} label @param {HTMLButtonElement} button */
  async copy(v, field, label, button) {
    if (!this.entry) return;
    try {
      const s = await api.copyVersion({ locker: this.entry.locker, id: this.entry.id }, v.version, field);
      confirmCopy(button);
      announce(t("record.copied", { label, s }));
    } catch (e) {
      this.refused(e, label);
    }
  }

  /** @param {unknown} e @param {string} label */
  refused(e, label) {
    const err = asApiError(e);
    if (err.code === "not_found") announce(t("history.noValue", { label }));
    else this.hooks.onError(err);
  }

  /** @param {Version} v @param {number} number */
  async restore(v, number) {
    const entry = this.entry;
    if (!entry) return;
    const ok = await confirmDialog(t("history.restoreTitle", { n: number }), t("history.restoreText"), t("history.restore"));
    if (!ok || this.entry !== entry) return;
    const ref = { locker: entry.locker, id: entry.id };
    try {
      await api.restoreVersion(ref, v.version);
    } catch (e) {
      this.hooks.onError(asApiError(e));
      return;
    }
    announce(t("history.restored", { n: number }));
    const now = await this.hooks.onRestored(ref);
    if (this.entry === entry) await this.open(now ?? entry);
  }
}

/** « Version 2 », 1 being the current one. @param {number} at */
function name(at) {
  return at === 0 ? t("history.versionCurrent", { n: 1 }) : t("history.version", { n: at + 1 });
}

/** @param {Version} v */
function moment(v) {
  return v.wall_ms > 0 ? formatDate(v.wall_ms) : t("history.unknownDate");
}
