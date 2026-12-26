// @ts-check
// Quick search (ADR 0105): the window in its small format, shown by a system shortcut above
// what the user is doing. It is this same page, in a narrow window: a field, at most five
// answers, what can be done with the one chosen, and « Ouvrir Hirzla ». Nothing is written before the first letter, and a secret
// value never is.

import { api } from "./api.js";
import { asApiError, byId, h, showError } from "./dom.js";
import { t } from "./i18n.js";
import { comboOf, comboText, heldModifiers } from "./shortcuts.js";
import { bestMatches, copiedFirst, copyLabel, inline, subtitle } from "./vault.js";

/** @typedef {import("./api.js").Entry} Entry */
/** @typedef {import("./api.js").VaultInfo} VaultInfo */
/** @typedef {{ entry: Entry, place: string, vault: string | undefined, near: boolean }} Answer  `vault`: the one it comes from, when there are several. */

/** @typedef {"copy" | "fill" | "openSite" | "copyUsername" | "copyTotp"} Action  The names of `commands.js`, but for the first two. */

/** The class of the page in the small format. The application says it (`quick.rs`): the width
 * would not do, a larger text of the system makes the usual window as narrow. */
const SMALL = "petit";
/** @type {(() => void)[]} */
const changed = [];

/** Answers shown: they fit the window without scrolling. */
const MAX_ANSWERS = 5;

/** Types of secret that hold what a sign-in form asks for. */
const FILLED = ["password", "ssh_connection", "rdp_connection"];

/** Once no modifier is held: with ⌘ or Ctrl still down, the letters typed into the other
 * application would be commands there. @returns {Promise<void>} */
function released() {
  if (!held) return Promise.resolve();
  return new Promise((done) => {
    /** @param {KeyboardEvent} e */
    const up = (e) => {
      if (heldModifiers(e).length > 0) return;
      document.removeEventListener("keyup", up, true);
      done();
    };
    document.addEventListener("keyup", up, true);
  });
}

/** Whether the last key event left a modifier down. */
let held = false;
for (const name of /** @type {const} */ (["keydown", "keyup", "mousedown"])) {
  document.addEventListener(name, (e) => { held = heldModifiers(/** @type {KeyboardEvent} */ (e)).length > 0; }, true);
}
window.addEventListener("blur", () => { held = false; });

/** Time without a letter before the search runs (ms). */
const PAUSE_MS = 80;

/** Whether the window has the small format. */
export function isSmall() {
  return document.documentElement.classList.contains(SMALL);
}

/** @param {boolean} small  What the application says of the window. */
export function setFormat(small) {
  if (small === isSmall()) return;
  document.documentElement.classList.toggle(SMALL, small);
  for (const run of changed) run();
}

/** @param {() => void} run  Called when the window changes format. */
export function onFormat(run) {
  changed.push(run);
}

/**
 * @typedef {object} QuickHooks
 * @property {(e: import("./api.js").ApiError) => boolean} handles  Refusals that change the screen.
 * @property {() => VaultInfo[]} vaults
 * @property {(id: string) => Promise<void>} selectVault  Makes another vault the active one.
 * @property {(command: string) => string} keys  The keys of a command.
 * @property {() => boolean} fills  Whether this workstation can type into another application (ADR 0072).
 * @property {(ref: import("./api.js").SecretRef, title: string, what: import("./api.js").TypedWhat[]) => Promise<void>} fill
 * @property {(ref: import("./api.js").SecretRef) => Promise<Set<string> | null>} fields  Names of the fields a secret holds.
 */

export class QuickSearch {
  /** @param {QuickHooks} hooks */
  constructor(hooks) {
    this.hooks = hooks;
    this.field = /** @type {HTMLInputElement} */ (byId("rapide-saisie"));
    this.list = byId("rapide-liste");
    this.message = byId("rapide-message");
    this.error = byId("rapide-erreur");
    this.bar = byId("rapide-actions");
    /** @type {Set<string> | null} Names of the fields of the answer chosen, once known. */
    this.fields = null;
    /** @type {Answer[]} */
    this.answers = [];
    this.active = -1;
    /** What was last searched for. */
    this.query = "";
    /** What the answers shown were found for. */
    this.shownFor = "";
    this.timer = 0;
    this.token = 0;
    /** @type {Promise<void> | null} The search under way. */
    this.loading = null;
    /** An action is under way: one press, one action. */
    this.busy = false;
    this.field.addEventListener("input", () => {
      clearTimeout(this.timer);
      this.timer = window.setTimeout(() => void this.search(), PAUSE_MS);
    });
    this.field.addEventListener("keydown", (e) => this.key(e));
    byId("ecran-recherche").addEventListener("keydown", (e) => {
      const combo = comboOf(e);
      const action = combo && !e.repeat ? this.offered().find((a) => a !== "copy" && this.keyOf(a) === combo) : undefined;
      if (!action) return;
      e.preventDefault();
      void this.enter(action);
    });
    // The mouse leaves the keyboard in the field.
    this.bar.addEventListener("mousedown", (e) => e.preventDefault());
  }

  /** What is typed, for the usual window to go on with. */
  get typed() {
    return this.field.value;
  }

  focus() {
    this.field.focus();
  }

  /** Forgets what was typed and found. */
  wipe() {
    clearTimeout(this.timer);
    this.token += 1;
    this.loading = null;
    this.field.value = "";
    this.query = "";
    this.show([], "");
  }

  /** @param {KeyboardEvent} e */
  key(e) {
    if (e.isComposing) return;
    if (e.key === "Enter" && !e.metaKey && !e.ctrlKey && !e.altKey) {
      e.preventDefault();
      if (!e.repeat) void this.enter("copy");
    } else if (e.key === "ArrowDown" || e.key === "ArrowUp") {
      e.preventDefault();
      const n = this.answers.length;
      if (n > 0) this.choose(Math.max(0, Math.min(n - 1, this.active + (e.key === "ArrowDown" ? 1 : -1))));
    }
  }

  /** « nas » then Enter, typed fast, must not copy an answer of what was typed before, nor of
   * what is typed after. @param {Action} action */
  async enter(action) {
    const query = this.field.value.trim();
    if (query !== this.query) void this.search();
    await this.loading;
    if (this.shownFor === query && this.offered().includes(action)) await this.act(action);
    else if (this.shownFor === query && this.active >= 0 && action === "copy") showError(this.error, t("quick.nothingToCopy"));
  }

  /** @returns {Promise<void>} */
  search() {
    clearTimeout(this.timer);
    const run = this.read(this.field.value.trim()).finally(() => {
      if (this.loading === run) this.loading = null;
    });
    this.loading = run;
    return run;
  }

  /** @param {string} query */
  async read(query) {
    const token = ++this.token;
    this.query = query;
    if (!query) {
      this.show([], query);
      return;
    }
    const vaults = this.hooks.vaults();
    const several = vaults.length > 1;
    try {
      const [found, elsewhere] = await Promise.all([
        api.list(query, false),
        // A vault that does not answer is left out.
        several ? api.searchVaults(query).catch(() => []) : [],
      ]);
      if (token !== this.token) return;
      const best = bestMatches(found, elsewhere);
      const here = vaults.find((v) => v.active);
      /** @param {import("./api.js").Locker[] | undefined} lockers @param {Entry} e @param {string} vault */
      const place = (lockers, e, vault) => [lockers?.find((l) => l.id === e.locker)?.name, several ? vault : ""].filter(Boolean).join(" · ");
      /** @type {Answer[]} */
      const answers = best.entries.map((entry) => ({ entry, place: place(found.lockers, entry, here?.alias ?? ""), vault: here?.id, near: best.suggested }));
      for (const m of best.elsewhere) {
        answers.push(...m.entries.map((entry) => ({ entry, place: place(m.lockers, entry, m.alias), vault: m.vault, near: !!m.suggested })));
      }
      this.show(answers.slice(0, MAX_ANSWERS), query);
      if (answers.length === 0) this.say(t("list.emptySearch", { query }));
    } catch (e) {
      if (token !== this.token) return;
      this.show([], query);
      const err = asApiError(e);
      if (!this.hooks.handles(err)) showError(this.error, err.message);
    }
  }

  /** @param {string} text */
  say(text) {
    this.message.textContent = text;
    this.message.hidden = !text;
  }

  /** @param {Answer[]} answers @param {string} query  What they were found for. */
  show(answers, query) {
    this.answers = answers;
    this.shownFor = query;
    showError(this.error, null);
    this.say("");
    this.list.replaceChildren(
      ...(answers[0]?.near ? [h("li", { class: "groupe", role: "presentation", text: t("list.groupSuggested") })] : []),
      ...answers.map((a, n) => {
        const li = h("li", { id: `rapide-${n}`, class: "element", role: "option", "aria-selected": "false" }, [
          h("span", { class: "element-texte" }, [h("span", { class: "element-titre", text: a.entry.title }), h("span", { class: "element-sous", text: subtitle(a.entry) })]),
          h("span", { class: "rapide-lieu", text: a.place }),
        ]);
        li.addEventListener("click", () => {
          this.choose(n);
          this.field.focus();
        });
        li.addEventListener("dblclick", () => void this.copy(n));
        return li;
      }),
    );
    this.list.hidden = answers.length === 0;
    this.field.setAttribute("aria-expanded", String(answers.length > 0));
    // A near match is never chosen for the user: Enter must not copy a password nobody asked for.
    this.choose(answers.length > 0 && !answers[0].near ? 0 : -1);
  }

  /** @param {number} n */
  choose(n) {
    this.active = n;
    for (const [i, li] of [...this.list.querySelectorAll("[role=option]")].entries()) li.setAttribute("aria-selected", String(i === n));
    if (n >= 0) this.field.setAttribute("aria-activedescendant", `rapide-${n}`);
    else this.field.removeAttribute("aria-activedescendant");
    showError(this.error, null);
    this.fields = null;
    this.drawActions();
    void this.look();
  }

  /** Asks which fields the answer chosen holds: a TOTP code is offered only if there is one. The
   * core tells for the active vault only. */
  async look() {
    const answer = this.answers[this.active];
    if (answer?.entry.kind !== "password") return;
    if (answer.vault && !this.hooks.vaults().find((v) => v.id === answer.vault)?.active) return;
    const fields = await this.hooks.fields({ locker: answer.entry.locker, id: answer.entry.id });
    if (this.answers[this.active] !== answer) return;
    this.fields = fields;
    if (fields?.has("totp")) this.drawActions();
  }

  /** Copies what the answer is for, then the window goes. @param {number} n */
  async copy(n) {
    if (n !== this.active) this.choose(n);
    await this.act("copy");
  }

  /** What can be done with the answer chosen, in the order shown. @returns {Action[]} */
  offered() {
    const entry = this.answers[this.active]?.entry;
    if (!entry) return [];
    const first = copiedFirst(entry);
    /** @type {Action[]} */
    const list = [];
    if (first) list.push("copy");
    if (this.hooks.fills() && FILLED.includes(entry.kind)) list.push("fill");
    if (["password", "totp"].includes(entry.kind) && entry.hosts.length > 0) list.push("openSite");
    if (entry.username) list.push("copyUsername");
    if (first !== "totp" && this.fields?.has("totp")) list.push("copyTotp");
    return list;
  }

  /** Draws the actions of the answer chosen. */
  drawActions() {
    const answer = this.answers[this.active];
    const first = answer ? copiedFirst(answer.entry) : null;
    const held = this.bar.contains(document.activeElement) ? document.activeElement?.getAttribute("data-action") : null;
    this.bar.replaceChildren(
      ...this.offered().map((action) => {
        // i18n-keys: quick.do.
        const label = action === "copy" && first && first !== "password" ? t("quick.do.copyField", { field: inline(copyLabel(first)) }) : t(`quick.do.${action}`);
        const keys = comboText(this.keyOf(action)).replace(t("key.enter"), "↵");
        const b = h("button", { type: "button", class: `bouton bouton-petit${action === "copy" ? " bouton-principal" : " bouton-discret bouton-texte"}`, "data-action": action, title: keys }, [
          h("span", { text: label }),
          h("kbd", { class: "touche", "aria-hidden": "true", text: keys }),
        ]);
        b.addEventListener("click", () => void this.act(action));
        return b;
      }),
    );
    this.bar.hidden = this.bar.childElementCount === 0;
    // A longer language, or Windows key names: the keys give way first, and stay in the tooltips.
    this.bar.classList.remove("serre");
    this.bar.classList.toggle("serre", this.bar.scrollWidth > this.bar.clientWidth);
    if (!held) return;
    const same = this.bar.querySelector(`[data-action="${held}"]`);
    (same instanceof HTMLElement ? same : this.field).focus();
  }

  /** The keys of an action: those of the usual window, which the user may have changed. @param {Action} action */
  keyOf(action) {
    if (action === "copy") return "Enter";
    return action === "fill" ? "Mod+Enter" : this.hooks.keys(action);
  }

  /**
   * Does it, then the window goes; it stays, and says why, otherwise.
   * @param {Action} action
   */
  async act(action) {
    const answer = this.answers[this.active];
    if (!answer || this.busy) return;
    const field = action === "copyUsername" ? "username" : action === "copyTotp" ? "totp" : copiedFirst(answer.entry);
    if (action === "copy" && !field) {
      showError(this.error, t("quick.nothingToCopy"));
      return;
    }
    this.busy = true;
    showError(this.error, null);
    try {
      // First: the change of vault forgets the copy of the one before.
      if (answer.vault && !this.hooks.vaults().find((v) => v.id === answer.vault)?.active) await this.hooks.selectVault(answer.vault);
      const ref = { locker: answer.entry.locker, id: answer.entry.id };
      if (action === "fill") {
        await released();
        // The window goes by itself, unless there is something to warn of.
        await this.hooks.fill(ref, answer.entry.title, answer.entry.username ? ["username_password", "username", "password"] : ["password"]);
        return;
      }
      if (action === "openSite") await api.openSite(ref);
      else if (field === "totp") await api.totpCopy(ref, false);
      else if (field) await api.copyField(ref, field);
      await api.quickWindow("hide");
    } catch (e) {
      const err = asApiError(e);
      if (err.code === "not_found" && field) showError(this.error, t("record.noValue", { label: copyLabel(field) }));
      else if (!this.hooks.handles(err)) showError(this.error, err.message);
    } finally {
      this.busy = false;
    }
  }
}
