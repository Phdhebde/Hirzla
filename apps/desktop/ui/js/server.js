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
import { announce, asApiError, busy, byId, confirmDialog, h, icon, showError } from "./dom.js";
import { ApprovalsCard } from "./approvals.js";
import { MembersDialog } from "./members.js";
import { OrganisationPage } from "./organisation-page.js";
import { savePrefs } from "./prefs.js";
import { QuarantineView } from "./quarantine.js";
import { Sections } from "./sections.js";
import { grouped, quoted, ROLE_NAMES, timeOf, when } from "./server-common.js";
import { t, tp } from "./i18n.js";
import { avatar } from "./vault.js";

/** @typedef {import("./api.js").ApiError} ApiError */
/** @typedef {import("./api.js").ServerStatus} ServerStatus */
/** @typedef {import("./api.js").SharedLocker} SharedLocker */
/** @typedef {import("./server-common.js").ServerHooks} ServerHooks */

/** Refusals of a device revocation (ADR 0059), by error code. */
const REVOKE_DEVICE_REFUSALS = ["forbidden", "unsupported", "not_found"];

/** Reasons why the key log is suspect, by code of the core. */
const SUSPECT_REASONS = ["root", "shorter", "rule", "peer", "proof"];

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

export class ServerView {
  /** @param {ServerHooks} hooks */
  constructor(hooks) {
    this.hooks = hooks;
    /** @type {ServerStatus | null} */
    this.status = null;
    /** @type {ApiError | null} Refusal of the last synchronisation, kept until the next one. */
    this.syncError = null;
    this.syncing = false;
    this.sections = new Sections(byId("vue-serveur"), {
      onShow: () => this.quarantine?.wipe(),
      onBack: () => this.quarantine.back(),
    });
    this.members = new MembersDialog(hooks, () => void this.refresh());
    this.lockerDialog = new LockerDialog(hooks, async (id) => {
      await this.refresh();
      await this.hooks.onChanged();
      this.hooks.onNewLocker(id);
      return id;
    });
    this.approvals = new ApprovalsCard(hooks, () => void this.refresh(), (n) =>
      this.sections.mark("accords", n ? String(n) : "", n ? tp("server.approvals.toExamine", n) : ""),
    );
    this.members.onPrepare = (locker, action, target) => this.approvals.prepare.open(locker, action, target);
    this.quarantine = new QuarantineView(hooks, async () => {
      await this.refresh();
      await this.hooks.onChanged();
    });
    this.organisation = new OrganisationPage({
      onError: hooks.onError,
      onChanged: () => this.refreshState(),
      onJoin: () => hooks.onShow(),
    });
    /** The section that tells more about the alert strip. */
    this.concern = "";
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
    // A refusal is about what was sent: it goes away as soon as the entry changes.
    for (const [form, error] of [["form-lien", "lien-erreur"], ["form-rejoindre", "rejoindre-erreur"], ["form-confirmer", "confirmer-erreur"]]) {
      byId(form).addEventListener("input", () => showError(byId(error), null));
    }
    byId("rejoindre-ac").addEventListener("click", () => void this.chooseCa());
    byId("form-confirmer").addEventListener("submit", (e) => {
      e.preventDefault();
      void this.confirm();
    });
    for (const id of ["connexion-synchroniser", "bouton-synchroniser"]) {
      byId(id).addEventListener("click", () => void this.sync());
    }
    byId("etat-serveur").addEventListener("click", () => this.hooks.onShow());
    byId("bandeau-voir").addEventListener("click", () => this.hooks.onShow(this.concern));
    byId("identite-exporter").addEventListener("click", () => void this.exportIdentity());
    byId("form-nom").addEventListener("submit", (e) => {
      e.preventDefault();
      void this.saveName();
    });
    byId("casiers-nouveau").addEventListener("click", () => this.newLocker());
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
      const err = asApiError(e);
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
    await busy({ onError: this.hooks.onError, errorBox: byId("appareil-erreur") }, async () => {
      const peer = await api.enrolFetch(input.value);
      this.enrolDevice = peer.device;
      byId("appareil-empreinte").textContent = grouped(peer.fingerprint);
      byId("form-appareil").hidden = true;
      byId("appareil-trouve").hidden = false;
    });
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
      const err = asApiError(e);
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
    this.organisation.wipe();
    this.quarantine.wipe();
    this.enrolReset();
    this.sections.chosen = false;
    for (const id of ["connexion", "casiers", "accords", "appareils", "registre"]) this.sections.mark(id, "", "");
    byId("appareils-lignes").replaceChildren();
    byId("appareils-a-changer").hidden = true;
    byId("appareils-a-changer-liste").replaceChildren();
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

  /** After an action of the organisation panel, which reads itself again: the rest of the page. */
  async refreshState() {
    try {
      this.status = await api.serverStatus();
    } catch (e) {
      this.hooks.onError(asApiError(e));
      return;
    }
    this.render();
    await this.approvals.load();
  }

  /** Reads the state of the server mode from the core and shows it. */
  async refresh() {
    try {
      this.status = await api.serverStatus();
    } catch (e) {
      const err = asApiError(e);
      if (!this.hooks.onError(err)) announce(err.message, 6000);
      return;
    }
    this.render();
    this.hooks.onStatus(this.status);
    if (this.timer === null) this.schedule();
    if (this.status?.joined && this.status.verified) {
      await this.approvals.load();
      await this.organisation.load();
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
      const err = asApiError(e);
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
      const err = asApiError(e);
      if (!this.hooks.onError(err)) announce(err.message, 6000);
      return;
    }
    const active = devices.filter((d) => !d.revoked).length;
    this.sections.mark("appareils", String(active), t("server.devices.title"));
    byId("appareils-lignes").replaceChildren(
      ...devices.map((d) => {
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
        return h("li", { class: d.revoked ? "rang rang-passe" : "rang" }, [
          icon(d.this_device ? "ecran" : "appareil"),
          h("div", { class: "rang-texte" }, [
            h("p", { class: "rang-nom", text: title }),
            h("p", { class: "rang-sous" }, [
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
    await busy({ onError: this.hooks.onError, onRefusal: (err) => announce(err.message, 6000) }, async () => {
      const id = await api.serverIdentity();
      byId("identite-membre").textContent = id.member;
      byId("identite-empreinte").textContent = grouped(id.fingerprint);
      byId("identite-poste").textContent = id.device;
      byId("identite-code").textContent = grouped(id.control_code);
      /** @type {HTMLInputElement} */ (byId("identite-nom")).value = id.name ?? "";
    });
  }

  /** Inscribes the display name typed, or withdraws it when empty (ADR 0069). */
  async saveName() {
    const input = /** @type {HTMLInputElement} */ (byId("identite-nom"));
    const error = byId("identite-nom-erreur");
    showError(error, null);
    const onRefusal = (/** @type {ApiError} */ err) => showError(error, err.code === "invalid" ? t("server.name.invalid") : err.message);
    await busy({ onError: this.hooks.onError, onRefusal }, async () => {
      await api.profileSet(input.value);
      announce(input.value.trim() ? t("server.name.saved") : t("server.name.removed"), 6000);
      await this.loadIdentity();
    });
  }

  /** Whether this device is joined to a server whose fingerprint was confirmed. */
  get verified() {
    return !!this.status?.joined && !!this.status.verified;
  }

  /** Creates a shared locker. */
  newLocker() {
    this.lockerDialog.open();
  }

  render() {
    const s = this.status;
    const joined = !!s?.joined;
    const verified = joined && !!s?.verified;
    byId("form-nom").hidden = !verified;
    this.sections.allow(!s ? [] : !joined ? ["rejoindre", "identite"] : !verified ? ["confirmer", "identite"] : ["connexion", "casiers", "accords", "appareils", "registre", "identite"]);
    byId("bouton-synchroniser").hidden = !verified;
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
    byId("casiers-lignes").replaceChildren(...s.lockers.map((l, i) => this.lockerRow(l, i)));
    this.renderMarks(s);
  }

  /** What needs a look, next to the names of the sections. @param {ServerStatus} s */
  renderMarks(s) {
    this.sections.mark("connexion", "", this.syncError ? this.syncErrorTitle() : "", true);
    const lost = s.lockers.filter((l) => !l.access).length;
    const waiting = s.lockers.reduce((n, l) => n + (l.access ? l.quarantined : 0), 0);
    if (lost || s.lockers.some((l) => l.frozen)) {
      this.sections.mark("casiers", "", lost ? tp("server.banner.lost.title", lost) : t("server.locker.frozen"), true);
    } else this.sections.mark("casiers", waiting ? String(waiting) : "", waiting ? tp("server.locker.quarantined", waiting) : "");
    const alerts = s.keylog?.alerts.length ?? 0;
    this.sections.mark("registre", "", s.keylog?.suspect ? t("server.keylog.suspect") : alerts ? tp("server.banner.alerts", alerts) : "", true);
  }

  /** @param {SharedLocker} l @param {number} rank */
  lockerRow(l, rank) {
    /** @type {string[]} */
    const notes = [];
    if (l.unsent) notes.push(tp("server.locker.unsent", l.unsent));
    if (l.pending) notes.push(tp("server.locker.pending", l.pending));
    const alert = (/** @type {string} */ text) =>
      h("span", { class: "etat etat-alerte etat-nu" }, [h("span", { class: "forme forme-triangle", "aria-hidden": "true" }), text]);
    const state = !l.access
      ? alert(t("server.accessLost"))
      : l.frozen
        ? alert(t("server.locker.frozen"))
        : notes.length || !l.quarantined
          ? h("span", { class: "rang-sous", text: notes.length ? notes.join(", ") : t("server.locker.upToDate") })
          : null;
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
        h("button", { class: "bouton bouton-secondaire bouton-petit", type: "button", text: tp("server.locker.quarantined", l.quarantined) })
      );
      quarantine.setAttribute("aria-label", t("server.quarantine.titleOf", { name }));
      quarantine.addEventListener("click", () => void this.quarantine.open(l.id, name));
    }
    return h("li", { class: "rang" }, [
      avatar(name, rank),
      h("div", { class: "rang-texte" }, [
        h("p", { class: "rang-nom", text: name }),
        h("p", { class: "rang-sous", text: t("server.locker.role", { role: l.role ? ROLE_NAMES[l.role] : t("server.locker.noRole") }) }),
      ]),
      state,
      quarantine,
      members,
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
    this.concern = "";
    const lost = s?.lockers.filter((l) => !l.access) ?? [];
    const frozen = s?.lockers.filter((l) => l.access && l.frozen) ?? [];
    if (s?.keylog?.suspect) {
      this.concern = "registre";
      title = t("server.banner.suspect.title");
      detail = t("server.banner.suspect.detail");
    } else if (frozen.length > 0) {
      const names = frozen.map((l) => quoted(l.name ?? l.id.slice(0, 8))).join(", ");
      this.concern = "casiers";
      title = t("server.banner.frozen.title");
      detail = t("server.banner.frozen.detail", { names });
    } else if (s?.keylog && s.keylog.alerts.length > 0) {
      const [first] = alertText(s.keylog.alerts[0]);
      this.concern = "registre";
      title = t("server.banner.alert.title", { title: first });
      detail = s.keylog.alerts.length > 1 ? tp("server.banner.alerts", s.keylog.alerts.length) : t("server.banner.warnAdmin");
    } else if (lost.length > 0) {
      const names = lost.map((l) => quoted(l.name ?? l.id.slice(0, 8))).join(", ");
      this.concern = "casiers";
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
      const err = asApiError(e);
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
    const labels = /** @type {[string, string]} */ ([t("server.join.connecting"), t("server.join.withLink")]);
    await busy({ onError: this.hooks.onError, button, labels, errorBox: error }, async () => {
      const r = await api.serverJoinLink(area.value);
      area.value = "";
      announce(
        r.account ? t("server.join.linkDoneAccount") : t("server.join.doneNoAccount"),
        8000,
      );
      await this.refresh();
      byId("connexion-synchroniser").focus();
    });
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
    const labels = /** @type {[string, string]} */ ([t("server.join.connecting"), t("server.join.submit")]);
    await busy({ onError: this.hooks.onError, button, labels, errorBox: error }, async () => {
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
    });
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
    await busy({ onError: this.hooks.onError, errorBox: error }, async () => {
      const account = await api.serverConfirm(input.value);
      input.value = "";
      announce(
        account ? t("server.confirm.doneAccount") : t("server.confirm.doneNoAccount"),
        8000,
      );
      await this.refresh();
      byId("connexion-synchroniser").focus();
    });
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
      const err = asApiError(e);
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
      const err = asApiError(e);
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
    const labels = /** @type {[string, string]} */ ([t("server.newLocker.creating"), t("server.newLocker.submit")]);
    await busy({ onError: this.hooks.onError, button, labels, dialog: this.dialog, errorBox: error }, async () => {
      const id = await api.createSharedLocker(name);
      this.dialog.close();
      announce(t("server.newLocker.created", { name: quoted(name) }));
      await this.onCreated(id);
    });
  }
}
