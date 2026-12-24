// @ts-check
// Approvals between owners (ADR 0044): preparing a request, signing one received, the card of
// pending and received requests; they travel through the server (ADR 0070).

import { api } from "./api.js";
import { announce, asApiError, busy, byId, confirmDialog, h, showError } from "./dom.js";
import { actionText, fingerprintOrUnknown, grouped, keyState, memberLabel, ROLE_NAMES, when } from "./server-common.js";
import { t, tp } from "./i18n.js";
import { policyText } from "./organisation.js";

/** @typedef {import("./api.js").RoleName} RoleName */
/** @typedef {import("./api.js").Member} Member */
/** @typedef {import("./api.js").QuorumRequest} QuorumRequest */
/** @typedef {import("./api.js").QuorumActionName} QuorumActionName */
/** @typedef {import("./api.js").ReceivedRequest} ReceivedRequest */
/** @typedef {import("./server-common.js").ServerHooks} ServerHooks */

/**
 * Copies a non-secret text (a request, an approval) and selects it, so that it can also be
 * copied by hand when the clipboard is refused.
 * @param {HTMLTextAreaElement} area
 */
async function copyText(area) {
  area.select();
  try {
    await navigator.clipboard.writeText(area.value);
    announce(t("server.copied"));
  } catch {
    announce(t("server.copySelected"));
  }
}

/** Preparing an approval request (ADR 0044): the core checks that it is needed and possible. */
class PrepareDialog {
  /**
   * @param {ServerHooks} hooks
   * @param {() => Promise<void>} onPrepared
   */
  constructor(hooks, onPrepared) {
    this.hooks = hooks;
    this.onPrepared = onPrepared;
    this.dialog = /** @type {HTMLDialogElement} */ (byId("dialogue-accord-preparer"));
    /** @type {{ locker: string, action: QuorumActionName, target: Member | null } | null} */
    this.what = null;
    this.role = /** @type {HTMLSelectElement} */ (h("select", { class: "saisie", id: "preparer-role" }, [
      h("option", { value: "manager", text: ROLE_NAMES.manager }),
      h("option", { value: "editor", text: ROLE_NAMES.editor }),
      h("option", { value: "reader", text: ROLE_NAMES.reader }),
    ]));
    this.roleField = h("label", { class: "champ", hidden: true }, [
      h("span", { class: "champ-libelle", text: t("server.prepare.newRole") }),
      this.role,
    ]);
    byId("preparer-quorum-champ").after(this.roleField);
    byId("form-preparer").addEventListener("submit", (e) => {
      e.preventDefault();
      void this.send();
    });
    byId("preparer-copier").addEventListener("click", () => void copyText(/** @type {HTMLTextAreaElement} */ (byId("preparer-demande"))));
    this.dialog.addEventListener("close", () => this.wipe());
  }

  wipe() {
    this.what = null;
    /** @type {HTMLTextAreaElement} */ (byId("preparer-demande")).value = "";
    byId("preparer-resultat").hidden = true;
    byId("preparer-copier").hidden = true;
    byId("preparer-envoyer").hidden = false;
    showError(byId("preparer-erreur"), null);
  }

  /** @param {string} locker @param {QuorumActionName} action @param {Member | null} target */
  open(locker, action, target) {
    this.wipe();
    this.what = { locker, action, target };
    const who = target ? t("server.prepare.who", { name: memberLabel(target.name, target.member), fingerprint: grouped(target.fingerprint) }) : "";
    byId("preparer-action").textContent =
      action === "owner_removal"
        ? t("server.prepare.ownerRemoval", { who })
        : action === "owner_role_change"
          ? t("server.prepare.ownerRoleChange", { who })
          : t("server.prepare.policy");
    byId("preparer-quorum-champ").hidden = action !== "policy";
    this.roleField.hidden = action !== "owner_role_change";
    this.dialog.showModal();
  }

  async send() {
    if (!this.what) return;
    const { locker, action, target } = this.what;
    const quorum = action === "policy" ? Number(/** @type {HTMLInputElement} */ (byId("preparer-quorum")).value) : null;
    const role = action === "owner_role_change" ? /** @type {RoleName} */ (this.role.value) : null;
    showError(byId("preparer-erreur"), null);
    await busy({ onError: this.hooks.onError, dialog: this.dialog, errorBox: byId("preparer-erreur") }, async () => {
      const q = await api.quorumPrepare(locker, action, target?.member ?? null, role, quorum);
      /** @type {HTMLTextAreaElement} */ (byId("preparer-demande")).value = q.offer;
      // The request leaves through the server at once; the copy route stays open below.
      let sent = t("server.prepare.notSent");
      try {
        const state = await api.quorumSend(q.request);
        sent = state.queued > 0 ? t("server.prepare.queued") : t("server.prepare.sent");
      } catch (e) {
        if (this.hooks.onError(asApiError(e))) {
          this.dialog.close();
          return;
        }
      }
      byId("preparer-compte").textContent = t("server.prepare.count", { counted: q.counted.length, required: q.required });
      byId("preparer-envoi").textContent = sent;
      byId("preparer-resultat").hidden = false;
      byId("preparer-copier").hidden = false;
      byId("preparer-envoyer").hidden = true;
      byId("preparer-copier").focus();
      await this.onPrepared();
    });
  }
}

/** Signing a request received from another owner (ADR 0044): inspect first, then sign. */
class SignDialog {
  /** @param {ServerHooks} hooks */
  constructor(hooks) {
    this.hooks = hooks;
    this.dialog = /** @type {HTMLDialogElement} */ (byId("dialogue-accord-signer"));
    this.input = /** @type {HTMLTextAreaElement} */ (byId("signer-saisie"));
    this.input.addEventListener("input", () => this.reset());
    byId("signer-examiner").addEventListener("click", () => void this.inspect());
    byId("form-signer").addEventListener("submit", (e) => {
      e.preventDefault();
      void this.sign();
    });
    byId("signer-copier").addEventListener("click", () => void copyText(/** @type {HTMLTextAreaElement} */ (byId("signer-accord"))));
    this.dialog.addEventListener("close", () => this.wipe());
  }

  reset() {
    byId("signer-detail").hidden = true;
    byId("signer-resultat").hidden = true;
    byId("signer-copier").hidden = true;
    /** @type {HTMLButtonElement} */ (byId("signer-envoyer")).disabled = true;
    /** @type {HTMLTextAreaElement} */ (byId("signer-accord")).value = "";
    showError(byId("signer-erreur"), null);
  }

  wipe() {
    this.input.value = "";
    this.reset();
  }

  open() {
    this.wipe();
    this.dialog.showModal();
    this.input.focus();
  }

  async inspect() {
    this.reset();
    if (!this.input.value.trim()) {
      showError(byId("signer-erreur"), t("server.sign.missing", { prefix: "hirzla-demande:" }));
      this.input.focus();
      return;
    }
    await busy({ onError: this.hooks.onError, dialog: this.dialog, errorBox: byId("signer-erreur") }, async () => {
      const d = await api.quorumInspect(this.input.value);
      byId("signer-casier").textContent = `${d.name ?? t("server.locker.unnamed")} (${d.locker.slice(0, 8)})`;
      byId("signer-action").textContent = actionText(d.action, memberLabel(d.target_name, d.target), d.role, d.quorum);
      byId("signer-demandeur").textContent = t("server.withFingerprint", {
        name: memberLabel(d.issuer_name, d.issuer),
        fingerprint: fingerprintOrUnknown(d.issuer_fingerprint),
      });
      byId("signer-cible").textContent = d.target
        ? t("server.withFingerprint", { name: memberLabel(d.target_name, d.target), fingerprint: fingerprintOrUnknown(d.target_fingerprint) })
        : t("server.sign.noTarget");
      byId("signer-regles").replaceChildren(...(d.rules ? [policyText(d.rules)] : []));
      for (const id of ["signer-regles", "signer-regles-titre"]) byId(id).hidden = !d.rules;
      byId("signer-detail").hidden = false;
      /** @type {HTMLButtonElement} */ (byId("signer-envoyer")).disabled = !d.can_sign;
      if (!d.can_sign) {
        showError(
          byId("signer-erreur"),
          t("server.sign.cannot"),
        );
      }
    });
  }

  async sign() {
    await busy({ onError: this.hooks.onError, dialog: this.dialog, errorBox: byId("signer-erreur") }, async () => {
      const token = await api.quorumApprove(this.input.value);
      /** @type {HTMLTextAreaElement} */ (byId("signer-accord")).value = token;
      byId("signer-resultat").hidden = false;
      byId("signer-copier").hidden = false;
      /** @type {HTMLButtonElement} */ (byId("signer-envoyer")).disabled = true;
      byId("signer-copier").focus();
      announce(t("server.sign.signed"));
    });
  }
}

/** Pending approval requests of this device, and approvals received (ADR 0044). */
export class ApprovalsCard {
  /**
   * @param {ServerHooks} hooks
   * @param {() => void} onApplied
   * @param {(n: number) => void} onCount  How many requests are to examine.
   */
  constructor(hooks, onApplied, onCount) {
    this.onCount = onCount;
    this.hooks = hooks;
    this.onApplied = onApplied;
    this.prepare = new PrepareDialog(hooks, () => this.load());
    this.sign = new SignDialog(hooks);
    /** @type {QuorumRequest[]} */
    this.list = [];
    /** @type {ReceivedRequest[]} Requests received through the server, to examine. */
    this.inbox = [];
    /** @type {Map<string, string>} Display names of the members of the lockers concerned. */
    this.names = new Map();
    byId("accords-signer").addEventListener("click", () => this.sign.open());
    byId("form-accord-ajout").addEventListener("submit", (e) => {
      e.preventDefault();
      void this.collect();
    });
  }

  wipe() {
    this.list = [];
    this.inbox = [];
    this.names = new Map();
    byId("accords-lignes").replaceChildren();
    byId("recues-lignes").replaceChildren();
    this.renderCount();
    /** @type {HTMLTextAreaElement} */ (byId("accord-ajout-saisie")).value = "";
    showError(byId("accord-ajout-erreur"), null);
  }

  async load() {
    try {
      this.list = await api.quorumList(null);
      this.inbox = await api.quorumInbox();
    } catch (e) {
      const err = asApiError(e);
      if (!this.hooks.onError(err)) announce(err.message, 6000);
      return;
    }
    // Names of the members the pending requests speak of: one reading per locker concerned.
    const names = new Map();
    for (const locker of new Set(this.list.map((q) => q.locker))) {
      try {
        for (const m of (await api.lockerMembers(locker)).members) if (m.name) names.set(m.member, m.name);
      } catch {
        // Without the members, a request shows identifiers: nothing else is lost.
      }
    }
    this.names = names;
    byId("accords-vide").hidden = this.list.length > 0;
    byId("accords-lignes").replaceChildren(...this.list.map((q) => this.row(q)));
    byId("recues-vide").hidden = this.inbox.length > 0;
    byId("recues-lignes").replaceChildren(...this.inbox.map((r) => this.received(r)));
    this.renderCount();
  }

  /** The number of requests to examine, next to « Serveur » in the navigation. */
  renderCount() {
    const badge = byId("compte-serveur");
    const n = this.inbox.length;
    this.onCount(n);
    badge.hidden = n === 0;
    badge.textContent = n === 0 ? "" : String(n);
    if (n === 0) badge.removeAttribute("aria-label");
    else badge.setAttribute("aria-label", tp("server.approvals.toExamine", n));
  }

  /** @param {string | null} member */
  who(member) {
    return memberLabel(member ? this.names.get(member) : null, member);
  }

  /**
   * A request received through the server (ADR 0070). The approver knows the quorum required,
   * never how many approvals the initiator already holds.
   * @param {ReceivedRequest} r
   */
  received(r) {
    const issuer = memberLabel(r.issuer_name, r.issuer);
    const what = actionText(r.action, memberLabel(r.target_name, r.target), r.role, r.quorum);
    const locker = r.name ?? t("server.approvals.lockerId", { id: r.locker.slice(0, 8) });
    const sign = /** @type {HTMLButtonElement} */ (h("button", { class: "bouton bouton-principal", type: "button", text: t("server.approvals.examineSign") }));
    sign.disabled = !r.can_sign;
    sign.addEventListener("click", () => void this.respond(r, true));
    const decline = /** @type {HTMLButtonElement} */ (h("button", { class: "bouton bouton-secondaire", type: "button", text: t("server.approvals.decline") }));
    decline.addEventListener("click", () => void this.respond(r, false));
    const copy = /** @type {HTMLButtonElement} */ (h("button", { class: "lien", type: "button", text: t("server.approvals.copyRequest") }));
    const area = /** @type {HTMLTextAreaElement} */ (h("textarea", { class: "visuellement-cache", readonly: true, tabindex: "-1" }));
    area.value = r.offer;
    copy.addEventListener("click", () => void copyText(area));
    return h("li", { class: "demande" }, [
      h("div", { class: "demande-ligne" }, [
        h("span", { class: "demande-qui" }, [
          h("span", { class: "demande-titre", text: `${what} · ${locker}` }),
          h("span", {
            class: "demande-sous",
            text: t("server.approvals.requestedBy", { name: issuer, fingerprint: fingerprintOrUnknown(r.issuer_fingerprint), when: when(r.received_ms) }),
          }),
          r.target
            ? h("span", {
                class: "demande-sous",
                text: t("server.approvals.target", { name: memberLabel(r.target_name, r.target), fingerprint: fingerprintOrUnknown(r.target_fingerprint) }),
              })
            : null,
        ]),
        keyState(r.issuer_verified),
      ]),
      // An organisation policy: its rules are read before anything is signed (ADR 0086 § 3).
      r.rules ? policyText(r.rules) : null,
      h("p", {
        class: "demande-sous",
        text: tp("server.approvals.required", r.required),
      }),
      h("p", { class: "rappel", text: t("server.approvals.checkVoice", { name: issuer }) }),
      r.can_sign
        ? null
        : h("p", { class: "demande-sous", text: t("server.approvals.cannotSign") }),
      h("div", { class: "ligne-actions" }, [sign, decline, copy, area]),
    ]);
  }

  /**
   * Signs or declines a received request; the answer goes back through the server.
   * @param {ReceivedRequest} r
   * @param {boolean} accept
   */
  async respond(r, accept) {
    const issuer = memberLabel(r.issuer_name, r.issuer);
    const what = actionText(r.action, memberLabel(r.target_name, r.target), r.role, r.quorum);
    const ok = accept
      ? await confirmDialog(
          t("server.question", { what }),
          r.issuer_verified
            ? t("server.approvals.signText", { name: issuer, fingerprint: fingerprintOrUnknown(r.issuer_fingerprint) })
            : t("server.approvals.signTextUnverified", { name: issuer, fingerprint: fingerprintOrUnknown(r.issuer_fingerprint) }),
          t("server.approvals.sign"),
        )
      : await confirmDialog(t("server.approvals.declineTitle"), t("server.approvals.declineText", { name: issuer }), t("server.approvals.decline"));
    if (!ok) return;
    try {
      await api.quorumRespond(r.locker, r.request, accept);
      announce(accept ? t("server.approvals.signedSent", { name: issuer }) : t("server.approvals.declined", { name: issuer }), 6000);
    } catch (e) {
      const err = asApiError(e);
      if (this.hooks.onError(err)) return;
      announce(err.message, 8000);
    }
    await this.load();
  }

  /** Sends one of this device's requests to the other owners through the server. @param {QuorumRequest} q */
  async send(q) {
    try {
      const state = await api.quorumSend(q.request);
      announce(
        state.queued > 0 ? t("server.approvals.queued") : t("server.approvals.sentDone"),
        6000,
      );
    } catch (e) {
      const err = asApiError(e);
      if (this.hooks.onError(err)) return;
      announce(err.message, 8000);
    }
    await this.load();
  }

  /** @param {QuorumRequest} q */
  row(q) {
    const button = (/** @type {string} */ text, /** @type {string} */ kind) =>
      /** @type {HTMLButtonElement} */ (h("button", { class: `bouton ${kind} bouton-petit`, type: "button", text }));
    const copy = button(t("server.approvals.copyRequest"), "bouton-secondaire");
    const area = /** @type {HTMLTextAreaElement} */ (h("textarea", { class: "visuellement-cache", readonly: true, tabindex: "-1" }));
    area.value = q.offer;
    copy.addEventListener("click", () => void copyText(area));
    const met = q.counted.length >= q.required;
    const apply = button(t("server.approvals.apply"), met ? "bouton-principal" : "bouton-secondaire");
    apply.disabled = !met;
    apply.addEventListener("click", () => void this.apply(q));
    const cancel = button(t("server.approvals.abandon"), "bouton-secondaire bouton-danger");
    cancel.addEventListener("click", () => void this.cancel(q));
    const send = button(q.sent_ms ? t("server.approvals.resend") : t("server.approvals.send"), "bouton-secondaire");
    send.addEventListener("click", () => void this.send(q));
    const journey =
      q.queued > 0
        ? t("server.approvals.waiting")
        : q.sent_ms
          ? t("server.approvals.sentAt", { when: when(q.sent_ms) })
          : t("server.approvals.notSent");
    const progress = t("server.approvals.progress", { counted: q.counted.length, required: q.required });
    return h("li", { class: "demande" }, [
      h("div", { class: "demande-ligne" }, [
        h("span", { class: "demande-qui" }, [
          h("span", { class: "demande-titre", text: actionText(q.action, this.who(q.target), q.role, q.quorum) }),
          h("span", { class: "demande-sous", text: journey }),
          h("span", { class: "demande-sous mono", text: t("server.approvals.ids", { request: q.request.slice(0, 8), locker: q.locker.slice(0, 8) }) }),
        ]),
        h("span", { class: `etat etat-nu ${met ? "etat-scelle" : "etat-neutre"}` }, [
          h("span", { class: `forme ${met ? "forme-carre" : "forme-rond"}`, "aria-hidden": "true" }),
          `${progress} · ${met ? t("server.approvals.met") : tp("server.approvals.missing", q.required - q.counted.length)}`,
        ]),
      ]),
      q.declined.length
        ? h("p", { class: "demande-refus", text: t("server.approvals.declinedBy", { names: q.declined.map((m) => this.who(m)).join(", ") }) })
        : null,
      h("div", { class: "ligne-actions" }, [apply, met ? null : send, copy, cancel, area]),
    ]);
  }

  async collect() {
    const area = /** @type {HTMLTextAreaElement} */ (byId("accord-ajout-saisie"));
    const error = byId("accord-ajout-erreur");
    if (!area.value.trim()) {
      showError(error, t("server.collect.missing", { prefix: "hirzla-accord:" }));
      area.focus();
      return;
    }
    showError(error, null);
    await busy({ onError: this.hooks.onError, errorBox: error }, async () => {
      const q = await api.quorumCollect(area.value);
      area.value = "";
      announce(
        q.counted.length >= q.required
          ? t("server.collect.met")
          : t("server.collect.progress", { counted: q.counted.length, required: q.required }),
        6000,
      );
      await this.load();
    });
  }

  /** @param {QuorumRequest} q */
  async apply(q) {
    const ok = await confirmDialog(
      t("server.question", { what: actionText(q.action, this.who(q.target), q.role, q.quorum) }),
      t("server.apply.text"),
      t("server.approvals.apply"),
    );
    if (!ok) return;
    await busy({ onError: this.hooks.onError, onRefusal: (err) => announce(err.message, 8000) }, async () => {
      await api.quorumApply(q.request);
      announce(t("server.apply.done"));
      await this.load();
      this.onApplied();
    });
  }

  /** @param {QuorumRequest} q */
  async cancel(q) {
    const ok = await confirmDialog(t("server.cancel.title"), t("server.cancel.text"), t("server.approvals.abandon"));
    if (!ok) return;
    await busy({ onError: this.hooks.onError, onRefusal: (err) => announce(err.message, 6000) }, async () => {
      await api.quorumCancel(q.request);
      await this.load();
    });
  }
}
