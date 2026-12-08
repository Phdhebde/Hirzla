// @ts-check
// Update from a configured source (ADR 0094): the « Mise à jour » card of the settings and
// the mark on « Réglages » when a newer version is known. The application fetches, verifies
// and launches; this page only shows the state and passes the user's choices.

import { api } from "./api.js";
import { announce, byId, showError } from "./dom.js";

/** @typedef {import("./api.js").UpdateStatus} UpdateStatus */

/** How often the page asks for the status (the check itself is at most daily). */
const POLL_MS = 10 * 60 * 1000;

/** @param {number | null} ms */
const date = (ms) =>
  ms === null ? "" : new Date(ms).toLocaleString("fr-FR", { dateStyle: "long", timeStyle: "short" });

const DECIDED = {
  organisation: "votre organisation",
  administrateur: "l'administrateur de ce poste",
  utilisateur: "vous",
};

/** @param {UpdateStatus} s */
function sentence(s) {
  if (s.state === "eteinte") return "Recherche des mises à jour désactivée : Hirzla ne contacte aucun serveur.";
  if (s.state === "interdite") {
    return s.conflict
      ? "Recherche des mises à jour désactivée : deux coffres imposent des sources différentes."
      : `Recherche des mises à jour interdite par ${DECIDED[s.decided_by]}.`;
  }
  if (s.busy) return "Recherche en cours…";
  if (s.available) return `Hirzla ${s.available} est disponible (version installée : ${s.installed}).`;
  if (s.silent) {
    return s.last_ok_ms
      ? `Source de mise à jour muette depuis le ${date(s.last_ok_ms)} : vérifiez-la.`
      : "La source de mise à jour n'a jamais répondu : vérifiez-la.";
  }
  if (s.up_to_date) return `Hirzla ${s.installed} est à jour (vérifié le ${date(s.last_check_ms)}).`;
  return `Version installée : ${s.installed}. Aucune recherche faite pour le moment.`;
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
        ? `Source imposée par ${DECIDED[s.decided_by]} : ${s.source}`
        : `Réglage fixé par ${DECIDED[s.decided_by]}.`;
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
    install.textContent = s.available ? `Installer Hirzla ${s.available} et redémarrer` : "";
    showError(byId("maj-erreur"), s.error);
    if (s.available && !s.installable) {
      showError(byId("maj-erreur"), null);
      byId("maj-etat").textContent += " Installez-la par le gestionnaire de paquets de votre système.";
    }
  }

  async save() {
    showError(byId("maj-erreur"), null);
    const enabled = /** @type {HTMLInputElement} */ (byId("maj-active")).checked;
    const source = /** @type {HTMLInputElement} */ (byId("maj-source")).value.trim();
    try {
      this.render(await api.updateSettings(enabled, source));
      announce(enabled ? "Recherche des mises à jour activée." : "Recherche des mises à jour désactivée.");
    } catch (e) {
      this.fail(e);
    }
  }

  async check() {
    showError(byId("maj-erreur"), null);
    byId("maj-etat").textContent = "Recherche en cours…";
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
    byId("maj-etat").textContent =
      "Téléchargement et vérification de l'installeur… Hirzla verrouillera vos coffres et se fermera pour l'installation.";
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
