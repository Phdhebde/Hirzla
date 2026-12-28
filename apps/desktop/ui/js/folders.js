// @ts-check
// Folders inside lockers (ADR 0076): the shown tree of each locker, as the core computes it,
// and the dialog that names a folder. A folder arranges the secrets of its locker; it carries no
// key and no right.

import { asApiError, byId, showError } from "./dom.js";
import { t } from "./i18n.js";

/** @typedef {import("./api.js").ApiError} ApiError */
/** @typedef {import("./api.js").FolderTree} FolderTree */

/**
 * @typedef {{ id: string, name: string, parent: string | null }} Folder
 * @typedef {{ folders: Map<string, Folder>, children: Map<string, Folder[]>, place: Map<string, string> }} Tree
 */

/** Between the names of a path. */
export const SEPARATOR = " › ";

/** Key of the root in `children`. */
const ROOT = "";

/** The trees of every locker this device holds. */
export class Trees {
  constructor() {
    /** @type {Map<string, Tree>} */
    this.byLocker = new Map();
  }

  /** @param {FolderTree[]} raw */
  set(raw) {
    this.byLocker = new Map();
    for (const t of raw) {
      /** @type {Tree} */
      const tree = { folders: new Map(), children: new Map(), place: new Map() };
      for (const f of t.folders) {
        tree.folders.set(f.id, f);
        const key = f.parent ?? ROOT;
        const siblings = tree.children.get(key);
        // The core gives the folders by name without case: siblings keep that order.
        if (siblings) siblings.push(f);
        else tree.children.set(key, [f]);
      }
      for (const [secret, folder] of t.placements) tree.place.set(secret, folder);
      this.byLocker.set(t.locker, tree);
    }
  }

  clear() {
    this.byLocker = new Map();
  }

  /** @param {string} locker @returns {boolean} */
  hasFolders(locker) {
    return (this.byLocker.get(locker)?.folders.size ?? 0) > 0;
  }

  /** @param {string} locker @param {string} folder @returns {Folder | undefined} */
  get(locker, folder) {
    return this.byLocker.get(locker)?.folders.get(folder);
  }

  /** Folder of a secret; `null`: the root. @param {string} locker @param {string} secret @returns {string | null} */
  folderOf(locker, secret) {
    return this.byLocker.get(locker)?.place.get(secret) ?? null;
  }

  /** @param {string} locker @param {string | null} parent @returns {Folder[]} */
  children(locker, parent) {
    return this.byLocker.get(locker)?.children.get(parent ?? ROOT) ?? [];
  }

  /** The folders from the root of the locker to this one. @param {string} locker @param {string} folder @returns {Folder[]} */
  chain(locker, folder) {
    const tree = this.byLocker.get(locker);
    /** @type {Folder[]} */
    const out = [];
    let at = tree?.folders.get(folder);
    while (tree && at && out.length <= tree.folders.size) {
      out.unshift(at);
      at = at.parent ? tree.folders.get(at.parent) : undefined;
    }
    return out;
  }

  /** `A › B › C`. @param {string} locker @param {string} folder @returns {string} */
  path(locker, folder) {
    return this.chain(locker, folder)
      .map((f) => f.name)
      .join(SEPARATOR);
  }

  /** Every folder of a locker. @param {string} locker @returns {Folder[]} */
  all(locker) {
    return [...(this.byLocker.get(locker)?.folders.values() ?? [])];
  }

  /** The folder and every folder under it. @param {string} locker @param {string} folder @returns {Set<string>} */
  subtree(locker, folder) {
    const out = new Set([folder]);
    const stack = [folder];
    while (stack.length > 0) {
      const at = /** @type {string} */ (stack.pop());
      for (const c of this.children(locker, at)) {
        if (!out.has(c.id)) {
          out.add(c.id);
          stack.push(c.id);
        }
      }
    }
    return out;
  }

}

/**
 * @typedef {object} FolderAsk
 * @property {string} title
 * @property {string} text
 * @property {string} submit  Label of the button.
 * @property {string} name  Shown first.
 * @property {(name: string) => Promise<void>} run
 */

/** The dialog that names a folder, new or not. */
export class FolderDialog {
  /** @param {(e: ApiError) => boolean} handles  Refusals that change the screen. */
  constructor(handles) {
    this.handles = handles;
    this.dialog = /** @type {HTMLDialogElement} */ (byId("dialogue-dossier"));
    this.name = /** @type {HTMLInputElement} */ (byId("dossier-nom"));
    this.button = /** @type {HTMLButtonElement} */ (byId("dossier-valider"));
    /** @type {FolderAsk | null} */
    this.ask = null;
    byId("form-dossier").addEventListener("submit", (e) => {
      e.preventDefault();
      void this.submit();
    });
    this.dialog.addEventListener("close", () => {
      this.name.value = "";
      this.ask = null;
      showError(byId("dossier-erreur"), null);
    });
  }

  /** @param {FolderAsk} ask */
  open(ask) {
    this.ask = ask;
    byId("dossier-titre").textContent = ask.title;
    byId("dossier-texte").textContent = ask.text;
    this.button.textContent = ask.submit;
    this.name.value = ask.name;
    showError(byId("dossier-erreur"), null);
    this.dialog.showModal();
    this.name.focus();
  }

  async submit() {
    const ask = this.ask;
    if (!ask) return;
    const error = byId("dossier-erreur");
    const name = this.name.value.trim();
    if (!name) {
      showError(error, t("folder.nameRequired"));
      this.name.focus();
      return;
    }
    if (new TextEncoder().encode(name).length > 255) {
      showError(error, t("folder.nameTooLong"));
      this.name.focus();
      return;
    }
    const label = this.button.textContent;
    this.button.disabled = true;
    try {
      await ask.run(name);
      this.dialog.close();
    } catch (e) {
      const err = asApiError(e);
      if (this.handles(err)) this.dialog.close();
      else showError(error, err.message);
    } finally {
      this.button.disabled = false;
      this.button.textContent = label;
    }
  }
}
