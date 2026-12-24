// @ts-check
// A page in sections: their names in a column on the left, the section chosen on the right.
// The markup is a vertical tab list; this module moves in it, from the pointer or the keyboard.

import { h } from "./dom.js";
import { play } from "./motion.js";

/** What a control of a page is: where « → » goes. */
const CONTROLS = "button, input, select, textarea, summary, a[href]";

export class Sections {
  /**
   * @param {HTMLElement} page
   * @param {{ onShow?: (id: string) => void, onBack?: () => boolean }} [hooks]  `onBack`: whether
   *   Escape was for something open inside the section.
   */
  constructor(page, { onShow = () => {}, onBack = () => false } = {}) {
    this.list = /** @type {HTMLElement} */ (page.querySelector("[role=tablist]"));
    this.content = /** @type {HTMLElement} */ (page.querySelector(".rubrique-contenu"));
    this.onShow = onShow;
    this.onBack = onBack;
    this.current = "";
    /** The section was asked for: it stays when others appear. */
    this.chosen = false;
    this.list.addEventListener("click", (ev) => {
      const tab = /** @type {HTMLElement} */ (ev.target).closest("[role=tab]");
      if (tab) this.show(tab.getAttribute("data-rubrique") ?? "");
    });
  }

  /** The sections one can go to now. @returns {HTMLElement[]} */
  tabs() {
    return /** @type {HTMLElement[]} */ ([...this.list.querySelectorAll("[role=tab]:not([hidden])")]);
  }

  /** @param {string} id @returns {HTMLElement | undefined} */
  tab(id) {
    return this.tabs().find((x) => x.dataset.rubrique === id);
  }

  /** The content of a tab. @param {Element} tab @returns {HTMLElement | null} */
  static panel(tab) {
    return document.getElementById(tab.getAttribute("aria-controls") ?? "");
  }

  /** The page opens: on its first section, or on the one asked for. @param {string} [id] */
  open(id) {
    this.chosen = false;
    if (id && this.tab(id)) this.show(id);
    else this.select(this.tabs()[0]?.dataset.rubrique ?? "");
    this.focus();
  }

  /** Shows a section that was asked for. @param {string} id */
  show(id) {
    this.chosen = true;
    if (!this.select(id)) return;
    const tab = this.tab(id);
    if (tab) play(Sections.panel(tab), [{ opacity: 0, transform: "translateY(4px)" }, { opacity: 1, transform: "none" }], 150);
  }

  /** @param {string} id @returns {boolean} Whether another section is shown. */
  select(id) {
    const chosen = this.tab(id);
    const shown = chosen ? Sections.panel(chosen) : null;
    for (const tab of this.list.querySelectorAll("[role=tab]")) {
      const on = tab === chosen;
      tab.setAttribute("aria-selected", String(on));
      tab.setAttribute("tabindex", on ? "0" : "-1");
      const panel = Sections.panel(tab);
      if (panel && panel !== shown) panel.hidden = true;
    }
    if (shown && chosen) {
      shown.hidden = false;
      shown.setAttribute("aria-labelledby", chosen.id);
    }
    chosen?.scrollIntoView({ block: "nearest" });
    if (id === this.current) return false;
    this.current = id;
    this.content.scrollTop = 0;
    this.onShow(id);
    return true;
  }

  /**
   * Only these sections exist now. The one shown stays if it was asked for; otherwise the
   * first one is shown.
   * @param {string[]} ids
   */
  allow(ids) {
    const focused = this.list.contains(document.activeElement);
    for (const tab of /** @type {NodeListOf<HTMLElement>} */ (this.list.querySelectorAll("[role=tab]"))) {
      tab.hidden = !ids.includes(tab.dataset.rubrique ?? "");
    }
    const keep = this.chosen && ids.includes(this.current);
    if (!keep) this.chosen = false;
    this.select(keep ? this.current : (this.tabs()[0]?.dataset.rubrique ?? ""));
    if (focused) this.focus();
  }

  /**
   * What a section holds, next to its name: a number, or the sign that something is wrong.
   * @param {string} id
   * @param {string} text  Shown; "" for the sign alone.
   * @param {string} label  In words, for screen readers and the tooltip; "" for no mark.
   * @param {boolean} [alert]
   */
  mark(id, text, label, alert = false) {
    const mark = /** @type {HTMLElement | null} */ (this.list.querySelector(`[data-rubrique="${id}"] .rubrique-repere`));
    if (!mark) return;
    mark.hidden = !label;
    mark.title = label;
    mark.classList.toggle("rubrique-alerte", alert);
    mark.replaceChildren(
      ...(alert ? [h("span", { class: "forme forme-triangle", "aria-hidden": "true" })] : []),
      ...(text ? [h("span", { "aria-hidden": "true", text })] : []),
      h("span", { class: "visuellement-cache", text: label }),
    );
  }

  /** The keyboard goes to the name of the section shown. */
  focus() {
    this.tab(this.current)?.focus({ preventScroll: true });
  }

  /** The keyboard goes into the section shown: its first control, or its text to scroll it. */
  enter() {
    const controls = /** @type {HTMLElement[]} */ ([...this.content.querySelectorAll(CONTROLS)]);
    const first = controls.find((c) => c.getClientRects().length > 0 && !(/** @type {HTMLButtonElement} */ (c).disabled) && c.tabIndex >= 0);
    (first ?? this.content).focus();
  }

  /** @param {number} step */
  move(step) {
    const tabs = this.tabs();
    const at = tabs.findIndex((x) => x.dataset.rubrique === this.current);
    const next = tabs[Math.min(Math.max(at + step, 0), tabs.length - 1)];
    if (!next) return;
    this.show(next.dataset.rubrique ?? "");
    this.focus();
  }

  /**
   * The plain keys: ↑ ↓ change section, → goes into it, ← and Escape come back to its name.
   * Inside a section, ↑ and ↓ scroll it; in a field, every key but Escape stays with the field.
   * @param {KeyboardEvent} ev
   * @returns {boolean} True when the key did something.
   */
  onKey(ev) {
    const at = /** @type {HTMLElement} */ (ev.target);
    const inside = this.content.contains(at);
    const field = at.closest("input:not([type=checkbox]), select, textarea");
    if (ev.key === "Escape") {
      if (field && inside) {
        this.focus();
        return true;
      }
      return this.onBack();
    }
    if (field) return false;
    if (inside) {
      if (ev.key !== "ArrowLeft") return false;
      this.focus();
      return true;
    }
    if (ev.key === "ArrowDown" || ev.key === "ArrowUp") this.move(ev.key === "ArrowDown" ? 1 : -1);
    else if (ev.key === "Home" || ev.key === "End") this.move(ev.key === "Home" ? -Infinity : Infinity);
    else if (ev.key === "ArrowRight") this.enter();
    else return false;
    return true;
  }
}
