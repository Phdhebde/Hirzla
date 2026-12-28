// @ts-check
// The sidebar of the open vault: the places of the vault with their counts, then the pages. It
// draws what the vault view holds; it reads nothing by itself.

import { byId, h, icon } from "./dom.js";
import { t, tp } from "./i18n.js";
import { HOME, LOCKERS, START, VaultView } from "./vault.js";

/**
 * @typedef {object} SidebarHooks
 * @property {(filter: string) => void} place  Shows a place of the vault.
 * @property {(view: string) => void} page
 * @property {() => string} view  The view shown: `secrets` or a page.
 * @property {() => boolean} startHidden  « Bien démarrer » is not wanted any more.
 */

/** Places and pages with an entry of their own. */
const PLACES = /** @type {Record<string, string>} */ ({ "nav-tous": HOME, "nav-favoris": "favoris", "nav-casiers-titre": LOCKERS, "nav-demarrer": START, "nav-corbeille": "corbeille" });
const PAGES = /** @type {Record<string, string>} */ ({ "nav-kit": "kit", "nav-generateur": "generateur", "nav-reglages": "reglages" });
/** Pages whose way in is the settings. */
const IN_SETTINGS = ["serveur", "organisation", "import"];

export class Sidebar {
  /** @param {VaultView} vault @param {SidebarHooks} hooks */
  constructor(vault, hooks) {
    this.vault = vault;
    this.hooks = hooks;
    for (const [id, filter] of Object.entries(PLACES)) byId(id).addEventListener("click", () => hooks.place(filter));
    for (const [id, view] of Object.entries(PAGES)) byId(id).addEventListener("click", () => hooks.page(view));
  }

  /** Draws the counts, the lockers and where one is. */
  render() {
    const v = this.vault;
    const page = this.hooks.view();
    const place = page === "secrets" ? v.filter : null;
    // The results of a search come from the whole vault: no place is the one shown.
    const here = v.query.trim() ? null : place;
    /** @param {string} id @param {number} n */
    const count = (id, n) => {
      byId(`${id}-compte`).textContent = n > 0 ? String(n) : "";
    };
    count("nav-tous", v.live.length);
    count("nav-favoris", v.live.filter((e) => e.favorite).length);
    count("nav-corbeille", v.trashed);
    const steps = v.startSteps().length;
    count("nav-demarrer", steps);
    byId("nav-demarrer").hidden = this.hooks.startHidden() || steps === 0;
    byId("nav-kit").hidden = !v.steps.some((s) => s.id === "kit");
    for (const [id, filter] of Object.entries(PLACES)) this.mark(byId(id), here === filter);
    for (const [id, view] of Object.entries(PAGES)) this.mark(byId(id), page === view || (view === "reglages" && IN_SETTINGS.includes(page)));

    const locker = place === null ? null : v.lockerFilter();
    byId("nav-casiers").replaceChildren(
      ...v.lockers.flatMap((l) => {
        const info = v.shared.get(l.id);
        const lost = !!info && !info.access;
        const said = [l.personal ? null : t("nav.sharedLocker"), lost ? t("nav.accessLost") : null].filter(Boolean).join(", ");
        const mark = lost ? h("span", { class: "forme forme-triangle nav-alerte", "aria-hidden": "true" }) : null;
        const line = this.entry(l.personal ? "casier" : "membres", l.name, v.countIn(l.id, null), VaultView.placeOf(l.id, null), here, { said, mark });
        return l.id === locker ? [line, ...this.folders(l.id, null, 0, here)] : [line];
      }),
    );
  }

  /**
   * The folders of the locker shown, one level at a time: those of the locker, then those of each
   * folder on the way to the one shown, itself included. The others say that they hold some.
   *
   * @param {string} locker @param {string | null} parent @param {number} depth @param {string | null} here
   * @returns {HTMLElement[]}
   */
  folders(locker, parent, depth, here) {
    if (depth > 32) return [];
    const { trees } = this.vault;
    const shown = this.vault.folderFilter()?.folder;
    const way = new Set(shown ? trees.chain(locker, shown).map((f) => f.id) : []);
    return trees.children(locker, parent).flatMap((f) => {
      const holds = trees.children(locker, f.id).length > 0;
      const open = holds ? way.has(f.id) : undefined;
      const line = this.entry(null, f.name, this.vault.countIn(locker, f.id), VaultView.placeOf(locker, f.id), here, { depth: depth + 1, open });
      return open ? [line, ...this.folders(locker, f.id, depth + 1, here)] : [line];
    });
  }

  /**
   * @param {string | null} iconName
   * @param {string} name
   * @param {number} n
   * @param {string} filter
   * @param {string | null} here
   * @param {{ said?: string, mark?: HTMLElement | null, depth?: number, open?: boolean }} [more]  `open`: whether the folders it holds are shown; absent when it holds none.
   */
  entry(iconName, name, n, filter, here, { said = "", mark = null, depth = 0, open } = {}) {
    const b = h("button", { class: "nav-lieu", type: "button", title: name }, [
      iconName ? icon(iconName) : null,
      open === undefined ? null : h("span", { class: "nav-ouvrir", "aria-hidden": "true" }, [icon(open ? "bas" : "chevron")]),
      h("span", { class: "nav-nom", text: name }),
      said ? h("span", { class: "visuellement-cache", text: said }) : null,
      mark,
      h("span", { class: "nav-compte", "aria-hidden": "true", text: n > 0 ? String(n) : "" }),
      h("span", { class: "visuellement-cache", text: tp("count.secrets", n) }),
    ]);
    if (depth) b.style.paddingLeft = `${26 + Math.min(depth, 4) * 14}px`;
    if (open !== undefined) b.setAttribute("aria-expanded", String(open));
    b.addEventListener("click", () => this.hooks.place(filter));
    this.mark(b, here === filter);
    return h("li", {}, [b]);
  }

  /** @param {Element} el @param {boolean} on */
  mark(el, on) {
    if (on) el.setAttribute("aria-current", "page");
    else el.removeAttribute("aria-current");
  }

  /** Forgets the names shown: called when the vault locks. */
  wipe() {
    byId("nav-casiers").replaceChildren();
    for (const id of ["nav-tous", "nav-favoris", "nav-corbeille", "nav-demarrer"]) byId(`${id}-compte`).textContent = "";
  }
}
