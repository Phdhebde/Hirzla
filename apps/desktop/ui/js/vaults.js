// @ts-check
// Several vaults on this workstation (ADR 0085, docs/api-locale.md § 25.10): one tab per
// registered vault, above every screen. The alias comes from the vault registry, which is
// readable without unlocking; nothing from inside a vault is shown here. With one vault the
// bar stays hidden and the application looks as it always did.

import { api } from "./api.js";
import { byId, h } from "./dom.js";
import { t } from "./i18n.js";

/** @typedef {import("./api.js").VaultInfo} VaultInfo */

/** Shape and wording (a key of the catalog) of each state (square sealed, round open, triangle alert). */
/** @type {Record<string, [string, string]>} */
const STATES = {
  unlocked: ["forme-rond", "vaults.state.unlocked"],
  locked: ["forme-carre", "vaults.state.locked"],
  absent: ["forme-triangle", "vaults.state.absent"],
  unavailable: ["forme-triangle", "vaults.state.unavailable"],
};

/**
 * @typedef {object} VaultBarHooks
 * @property {(id: string) => void} onPick  The user chose another vault.
 * @property {(vaults: VaultInfo[]) => void} onVaults  The vaults, or their states, changed.
 */

/** Shape of a state and key of its wording. @param {string} state */
export function shapeOf(state) {
  return STATES[state] ?? STATES.unavailable;
}

export class VaultBar {
  /** @param {VaultBarHooks} hooks */
  constructor(hooks) {
    this.hooks = hooks;
    this.nav = byId("coffres");
    this.list = byId("coffres-liste");
    /** @type {VaultInfo[]} */
    this.vaults = [];
    this.shown = "";
    this.list.addEventListener("click", (ev) => {
      const tab = /** @type {HTMLElement} */ (ev.target).closest("[data-coffre]");
      const id = tab?.getAttribute("data-coffre");
      if (typeof id === "string" && !this.vaults.find((v) => v.id === id)?.active) this.hooks.onPick(id);
    });
  }

  /** Whether several vaults are registered. */
  get multiple() {
    return this.vaults.length > 1;
  }

  /** Alias of the active vault when several are registered, else null. */
  activeAlias() {
    return this.multiple ? (this.vaults.find((v) => v.active)?.alias ?? null) : null;
  }

  /** Reads the vaults again. A failure leaves the bar as it is: the status poll reports it. */
  async refresh() {
    try {
      this.vaults = await api.listVaults();
    } catch {
      return;
    }
    this.render();
  }

  /**
   * Makes another vault the active one.
   * @param {string} id
   * @returns {Promise<void>}
   */
  async select(id) {
    await api.selectVault(id);
    this.vaults = this.vaults.map((v) => ({ ...v, active: v.id === id }));
    this.render();
  }

  render() {
    const key = JSON.stringify(this.vaults);
    if (key === this.shown) return;
    this.shown = key;
    this.hooks.onVaults(this.vaults);
    this.nav.hidden = !this.multiple;
    document.body.classList.toggle("plusieurs-coffres", this.multiple);
    if (!this.multiple) {
      this.list.replaceChildren();
      return;
    }
    const focused = document.activeElement?.getAttribute("data-coffre");
    this.list.replaceChildren(
      ...this.vaults.map((v) => {
        const [shape, wordKey] = shapeOf(v.state);
        // i18n-keys: vaults.state.
        const word = t(wordKey);
        return h("li", {}, [
          h(
            "button",
            {
              class: "coffres-onglet",
              type: "button",
              "data-coffre": v.id,
              "aria-current": v.active ? "true" : null,
              title: t("vaults.tabTitle", { alias: v.alias, state: word }),
            },
            [
              h("span", { class: `forme ${shape}`, "aria-hidden": "true" }),
              h("span", { text: v.alias }),
              h("span", { class: "visuellement-cache", text: v.active ? t("vaults.labelShown", { state: word }) : t("vaults.label", { state: word }) }),
            ],
          ),
        ]);
      }),
    );
    if (typeof focused === "string") {
      for (const b of this.list.querySelectorAll("[data-coffre]")) {
        if (b.getAttribute("data-coffre") === focused) /** @type {HTMLElement} */ (b).focus();
      }
    }
  }
}
