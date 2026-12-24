// @ts-check
// Quarantined operations of a shared locker (ADR 0045): an owner accepts or rejects them, or
// removes their author (ADR 0059, part 2).

import { api } from "./api.js";
import { announce, asApiError, busy, byId, confirmDialog, h, showError } from "./dom.js";
import { quoted, when } from "./server-common.js";
import { t, tp } from "./i18n.js";
import { play } from "./motion.js";

/** @typedef {import("./api.js").QuarantinedOp} QuarantinedOp */
/** @typedef {import("./server-common.js").ServerHooks} ServerHooks */

/** Quarantined operations of a shared locker (ADR 0045), shown in place of the lockers. */
export class QuarantineView {
  /**
   * @param {ServerHooks} hooks
   * @param {() => Promise<void>} onDecided
   */
  constructor(hooks, onDecided) {
    this.hooks = hooks;
    this.onDecided = onDecided;
    this.box = byId("quarantaine");
    /** @type {string | null} */
    this.locker = null;
    this.name = "";
    /** @type {string | null} The current member, never offered to remove. */
    this.me = null;
    byId("quarantaine-accepter").addEventListener("click", () => void this.decide(true));
    byId("quarantaine-rejeter").addEventListener("click", () => void this.decide(false));
    byId("quarantaine-retour").addEventListener("click", () => this.back());
  }

  /** Back to the lockers, if the quarantine was shown. @returns {boolean} */
  back() {
    if (this.box.hidden) return false;
    this.wipe();
    byId("casiers-nouveau").focus();
    return true;
  }

  wipe() {
    this.locker = null;
    this.me = null;
    this.box.hidden = true;
    byId("casiers-bloc").hidden = false;
    byId("quarantaine-titre").textContent = "";
    byId("quarantaine-lignes").replaceChildren();
    showError(byId("quarantaine-erreur"), null);
  }

  /** @param {string} locker @param {string} name */
  async open(locker, name) {
    this.locker = locker;
    this.name = name;
    byId("quarantaine-titre").textContent = t("server.quarantine.titleOf", { name: quoted(name) });
    if (!(await this.load()) || this.locker !== locker) return;
    byId("casiers-bloc").hidden = true;
    this.box.hidden = false;
    play(this.box, [{ opacity: 0, transform: "translateX(12px)" }, { opacity: 1, transform: "none" }], 170);
    byId("quarantaine-retour").focus();
  }

  /** @returns {Promise<boolean>} */
  async load() {
    const locker = this.locker;
    if (!locker) return false;
    let q;
    try {
      q = await api.quarantineList(locker);
      if (this.me === null) this.me = (await api.serverIdentity()).member;
    } catch (e) {
      const err = asApiError(e);
      if (!this.hooks.onError(err)) announce(err.message, 6000);
      return false;
    }
    if (this.locker !== locker) return false;
    byId("quarantaine-lignes").replaceChildren(...q.ops.map((o) => this.row(o, q.can_decide)));
    for (const id of ["quarantaine-accepter", "quarantaine-rejeter"]) {
      /** @type {HTMLButtonElement} */ (byId(id)).disabled = !q.can_decide || q.ops.length === 0;
    }
    byId("quarantaine-aide").textContent = q.ops.length === 0
      ? t("server.quarantine.empty")
      : q.can_decide
        ? t("server.quarantine.canDecide")
        : t("server.quarantine.cannotDecide");
    return true;
  }

  /** @param {QuarantinedOp} o @param {boolean} canDecide */
  row(o, canDecide) {
    const box = /** @type {HTMLInputElement} */ (h("input", { type: "checkbox", value: o.op_id }));
    box.disabled = !canDecide;
    const what = o.title ?? (o.class === "control" ? t("server.quarantine.control") : t("server.quarantine.unreadable"));
    box.setAttribute("aria-label", t("server.quarantine.choose", { what }));
    /** @type {HTMLButtonElement | null} */
    let remove = null;
    if (canDecide && o.member !== this.me) {
      remove = /** @type {HTMLButtonElement} */ (
        h("button", { class: "bouton bouton-secondaire bouton-danger", type: "button", text: t("server.quarantine.removeMember") })
      );
      remove.addEventListener("click", () => void this.removeMember(o.member));
    }
    const written = o.wall_ms ? t("server.quarantine.opWritten", { id: o.op_id.slice(0, 16), when: when(o.wall_ms) }) : `${o.op_id.slice(0, 16)}…`;
    const why = [
      o.cause === "fork" ? t("server.quarantine.fork") : t("server.quarantine.duringRemoval"),
      t("server.quarantine.by", { member: `${o.member.slice(0, 8)}…` }),
      t("server.quarantine.dueOn", { when: when(o.due_ms) }),
    ].join(" · ");
    return h("li", { class: "rang" }, [
      h("label", { class: "rang-choix" }, [
        box,
        h("span", { class: "rang-texte" }, [
          h("span", { class: "rang-nom", text: what }),
          h("span", { class: "rang-sous", text: why }),
          h("span", { class: "rang-sous mono", text: written }),
        ]),
      ]),
      remove,
    ]);
  }

  /**
   * Removes the author of a quarantined operation from the locker (ADR 0059, part 2): the
   * existing `RoleRevoke`, the only removal an owner can sign for another member's device.
   * @param {string} member
   */
  async removeMember(member) {
    const ok = await confirmDialog(
      t("server.quarantine.removeTitle"),
      t("server.quarantine.removeText", { member: member.slice(0, 8), name: quoted(this.name) }),
      t("common.remove"),
    );
    const locker = this.locker;
    if (!ok || !locker) return;
    showError(byId("quarantaine-erreur"), null);
    await busy({ onError: this.hooks.onError, errorBox: byId("quarantaine-erreur") }, async () => {
      await api.revokeRole(locker, member);
      announce(t("server.members.removed"));
      await this.load();
      await this.onDecided();
    });
  }

  /** @param {boolean} accept */
  async decide(accept) {
    const locker = this.locker;
    if (!locker) return;
    const ops = [...this.box.querySelectorAll("#quarantaine-lignes input:checked")].map((b) => /** @type {HTMLInputElement} */ (b).value);
    if (ops.length === 0) {
      showError(byId("quarantaine-erreur"), t("server.quarantine.noneChecked"));
      return;
    }
    showError(byId("quarantaine-erreur"), null);
    await busy({ onError: this.hooks.onError, errorBox: byId("quarantaine-erreur") }, async () => {
      await api.quarantineDecide(locker, ops, accept);
      announce(accept ? tp("server.quarantine.accepted", ops.length) : tp("server.quarantine.rejected", ops.length));
      await this.load();
      await this.onDecided();
      // Everything is decided: the lockers again.
      if (this.locker === locker && byId("quarantaine-lignes").childElementCount === 0) this.back();
    });
  }
}
