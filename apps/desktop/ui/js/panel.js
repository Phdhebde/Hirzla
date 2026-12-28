// @ts-check
// A panel of actions over the window: a list driven by the arrows, and a field that narrows
// it. Used for the actions (Ctrl+K), « Plus », « Ajouter » and the vaults. It holds labels and
// functions, never a secret value.

import { byId, h, icon } from "./dom.js";
import { lower, t } from "./i18n.js";

/**
 * @typedef {object} PanelItem
 * @property {string} label
 * @property {string} icon
 * @property {string} group  Title of the group the item belongs to.
 * @property {string} [keys]  Shortcut shown on the right.
 * @property {string} [note]  Short grey text on the right.
 * @property {boolean} [rule]  A line above it, unless it comes first.
 * @property {boolean} [danger]
 * @property {boolean} [off]  Shown with the reason in `note`, but does nothing.
 * @property {boolean} [current]  The item is where one already is.
 * @property {string} [shape]  State shape shown instead of the icon (`forme-rond`…).
 * @property {() => void} run
 */

export class Panel {
  /**
   * @param {string} id  Of the `<dialog>`; its field and its list carry `-saisie` and `-liste`.
   * @param {() => PanelItem[]} items  Asked each time the panel opens.
   * @param {() => void} onClose  Nothing else opened: gives the focus back.
   * @param {() => HTMLElement | null} [anchor]  The panel opens at this button.
   */
  constructor(id, items, onClose, anchor = () => null) {
    this.anchor = anchor;
    this.id = id;
    this.items = items;
    this.dialog = /** @type {HTMLDialogElement} */ (byId(id));
    this.list = byId(`${id}-liste`);
    /** The field that narrows the list; a short menu has none, and its list takes the keyboard. */
    this.input = /** @type {HTMLInputElement | null} */ (document.getElementById(`${id}-saisie`));
    this.focused = this.input ?? this.list;
    /** @type {PanelItem[]} */
    this.all = [];
    /** @type {PanelItem[]} */
    this.shown = [];
    this.active = 0;
    this.input?.addEventListener("input", () => {
      this.active = 0;
      this.render();
    });
    this.dialog.addEventListener("keydown", (e) => this.onKey(e));
    this.dialog.addEventListener("click", (e) => {
      if (e.target === this.dialog) this.close();
    });
    this.dialog.addEventListener("close", () => {
      // The event comes later than the closing: the panel may be open again.
      if (this.dialog.open) return;
      this.all = [];
      this.shown = [];
      if (this.input) this.input.value = "";
      this.list.replaceChildren();
      if (!document.querySelector("dialog[open]")) onClose();
    });
  }

  get open() {
    return this.dialog.open;
  }

  /** @param {{ x: number, y: number }} [at]  Where the pointer is, after a right click. */
  show(at) {
    if (this.dialog.open) return;
    if (this.input) this.input.value = "";
    this.all = this.items();
    this.active = Math.max(0, this.all.findIndex((i) => i.current));
    this.render();
    this.dialog.showModal();
    this.place(at);
    this.focused.focus();
    this.reach();
  }

  /**
   * Under the pointer or its button, above when there is no room below; kept inside the window.
   * @param {{ x: number, y: number }} [at]
   */
  place(at) {
    const from = at ? new DOMRect(at.x, at.y) : this.anchor()?.getBoundingClientRect();
    if (!from) return;
    const edge = 12;
    const gap = at ? 0 : 6;
    // The laid out size: the opening scale does not change it.
    const { offsetWidth: width, offsetHeight: height, style } = this.dialog;
    const right = from.left + width > innerWidth - edge;
    const under = from.bottom + gap;
    const last = innerHeight - edge - height;
    const up = under > last && from.top - gap - height >= edge;
    style.left = `${Math.max(edge, Math.min(right ? from.right - width : from.left, innerWidth - edge - width))}px`;
    // Held by the side of its button: narrowed by the search, it stays against it.
    // No room on either side: as low as it fits, over its button, so that no action is hidden.
    style.top = up ? "auto" : `${Math.max(edge, Math.min(under, last))}px`;
    style.bottom = up ? `${innerHeight - from.top + gap}px` : "auto";
    style.transformOrigin = `${right ? "right" : "left"} ${up ? "bottom" : "top"}`;
  }

  close() {
    if (this.dialog.open) this.dialog.close();
  }

  render() {
    const words = lower((this.input?.value ?? "").trim()).split(/\s+/).filter(Boolean);
    this.shown = this.all.filter((i) => words.every((w) => lower(`${i.label} ${i.group}`).includes(w)));
    /** @type {HTMLElement[]} */
    const lines = [];
    let group = "";
    for (const [n, item] of this.shown.entries()) {
      if (item.group !== group) {
        group = item.group;
        lines.push(h("li", { class: "groupe", role: "presentation", text: group }));
      }
      if (item.rule && n > 0) lines.push(h("li", { class: "filet", role: "presentation" }));
      const li = h(
        "li",
        { id: `${this.id}-${n}`, class: `action${item.danger ? " action-danger" : ""}${item.off ? " inactive" : ""}`, role: "option", "aria-selected": n === this.active ? "true" : "false", "aria-current": item.current ? "true" : null, "aria-disabled": item.off ? "true" : null },
        [
          item.shape ? h("span", { class: `forme ${item.shape}`, "aria-hidden": "true" }) : icon(item.icon),
          h("span", { class: "action-nom", title: item.label, text: item.label }),
          item.note ? h("span", { class: "action-note", text: item.note }) : null,
          item.keys ? h("kbd", { class: "touche", text: item.keys }) : null,
        ],
      );
      li.addEventListener("click", () => this.run(n));
      lines.push(li);
    }
    if (this.shown.length === 0) lines.push(h("li", { class: "vide", role: "presentation", text: t("actions.none") }));
    this.list.replaceChildren(...lines);
    this.mark();
  }

  mark() {
    for (const [n, li] of [...this.list.querySelectorAll("[role=option]")].entries()) {
      li.setAttribute("aria-selected", n === this.active ? "true" : "false");
    }
    if (this.shown.length > 0) this.focused.setAttribute("aria-activedescendant", `${this.id}-${this.active}`);
    else this.focused.removeAttribute("aria-activedescendant");
  }

  reach() {
    document.getElementById(`${this.id}-${this.active}`)?.scrollIntoView({ block: "nearest" });
  }

  /** @param {KeyboardEvent} e */
  onKey(e) {
    const n = this.shown.length;
    if (e.altKey || e.ctrlKey || e.metaKey) return;
    if ((e.key === "ArrowDown" || e.key === "ArrowUp") && n > 0) {
      e.preventDefault();
      this.active = (this.active + (e.key === "ArrowDown" ? 1 : n - 1)) % n;
      this.mark();
      this.reach();
    } else if (e.key === "Enter" && n > 0) {
      e.preventDefault();
      this.run(this.active);
    }
  }

  /** @param {number} n */
  run(n) {
    const item = this.shown[n];
    if (!item || item.off) return;
    this.close();
    item.run();
  }
}
