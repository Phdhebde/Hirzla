// @ts-check
// Members and roles of a shared locker (ADR 0032), the out-of-band comparison of a member's
// fingerprint (ADR 0069) and the search of members by display name.

import { api } from "./api.js";
import { announce, asApiError, byId, confirmDialog, h, modalAnswer, showError } from "./dom.js";
import { grouped, keyState, memberLabel, quoted, ROLE_HINTS, ROLE_NAMES, roleInline, ROLES } from "./server-common.js";
import { t, tp } from "./i18n.js";

/** @typedef {import("./api.js").RoleName} RoleName */
/** @typedef {import("./api.js").Refusal} Refusal */
/** @typedef {import("./api.js").Member} Member */
/** @typedef {import("./api.js").QuorumActionName} QuorumActionName */
/** @typedef {import("./api.js").FoundMember} FoundMember */
/** @typedef {import("./server-common.js").ServerHooks} ServerHooks */

/**
 * Why a control is disabled, by action (`docs/api-locale.md` § 15.2, refusal codes).
 * @param {"grant" | "change" | "remove"} action @param {Refusal} code
 */
function refusal(action, code) {
  if (code === "access_lost") return t("server.refusal.accessLost");
  // i18n-keys: server.refusal.
  return t(`server.refusal.${action}.${code}`);
}

/**
 * Asks the user to compare the fingerprint of a member out of band, and records the
 * comparison in the core (ADR 0069).
 * @param {string} member @param {string} label @param {string} fingerprint
 * @returns {Promise<boolean>} True once the core recorded it. A refusal is thrown.
 */
async function compareFingerprint(member, label, fingerprint) {
  const dialog = /** @type {HTMLDialogElement} */ (byId("dialogue-empreinte"));
  byId("empreinte-titre").textContent = t("server.compare.title", { name: label });
  byId("empreinte-texte").textContent = t("server.compare.text", { name: label });
  byId("empreinte-valeur").textContent = grouped(fingerprint);
  if (!(await modalAnswer(dialog))) return false;
  await api.memberVerify(member, fingerprint);
  announce(t("server.compare.done", { name: label }), 6000);
  return true;
}

/** Members and roles of a shared locker. Every control follows what the core allows. */
export class MembersDialog {
  /**
   * @param {ServerHooks} hooks
   * @param {() => void} onChanged
   */
  constructor(hooks, onChanged) {
    this.hooks = hooks;
    this.onChanged = onChanged;
    this.dialog = /** @type {HTMLDialogElement} */ (byId("dialogue-membres"));
    /** @type {string | null} */
    this.locker = null;
    this.name = "";
    this.busy = false;
    /** @type {(locker: string, action: QuorumActionName, target: Member | null) => void} */
    this.onPrepare = () => {};
    /** @type {FoundMember | null} Member chosen among the results of a search. */
    this.chosen = null;
    byId("ajout-envoyer").addEventListener("click", () => void this.add());
    byId("ajout-chercher").addEventListener("click", () => void this.search());
    byId("ajout-recherche").addEventListener("keydown", (e) => {
      // Enter searches; it must not close the dialog (its form has method="dialog").
      if (e.key !== "Enter") return;
      e.preventDefault();
      void this.search();
    });
    byId("membres-quorum-changer").addEventListener("click", () => {
      if (!this.locker) return;
      const locker = this.locker;
      this.dialog.close();
      this.onPrepare(locker, "policy", null);
    });
    this.dialog.addEventListener("close", () => this.wipe());
    // A click on the backdrop, left of the panel, closes it: it holds no typing to lose
    // (the search field only finds; nothing is sent until "Ajouter").
    this.dialog.addEventListener("click", (e) => {
      if (e.target !== this.dialog || this.busy) return;
      if (e.clientX < this.dialog.getBoundingClientRect().left) this.dialog.close();
    });
    byId("ajout-role").addEventListener("change", () => this.showRoleHint());
  }

  /** The line under the role chosen for a new member: what it may do. */
  showRoleHint() {
    const role = /** @type {RoleName} */ (/** @type {HTMLSelectElement} */ (byId("ajout-role")).value);
    byId("ajout-role-aide").textContent = ROLES.includes(role) ? ROLE_HINTS[role] : "";
  }

  wipe() {
    this.locker = null;
    this.chosen = null;
    byId("membres-lignes").replaceChildren();
    byId("ajout-resultats").replaceChildren();
    byId("ajout-resultats-note").textContent = "";
    for (const id of ["ajout-membre", "ajout-empreinte", "ajout-recherche"]) /** @type {HTMLInputElement} */ (byId(id)).value = "";
    showError(byId("membres-erreur"), null);
  }

  /** @param {string} locker @param {string} name */
  async open(locker, name) {
    this.locker = locker;
    this.name = name;
    showError(byId("membres-erreur"), null);
    byId("membres-titre").textContent = t("server.members.titleOf", { name: quoted(name) });
    if (!(await this.load())) return;
    if (!this.dialog.open) this.dialog.showModal();
    const first = /** @type {HTMLElement | null} */ (this.dialog.querySelector("select:not(:disabled), input:not(:disabled), button:not(:disabled)"));
    first?.focus();
  }

  /** @returns {Promise<boolean>} */
  async load() {
    if (!this.locker) return false;
    let m;
    try {
      m = await api.lockerMembers(this.locker);
    } catch (e) {
      const err = asApiError(e);
      if (!this.hooks.onError(err)) {
        if (this.dialog.open) showError(byId("membres-erreur"), err.message);
        else announce(err.message, 6000);
      }
      return false;
    }
    const me = m.members.find((x) => x.me);
    byId("membres-role").textContent = me
      ? t("server.members.myRole", { role: roleInline(me.role), count: tp("server.members.count", m.members.length) })
      : t("server.members.noRole");
    byId("membres-lignes").replaceChildren(...m.members.map((x) => this.row(x)));
    byId("membres-quorum").textContent = m.quorum ? t("server.members.quorum", { n: m.quorum }) : "";
    byId("membres-quorum-changer").hidden = me?.role !== "owner";

    // Adding a member.
    const fieldset = /** @type {HTMLFieldSetElement} */ (byId("membres-ajout"));
    const select = /** @type {HTMLSelectElement} */ (byId("ajout-role"));
    select.replaceChildren(
      ...(m.grantable.length
        ? m.grantable.map((r) => h("option", { value: r, text: ROLE_NAMES[r] }))
        : [h("option", { value: "", text: t("server.members.noGrantable") })]),
    );
    if (m.grantable.includes("reader")) select.value = "reader";
    this.showRoleHint();
    fieldset.disabled = m.grantable.length === 0;
    const help = byId("ajout-aide");
    if (m.grant_refusal) {
      help.textContent = refusal("grant", m.grant_refusal);
    } else {
      help.textContent = m.grantable.includes("owner")
        ? t("server.members.addHelp")
        : `${t("server.members.addHelp")} ${t("server.members.addHelpOwnerOnly")}`;
    }
    return true;
  }

  /** @param {Member} x */
  row(x) {
    const label = x.me ? t("server.members.yourself") : memberLabel(x.name, x.member);
    const display = x.name ?? t("server.members.noName");
    const who = h("td", {}, [
      h("span", { class: "nom-membre", text: x.me ? t("server.members.you", { name: display }) : display }),
      h("span", { class: "refus mono", text: `${x.member.slice(0, 16)}…`, title: x.member }),
      h("span", { class: "refus", text: tp("server.members.devices", x.devices) }),
    ]);

    /** @type {HTMLElement} */
    let role;
    if (x.change_to.length > 0) {
      const select = /** @type {HTMLSelectElement} */ (
        h("select", { class: "saisie" }, [
          h("option", { value: x.role, text: ROLE_NAMES[x.role], selected: true }),
          ...x.change_to.map((r) => h("option", { value: r, text: ROLE_NAMES[r] })),
        ])
      );
      select.setAttribute("aria-label", t("server.members.roleOf", { name: label }));
      select.addEventListener("change", () => void this.change(x, /** @type {RoleName} */ (select.value), select));
      const readerLimit = ["owner", "manager", "editor", "reader"].includes(x.role)
        ? h("span", { class: "refus", text: t("server.members.readerLimit") })
        : null;
      role = h("td", {}, [select, readerLimit]);
    } else {
      role = h("td", {}, [
        h("span", { text: ROLE_NAMES[x.role] }),
        x.change_refusal ? h("span", { class: "refus", text: refusal("change", x.change_refusal) }) : null,
      ]);
    }

    /** @type {HTMLButtonElement | null} */
    let compare = null;
    if (!x.me && !x.verified) {
      compare = /** @type {HTMLButtonElement} */ (h("button", { class: "lien", type: "button", text: t("server.members.compare") }));
      compare.setAttribute("aria-label", t("server.compare.title", { name: label }));
      compare.addEventListener("click", () => void this.run(async () => void (await compareFingerprint(x.member, label, x.fingerprint))));
    }
    const fp = h("td", {}, [
      h("span", { class: "mono", text: grouped(x.fingerprint) }),
      x.me ? null : keyState(x.verified),
      x.proven ? null : h("span", { class: "preuve-absente", text: t("server.members.unproven") }),
      compare,
    ]);

    const remove = /** @type {HTMLButtonElement} */ (
      h("button", {
        class: "bouton bouton-secondaire bouton-danger bouton-petit",
        type: "button",
        text: x.me ? t("server.members.leave") : t("common.remove"),
      })
    );
    remove.disabled = !!x.remove_refusal;
    const why = x.remove_refusal
      ? h("span", { class: "refus", id: `refus-retrait-${x.member}`, text: refusal("remove", x.remove_refusal) })
      : null;
    if (why) remove.setAttribute("aria-describedby", `refus-retrait-${x.member}`);
    remove.addEventListener("click", () => void this.remove(x));
    /** @type {HTMLElement[]} */
    const ask = [];
    const prepare = (/** @type {QuorumActionName} */ action, /** @type {string} */ text) => {
      const b = /** @type {HTMLButtonElement} */ (h("button", { class: "bouton bouton-secondaire bouton-petit", type: "button", text }));
      b.addEventListener("click", () => {
        if (!this.locker) return;
        const locker = this.locker;
        this.dialog.close();
        this.onPrepare(locker, action, x);
      });
      ask.push(b);
    };
    if (x.remove_refusal === "quorum") prepare("owner_removal", t("server.members.askRemove"));
    if (x.change_refusal === "quorum") prepare("owner_role_change", t("server.members.askRoleChange"));
    // Explicit roles: in the side panel the table is laid out as blocks, and keeps its meaning.
    const row = h("tr", { role: "row" }, [who, role, fp, h("td", { class: "membre-actions" }, [remove, why, ...ask])]);
    for (const cell of row.children) cell.setAttribute("role", "cell");
    return row;
  }

  /**
   * @param {Member} x
   * @param {RoleName} to
   * @param {HTMLSelectElement} select
   */
  async change(x, to, select) {
    const roles = { from: roleInline(x.role), to: roleInline(to) };
    const ok = await confirmDialog(
      t("server.members.changeTitle", { role: roleInline(to) }),
      x.me ? t("server.members.changeTextSelf", roles) : t("server.members.changeTextOther", { name: memberLabel(x.name, x.member), ...roles }),
      t("server.members.changeConfirm"),
    );
    if (!ok || !this.locker) {
      select.value = x.role;
      return;
    }
    await this.run(async () => {
      if (!this.locker) return;
      await api.grantRole(this.locker, x.member, to, null);
      announce(t("server.members.roleGiven", { role: roleInline(to) }));
    });
  }

  /** @param {Member} x */
  async remove(x) {
    const ok = await confirmDialog(
      x.me ? t("server.members.leaveTitle", { name: quoted(this.name) }) : t("server.members.removeTitle"),
      x.me ? t("server.members.leaveText") : t("server.members.removeText", { name: memberLabel(x.name, x.member) }),
      x.me ? t("server.members.leaveConfirm") : t("common.remove"),
    );
    if (!ok) return;
    await this.run(async () => {
      if (!this.locker) return;
      await api.revokeRole(this.locker, x.member);
      announce(x.me ? t("server.members.left") : t("server.members.removed"));
    });
  }

  /** Searches the members of the server by display name (ADR 0069). */
  async search() {
    const input = /** @type {HTMLInputElement} */ (byId("ajout-recherche"));
    const note = byId("ajout-resultats-note");
    const list = byId("ajout-resultats");
    showError(byId("membres-erreur"), null);
    this.chosen = null;
    if (input.value.trim().length < 2) {
      list.replaceChildren();
      note.textContent = t("server.search.tooShort");
      input.focus();
      return;
    }
    /** @type {import("./api.js").MemberSearch} */
    let found;
    try {
      found = await api.memberSearch(input.value);
    } catch (e) {
      const err = asApiError(e);
      if (this.hooks.onError(err)) this.dialog.close();
      else showError(byId("membres-erreur"), err.message);
      return;
    }
    note.textContent =
      found.members.length === 0
        ? t("server.search.none")
        : found.more
          ? t("server.search.more")
          : "";
    list.replaceChildren(
      ...found.members.map((m) => {
        const radio = /** @type {HTMLInputElement} */ (h("input", { type: "radio", name: "ajout-choix", value: m.member }));
        radio.addEventListener("change", () => {
          this.chosen = m;
        });
        return h("li", { class: "demande" }, [
          h("label", { class: "demande-ligne" }, [
            radio,
            h("span", { class: "demande-qui" }, [
              h("span", { class: "demande-titre", text: m.name }),
              h("span", { class: "demande-sous mono", text: t("server.search.fingerprint", { fingerprint: grouped(m.fingerprint) }) }),
            ]),
            keyState(m.verified),
          ]),
        ]);
      }),
    );
    if (found.members.length === 1) {
      const only = /** @type {HTMLInputElement | null} */ (list.querySelector("input"));
      if (only) only.checked = true;
      this.chosen = found.members[0];
    }
  }

  async add() {
    const member = /** @type {HTMLInputElement} */ (byId("ajout-membre"));
    const fp = /** @type {HTMLInputElement} */ (byId("ajout-empreinte"));
    const role = /** @type {RoleName} */ (/** @type {HTMLSelectElement} */ (byId("ajout-role")).value);
    const chosen = this.chosen;
    if (chosen) {
      await this.run(async () => {
        if (!this.locker) return;
        // A name proves nothing: before a first sharing, the fingerprint is compared once.
        if (!chosen.verified && !(await compareFingerprint(chosen.member, chosen.name, chosen.fingerprint))) {
          showError(byId("membres-erreur"), t("server.add.notCompared", { name: chosen.name }));
          return;
        }
        await api.grantRole(this.locker, chosen.member, role, chosen.fingerprint);
        this.chosen = null;
        byId("ajout-resultats").replaceChildren();
        /** @type {HTMLInputElement} */ (byId("ajout-recherche")).value = "";
        announce(t("server.add.added", { name: chosen.name, role: roleInline(role) }), 6000);
      });
      return;
    }
    if (!member.value.trim()) {
      showError(byId("membres-erreur"), t("server.add.missing"));
      byId("ajout-recherche").focus();
      return;
    }
    await this.run(async () => {
      if (!this.locker) return;
      const got = await api.grantRole(this.locker, member.value, role, fp.value.trim() || null);
      member.value = "";
      fp.value = "";
      announce(t("server.add.addedById", { role: roleInline(role), fingerprint: grouped(got) }), 6000);
    });
  }

  /** Runs one change, then reloads the members and the state. @param {() => Promise<void>} f */
  async run(f) {
    if (this.busy) return;
    this.busy = true;
    showError(byId("membres-erreur"), null);
    try {
      await f();
    } catch (e) {
      const err = asApiError(e);
      if (this.hooks.onError(err)) {
        this.dialog.close();
        return;
      }
      showError(byId("membres-erreur"), err.message);
    } finally {
      this.busy = false;
    }
    await this.load();
    this.onChanged();
  }
}
