// @ts-check
// Typing a field into another application (ADR 0072). The page names the secret and what
// to type; the value never comes here. The Rust process steps aside, finds the application
// that takes the keyboard, and comes back with its name for the warning below, unless the
// user asked not to be warned for that application.

import { api } from "./api.js";
import { announce, asApiError, byId, fillText, h, showError } from "./dom.js";
import { t } from "./i18n.js";

/** @typedef {import("./api.js").TypedWhat} TypedWhat */
/** @typedef {import("./api.js").SecretRef} SecretRef */

/** What can be typed, in the order offered. Its label and the words of the warning are the
 * catalog keys `autotype.choice.<what>` and `autotype.words.<what>`. */
/** @type {TypedWhat[]} */
const CHOICES = ["username_password", "password", "username", "ssh_passphrase", "notes"];

/** `null` until asked; then whether this workstation can type into another application. */
/** @type {boolean | null} */
let available = null;

/** Asks once whether typing is available here. */
export async function loadAutoType() {
  if (available !== null) return available;
  try {
    available = await api.autoTypeAvailable();
  } catch {
    available = false;
  }
  return available;
}

export class AutoType {
  /** @param {(e: import("./api.js").ApiError) => boolean} onError  Handles a locked vault or a lost core. */
  constructor(onError) {
    this.onError = onError;
    this.dialog = /** @type {HTMLDialogElement} */ (byId("dialogue-saisie"));
    /** @type {SecretRef | null} */
    this.ref = null;
    this.title = "";
    /** @type {TypedWhat} */
    this.what = "password";
    this.busy = false;
    /** From the quick search, which knows the application already: straight to the warning. */
    this.direct = false;
    byId("form-saisie").addEventListener("submit", (e) => {
      e.preventDefault();
      void this.next();
    });
    byId("saisie-choix-direct").addEventListener("change", () => this.sentence());
    byId("saisie-annuler").addEventListener("click", () => this.dialog.close());
    this.dialog.addEventListener("close", () => {
      // Whatever closed the dialog, nothing stays waiting on the other side.
      void api.autoTypeCancel().catch(() => {});
      this.ref = null;
    });
  }

  /** Whether this workstation can type, as far as it is known. */
  get available() {
    return available === true;
  }

  /**
   * What a record types when asked, or null when typing is not available or nothing can be typed.
   * @param {SecretRef} ref
   * @param {string} title
   * @param {TypedWhat[]} offered
   * @returns {(() => void) | null}
   */
  offer(ref, title, offered) {
    return available && offered.length > 0 ? () => this.open(ref, title, offered) : null;
  }

  /**
   * @param {SecretRef} ref
   * @param {string} title
   * @param {TypedWhat[]} offered
   */
  open(ref, title, offered) {
    this.ref = ref;
    this.title = title;
    this.direct = false;
    this.step("choice");
    showError(byId("saisie-erreur"), null);
    this.choices("saisie-choix", offered);
    this.dialog.showModal();
  }

  /**
   * From the quick search (ADR 0105): types into the window the shortcut was pressed in.
   * Resolves once the keys were sent, the warning is shown, or macOS is to be asked first.
   * @param {SecretRef} ref
   * @param {string} title
   * @param {TypedWhat[]} offered  The first one, unless the user chooses in the warning.
   */
  async fill(ref, title, offered) {
    if (this.dialog.open) return;
    this.ref = ref;
    this.title = title;
    this.direct = true;
    this.what = offered[0];
    showError(byId("saisie-erreur"), null);
    const r = await api.autoTypePrepare(ref, this.what);
    if (r.typed) return;
    this.choices("saisie-choix-direct", offered);
    this.found(r);
    this.dialog.showModal();
    byId("saisie-valider").focus();
  }

  /** @param {string} id @param {TypedWhat[]} offered */
  choices(id, offered) {
    byId("saisie-quoi-direct").hidden = !this.direct || offered.length < 2;
    for (const other of ["saisie-choix", "saisie-choix-direct"]) byId(other).replaceChildren();
    byId(id).replaceChildren(
      ...CHOICES.filter((what) => offered.includes(what)).map((what, i) =>
        // i18n-keys: autotype.choice.
        h("label", { class: "case" }, [h("input", { type: "radio", name: "saisie-quoi", value: what, checked: i === 0 }), ` ${t(`autotype.choice.${what}`)}`]),
      ),
    );
  }

  /** What is chosen in the step shown. */
  chosen() {
    const at = /** @type {HTMLInputElement | null} */ (this.dialog.querySelector("input[name=saisie-quoi]:checked"));
    return /** @type {TypedWhat | undefined} */ (at?.value);
  }

  /** @param {"choice" | "permission" | "warning"} step  The warning names the application. */
  step(step) {
    byId("saisie-etape-choix").hidden = step !== "choice";
    byId("saisie-etape-autorisation").hidden = step !== "permission";
    byId("saisie-etape-avertissement").hidden = step !== "warning";
    byId("saisie-valider").textContent = step === "warning" ? t("autotype.type") : step === "permission" ? t("autotype.permissionOpen") : t("common.continue");
  }

  async next() {
    if (!this.ref || this.busy) return;
    const error = byId("saisie-erreur");
    showError(error, null);
    this.busy = true;
    try {
      if (!byId("saisie-etape-autorisation").hidden) {
        // The settings of the system open; the user starts again once the consent is given.
        await api.autoTypePermission();
        this.dialog.close();
      } else if (byId("saisie-etape-avertissement").hidden) {
        const chosen = this.chosen();
        if (!chosen) return;
        this.what = chosen;
        const r = await api.autoTypePrepare(this.ref, this.what);
        if (r.typed) return this.done(r.target.name);
        this.found(r);
      } else {
        const remember = /** @type {HTMLInputElement} */ (byId("saisie-ne-plus"));
        const name = byId("saisie-application").textContent ?? "";
        await api.autoTypeConfirm(remember.checked && !remember.disabled, this.chosen() ?? this.what);
        // The page of the small window is read again: nothing to say there.
        if (this.direct) this.dialog.close();
        else this.done(name);
      }
    } catch (e) {
      const err = asApiError(e);
      // A refusal after the warning ends that attempt: back to the first step.
      if (this.direct) byId("saisie-valider").textContent = t("autotype.type");
      else this.step("choice");
      if (err.code === "not_found") showError(error, t("autotype.empty"));
      else if (!this.onError(err)) showError(error, err.message);
      else this.dialog.close();
      if (this.direct) void this.again();
    } finally {
      this.busy = false;
    }
  }

  /** After a refusal in the small window: the same warning is asked for again, for the next try. */
  async again() {
    const ref = this.ref;
    if (ref && this.dialog.open) await api.autoTypePrepare(ref, this.what).catch(() => this.dialog.close());
  }

  /** What will be typed, as chosen now. */
  sentence() {
    const what = (this.direct && this.chosen()) || this.what;
    // i18n-keys: autotype.words.
    const words = CHOICES.includes(what) ? t(`autotype.words.${what}`) : t("autotype.wordsValue");
    fillText(byId("saisie-phrase"), t("autotype.warning"), {
      what: h("strong", { text: words }),
      title: h("span", { text: this.title }),
    });
  }

  /**
   * The application is known: the warning, or first what macOS is about to ask.
   * @param {import("./api.js").AutoTypePrepared} r
   */
  found(r) {
    if (r.allowed) return this.warn(r.target);
    fillText(byId("saisie-autorisation-pourquoi"), t("autotype.permissionWhy"), {
      name: h("strong", { text: r.target.name }),
    });
    this.step("permission");
    byId("saisie-valider").focus();
  }

  /** @param {import("./api.js").AutoTypeTarget} target */
  warn(target) {
    this.sentence();
    byId("saisie-application").textContent = target.name;
    byId("saisie-application").title = target.path;
    const path = byId("saisie-chemin");
    path.textContent = target.path;
    path.hidden = target.path === "";
    const window = byId("saisie-fenetre");
    window.textContent = target.title ? t("autotype.window", { title: target.title }) : "";
    window.hidden = target.title === "";
    byId("saisie-terminal").hidden = !target.terminal;
    byId("saisie-navigateur").hidden = !target.browser;
    const remember = /** @type {HTMLInputElement} */ (byId("saisie-ne-plus"));
    remember.checked = false;
    remember.disabled = !target.can_remember;
    byId("saisie-ne-plus-ligne").hidden = !target.can_remember;
    this.step("warning");
    byId("saisie-valider").focus();
  }

  /** @param {string} name */
  done(name) {
    this.dialog.close();
    announce(t("autotype.done", { name }), 6000);
  }
}
