// @ts-check
// Server mode (local API version 4, ADR 0032 and 0041): joining a server (by invitation link
// or by its three parts, ADR 0046), confirming its fingerprint, synchronising (also in the
// background, ADR 0048), shared lockers, members and roles, approvals between owners
// (ADR 0044), quarantine and frozen lockers (ADR 0045), the state of the key transparency
// log, and the revocation of an unknown device from its alert (ADR 0059). Members carry a
// display name next to their fingerprint (ADR 0069), and approval requests travel through the
// server (ADR 0070). The core does every network exchange; this page only shows what it
// answers and sends what the user typed.

import { api } from "./api.js";
import { announce, byId, h, showError } from "./dom.js";
import { savePrefs } from "./prefs.js";
import { confirmDialog } from "./vault.js";
import { formatDate, locale, lower, t, tp } from "./i18n.js";

/** @typedef {import("./api.js").ApiError} ApiError */
/** @typedef {import("./api.js").ServerStatus} ServerStatus */
/** @typedef {import("./api.js").SharedLocker} SharedLocker */
/** @typedef {import("./api.js").RoleName} RoleName */
/** @typedef {import("./api.js").Refusal} Refusal */
/** @typedef {import("./api.js").Member} Member */
/** @typedef {import("./api.js").QuorumRequest} QuorumRequest */
/** @typedef {import("./api.js").QuorumActionName} QuorumActionName */
/** @typedef {import("./api.js").QuarantinedOp} QuarantinedOp */
/** @typedef {import("./api.js").ReceivedRequest} ReceivedRequest */
/** @typedef {import("./api.js").FoundMember} FoundMember */
/** @typedef {import("./prefs.js").Prefs} Prefs */

/** The roles, in the order of `roles.md`. */
const ROLES = /** @type {RoleName[]} */ (["owner", "manager", "editor", "reader", "blind_user", "auditor"]);

/**
 * A table of texts by role, read from the catalog each time it is read, so that it follows the
 * current language.
 * @param {(role: RoleName) => string} text
 * @returns {Readonly<Record<RoleName, string>>}
 */
function byRole(text) {
  const table = {};
  for (const r of ROLES) Object.defineProperty(table, r, { get: () => text(r), enumerable: true });
  return /** @type {Readonly<Record<RoleName, string>>} */ (Object.freeze(table));
}

/** Role names, in the order of `roles.md`. */
// i18n-keys: server.role.
export const ROLE_NAMES = byRole((r) => t(`server.role.${r}`));

/** What each role may do in a locker, in one line (docs/roles.md), shown under the choice. */
// i18n-keys: server.roleHint.
export const ROLE_HINTS = byRole((r) => t(`server.roleHint.${r}`));

/**
 * A role name inside a sentence: lower case, except in German, where nouns keep their capital.
 * @param {RoleName} role
 */
function roleInline(role) {
  return locale() === "de" ? ROLE_NAMES[role] : lower(ROLE_NAMES[role]);
}

/** Roles that may write secrets in a shared locker. */
export const WRITING_ROLES = /** @type {RoleName[]} */ (["owner", "manager", "editor"]);

/**
 * Why a control is disabled, by action (`docs/api-locale.md` § 15.2, refusal codes).
 * @param {"grant" | "change" | "remove"} action @param {Refusal} code
 */
function refusal(action, code) {
  if (code === "access_lost") return t("server.refusal.accessLost");
  // i18n-keys: server.refusal.
  return t(`server.refusal.${action}.${code}`);
}

/** Refusals of a device revocation (ADR 0059), by error code. */
const REVOKE_DEVICE_REFUSALS = ["forbidden", "unsupported", "not_found"];

/** Reasons why the key log is suspect, by code of the core. */
const SUSPECT_REASONS = ["root", "shorter", "rule", "peer", "proof"];

/**
 * A name between the quotation marks of the language.
 * @param {string} name
 */
function quoted(name) {
  return t("server.quoted", { name });
}

/** @param {import("./api.js").KeyLogAlert} a */
function alertText(a) {
  const device = a.device ? a.device.slice(0, 8) : null;
  const locker = a.locker ? a.locker.slice(0, 8) : null;
  const index = a.index ?? "?";
  if (a.kind === "foreign_member_key") {
    return [t("server.alert.foreignKey.title"), t("server.alert.foreignKey.text", { index })];
  }
  if (a.kind === "unknown_device") {
    return [
      t("server.alert.unknownDevice.title"),
      device ? t("server.alert.unknownDevice.textDevice", { device, index }) : t("server.alert.unknownDevice.text", { index }),
    ];
  }
  if (a.kind === "unknown_revocation") {
    return [
      t("server.alert.unknownRevocation.title"),
      device ? t("server.alert.unknownRevocation.textDevice", { device, index }) : t("server.alert.unknownRevocation.text", { index }),
    ];
  }
  if (a.kind === "withheld_removal") {
    return [
      t("server.alert.withheldRemoval.title"),
      locker ? t("server.alert.withheldRemoval.textLocker", { locker }) : t("server.alert.withheldRemoval.text"),
    ];
  }
  if (a.kind === "uninscribed_removal") {
    return [
      t("server.alert.uninscribedRemoval.title"),
      locker ? t("server.alert.uninscribedRemoval.textLocker", { locker }) : t("server.alert.uninscribedRemoval.text"),
    ];
  }
  if (a.kind === "unknown_profile") {
    return [t("server.alert.unknownProfile.title"), t("server.alert.unknownProfile.text", { index })];
  }
  if (a.kind === "withheld_inscription") {
    return [t("server.alert.withheldInscription.title"), t("server.alert.withheldInscription.text")];
  }
  return [
    t("server.alert.withheldOps.title"),
    locker ? t("server.alert.withheldOps.textLocker", { locker }) : t("server.alert.withheldOps.text"),
  ];
}

/**
 * How a member is called: its display name when the core verified one, else the start of its
 * identifier. The fingerprint, shown next to it, stays the proof.
 * @param {string | null | undefined} name @param {string | null | undefined} member
 */
function memberLabel(name, member) {
  return name || (member ? `${member.slice(0, 8)}…` : t("server.member.unknown"));
}

/**
 * @param {QuorumActionName} action @param {string} who  The member targeted, as {@link memberLabel} calls it.
 * @param {RoleName | null} role @param {number | null} quorum
 */
function actionText(action, who, role, quorum) {
  if (action === "owner_removal") return t("server.action.ownerRemoval", { who });
  if (action === "owner_role_change") return t("server.action.ownerRoleChange", { who, role: role ? roleInline(role) : "?" });
  return t("server.action.policy", { quorum: quorum ?? "?" });
}

/**
 * A fingerprint for a sentence: grouped, or « unknown here » when this device has none.
 * @param {string | null | undefined} fp
 */
function fingerprintOrUnknown(fp) {
  return fp ? grouped(fp) : t("server.fingerprint.unknownHere");
}

/**
 * The state of a member key: compared out of band by the user, or not yet.
 * @param {boolean} verified
 */
function keyState(verified) {
  return verified
    ? h("span", { class: "etat etat-scelle" }, [h("span", { class: "forme forme-carre", "aria-hidden": "true" }), t("server.key.verified")])
    : h("span", { class: "etat etat-alerte" }, [h("span", { class: "forme forme-triangle", "aria-hidden": "true" }), t("server.key.toVerify")]);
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
  dialog.returnValue = "";
  dialog.showModal();
  const same = await new Promise((resolve) => {
    dialog.addEventListener("close", () => resolve(dialog.returnValue === "oui"), { once: true });
  });
  if (!same) return false;
  await api.memberVerify(member, fingerprint);
  announce(t("server.compare.done", { name: label }), 6000);
  return true;
}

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

/**
 * A fingerprint in groups of five characters, easier to compare aloud.
 * @param {string | null | undefined} fp
 */
export function grouped(fp) {
  return (fp ?? "").replace(/(.{5})(?=.)/g, "$1 ");
}

/** The hour and minute of a moment, for the current language. @param {number} ms */
function timeOf(ms) {
  return formatDate(ms, { hour: "2-digit", minute: "2-digit" });
}

/** A moment: « today at » and the time, or the date and time. @param {number} ms */
function when(ms) {
  const today = new Date().toDateString() === new Date(ms).toDateString();
  return today ? t("server.todayAt", { time: timeOf(ms) }) : formatDate(ms);
}

/**
 * @param {HTMLElement} el
 * @param {"scelle" | "ouvert" | "alerte" | "neutre"} kind
 * @param {"carre" | "rond" | "triangle"} shape
 * @param {string} text
 */
function setState(el, kind, shape, text) {
  el.className = `${el.className.replace(/\betat-(scelle|ouvert|alerte|neutre)\b/g, "").trim()} etat-${kind}`;
  if (!el.classList.contains("etat")) el.classList.add("etat");
  el.replaceChildren(h("span", { class: `forme forme-${shape}`, "aria-hidden": "true" }), text);
}

/**
 * @typedef {object} ServerHooks
 * @property {Prefs} prefs  Display preferences, including the background synchronisation.
 * @property {(e: ApiError) => boolean} onError  True when handled globally (locked vault, lost core).
 * @property {() => Promise<void>} onChanged  The lockers may have changed: refresh the list.
 * @property {(status: ServerStatus | null) => void} onStatus  New state of the server mode.
 * @property {() => void} onShow  Show the server view.
 */

export class ServerView {
  /** @param {ServerHooks} hooks */
  constructor(hooks) {
    this.hooks = hooks;
    /** @type {ServerStatus | null} */
    this.status = null;
    /** @type {ApiError | null} Refusal of the last synchronisation, kept until the next one. */
    this.syncError = null;
    this.syncing = false;
    this.members = new MembersDialog(hooks, () => void this.refresh());
    this.lockerDialog = new LockerDialog(hooks, async (id) => {
      await this.refresh();
      await this.hooks.onChanged();
      return id;
    });
    this.approvals = new ApprovalsCard(hooks, () => void this.refresh());
    this.members.onPrepare = (locker, action, target) => this.approvals.prepare.open(locker, action, target);
    this.quarantine = new QuarantineDialog(hooks, async () => {
      await this.refresh();
      await this.hooks.onChanged();
    });
    /** @type {number | null} Timer of the background synchronisation. */
    this.timer = null;

    byId("form-lien").addEventListener("submit", (e) => {
      e.preventDefault();
      void this.joinLink();
    });
    const every = /** @type {HTMLSelectElement} */ (byId("reglage-synchro"));
    every.value = String(hooks.prefs.sync_min);
    every.addEventListener("change", () => {
      hooks.prefs.sync_min = Number(every.value);
      savePrefs(hooks.prefs);
      this.schedule();
    });

    byId("form-rejoindre").addEventListener("submit", (e) => {
      e.preventDefault();
      void this.join();
    });
    byId("rejoindre-ac").addEventListener("click", () => void this.chooseCa());
    byId("form-confirmer").addEventListener("submit", (e) => {
      e.preventDefault();
      void this.confirm();
    });
    for (const id of ["connexion-synchroniser", "bouton-synchroniser"]) {
      byId(id).addEventListener("click", () => void this.sync());
    }
    for (const id of ["etat-serveur", "bandeau-voir"]) {
      byId(id).addEventListener("click", () => this.hooks.onShow());
    }
    byId("identite-exporter").addEventListener("click", () => void this.exportIdentity());
    byId("form-nom").addEventListener("submit", (e) => {
      e.preventDefault();
      void this.saveName();
    });
    for (const id of ["casiers-nouveau", "bouton-casier-partage"]) {
      byId(id).addEventListener("click", () => this.lockerDialog.open());
    }
    /** @type {string | null} Device found by its code, waiting for approval (ADR 0081). */
    this.enrolDevice = null;
    byId("form-appareil").addEventListener("submit", (e) => {
      e.preventDefault();
      void this.enrolFetch();
    });
    byId("appareil-ajouter").addEventListener("click", () => void this.enrolApprove());
    byId("appareil-annuler").addEventListener("click", () => this.enrolReset());
    byId("appareil-qr").addEventListener("click", () => void this.showInvitation());
  }

  /** Shows the invitation link of the server and its QR code, drawn as SVG (no image file). */
  async showInvitation() {
    let inv;
    try {
      inv = await api.serverInvitation();
    } catch (e) {
      const err = /** @type {ApiError} */ (e);
      if (!this.hooks.onError(err)) showError(byId("appareil-erreur"), err.message);
      return;
    }
    const NS = "http://www.w3.org/2000/svg";
    const q = 4;
    const svg = document.createElementNS(NS, "svg");
    svg.setAttribute("viewBox", `0 0 ${inv.size + 2 * q} ${inv.size + 2 * q}`);
    svg.setAttribute("shape-rendering", "crispEdges");
    svg.setAttribute("role", "img");
    svg.setAttribute("aria-label", t("server.enrol.qrLabel"));
    let d = "";
    for (let y = 0; y < inv.size; y++) {
      for (let x = 0; x < inv.size; x++) {
        if (inv.modules[y * inv.size + x] === "1") d += `M${x + q} ${y + q}h1v1h-1z`;
      }
    }
    const path = document.createElementNS(NS, "path");
    path.setAttribute("d", d);
    path.setAttribute("fill", "#000");
    svg.append(path);
    byId("appareil-qr-image").replaceChildren(svg);
    /** @type {HTMLTextAreaElement} */ (byId("appareil-lien-texte")).value = inv.link;
    byId("appareil-lien").hidden = false;
  }

  /** Back to the code field. */
  enrolReset() {
    this.enrolDevice = null;
    byId("appareil-lien").hidden = true;
    byId("appareil-qr-image").replaceChildren();
    byId("appareil-trouve").hidden = true;
    byId("appareil-attente").hidden = true;
    byId("form-appareil").hidden = false;
    byId("appareil-empreinte").textContent = "";
    /** @type {HTMLInputElement} */ (byId("appareil-code")).value = "";
    showError(byId("appareil-erreur"), null);
  }

  /** Fetches the keys of the new device by the code it shows, then the fingerprint to compare. */
  async enrolFetch() {
    const input = /** @type {HTMLInputElement} */ (byId("appareil-code"));
    showError(byId("appareil-erreur"), null);
    try {
      const peer = await api.enrolFetch(input.value);
      this.enrolDevice = peer.device;
      byId("appareil-empreinte").textContent = grouped(peer.fingerprint);
      byId("form-appareil").hidden = true;
      byId("appareil-trouve").hidden = false;
    } catch (e) {
      const err = /** @type {ApiError} */ (e);
      if (!this.hooks.onError(err)) showError(byId("appareil-erreur"), err.message);
    }
  }

  /** Certifies the device, then waits until it authenticated to add it to the shared lockers. */
  async enrolApprove() {
    const device = this.enrolDevice;
    if (!device) return;
    const wait = byId("appareil-attente");
    byId("appareil-trouve").hidden = true;
    wait.hidden = false;
    try {
      await api.enrolApprove(device);
      wait.textContent = t("server.enrol.certified");
      for (let i = 0; i < 300 && this.enrolDevice === device; i++) {
        const lockers = await api.enrolComplete(device);
        if (lockers !== null) {
          this.enrolReset();
          announce(tp("server.enrol.added", lockers), 8000);
          await this.refresh();
          return;
        }
        await new Promise((r) => setTimeout(r, 2000));
      }
      if (this.enrolDevice === device) {
        this.enrolReset();
        showError(byId("appareil-erreur"), t("server.enrol.timeout"));
      }
    } catch (e) {
      const err = /** @type {ApiError} */ (e);
      this.enrolReset();
      if (!this.hooks.onError(err)) showError(byId("appareil-erreur"), err.message);
    }
  }

  /** @param {string} id @returns {SharedLocker | undefined} */
  locker(id) {
    return this.status?.lockers.find((l) => l.id === id);
  }

  /**
   * (Re)starts the background synchronisation (ADR 0048): only with a server joined and its
   * fingerprint confirmed, at the interval chosen; never in Self mode.
   */
  schedule() {
    if (this.timer !== null) {
      clearInterval(this.timer);
      this.timer = null;
    }
    const minutes = this.hooks.prefs.sync_min;
    if (!this.status?.joined || !this.status.verified || minutes <= 0) return;
    this.timer = window.setInterval(() => void this.sync(true), minutes * 60_000);
  }

  /** Forgets everything shown: called when the vault locks. */
  wipe() {
    this.status = null;
    this.syncError = null;
    this.schedule();
    this.members.wipe();
    this.approvals.wipe();
    this.quarantine.wipe();
    this.enrolReset();
    /** @type {HTMLTextAreaElement} */ (byId("lien-saisie")).value = "";
    showError(byId("lien-erreur"), null);
    for (const id of ["identite-membre", "identite-empreinte", "identite-poste", "identite-code", "rejoindre-ac-nom"]) {
      byId(id).textContent = "";
    }
    for (const id of ["rejoindre-adresse", "rejoindre-empreinte", "confirmer-saisie", "identite-nom"]) {
      /** @type {HTMLInputElement} */ (byId(id)).value = "";
    }
    for (const id of ["rejoindre-erreur", "confirmer-erreur", "connexion-erreur", "identite-nom-erreur"]) showError(byId(id), null);
    byId("connexion-resultat").hidden = true;
    for (const id of ["casiers-lignes", "registre-alertes", "confirmer-empreinte", "confirmer-adresse"]) {
      byId(id).replaceChildren();
    }
    this.render();
  }

  /** Reads the state of the server mode from the core and shows it. */
  async refresh() {
    try {
      this.status = await api.serverStatus();
    } catch (e) {
      const err = /** @type {ApiError} */ (e);
      if (!this.hooks.onError(err)) announce(err.message, 6000);
      return;
    }
    this.render();
    this.hooks.onStatus(this.status);
    if (this.timer === null) this.schedule();
    if (this.status?.joined && this.status.verified) {
      await this.approvals.load();
      await this.loadDevices();
    }
  }

  /**
   * Revokes an unknown device of the member, from its alert (ADR 0059): signed by the member
   * key on this device, published in every locker where the device appears.
   * @param {string} device
   * @param {string[]} [lockers] lockers it could read (`MemberDevices`): their secrets are
   *   listed afterwards, to be changed.
   */
  async revokeDevice(device, lockers = []) {
    const ok = await confirmDialog(
      t("server.revoke.title"),
      t("server.revoke.text", { device: device.slice(0, 8) }),
      t("server.revoke.button"),
    );
    if (!ok) return;
    try {
      const n = await api.revokeDevice(device);
      announce(tp("server.revoke.done", n), 6000);
      await this.showSecretsToChange(device, lockers);
    } catch (e) {
      const err = /** @type {ApiError} */ (e);
      // i18n-keys: server.revokeRefusal.
      if (!this.hooks.onError(err)) announce(REVOKE_DEVICE_REFUSALS.includes(err.code) ? t(`server.revokeRefusal.${err.code}`) : err.message, 8000);
    }
    await this.refresh();
  }

  /**
   * The devices of the member (`MemberDevices`): this one first, then the active ones, the
   * revoked ones last. Another active device can be revoked from its row: a lost or stolen
   * phone.
   */
  async loadDevices() {
    /** @type {Awaited<ReturnType<typeof api.memberDevices>>} */
    let devices;
    try {
      devices = await api.memberDevices();
    } catch (e) {
      const err = /** @type {ApiError} */ (e);
      if (!this.hooks.onError(err)) announce(err.message, 6000);
      return;
    }
    byId("appareils-lignes").replaceChildren(
      ...devices.map((d) => {
        const shape = d.revoked ? "forme-triangle" : d.this_device ? "forme-carre" : "forme-rond";
        const title = d.this_device ? t("server.devices.thisOne") : t("server.devices.another", { id: d.device.slice(0, 8) });
        const details = [
          d.logged_ms ? t("server.devices.logged", { when: when(d.logged_ms) }) : t("server.devices.notLogged"),
          d.revoked ? t("server.devices.revoked") : tp("server.devices.lockers", d.lockers.length),
        ];
        /** @type {HTMLButtonElement | null} */
        let revoke = null;
        if (!d.this_device && !d.revoked) {
          revoke = /** @type {HTMLButtonElement} */ (
            h("button", { class: "bouton bouton-secondaire bouton-danger", type: "button", text: t("server.revoke.button") })
          );
          revoke.addEventListener("click", () => void this.revokeDevice(d.device, d.lockers));
        }
        return h("li", { class: d.revoked ? "appareil appareil-revoque" : "appareil" }, [
          h("span", { class: `forme ${shape}`, "aria-hidden": "true" }),
          h("div", { class: "appareil-texte" }, [
            h("p", { class: "appareil-titre", text: title }),
            h("p", { class: "appareil-details" }, [
              d.enrol_code ? h("span", { class: "mono", text: grouped(d.enrol_code) }) : null,
              d.enrol_code ? " · " : null,
              details.join(" · "),
            ]),
          ]),
          revoke,
        ]);
      }),
    );
  }

  /**
   * After a revocation: the secrets of the lockers the device could read, to be changed on
   * their targets. Titles only, from the listing of this vault.
   * @param {string} device @param {string[]} lockers
   */
  async showSecretsToChange(device, lockers) {
    const box = byId("appareils-a-changer");
    if (lockers.length === 0) {
      box.hidden = true;
      return;
    }
    /** @type {Awaited<ReturnType<typeof api.list>>} */
    let listing;
    try {
      listing = await api.list("", false);
    } catch {
      box.hidden = true;
      return;
    }
    const names = new Map(listing.lockers.map((l) => [l.id, l.name]));
    const items = listing.entries.filter((e) => lockers.includes(e.locker));
    byId("appareils-a-changer-titre").textContent = t("server.toChange.title", {
      secrets: tp("server.toChange.secrets", items.length),
      device: device.slice(0, 8),
      lockers: tp("server.devices.lockers", lockers.length),
    });
    byId("appareils-a-changer-liste").replaceChildren(
      ...items.map((e) =>
        h("li", {}, [
          h("span", { class: "a-changer-titre", text: e.title }),
          h("span", { class: "a-changer-casier", text: names.get(e.locker) ?? "" }),
        ]),
      ),
    );
    box.hidden = false;
  }

  async loadIdentity() {
    try {
      const id = await api.serverIdentity();
      byId("identite-membre").textContent = id.member;
      byId("identite-empreinte").textContent = grouped(id.fingerprint);
      byId("identite-poste").textContent = id.device;
      byId("identite-code").textContent = grouped(id.control_code);
      /** @type {HTMLInputElement} */ (byId("identite-nom")).value = id.name ?? "";
    } catch (e) {
      const err = /** @type {ApiError} */ (e);
      if (!this.hooks.onError(err)) announce(err.message, 6000);
    }
  }

  /** Inscribes the display name typed, or withdraws it when empty (ADR 0069). */
  async saveName() {
    const input = /** @type {HTMLInputElement} */ (byId("identite-nom"));
    const error = byId("identite-nom-erreur");
    showError(error, null);
    try {
      await api.profileSet(input.value);
      announce(input.value.trim() ? t("server.name.saved") : t("server.name.removed"), 6000);
      await this.loadIdentity();
    } catch (e) {
      const err = /** @type {ApiError} */ (e);
      if (this.hooks.onError(err)) return;
      showError(
        error,
        err.code === "invalid" ? t("server.name.invalid") : err.message,
      );
    }
  }

  render() {
    const s = this.status;
    const joined = !!s?.joined;
    const verified = joined && !!s?.verified;
    byId("form-nom").hidden = !verified;
    byId("serveur-rejoindre").hidden = !s || joined;
    byId("serveur-confirmer").hidden = !joined || verified;
    for (const id of ["serveur-connexion", "serveur-registre", "serveur-casiers", "serveur-accords"]) byId(id).hidden = !verified;
    byId("serveur-appareil").hidden = !verified;
    byId("serveur-appareils").hidden = !verified;
    byId("bouton-synchroniser").hidden = !verified;
    byId("bouton-casier-partage").hidden = !verified;
    /** @type {HTMLButtonElement} */ (byId("bouton-synchroniser")).disabled = this.syncing;
    /** @type {HTMLButtonElement} */ (byId("connexion-synchroniser")).disabled = this.syncing;
    this.renderPill();
    this.renderBanner();
    if (!s || !joined) return;
    byId("confirmer-empreinte").textContent = grouped(s.fingerprint);
    byId("confirmer-adresse").textContent = t("server.confirm.address", { url: s.url ?? "", id: s.server_id ?? "" });
    if (!verified) return;

    // Connection.
    const state = byId("connexion-etat");
    if (this.syncing) setState(state, "neutre", "rond", t("server.conn.syncing"));
    else if (this.syncError) setState(state, "alerte", "triangle", this.syncErrorTitle());
    else if (s.last_sync_ms) setState(state, "scelle", "carre", t("server.conn.synced"));
    else setState(state, "neutre", "rond", t("server.conn.never"));
    byId("connexion-adresse").textContent = s.url ?? "";
    byId("connexion-empreinte").textContent = t("server.conn.fingerprintVerified", { fingerprint: grouped(s.fingerprint) });
    byId("connexion-synchro").textContent = s.last_sync_ms ? when(s.last_sync_ms) : t("server.conn.noSync");
    showError(byId("connexion-erreur"), this.syncError?.message ?? null);

    // Key log.
    const k = s.keylog;
    const reg = byId("registre-etat");
    if (k?.suspect) {
      setState(reg, "alerte", "triangle", t("server.keylog.suspect"));
      // i18n-keys: server.suspect.
      const reason = SUSPECT_REASONS.includes(k.reason ?? "") ? t(`server.suspect.${k.reason}`) : t("server.suspect.unknown");
      byId("registre-detail").textContent = t("server.keylog.suspectDetail", { reason });
    } else {
      setState(reg, "scelle", "carre", t("server.keylog.consistent"));
      byId("registre-detail").textContent = k ? tp("server.keylog.entries", k.entries) : "";
    }
    byId("registre-alertes").replaceChildren(
      ...(k?.alerts ?? []).map((a) => {
        const [title, text] = alertText(a);
        /** @type {HTMLButtonElement | null} */
        let revoke = null;
        if (a.kind === "unknown_device" && a.device) {
          const device = a.device;
          revoke = /** @type {HTMLButtonElement} */ (
            h("button", { class: "bouton bouton-secondaire bouton-danger", type: "button", text: t("server.revoke.thisDevice") })
          );
          revoke.addEventListener("click", () => void this.revokeDevice(device));
        }
        return h("li", { class: "alerte" }, [
          h("p", { class: "alerte-titre" }, [h("span", { class: "forme forme-triangle", "aria-hidden": "true" }), title]),
          h("p", { text }),
          revoke ? h("div", { class: "ligne-actions" }, [revoke]) : null,
        ]);
      }),
    );

    // Shared lockers.
    byId("casiers-vide").hidden = s.lockers.length > 0;
    byId("casiers-lignes").replaceChildren(...s.lockers.map((l) => this.lockerRow(l)));
  }

  /** @param {SharedLocker} l */
  lockerRow(l) {
    /** @type {string[]} */
    const notes = [];
    if (l.unsent) notes.push(tp("server.locker.unsent", l.unsent));
    if (l.pending) notes.push(tp("server.locker.pending", l.pending));
    if (l.quarantined) notes.push(tp("server.locker.quarantined", l.quarantined));
    const alert = (/** @type {string} */ text) =>
      h("span", { class: "etat etat-alerte" }, [h("span", { class: "forme forme-triangle", "aria-hidden": "true" }), text]);
    const state = !l.access
      ? alert(t("server.accessLost"))
      : l.frozen
        ? alert(t("server.locker.frozen"))
        : h("span", { text: notes.length ? notes.join(", ") : t("server.locker.upToDate") });
    const members = /** @type {HTMLButtonElement} */ (
      h("button", { class: "bouton bouton-secondaire bouton-petit", type: "button", text: t("server.members.title") })
    );
    const name = l.name ?? t("server.locker.unnamed");
    members.setAttribute("aria-label", t("server.members.titleOf", { name }));
    members.addEventListener("click", () => void this.members.open(l.id, name));
    /** @type {HTMLButtonElement | null} */
    let quarantine = null;
    if (l.quarantined > 0 && l.access) {
      quarantine = /** @type {HTMLButtonElement} */ (
        h("button", { class: "bouton bouton-secondaire bouton-petit", type: "button", text: t("server.quarantine.title") })
      );
      quarantine.setAttribute("aria-label", t("server.quarantine.titleOf", { name }));
      quarantine.addEventListener("click", () => void this.quarantine.open(l.id, name));
    }
    return h("tr", {}, [
      h("td", {}, [h("span", { text: name }), h("span", { class: "refus mono", text: l.id.slice(0, 8) })]),
      h("td", { text: l.role ? ROLE_NAMES[l.role] : t("server.locker.noRole") }),
      h("td", {}, [state]),
      h("td", {}, [members, quarantine ? " " : null, quarantine]),
    ]);
  }

  syncErrorTitle() {
    const code = this.syncError?.code;
    if (code === "server_unreachable") return t("server.syncError.unreachable");
    if (code === "access_lost") return t("server.accessLost");
    if (code === "keylog_rejected") return t("server.syncError.keylog");
    if (code === "server_refused") return t("server.syncError.refused");
    return t("server.syncError.failed");
  }

  /** The state of the connection in the header. */
  renderPill() {
    const pill = byId("etat-serveur");
    const s = this.status;
    pill.hidden = !s?.joined;
    if (!s?.joined) return;
    if (!s.verified) setState(pill, "alerte", "triangle", t("server.pill.confirm"));
    else if (this.syncing) setState(pill, "neutre", "rond", t("server.pill.syncing"));
    else if (this.syncError) setState(pill, "alerte", "triangle", this.syncErrorTitle());
    else if (s.last_sync_ms) setState(pill, "neutre", "rond", t("server.pill.syncedAt", { time: timeOf(s.last_sync_ms) }));
    else setState(pill, "neutre", "rond", t("server.pill.never"));
  }

  /** The alert strip of the open vault: the most serious server mode problem, if any. */
  renderBanner() {
    const s = this.status;
    let title = "";
    let detail = "";
    const lost = s?.lockers.filter((l) => !l.access) ?? [];
    const frozen = s?.lockers.filter((l) => l.access && l.frozen) ?? [];
    if (s?.keylog?.suspect) {
      title = t("server.banner.suspect.title");
      detail = t("server.banner.suspect.detail");
    } else if (frozen.length > 0) {
      const names = frozen.map((l) => quoted(l.name ?? l.id.slice(0, 8))).join(", ");
      title = t("server.banner.frozen.title");
      detail = t("server.banner.frozen.detail", { names });
    } else if (s?.keylog && s.keylog.alerts.length > 0) {
      const [first] = alertText(s.keylog.alerts[0]);
      title = t("server.banner.alert.title", { title: first });
      detail = s.keylog.alerts.length > 1 ? tp("server.banner.alerts", s.keylog.alerts.length) : t("server.banner.warnAdmin");
    } else if (lost.length > 0) {
      const names = lost.map((l) => quoted(l.name ?? l.id.slice(0, 8))).join(", ");
      title = tp("server.banner.lost.title", lost.length);
      detail = t("server.banner.lost.detail", { names });
    } else if (s?.joined && !s.verified) {
      title = t("server.banner.confirm.title");
      detail = t("server.banner.confirm.detail");
    }
    byId("bandeau-serveur").hidden = !title;
    byId("bandeau-titre").textContent = title;
    byId("bandeau-detail").textContent = detail;
  }

  async chooseCa() {
    const error = byId("rejoindre-erreur");
    showError(error, null);
    try {
      byId("rejoindre-ac-nom").textContent = await api.chooseServerCa();
    } catch (e) {
      const err = /** @type {ApiError} */ (e);
      if (err.code !== "cancelled" && !this.hooks.onError(err)) showError(error, err.message);
    }
  }

  async joinLink() {
    const area = /** @type {HTMLTextAreaElement} */ (byId("lien-saisie"));
    const error = byId("lien-erreur");
    const button = /** @type {HTMLButtonElement} */ (byId("lien-envoyer"));
    if (!area.value.trim()) {
      showError(error, t("server.join.linkMissing"));
      area.focus();
      return;
    }
    showError(error, null);
    button.disabled = true;
    button.textContent = t("server.join.connecting");
    try {
      const r = await api.serverJoinLink(area.value);
      area.value = "";
      announce(
        r.account ? t("server.join.linkDoneAccount") : t("server.join.doneNoAccount"),
        8000,
      );
      await this.refresh();
      byId("connexion-synchroniser").focus();
    } catch (e) {
      const err = /** @type {ApiError} */ (e);
      if (!this.hooks.onError(err)) showError(error, err.message);
    } finally {
      button.disabled = false;
      button.textContent = t("server.join.withLink");
    }
  }

  async join() {
    const address = /** @type {HTMLInputElement} */ (byId("rejoindre-adresse"));
    const fp = /** @type {HTMLInputElement} */ (byId("rejoindre-empreinte"));
    const error = byId("rejoindre-erreur");
    const button = /** @type {HTMLButtonElement} */ (byId("rejoindre-envoyer"));
    if (!address.value.trim()) {
      showError(error, t("server.join.addressMissing"));
      address.focus();
      return;
    }
    if (!byId("rejoindre-ac-nom").textContent) {
      showError(error, t("server.join.caMissing"));
      byId("rejoindre-ac").focus();
      return;
    }
    showError(error, null);
    button.disabled = true;
    button.textContent = t("server.join.connecting");
    try {
      const r = await api.serverJoin(address.value, fp.value.trim() || null);
      address.value = "";
      fp.value = "";
      byId("rejoindre-ac-nom").textContent = "";
      if (r.verified) {
        announce(
          r.account ? t("server.join.doneAccount") : t("server.join.doneNoAccount"),
          8000,
        );
      } else {
        announce(t("server.join.saved"), 6000);
      }
      await this.refresh();
      byId(r.verified ? "connexion-synchroniser" : "confirmer-saisie").focus();
    } catch (e) {
      const err = /** @type {ApiError} */ (e);
      if (!this.hooks.onError(err)) showError(error, err.message);
    } finally {
      button.disabled = false;
      button.textContent = t("server.join.submit");
    }
  }

  async confirm() {
    const input = /** @type {HTMLInputElement} */ (byId("confirmer-saisie"));
    const error = byId("confirmer-erreur");
    if (!input.value.trim()) {
      showError(error, t("server.confirm.missing"));
      input.focus();
      return;
    }
    showError(error, null);
    try {
      const account = await api.serverConfirm(input.value);
      input.value = "";
      announce(
        account ? t("server.confirm.doneAccount") : t("server.confirm.doneNoAccount"),
        8000,
      );
      await this.refresh();
      byId("connexion-synchroniser").focus();
    } catch (e) {
      const err = /** @type {ApiError} */ (e);
      if (!this.hooks.onError(err)) showError(error, err.message);
    }
  }

  /** @param {boolean} [background] From the timer: no announcement, nothing moves. */
  async sync(background = false) {
    if (this.syncing) return;
    if (background && (!this.status?.joined || !this.status.verified)) return;
    this.syncing = true;
    if (!background) byId("connexion-resultat").hidden = true;
    this.render();
    try {
      const reports = await api.serverSync();
      this.syncError = null;
      const received = reports.reduce((n, r) => n + r.received, 0);
      const sent = reports.reduce((n, r) => n + r.sent, 0);
      const refused = reports.reduce((n, r) => n + r.refused, 0);
      const parts = [t("server.sync.result", { received: tp("server.sync.received", received), sent: tp("server.sync.sent", sent) })];
      if (refused) parts.push(tp("server.sync.refused", refused));
      if (reports.some((r) => !r.access)) parts.push(t("server.sync.accessRemoved"));
      const text = parts.join(" ");
      if (!background) {
        const box = byId("connexion-resultat");
        box.textContent = text;
        box.hidden = false;
        announce(text);
      }
    } catch (e) {
      const err = /** @type {ApiError} */ (e);
      if (this.hooks.onError(err)) return;
      if (err.code === "device_revoked") {
        // Revoked from another device (ADR 0089): the shared lockers are gone, the vault is
        // back to the Self mode; said once, then the screen shows the server as not joined.
        announce(err.message, 12000);
        this.syncError = null;
      } else {
        this.syncError = err;
      }
    } finally {
      this.syncing = false;
    }
    await this.refresh();
    await this.hooks.onChanged();
  }

  async exportIdentity() {
    try {
      const name = await api.exportServerIdentity();
      announce(t("server.identity.exported", { file: name }), 6000);
    } catch (e) {
      const err = /** @type {ApiError} */ (e);
      if (err.code !== "cancelled" && !this.hooks.onError(err)) announce(err.message, 6000);
    }
  }
}

/** Creation of a shared locker. */
class LockerDialog {
  /**
   * @param {ServerHooks} hooks
   * @param {(id: string) => Promise<string>} onCreated
   */
  constructor(hooks, onCreated) {
    this.hooks = hooks;
    this.onCreated = onCreated;
    this.dialog = /** @type {HTMLDialogElement} */ (byId("dialogue-casier"));
    this.name = /** @type {HTMLInputElement} */ (byId("casier-nom"));
    byId("form-casier").addEventListener("submit", (e) => {
      e.preventDefault();
      void this.create();
    });
    this.dialog.addEventListener("close", () => {
      this.name.value = "";
      showError(byId("casier-erreur"), null);
    });
  }

  open() {
    this.name.value = "";
    showError(byId("casier-erreur"), null);
    this.dialog.showModal();
    this.name.focus();
  }

  async create() {
    const error = byId("casier-erreur");
    const name = this.name.value.trim();
    if (!name) {
      showError(error, t("server.newLocker.nameMissing"));
      this.name.focus();
      return;
    }
    const button = /** @type {HTMLButtonElement} */ (byId("casier-creer"));
    button.disabled = true;
    button.textContent = t("server.newLocker.creating");
    try {
      const id = await api.createSharedLocker(name);
      this.dialog.close();
      announce(t("server.newLocker.created", { name: quoted(name) }));
      await this.onCreated(id);
    } catch (e) {
      const err = /** @type {ApiError} */ (e);
      if (this.hooks.onError(err)) this.dialog.close();
      else showError(error, err.message);
    } finally {
      button.disabled = false;
      button.textContent = t("server.newLocker.submit");
    }
  }
}

/** Members and roles of a shared locker. Every control follows what the core allows. */
class MembersDialog {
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
      const err = /** @type {ApiError} */ (e);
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
      const err = /** @type {ApiError} */ (e);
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
      const err = /** @type {ApiError} */ (e);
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
    try {
      const q = await api.quorumPrepare(locker, action, target?.member ?? null, role, quorum);
      /** @type {HTMLTextAreaElement} */ (byId("preparer-demande")).value = q.offer;
      // The request leaves through the server at once; the copy route stays open below.
      let sent = t("server.prepare.notSent");
      try {
        const state = await api.quorumSend(q.request);
        sent = state.queued > 0 ? t("server.prepare.queued") : t("server.prepare.sent");
      } catch (e) {
        if (this.hooks.onError(/** @type {ApiError} */ (e))) {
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
    } catch (e) {
      const err = /** @type {ApiError} */ (e);
      if (this.hooks.onError(err)) this.dialog.close();
      else showError(byId("preparer-erreur"), err.message);
    }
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
    try {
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
      byId("signer-detail").hidden = false;
      /** @type {HTMLButtonElement} */ (byId("signer-envoyer")).disabled = !d.can_sign;
      if (!d.can_sign) {
        showError(
          byId("signer-erreur"),
          t("server.sign.cannot"),
        );
      }
    } catch (e) {
      const err = /** @type {ApiError} */ (e);
      if (this.hooks.onError(err)) this.dialog.close();
      else showError(byId("signer-erreur"), err.message);
    }
  }

  async sign() {
    try {
      const token = await api.quorumApprove(this.input.value);
      /** @type {HTMLTextAreaElement} */ (byId("signer-accord")).value = token;
      byId("signer-resultat").hidden = false;
      byId("signer-copier").hidden = false;
      /** @type {HTMLButtonElement} */ (byId("signer-envoyer")).disabled = true;
      byId("signer-copier").focus();
      announce(t("server.sign.signed"));
    } catch (e) {
      const err = /** @type {ApiError} */ (e);
      if (this.hooks.onError(err)) this.dialog.close();
      else showError(byId("signer-erreur"), err.message);
    }
  }
}

/** Pending approval requests of this device, and approvals received (ADR 0044). */
class ApprovalsCard {
  /**
   * @param {ServerHooks} hooks
   * @param {() => void} onApplied
   */
  constructor(hooks, onApplied) {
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
      const err = /** @type {ApiError} */ (e);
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
      const err = /** @type {ApiError} */ (e);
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
      const err = /** @type {ApiError} */ (e);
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
    return h("tr", {}, [
      h("td", {}, [
        h("span", { text: actionText(q.action, this.who(q.target), q.role, q.quorum) }),
        h("span", { class: "refus", text: journey }),
        h("span", { class: "refus mono", text: t("server.approvals.ids", { request: q.request.slice(0, 8), locker: q.locker.slice(0, 8) }) }),
      ]),
      h("td", {}, [
        h("span", { text: t("server.approvals.progress", { counted: q.counted.length, required: q.required }) }),
        h("span", { class: "refus", text: met ? t("server.approvals.met") : tp("server.approvals.missing", q.required - q.counted.length) }),
        q.declined.length
          ? h("span", { class: "preuve-absente", text: t("server.approvals.declinedBy", { names: q.declined.map((m) => this.who(m)).join(", ") }) })
          : null,
      ]),
      h("td", {}, [met ? null : send, met ? null : " ", copy, " ", apply, " ", cancel, area]),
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
    try {
      const q = await api.quorumCollect(area.value);
      area.value = "";
      announce(
        q.counted.length >= q.required
          ? t("server.collect.met")
          : t("server.collect.progress", { counted: q.counted.length, required: q.required }),
        6000,
      );
      await this.load();
    } catch (e) {
      const err = /** @type {ApiError} */ (e);
      if (!this.hooks.onError(err)) showError(error, err.message);
    }
  }

  /** @param {QuorumRequest} q */
  async apply(q) {
    const ok = await confirmDialog(
      t("server.question", { what: actionText(q.action, this.who(q.target), q.role, q.quorum) }),
      t("server.apply.text"),
      t("server.approvals.apply"),
    );
    if (!ok) return;
    try {
      await api.quorumApply(q.request);
      announce(t("server.apply.done"));
      await this.load();
      this.onApplied();
    } catch (e) {
      const err = /** @type {ApiError} */ (e);
      if (!this.hooks.onError(err)) announce(err.message, 8000);
    }
  }

  /** @param {QuorumRequest} q */
  async cancel(q) {
    const ok = await confirmDialog(t("server.cancel.title"), t("server.cancel.text"), t("server.approvals.abandon"));
    if (!ok) return;
    try {
      await api.quorumCancel(q.request);
      await this.load();
    } catch (e) {
      const err = /** @type {ApiError} */ (e);
      if (!this.hooks.onError(err)) announce(err.message, 6000);
    }
  }
}

/** Quarantined operations of a shared locker (ADR 0045): an owner accepts or rejects them. */
class QuarantineDialog {
  /**
   * @param {ServerHooks} hooks
   * @param {() => Promise<void>} onDecided
   */
  constructor(hooks, onDecided) {
    this.hooks = hooks;
    this.onDecided = onDecided;
    this.dialog = /** @type {HTMLDialogElement} */ (byId("dialogue-quarantaine"));
    /** @type {string | null} */
    this.locker = null;
    this.name = "";
    /** @type {string | null} The current member, never offered to remove. */
    this.me = null;
    byId("quarantaine-accepter").addEventListener("click", () => void this.decide(true));
    byId("quarantaine-rejeter").addEventListener("click", () => void this.decide(false));
    this.dialog.addEventListener("close", () => this.wipe());
  }

  wipe() {
    this.locker = null;
    byId("quarantaine-lignes").replaceChildren();
    showError(byId("quarantaine-erreur"), null);
  }

  /** @param {string} locker @param {string} name */
  async open(locker, name) {
    this.locker = locker;
    this.name = name;
    byId("quarantaine-titre").textContent = t("server.quarantine.titleOf", { name: quoted(name) });
    if (!(await this.load())) return;
    if (!this.dialog.open) this.dialog.showModal();
  }

  /** @returns {Promise<boolean>} */
  async load() {
    if (!this.locker) return false;
    let q;
    try {
      q = await api.quarantineList(this.locker);
      if (this.me === null) this.me = (await api.serverIdentity()).member;
    } catch (e) {
      const err = /** @type {ApiError} */ (e);
      if (!this.hooks.onError(err)) announce(err.message, 6000);
      return false;
    }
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
    return h("tr", {}, [
      h("td", {}, [box]),
      h("td", {}, [
        h("span", { text: what }),
        h("span", { class: "refus mono", text: o.wall_ms ? t("server.quarantine.opWritten", { id: o.op_id.slice(0, 16), when: when(o.wall_ms) }) : `${o.op_id.slice(0, 16)}…` }),
      ]),
      h("td", { class: "mono", text: `${o.member.slice(0, 8)}…` }),
      h("td", { text: o.cause === "fork" ? t("server.quarantine.fork") : t("server.quarantine.duringRemoval") }),
      h("td", { text: when(o.due_ms) }),
      h("td", {}, [remove]),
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
    if (!ok || !this.locker) return;
    showError(byId("quarantaine-erreur"), null);
    try {
      await api.revokeRole(this.locker, member);
      announce(t("server.members.removed"));
      await this.load();
      await this.onDecided();
    } catch (e) {
      const err = /** @type {ApiError} */ (e);
      if (this.hooks.onError(err)) this.dialog.close();
      else showError(byId("quarantaine-erreur"), err.message);
    }
  }

  /** @param {boolean} accept */
  async decide(accept) {
    if (!this.locker) return;
    const ops = [...this.dialog.querySelectorAll("#quarantaine-lignes input:checked")].map((b) => /** @type {HTMLInputElement} */ (b).value);
    if (ops.length === 0) {
      showError(byId("quarantaine-erreur"), t("server.quarantine.noneChecked"));
      return;
    }
    showError(byId("quarantaine-erreur"), null);
    try {
      await api.quarantineDecide(this.locker, ops, accept);
      announce(accept ? tp("server.quarantine.accepted", ops.length) : tp("server.quarantine.rejected", ops.length));
      await this.load();
      await this.onDecided();
    } catch (e) {
      const err = /** @type {ApiError} */ (e);
      if (this.hooks.onError(err)) this.dialog.close();
      else showError(byId("quarantaine-erreur"), err.message);
    }
  }
}
