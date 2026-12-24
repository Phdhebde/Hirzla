// @ts-check
// Import (ADR 0077 for a locker export): one section per source. The files are chosen by the
// application and read by the core; this page never sees their content.

import { api } from "./api.js";
import { announce, busy, byId, h, showError } from "./dom.js";
import { t, tp } from "./i18n.js";
import { Sections } from "./sections.js";

/**
 * @typedef {object} ImportHooks
 * @property {(e: import("./api.js").ApiError) => boolean} onError  True when handled globally.
 * @property {() => void} onImported  Secrets arrived: the list is read again.
 * @property {() => void} onSee  Shows the secrets.
 */

/** @param {string} id */
const input = (id) => /** @type {HTMLInputElement} */ (byId(id));

export class ImportView {
  /** @param {ImportHooks} hooks */
  constructor(hooks) {
    this.hooks = hooks;
    this.sections = new Sections(byId("vue-import"), { onShow: () => this.reset() });
    for (const b of document.querySelectorAll("[data-import-csv]")) {
      b.addEventListener("click", () => void this.csv(/** @type {HTMLButtonElement} */ (b)));
    }
    byId("kdbx-choisir").addEventListener("click", () => void this.chooseKdbx());
    byId("kdbx-cle-choisir").addEventListener("click", () => void this.chooseKdbxKey());
    byId("kdbx-cle-retirer").addEventListener("click", () => void this.clearKdbxKey());
    byId("form-kdbx").addEventListener("submit", (e) => {
      e.preventDefault();
      if (byId("kdbx-fichier").textContent) void this.kdbx();
    });
    byId("import-export-choisir").addEventListener("click", () => void this.chooseLocker());
    byId("form-import-export").addEventListener("submit", (e) => {
      e.preventDefault();
      if (byId("import-export-fichier").textContent) void this.locker();
    });
  }

  open() {
    this.reset();
    this.sections.open();
  }

  /** Back to the choice of a file: nothing typed stays behind. */
  reset() {
    this.showKdbx("");
    this.showLocker("");
    const box = byId("import-resultat");
    box.hidden = true;
    box.replaceChildren();
  }

  /** The base chosen, "" for none: its password comes next. @param {string} name */
  showKdbx(name) {
    input("kdbx-mdp").value = "";
    // The core forgets the key file of another database.
    this.showKdbxKey("");
    this.showFile("kdbx", name);
  }

  /** @param {string} name */
  showKdbxKey(name) {
    byId("kdbx-cle").textContent = name;
    byId("kdbx-cle-retirer").hidden = !name;
  }

  /** The locker export chosen, "" for none. @param {string} name */
  showLocker(name) {
    input("import-export-mdp").value = "";
    input("import-export-nom").value = "";
    this.showFile("import-export", name);
  }

  /** @param {"kdbx" | "import-export"} form @param {string} name */
  showFile(form, name) {
    showError(byId(`${form}-erreur`), null);
    byId(`${form}-fichier`).textContent = name;
    byId(`${form}-aucun`).hidden = !!name;
    byId(`${form}-suite`).hidden = !name;
    byId(`${form}-actions`).hidden = !name;
    // Once a file is chosen, the main action is to import it.
    const choose = byId(`${form}-choisir`);
    choose.classList.toggle("bouton-principal", !name);
    choose.classList.toggle("bouton-secondaire", !!name);
  }

  async chooseKdbx() {
    showError(byId("kdbx-erreur"), null);
    await busy({ onError: this.hooks.onError, errorBox: byId("kdbx-erreur"), quiet: "cancelled" }, async () => {
      this.showKdbx(await api.chooseKdbxFile());
      this.report([]);
      input("kdbx-mdp").focus();
    });
  }

  async chooseKdbxKey() {
    showError(byId("kdbx-erreur"), null);
    await busy({ onError: this.hooks.onError, errorBox: byId("kdbx-erreur"), quiet: "cancelled" }, async () => {
      this.showKdbxKey(await api.chooseKdbxKeyFile());
      input("kdbx-mdp").focus();
    });
  }

  async clearKdbxKey() {
    await busy({ onError: this.hooks.onError, errorBox: byId("kdbx-erreur") }, async () => {
      await api.clearKdbxKeyFile();
      this.showKdbxKey("");
      input("kdbx-mdp").focus();
    });
  }

  async kdbx() {
    const pw = input("kdbx-mdp");
    const button = /** @type {HTMLButtonElement} */ (byId("kdbx-importer"));
    if (button.disabled) return;
    showError(byId("kdbx-erreur"), null);
    const labels = /** @type {[string, string]} */ ([t("import.running"), t("common.import")]);
    const ok = await busy({ onError: this.hooks.onError, button, labels, errorBox: byId("kdbx-erreur") }, async () => {
      const r = await api.importKdbx(pw.value);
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
      this.showKdbx("");
      // i18n-keys: import.kdbx
      this.done(r.imported === 0 ? t("import.none") : tp("import.imported", r.imported), notes.filter(([n]) => n).map(([n, key]) => tp(key, n)));
    });
    pw.value = "";
    if (!ok) pw.focus();
  }

  async chooseLocker() {
    showError(byId("import-export-erreur"), null);
    await busy({ onError: this.hooks.onError, errorBox: byId("import-export-erreur"), quiet: "cancelled" }, async () => {
      this.showLocker(await api.chooseExportFile());
      this.report([]);
      input("import-export-mdp").focus();
    });
  }

  async locker() {
    const pw = input("import-export-mdp");
    const button = /** @type {HTMLButtonElement} */ (byId("import-export-importer"));
    if (button.disabled) return;
    showError(byId("import-export-erreur"), null);
    const labels = /** @type {[string, string]} */ ([t("import.running"), t("common.import")]);
    const ok = await busy({ onError: this.hooks.onError, button, labels, errorBox: byId("import-export-erreur") }, async () => {
      const r = await api.importLocker(pw.value, input("import-export-nom").value.trim() || null);
      this.showLocker("");
      const notes = [];
      if (r.folders) notes.push(tp("import.foldersRecreated", r.folders));
      if (r.refused) notes.push(tp("import.itemsRefused", r.refused));
      this.done(t("import.lockerCreated", { secrets: tp("count.secrets", r.secrets), attachments: tp("count.attachments", r.attachments) }), notes);
    });
    pw.value = "";
    if (!ok) pw.focus();
  }

  /** @param {HTMLButtonElement} button */
  async csv(button) {
    this.report([]);
    await busy({
      onError: this.hooks.onError,
      button,
      quiet: "cancelled",
      onRefusal: (err) => this.report([h("p", { class: "alerte", text: err.message })]),
    }, async () => {
      const r = await api.importCsv();
      const notes = [];
      if (r.empty) notes.push(tp("import.csvEmpty", r.empty));
      if (r.refused_lines.length) {
        const shown = r.refused_lines.slice(0, 20).join(", ");
        const more = r.refused_lines.length > 20 ? "…" : "";
        notes.push(t("import.csvRefused", { lines: `${shown}${more}` }));
      }
      if (r.totp_skipped) notes.push(tp("import.csvTotp", r.totp_skipped));
      this.done(r.imported === 0 ? t("import.none") : tp("import.imported", r.imported), notes, t("import.csvDelete"));
    });
  }

  /**
   * What an import did.
   * @param {string} title @param {string[]} notes  What was left out, one line each.
   * @param {string} [warning]
   */
  done(title, notes, warning) {
    const see = h("button", { class: "bouton bouton-secondaire", type: "button", text: t("import.see") });
    see.addEventListener("click", () => this.hooks.onSee());
    this.report([
      h("h3", { class: "titre-carte", text: title }),
      ...(notes.length ? [h("ul", { class: "liste-puces" }, notes.map((text) => h("li", { text })))] : []),
      ...(warning ? [h("p", { class: "rappel", text: warning })] : []),
      h("div", { class: "ligne-actions" }, [see]),
    ]);
    // The page may have been left meanwhile.
    if (byId("vue-import").hidden) announce(title, 6000);
    else {
      byId("import-resultat").scrollIntoView({ block: "nearest" });
      see.focus({ preventScroll: true });
    }
    this.hooks.onImported();
  }

  /** @param {HTMLElement[]} content */
  report(content) {
    const box = byId("import-resultat");
    box.replaceChildren(...content);
    box.hidden = content.length === 0;
  }
}
