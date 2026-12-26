// @ts-check
// Choosing where to put something: the lockers and their folders in one tree, with a field that
// searches them all. The keyboard stays in the field; the tree only shows what is chosen.

import { byId, h, icon } from "./dom.js";
import { SEPARATOR } from "./folders.js";
import { fold, t } from "./i18n.js";

/**
 * @typedef {object} Place
 * @property {string} locker
 * @property {string | null} folder  `null`: the root of the locker.
 * @property {string | null} parent  Folder it is in; `null`: the locker itself.
 * @property {string} name
 * @property {string[]} path  Names from the locker to it.
 * @property {boolean} personal
 * @property {string} text  What to know before choosing it: who reads it, or why not.
 * @property {boolean} off  Shown, never chosen.
 */

/** @param {string} locker @param {string | null} folder */
const keyOf = (locker, folder) => `${locker}/${folder ?? ""}`;
/** @param {Place} p */
const key = (p) => keyOf(p.locker, p.folder);

/**
 * The places that answer what is typed: every word is in the path, one at least in the name
 * itself, so that a locker does not bring all its folders along. Names that begin with it first.
 * @param {Place[]} places @param {string} query @returns {Place[]}
 */
export function matching(places, query) {
  const words = fold(query).split(/\s+/).filter(Boolean);
  /** @type {[Place[], Place[]]} */
  const found = [[], []];
  for (const p of places) {
    const name = fold(p.name);
    const path = fold(p.path.join(" "));
    if (!words.every((w) => path.includes(w)) || !words.some((w) => name.includes(w))) continue;
    found[words.some((w) => name.startsWith(w)) ? 0 : 1].push(p);
  }
  return found.flat();
}

export class PlacePicker {
  /** @param {() => void} changed  Another place is chosen, or none. */
  constructor(changed) {
    this.changed = changed;
    this.field = /** @type {HTMLInputElement} */ (byId("deplacer-recherche"));
    this.tree = byId("deplacer-arbre");
    this.empty = byId("deplacer-aucun");
    /** @type {Place[]} Depth first, each locker then its folders. */
    this.places = [];
    /** Keys of the places whose folders are shown. */
    this.open = new Set();
    /** @type {Place | null} */
    this.active = null;
    /** @type {Place | null}  The last one chosen in the tree, before a search. */
    this.last = null;
    /** @type {Place[]} Lines shown. */
    this.shown = [];
    this.disabled = false;
    this.field.addEventListener("input", () => this.search());
    this.field.addEventListener("keydown", (e) => this.key(e));
    // The mouse leaves the keyboard in the field.
    this.tree.addEventListener("mousedown", (e) => e.preventDefault());
  }

  /** The place chosen, if it can be. */
  get chosen() {
    return this.active && !this.active.off ? this.active : null;
  }

  /** @param {Place[]} places @param {boolean} [again]  The same places, changed: what was unfolded stays so. */
  set(places, again = false) {
    this.places = places;
    this.active = null;
    this.last = null;
    this.field.value = "";
    const lockers = places.filter((p) => p.folder === null);
    // A single locker is only a frame around its folders.
    if (!again) this.open = new Set(lockers.length === 1 ? [key(lockers[0])] : []);
    this.draw();
    this.tree.scrollTop = 0;
  }

  /** Forgets the names shown. */
  clear() {
    this.set([]);
  }

  /** @param {boolean} on  Nothing can be chosen while a move is being written. */
  lock(on) {
    this.disabled = on;
    this.field.disabled = on;
    this.tree.setAttribute("aria-disabled", String(on));
  }

  /** Chooses a place by its identifiers, where it is in the tree. @param {string} locker @param {string | null} folder */
  pick(locker, folder) {
    const p = this.places.find((x) => key(x) === keyOf(locker, folder));
    if (p) this.choose(p);
  }

  /** @param {Place} p */
  children(p) {
    return this.places.filter((x) => x.folder !== null && x.locker === p.locker && x.parent === p.folder);
  }

  /** @param {Place} p @returns {Place | undefined} */
  parent(p) {
    return p.folder === null ? undefined : this.places.find((x) => key(x) === keyOf(p.locker, p.parent));
  }

  get searching() {
    return this.field.value.trim() !== "";
  }

  search() {
    if (this.searching) {
      const found = matching(this.places, this.field.value);
      this.active = found.find((p) => !p.off) ?? null;
    }
    this.choose(this.active);
    if (this.searching) this.tree.scrollTop = 0;
  }

  /** @param {Place | null} p */
  choose(p) {
    this.active = p;
    if (p && !this.searching) this.last = p;
    // What is chosen is in sight, whatever hid it.
    for (let up = p && this.parent(p); up; up = this.parent(up)) this.open.add(key(up));
    this.draw();
    this.changed();
  }

  /** @param {Place} p @param {boolean} on */
  unfold(p, on) {
    if (on) this.open.add(key(p));
    else {
      this.open.delete(key(p));
      // The choice does not stay on a line that is no longer there.
      for (let up = this.active && this.parent(this.active); up; up = this.parent(up)) {
        if (up === p) return this.choose(p);
      }
    }
    this.draw();
  }

  /** @param {KeyboardEvent} e */
  key(e) {
    if (e.isComposing || e.metaKey || e.ctrlKey || e.altKey || e.shiftKey) return;
    const at = this.active ? this.shown.indexOf(this.active) : -1;
    if (e.key === "ArrowDown" || e.key === "ArrowUp") {
      e.preventDefault();
      if (this.shown.length === 0) return;
      const next = at < 0 ? (e.key === "ArrowDown" ? 0 : this.shown.length - 1) : at + (e.key === "ArrowDown" ? 1 : -1);
      this.choose(this.shown[Math.max(0, Math.min(this.shown.length - 1, next))]);
    } else if ((e.key === "ArrowRight" || e.key === "ArrowLeft") && this.field.value === "" && this.active) {
      e.preventDefault();
      const p = this.active;
      const under = this.children(p);
      const open = this.open.has(key(p));
      if (e.key === "ArrowRight") {
        if (under.length && !open) this.unfold(p, true);
        else if (under.length) this.choose(under[0]);
      } else if (under.length && open) this.unfold(p, false);
      else this.choose(this.parent(p) ?? p);
    }
  }

  draw() {
    const flat = this.searching;
    this.shown = flat ? matching(this.places, this.field.value) : this.places.filter((p) => {
      for (let up = this.parent(p); up; up = this.parent(up)) if (!this.open.has(key(up))) return false;
      return true;
    });
    this.tree.replaceChildren(...this.shown.map((p, i) => this.line(p, i, flat)));
    this.tree.hidden = this.shown.length === 0;
    this.empty.hidden = this.shown.length > 0 || !flat;
    this.empty.textContent = this.empty.hidden ? "" : t("move.noPlace", { query: this.field.value.trim() });
    const at = this.active ? this.shown.indexOf(this.active) : -1;
    if (at < 0) this.field.removeAttribute("aria-activedescendant");
    else {
      this.field.setAttribute("aria-activedescendant", `deplacer-lieu-${at}`);
      this.tree.children[at].scrollIntoView({ block: "nearest" });
    }
  }

  /** @param {Place} p @param {number} i @param {boolean} flat  Found by a search: its path instead of its rank. */
  line(p, i, flat) {
    const under = flat ? [] : this.children(p);
    const open = this.open.has(key(p));
    const where = flat && p.folder !== null ? p.path.slice(0, -1).join(SEPARATOR) : "";
    const text = [where, p.text].filter(Boolean).join(" · ");
    const arrow = under.length ? h("span", { class: "lieu-ouvrir", "aria-hidden": "true" }, [icon(open ? "bas" : "chevron")]) : h("span", { class: "lieu-ouvrir" });
    const li = h(
      "li",
      {
        id: `deplacer-lieu-${i}`,
        class: `element lieu${p.off ? " inactive" : ""}`,
        role: "treeitem",
        "aria-level": flat ? 1 : p.path.length,
        "aria-selected": String(p === this.active),
        "aria-disabled": p.off ? "true" : null,
        "aria-expanded": under.length ? String(open) : null,
      },
      [
        flat ? null : arrow,
        icon(p.folder !== null ? "dossier" : p.personal ? "casier" : "membres"),
        h("span", { class: "element-texte" }, [h("span", { class: "element-titre", text: p.name, title: p.name }), text ? h("span", { class: "element-sous", text, title: text }) : null]),
      ],
    );
    if (!flat && p.path.length > 1) li.style.paddingLeft = `${12 + Math.min(p.path.length - 1, 5) * 20}px`;
    li.addEventListener("click", (e) => {
      if (this.disabled) return;
      if (under.length && arrow.contains(/** @type {Node} */ (e.target))) return this.unfold(p, !open);
      // Its folders come with it: one press shows where one can go further.
      if (under.length) this.open.add(key(p));
      this.choose(p);
    });
    return li;
  }
}
