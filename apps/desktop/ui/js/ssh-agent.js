// @ts-check
// The questions and the messages of the SSH agent (ADR 0109): a client opened by Hirzla asks
// for a key of the vault. The Rust process checked the session; the user says yes or no here.
// No key and no signature ever comes to the page.

import { api } from "./api.js";
import { announce, byId, fillText, h } from "./dom.js";
import { t } from "./i18n.js";

/** @typedef {import("./api.js").SshNotice} SshNotice */

export class SshAgent {
  constructor() {
    this.dialog = /** @type {HTMLDialogElement} */ (byId("dialogue-ssh"));
    this.message = /** @type {HTMLDialogElement} */ (byId("dialogue-ssh-avis"));
    this.remember = /** @type {HTMLInputElement} */ (byId("ssh-ne-plus"));
    this.save = /** @type {HTMLInputElement} */ (byId("ssh-enregistrer"));
    /** The question shown. @type {number | null} */
    this.asked = null;
    /** Messages that wait for the one shown to be read. @type {{ notice: SshNotice, title: string }[]} */
    this.waiting = [];
    byId("form-ssh").addEventListener("submit", (e) => {
      const button = /** @type {HTMLButtonElement | null} */ (/** @type {SubmitEvent} */ (e).submitter);
      this.answer(button?.value === "oui");
    });
    this.dialog.addEventListener("cancel", () => this.answer(false));
    // However else it closed, it is a refusal. This event comes late: by then the next question
    // may be on screen, and is not answered.
    this.dialog.addEventListener("close", () => {
      if (!this.dialog.open) this.answer(false);
    });
    this.message.addEventListener("close", () => {
      const next = this.waiting.shift();
      if (next) this.tell(next.notice, next.title);
    });
  }

  /** Listens to the agent. */
  watch() {
    return api.sshWatch((event) => {
      if (event.kind === "ask") this.ask(event.id, event.question);
      else if (event.kind === "closed") this.closed(event.id, event.expired);
      else this.tell(event.notice, event.title);
    });
  }

  /** @param {number} id @param {import("./api.js").SshQuestion} question */
  ask(id, question) {
    if (this.dialog.open) this.dialog.close();
    fillText(byId("ssh-phrase"), t("ssh.ask.sentence"), {
      program: h("strong", { text: question.program || t("ssh.ask.program") }),
      key: h("strong", { text: question.key }),
      connection: h("strong", { text: question.connection }),
    });
    byId("ssh-empreinte").textContent = question.fingerprint;
    byId("ssh-inconnue").hidden = question.known;
    byId("ssh-enregistrer-ligne").hidden = question.known;
    const path = byId("ssh-chemin");
    path.textContent = question.path;
    path.hidden = question.path === "";
    this.remember.checked = false;
    this.save.checked = false;
    this.asked = id;
    this.dialog.showModal();
  }

  /** @param {boolean} allow */
  answer(allow) {
    const id = this.asked;
    if (id === null) return;
    this.asked = null;
    void api.sshAnswer(id, allow, allow && this.remember.checked, allow && this.save.checked).catch(() => {});
  }

  /** The question is over, answered or not. @param {number} id @param {boolean} expired */
  closed(id, expired) {
    if (this.asked === id) {
      this.asked = null;
      this.dialog.close();
    }
    if (expired) announce(t("ssh.ask.expired"), 6000);
  }

  /** @param {SshNotice} notice @param {string} title */
  tell(notice, title) {
    if (this.message.open) {
      if (!this.waiting.some((w) => w.notice === notice && w.title === title)) this.waiting.push({ notice, title });
      return;
    }
    // i18n-keys: ssh.notice.
    byId("ssh-avis-titre").textContent = t(`ssh.notice.${notice}.title`);
    byId("ssh-avis-texte").textContent = t(`ssh.notice.${notice}.text`, { title });
    this.message.showModal();
  }

  /** The vault is locked: no title stays. The dialogs are closed by the caller. */
  wipe() {
    this.waiting = [];
    this.answer(false);
    if (this.dialog.open) this.dialog.close();
    if (this.message.open) this.message.close();
    for (const id of ["ssh-phrase", "ssh-empreinte", "ssh-chemin", "ssh-avis-texte"]) byId(id).replaceChildren();
  }
}
