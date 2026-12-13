// @ts-check
// Update from a configured source (ADR 0094): the « Mise à jour » card of the settings and
// the mark on « Réglages » when a newer version is known. The application fetches, verifies
// and launches; this page only shows the state and passes the user's choices.

import { api } from "./api.js";
import { announce, byId, showError } from "./dom.js";
import { formatDate, t } from "./i18n.js";

/** @typedef {import("./api.js").UpdateStatus} UpdateStatus */

/** How often the page asks for the status (the check itself is at most daily). */
const POLL_MS = 10 * 60 * 1000;

/** @param {number | null} ms */
const date = (ms) => (ms === null ? "" : formatDate(ms, { dateStyle: "long", timeStyle: "short" }));

/** Who fixed the setting: the organisation, or the administrator of this workstation. @param {UpdateStatus} s */
const byOrganisation = (s) => s.decided_by === "organisation";

/** @param {UpdateStatus} s */
function sentence(s) {
  if (s.state === "eteinte") return t("update.off");
  if (s.state === "interdite") {
    if (s.conflict) return t("update.conflict");
    return byOrganisation(s) ? t("update.forbiddenByOrganisation") : t("update.forbiddenByAdministrator");
  }
  if (s.busy) return t("update.busy");
  if (s.available) return t("update.available", { available: s.available, installed: s.installed });
  if (s.silent) {
    return s.last_ok_ms ? t("update.silentSince", { date: date(s.last_ok_ms) }) : t("update.neverAnswered");
  }
  if (s.up_to_date) return t("update.upToDate", { installed: s.installed, date: date(s.last_check_ms) });
  return t("update.notChecked", { installed: s.installed });
}

export class UpdateView {
  /** @param {(err: import("./api.js").ApiError) => boolean} onError */
  constructor(onError) {
    this.onError = onError;
    /** @type {UpdateStatus | null} */
    this.status = null;
    byId("form-maj").addEventListener("submit", (e) => {
      e.preventDefault();
      void this.save();
    });
    byId("maj-rechercher").addEventListener("click", () => void this.check());
    byId("maj-installer").addEventListener("click", () => void this.install());
  }

  /** At start, then every few minutes: only the mark on « Réglages ». */
  watch() {
    void this.refresh();
    setInterval(() => void this.refresh(), POLL_MS);
  }

  async refresh() {
    try {
      this.mark(await api.updateStatus());
    } catch {
      // The mark is a convenience: the card says the error when it opens.
    }
  }

  /** When the settings open. */
  async load() {
    showError(byId("maj-erreur"), null);
    try {
      this.render(await api.updateStatus());
    } catch (e) {
      this.fail(e);
    }
  }

  /** @param {UpdateStatus} s */
  mark(s) {
    this.status = s;
    byId("compte-maj").hidden = !s.available;
  }

  /** @param {UpdateStatus} s */
  render(s) {
    this.mark(s);
    byId("maj-etat").textContent = sentence(s);
    const fixed = byId("maj-fixee");
    fixed.hidden = s.editable;
    fixed.textContent = s.editable
      ? ""
      : s.state === "active"
        ? byOrganisation(s)
          ? t("update.imposedByOrganisation", { source: s.source ?? "" })
          : t("update.imposedByAdministrator", { source: s.source ?? "" })
        : byOrganisation(s)
          ? t("update.fixedByOrganisation")
          : t("update.fixedByAdministrator");
    const box = /** @type {HTMLInputElement} */ (byId("maj-active"));
    const source = /** @type {HTMLInputElement} */ (byId("maj-source"));
    box.checked = s.editable ? s.user_enabled : s.state === "active";
    source.value = s.editable ? s.user_source : (s.source ?? s.user_source);
    for (const el of [box, source, byId("maj-enregistrer")]) {
      /** @type {HTMLInputElement | HTMLButtonElement} */ (el).disabled = !s.editable;
    }
    const search = /** @type {HTMLButtonElement} */ (byId("maj-rechercher"));
    search.hidden = s.state !== "active";
    search.disabled = s.busy;
    const install = /** @type {HTMLButtonElement} */ (byId("maj-installer"));
    install.hidden = !(s.available && s.installable);
    install.disabled = s.busy;
    install.textContent = s.available ? t("update.install", { version: s.available }) : "";
    showError(byId("maj-erreur"), s.error);
    if (s.available && !s.installable) {
      showError(byId("maj-erreur"), null);
      byId("maj-etat").textContent += ` ${t("update.usePackageManager")}`;
    }
  }

  async save() {
    showError(byId("maj-erreur"), null);
    const enabled = /** @type {HTMLInputElement} */ (byId("maj-active")).checked;
    const source = /** @type {HTMLInputElement} */ (byId("maj-source")).value.trim();
    try {
      this.render(await api.updateSettings(enabled, source));
      announce(enabled ? t("update.enabled") : t("update.disabled"));
    } catch (e) {
      this.fail(e);
    }
  }

  async check() {
    showError(byId("maj-erreur"), null);
    byId("maj-etat").textContent = t("update.busy");
    /** @type {HTMLButtonElement} */ (byId("maj-rechercher")).disabled = true;
    try {
      const s = await api.updateCheck();
      this.render(s);
      announce(sentence(s));
    } catch (e) {
      this.fail(e);
    }
  }

  async install() {
    showError(byId("maj-erreur"), null);
    const button = /** @type {HTMLButtonElement} */ (byId("maj-installer"));
    button.disabled = true;
    byId("maj-etat").textContent = t("update.downloading");
    try {
      await api.updateInstall();
    } catch (e) {
      button.disabled = false;
      this.fail(e);
      void this.load();
    }
  }

  /** @param {unknown} e */
  fail(e) {
    const err = /** @type {import("./api.js").ApiError} */ (e);
    if (!this.onError(err)) showError(byId("maj-erreur"), err.message);
  }
}
