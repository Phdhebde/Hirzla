// @ts-check
// The « Organisation » screen (ADR 0086, docs/api-locale.md § 27.5): the kind of this account,
// the policy locker, the rules applied and, for an owner of the policy locker, the accounts and
// the policy. The same file serves the desktop and the Android application (the test
// `both_interfaces_share_their_common_modules` compares them): it draws itself inside one
// element and receives from its application what differs (`Kit`).
//
// The core applies the rules; this screen only shows what it answers. The names of the rules,
// their values and the form of a policy come from Rust (`hirzla-screens`), in the language of
// the interface.

import { formatDate, t, tp } from "./i18n.js";

/**
 * @typedef {{ key: number, name: string, value: string }} RuleLine
 * @typedef {{ name: string, rules: RuleLine[] }} KindLines
 * @typedef {{ auto_lock_max_s: number | null, clipboard_clear_max_s: number | null, lock_on_sleep: boolean,
 *   lock_on_session_lock: boolean, export: boolean, methods: number[] | null, forced: number[] }} OrgLimits
 * @typedef {"internal" | "contractor" | "machine" | "unknown"} AccountKind
 * @typedef {{ id: string, fingerprint: string, verified: boolean }} PolicyLocker
 * @typedef {{ kind: AccountKind, kind_name: string, not_after_ms: number | null, locker: PolicyLocker | null,
 *   received: boolean, rules: (RuleLine & { local: string | null })[], not_applied: string | null,
 *   alerts: string[], limits: OrgLimits, owner: boolean }} OrgOverview
 * @typedef {{ member: string, name: string | null, fingerprint: string | null, me: boolean, kind: AccountKind,
 *   kind_name: string, not_after_ms: number | null, published: boolean, expired: boolean, lockers: number }} OrgAccount
 * @typedef {{ id: string, label: string, help: string | null, input: "choice" | "set" | "text",
 *   options: { value: string, label: string }[], value: string[],
 *   when: { field: string, value: string } | null }} PolicyField
 * @typedef {{ kind: AccountKind, name: string, fields: PolicyField[], kept: string | null }} KindForm
 * @typedef {{ kind: AccountKind, values: Record<string, string[]> }} KindValues
 * @typedef {{ request: string, counted: number, required: number, declined: number, sent: boolean,
 *   rules: KindLines[] }} PolicyProposal
 * @typedef {{ request: string, locker: string, issuer_name: string | null, issuer: string,
 *   issuer_fingerprint: string | null, issuer_verified: boolean, can_sign: boolean, rules: KindLines[] }} PolicyReceived
 * @typedef {{ accounts: OrgAccount[], owners: number, form: KindForm[], proposals: PolicyProposal[],
 *   received: PolicyReceived[] }} OrgManagement
 * @typedef {"send" | "apply" | "cancel"} ProposalStep
 */

/**
 * The commands of the application, all `org_…`.
 * @typedef {object} OrgApi
 * @property {() => Promise<OrgOverview | null>} overview
 * @property {() => Promise<PolicyLocker>} create
 * @property {(fingerprint: string) => Promise<void>} confirm
 * @property {() => Promise<OrgManagement>} management
 * @property {(text: string) => Promise<OrgAccount[]>} find  By display name or identifier.
 * @property {(member: string, kind: AccountKind, notAfterMs: number | null) => Promise<void>} setKind
 * @property {(member: string) => Promise<{ removed: number, left: number }>} removeExpired
 * @property {(kinds: KindValues[]) => Promise<PolicyProposal>} propose
 */

/**
 * The approvals of a policy, for an application without an approvals card of its own.
 * @typedef {object} OrgApprovals
 * @property {(locker: string, request: string, accept: boolean) => Promise<void>} respond
 * @property {(request: string, step: ProposalStep) => Promise<void>} proceed
 */

/** A part of the screen, for an application that shows one at a time. @typedef {"rules" | "locker" | "accounts" | "policy"} OrgPart */

/**
 * What differs from one application to the other.
 * @typedef {object} Kit
 * @property {OrgApi} api
 * @property {(title: string, text: string, button: string, danger?: boolean) => Promise<boolean>} confirm
 * @property {(text: string) => void} announce
 * @property {(e: unknown) => string | null} refusal  The sentence to show, or null when the
 *   application already dealt with it (locked vault, lost core).
 * @property {OrgApprovals | null} approvals  Approvals handled here; null on the desktop, where
 *   they have their own card.
 * @property {(o: OrgOverview | null) => void} [onOverview]  A new state was read.
 * @property {() => Promise<void>} [onChanged]  An action changed something the rest shows.
 */

/** Keys of the rules (`Rules`, ADR 0086 § 3) an application tests by itself. */
export const RULE = Object.freeze({ autoLock: 1, onSleep: 2, onSession: 3, methods: 4, clipboard: 5, export: 10 });

const KINDS = /** @type {AccountKind[]} */ (["internal", "contractor", "machine"]);

/**
 * An element: text and attributes only, never HTML.
 * @param {string} tag @param {Record<string, string | boolean | null>} [attrs]
 * @param {(Node | string | null)[]} [children]
 */
function el(tag, attrs = {}, children = []) {
  const e = document.createElement(tag);
  for (const [k, v] of Object.entries(attrs)) {
    if (v === null || v === false) continue;
    if (k === "text") e.textContent = String(v);
    else e.setAttribute(k, v === true ? "" : v);
  }
  for (const c of children) if (c !== null) e.append(c);
  return e;
}

/** @param {string} text @param {string} look @param {() => void} run */
function button(text, look, run) {
  const b = /** @type {HTMLButtonElement} */ (el("button", { type: "button", class: `bouton ${look}`, text }));
  b.addEventListener("click", run);
  return b;
}

/** @param {string} text */
const note = (text) => el("p", { class: "org-note", text });

/** @param {string} label @param {HTMLElement} control @param {string | null} [help] */
function field(label, control, help = null) {
  return el("label", { class: "champ" }, [
    el("span", { class: "champ-libelle", text: label }),
    control,
    help ? el("span", { class: "org-note", text: help }) : null,
  ]);
}

/** @param {{ value: string, label: string }[]} options @param {string} value */
function select(options, value) {
  const s = /** @type {HTMLSelectElement} */ (el("select", { class: "saisie" }));
  s.append(...options.map((o) => el("option", { value: o.value, text: o.label })));
  s.value = value;
  return s;
}

/** A fingerprint in groups of five characters. @param {string | null} fp */
const groups = (fp) => (fp ?? "").replace(/(.{5})(?=.)/g, "$1 ");

/** @param {number} ms */
const day = (ms) => formatDate(ms, { dateStyle: "long" });

/** The value of a date field for a moment, in local time. @param {number | null} ms */
function dateValue(ms) {
  if (ms === null) return "";
  const d = new Date(ms);
  const two = (/** @type {number} */ n) => String(n).padStart(2, "0");
  return `${d.getFullYear()}-${two(d.getMonth() + 1)}-${two(d.getDate())}`;
}

/** The end of the day chosen, in local time: an account lasts through its last day. @param {string} value */
export function endOfDay(value) {
  const m = /^(\d{4})-(\d{2})-(\d{2})$/.exec(value);
  return m ? new Date(Number(m[1]), Number(m[2]) - 1, Number(m[3]), 23, 59, 59, 999).getTime() : null;
}

/** A name, or the start of the identifier. @param {string | null} name @param {string} id */
const label = (name, id) => name || `${id.slice(0, 8)}…`;

/**
 * Rules, one line each: the name, then its value.
 * @param {(RuleLine & { local?: string | null })[]} rules
 */
function ruleList(rules) {
  return el(
    "ul",
    { class: "org-regles" },
    rules.map((r) =>
      el("li", {}, [
        el("span", { class: "org-regle-nom", text: r.name }),
        el("span", { class: "visuellement-cache", text: ", " }),
        el("span", { class: "org-regle-valeur", text: r.value }),
        r.local ? el("span", { class: "org-note", text: t("org.imposedOver", { value: r.local }) }) : null,
      ]),
    ),
  );
}

/**
 * A policy in plain words, kind by kind: what an approver reads before signing.
 * @param {KindLines[]} kinds
 */
export function policyText(kinds) {
  return el(
    "div",
    { class: "org-politique" },
    kinds.map((k) =>
      el("div", {}, [
        el("p", { class: "org-type", text: k.name }),
        k.rules.length ? ruleList(k.rules) : note(t("org.noConstraint")),
      ]),
    ),
  );
}

/** One account kind and its deadline, to choose. */
class KindInput {
  /** @param {AccountKind} kind @param {number | null} notAfterMs */
  constructor(kind, notAfterMs) {
    // i18n-keys: org.kindName.
    this.kind = select(KINDS.map((k) => ({ value: k, label: t(`org.kindName.${k}`) })), kind === "unknown" ? "contractor" : kind);
    this.date = /** @type {HTMLInputElement} */ (el("input", { type: "date", class: "saisie", min: dateValue(Date.now()) }));
    this.date.value = dateValue(notAfterMs);
    this.dateField = field(t("org.deadlineField"), this.date);
    // An internal account has no deadline (§ 27.2).
    const follow = () => (this.dateField.hidden = this.kind.value === "internal");
    this.kind.addEventListener("change", follow);
    follow();
    this.node = el("div", { class: "org-champs" }, [field(t("org.kind"), this.kind), this.dateField]);
  }

  /** @returns {[AccountKind, number | null]} */
  value() {
    const kind = /** @type {AccountKind} */ (this.kind.value);
    return [kind, kind === "internal" ? null : endOfDay(this.date.value)];
  }
}

/** The rules of the three account kinds, to change. */
class PolicyForm {
  /** @param {KindForm[]} kinds */
  constructor(kinds) {
    /** @type {{ kind: AccountKind, read: () => Record<string, string[]> }[]} */
    this.kinds = [];
    const boxes = kinds.map((k) => this.kindNode(k));
    // One account kind at a time; the three are proposed together.
    const names = kinds.map((k) => /** @type {HTMLButtonElement} */ (el("button", { type: "button", class: "org-choix", text: k.name })));
    const show = (/** @type {number} */ at) => {
      boxes.forEach((b, i) => (b.hidden = i !== at));
      names.forEach((n, i) => n.setAttribute("aria-pressed", String(i === at)));
    };
    names.forEach((n, i) => n.addEventListener("click", () => show(i)));
    show(0);
    this.node = el("div", { class: "org-politique" }, [
      el("div", { class: "org-choix-groupe", role: "group", "aria-label": t("org.kind") }, names),
      ...boxes,
    ]);
  }

  /** @param {KindForm} k */
  kindNode(k) {
    /** @type {Map<string, () => string[]>} */
    const readers = new Map();
    /** @type {(() => void)[]} */
    const follow = [];
    const nodes = k.fields.map((f) => {
      const { node, read } = this.fieldNode(f);
      readers.set(f.id, read);
      const when = f.when;
      if (when) follow.push(() => (node.hidden = readers.get(when.field)?.()[0] !== when.value));
      // A field that no longer says what the policy in force says is marked.
      const before = read().join();
      const mark = el("span", { class: "org-modifie", text: t("org.changed") });
      node.querySelector(".champ-libelle")?.append(mark);
      follow.push(() => (mark.hidden = read().join() === before));
      return node;
    });
    const box = el("div", { class: "org-champs" }, [
      el("div", { class: "org-reglages" }, nodes),
      k.kept ? note(k.kept) : null,
    ]);
    const update = () => follow.forEach((f) => f());
    box.addEventListener("input", update);
    update();
    this.kinds.push({ kind: k.kind, read: () => Object.fromEntries([...readers].map(([id, read]) => [id, read()])) });
    return box;
  }

  /** @param {PolicyField} f @returns {{ node: HTMLElement, read: () => string[] }} */
  fieldNode(f) {
    if (f.input === "set") {
      const boxes = f.options.map((o) => {
        const box = /** @type {HTMLInputElement} */ (el("input", { type: "checkbox", value: o.value }));
        box.checked = f.value.includes(o.value);
        return { box, node: el("label", { class: "case" }, [box, el("span", { text: o.label })]) };
      });
      return {
        node: el("fieldset", { class: "cases org-cases" }, [
          el("legend", { class: "champ-libelle", text: f.label }),
          ...boxes.map((b) => b.node),
          f.help ? note(f.help) : null,
        ]),
        read: () => boxes.filter((b) => b.box.checked).map((b) => b.box.value),
      };
    }
    /** @type {HTMLInputElement | HTMLSelectElement} */
    let control;
    if (f.input === "text") {
      control = /** @type {HTMLInputElement} */ (
        el("input", { type: "text", class: "saisie saisie-mono", autocomplete: "off", spellcheck: "false", maxlength: "2048" })
      );
      control.value = f.value[0] ?? "";
    } else {
      control = select(f.options, f.value[0] ?? "");
    }
    return { node: field(f.label, control, f.help), read: () => [control.value] };
  }

  /** @returns {KindValues[]} */
  values() {
    return this.kinds.map((k) => ({ kind: k.kind, values: k.read() }));
  }
}

export class OrganisationPanel {
  /** @param {HTMLElement} host @param {Kit} kit */
  constructor(host, kit) {
    this.host = host;
    this.kit = kit;
    /** @type {OrgOverview | null} */
    this.overview = null;
    /** @type {OrgManagement | null} Read on demand: it reads every shared locker. */
    this.managed = null;
    /** @type {OrgPart | null} The only part shown; every one when null. */
    this.part = null;
    /** The accounts and the policy are being read. */
    this.managing = false;
    /** What is on screen was drawn from this: the same answer does not draw it again. */
    this.drawn = "";
    /** Counts the readings: an answer that comes back after a wipe is dropped. */
    this.turn = 0;
  }

  /** Forgets everything shown: the vault locks, or another one is opened. */
  wipe() {
    this.turn += 1;
    this.overview = null;
    this.managed = null;
    this.drawn = "";
    this.host.replaceChildren();
  }

  /** Shows one part only, and reads what it needs. @param {OrgPart} part */
  show(part) {
    this.part = part;
    this.reveal();
    if (part === "accounts" || part === "policy") void this.manage();
  }

  /** Hides the parts that were not asked for. */
  reveal() {
    for (const node of /** @type {NodeListOf<HTMLElement>} */ (this.host.querySelectorAll(":scope > [data-partie]"))) {
      node.hidden = this.part !== null && node.dataset.partie !== this.part;
    }
  }

  /** Reads the accounts and the policy, once: every shared locker is gone through. */
  async manage() {
    if (!this.overview?.owner || this.managed || this.managing) return;
    const turn = this.turn;
    this.managing = true;
    this.host.setAttribute("aria-busy", "true");
    this.host.querySelector(":scope > .org-erreur")?.remove();
    try {
      const managed = await this.kit.api.management();
      if (turn !== this.turn) return;
      this.managed = managed;
      this.render();
      this.kit.onOverview?.(this.overview);
    } catch (e) {
      const text = turn === this.turn ? this.kit.refusal(e) : null;
      if (text) this.host.append(this.errorBox(text));
    } finally {
      this.managing = false;
      this.host.removeAttribute("aria-busy");
    }
  }

  /** Reads the state again and shows it. @returns {Promise<OrgOverview | null>} */
  async load() {
    const turn = ++this.turn;
    try {
      const overview = await this.kit.api.overview();
      // The second part stays open through a reload, with what is true now.
      const managed = overview?.owner && this.managed ? await this.kit.api.management() : null;
      if (turn !== this.turn) return this.overview;
      this.overview = overview;
      this.managed = managed;
      this.render();
      if (this.part === "accounts" || this.part === "policy") void this.manage();
    } catch (e) {
      if (turn !== this.turn) return this.overview;
      this.overview = null;
      this.managed = null;
      this.drawn = "";
      const text = this.kit.refusal(e);
      this.host.replaceChildren(...(text ? [this.errorBox(text)] : []));
    }
    this.kit.onOverview?.(this.overview);
    return this.overview;
  }

  /** @param {string} text */
  errorBox(text) {
    return el("p", { class: "org-erreur", role: "alert", text });
  }

  /**
   * Runs an action with the buttons of the panel held back, then reads the state again. A
   * refusal is shown inside `zone`, and nothing typed is lost.
   * @param {HTMLElement} zone @param {() => Promise<string | null>} action  What to announce.
   */
  async run(zone, action) {
    zone.querySelector(":scope > .org-erreur")?.remove();
    const buttons = [...this.host.querySelectorAll("button")].filter((b) => !b.disabled);
    buttons.forEach((b) => (b.disabled = true));
    this.host.setAttribute("aria-busy", "true");
    try {
      const said = await action();
      if (said) {
        this.kit.announce(said);
        await this.kit.onChanged?.();
      }
      await this.load();
    } catch (e) {
      const text = this.kit.refusal(e);
      if (text) zone.append(this.errorBox(text));
    } finally {
      buttons.forEach((b) => (b.disabled = false));
      this.host.removeAttribute("aria-busy");
    }
  }

  render() {
    const o = this.overview;
    if (!o) {
      this.drawn = "";
      this.host.replaceChildren();
      return;
    }
    // A reading in the background that says the same keeps what is being typed.
    const drawn = JSON.stringify([o, this.managed]);
    if (drawn === this.drawn) return;
    this.drawn = drawn;
    const m = this.managed;
    /** @type {[OrgPart | null, HTMLElement][]} */
    const parts = [
      ["rules", this.account(o)],
      ["locker", this.policyLocker(o)],
      ["rules", this.rules(o)],
    ];
    if (o.owner && m) parts.push(["accounts", this.accounts(m)], ["policy", this.policy(m)]);
    else if (o.owner) parts.push([null, this.management()]);
    for (const [part, node] of parts) node.dataset.partie = part ?? "";
    this.host.replaceChildren(...parts.map(([, node]) => node));
    this.reveal();
  }

  /** @param {OrgOverview} o */
  account(o) {
    return el("div", { class: "org-partie" }, [
      ...o.alerts.map((a) => this.errorBox(a)),
      el("dl", { class: "org-etat" }, [
        el("dt", { text: t("org.kind") }),
        el("dd", { text: o.kind_name }),
        o.not_after_ms === null ? null : el("dt", { text: t("org.deadline") }),
        o.not_after_ms === null ? null : el("dd", { text: day(o.not_after_ms) }),
      ]),
    ]);
  }

  /** @param {OrgOverview} o */
  policyLocker(o) {
    const zone = el("div", { class: "org-partie" }, [el("h3", { class: "org-titre", text: t("org.locker") })]);
    const l = o.locker;
    if (!l) {
      zone.append(
        note(t("org.noLocker")),
        note(t("org.createText")),
        button(t("org.create"), "bouton-secondaire", () => void this.create(zone)),
      );
      return zone;
    }
    zone.append(
      el("dl", { class: "org-etat" }, [
        el("dt", { text: t("org.identifier") }),
        el("dd", { class: "mono", text: l.id }),
        el("dt", { text: t("org.fingerprint") }),
        el("dd", { class: "mono", text: groups(l.fingerprint) }),
      ]),
      el("p", { class: "org-forme" }, [
        el("span", { class: `forme ${l.verified ? "forme-carre" : "forme-triangle"}`, "aria-hidden": "true" }),
        l.verified ? t("org.verified") : t("org.toVerify"),
      ]),
    );
    if (o.owner && l.verified) zone.append(note(t("org.giveAdmin")));
    if (!l.verified) {
      const typed = /** @type {HTMLInputElement} */ (
        el("input", { type: "text", class: "saisie saisie-mono", autocomplete: "off", spellcheck: "false", autocapitalize: "characters", maxlength: "64" })
      );
      const form = el("form", { class: "org-champs", novalidate: true }, [
        note(t("org.confirmText")),
        field(t("org.confirmLabel"), typed),
        el("button", { type: "submit", class: "bouton bouton-secondaire", text: t("org.confirm") }),
      ]);
      form.addEventListener("submit", (e) => {
        e.preventDefault();
        void this.run(form, async () => {
          await this.kit.api.confirm(typed.value);
          return t("org.confirmed");
        });
      });
      zone.append(form);
    }
    return zone;
  }

  /** @param {HTMLElement} zone */
  async create(zone) {
    if (!(await this.kit.confirm(t("org.createTitle"), t("org.createConfirm"), t("org.createButton")))) return;
    await this.run(zone, async () => {
      await this.kit.api.create();
      // The accounts come next: they receive nothing until their kind is published.
      this.managed = await this.kit.api.management();
      return t("org.created");
    });
  }

  /** @param {OrgOverview} o */
  rules(o) {
    return el("div", { class: "org-partie" }, [
      el("h3", { class: "org-titre", text: t("org.rules") }),
      o.received ? null : note(t("org.notReceived")),
      o.rules.length ? ruleList(o.rules) : note(t("org.noConstraint")),
      o.not_applied ? note(o.not_applied) : null,
      note(t("org.modelLimit")),
    ]);
  }

  /** What an owner of the policy locker manages, before it is read. */
  management() {
    const zone = el("div", { class: "org-partie" }, [el("h3", { class: "org-titre", text: t("org.manage") }), note(t("org.manageText"))]);
    zone.append(button(t("org.manageOpen"), "bouton-secondaire", () => void this.manage()));
    return zone;
  }

  /** @param {OrgManagement} m */
  accounts(m) {
    const known = m.accounts.filter((a) => a.published);
    const rest = m.accounts.filter((a) => !a.published);
    const zone = el("div", { class: "org-partie" }, [
      el("h3", { class: "org-titre", text: t("org.accounts") }),
      known.length ? el("ul", { class: "org-comptes" }, known.map((a) => this.accountRow(a))) : note(t("org.accountsEmpty")),
    ]);
    zone.append(this.search(known));
    if (rest.length === 0) return zone;
    // What waits for a decision comes first.
    // Published in one gesture (ADR 0086 § 1): « internal » proposed, each one changed at will.
    const inputs = rest.map((a) => ({ a, input: new KindInput(a.kind === "contractor" ? "internal" : a.kind, null) }));
    const form = el("div", { class: "org-partie" }, [
      el("p", { class: "org-type", text: tp("org.unpublished", rest.length) }),
      note(t("org.unpublishedText")),
      el("ul", { class: "org-comptes" }, inputs.map(({ a, input }) => el("li", {}, [this.who(a), input.node]))),
    ]);
    form.append(
      button(tp("org.publish", rest.length), "bouton-secondaire", () =>
        void this.run(form, async () => {
          for (const { a, input } of inputs) await this.kit.api.setKind(a.member, ...input.value());
          return tp("org.publishDone", inputs.length);
        }),
      ),
    );
    zone.querySelector(":scope > .org-titre")?.after(form);
    return zone;
  }

  /**
   * An account met in no shared locker yet: found in the directory by its name, or by its
   * identifier (ADR 0086 § 1: the administrator creates it, an owner publishes its kind).
   * @param {OrgAccount[]} known
   */
  search(known) {
    const typed = /** @type {HTMLInputElement} */ (
      el("input", { type: "search", class: "saisie", autocomplete: "off", spellcheck: "false", maxlength: "64" })
    );
    const found = el("ul", { class: "org-comptes" });
    const form = el("form", { class: "org-champs", novalidate: true }, [
      field(t("org.searchLabel"), typed, t("org.searchHelp")),
      el("button", { type: "submit", class: "bouton bouton-secondaire", text: t("org.search") }),
      found,
    ]);
    form.addEventListener("submit", async (e) => {
      e.preventDefault();
      form.querySelector(":scope > .org-erreur")?.remove();
      try {
        const published = new Set(known.map((a) => a.member));
        const accounts = (await this.kit.api.find(typed.value)).filter((a) => !published.has(a.member));
        found.replaceChildren(...accounts.map((a) => this.foundRow(a)));
        if (accounts.length === 0) this.kit.announce(t("org.searchNone"));
      } catch (err) {
        const text = this.kit.refusal(err);
        if (text) form.append(this.errorBox(text));
      }
    });
    return form;
  }

  /** @param {OrgAccount} a */
  foundRow(a) {
    const input = new KindInput("internal", null);
    const row = el("li", {}, [this.who(a), input.node]);
    row.append(button(t("org.save"), "bouton-secondaire", () => void this.publish(row, a, input)));
    return row;
  }

  /** @param {HTMLElement} zone @param {OrgAccount} a @param {KindInput} input */
  async publish(zone, a, input) {
    await this.run(zone, async () => {
      await this.kit.api.setKind(a.member, ...input.value());
      return t("org.saved", { name: label(a.name, a.member) });
    });
  }

  /** @param {OrgAccount} a */
  who(a) {
    return el("div", { class: "org-qui" }, [
      el("span", { class: "org-nom", text: a.me ? t("org.you", { name: label(a.name, a.member) }) : label(a.name, a.member) }),
      a.fingerprint ? el("span", { class: "org-note mono", text: groups(a.fingerprint) }) : null,
    ]);
  }

  /** @param {OrgAccount} a */
  accountRow(a) {
    const kind =
      a.not_after_ms === null
        ? a.kind_name
        : a.expired
          ? t("org.expiredOn", { kind: a.kind_name, date: day(a.not_after_ms) })
          : t("org.until", { kind: a.kind_name, date: day(a.not_after_ms) });
    const row = el("li", { class: "org-compte" }, [this.who(a), el("p", { class: a.expired ? "org-expire" : "org-note", text: kind })]);
    const input = new KindInput(a.kind, a.not_after_ms);
    const edit = el("details", { class: "repli org-repli" }, [el("summary", { text: t("org.editShort"), "aria-label": t("org.edit") }), input.node]);
    edit.append(button(t("org.save"), "bouton-secondaire", () => void this.publish(edit, a, input)));
    row.append(edit);
    if (a.expired && a.lockers > 0) {
      row.append(
        button(tp("org.remove", a.lockers), "bouton-secondaire bouton-danger", () => void this.removeExpired(row, a)),
      );
    }
    return row;
  }

  /** @param {HTMLElement} zone @param {OrgAccount} a */
  async removeExpired(zone, a) {
    const name = label(a.name, a.member);
    if (!(await this.kit.confirm(t("org.removeTitle", { name }), t("org.removeText"), t("org.removeButton"), true))) return;
    await this.run(zone, async () => {
      const r = await this.kit.api.removeExpired(a.member);
      const done = tp("org.removed", r.removed, { name });
      return r.left > 0 ? `${done} ${tp("org.removeLeft", r.left)}` : done;
    });
  }

  /** @param {OrgManagement} m */
  policy(m) {
    const form = new PolicyForm(m.form);
    const zone = el("div", { class: "org-partie" }, [el("h3", { class: "org-titre", text: t("org.policy") }), note(t("org.policyText"))]);
    const approvals = this.kit.approvals;
    if (approvals) zone.append(...m.received.map((r) => this.received(r, approvals)));
    zone.append(...m.proposals.map((p) => this.proposal(p)), form.node);
    const send = button(t("org.propose"), "bouton-principal", () => void this.propose(zone, form));
    // The core counts two owners at least for a policy, whatever the quorum of the locker.
    send.disabled = m.owners < 2;
    if (m.owners < 2) zone.append(note(t("org.twoOwners")));
    zone.append(send);
    return zone;
  }

  /** @param {HTMLElement} zone @param {PolicyForm} form */
  async propose(zone, form) {
    if (!(await this.kit.confirm(t("org.proposeTitle"), t("org.proposeText"), t("org.proposeButton")))) return;
    await this.run(zone, async () => {
      const p = await this.kit.api.propose(form.values());
      return p.sent ? t("org.proposed") : t("org.proposedNotSent");
    });
  }

  /** A policy proposed from this device. @param {PolicyProposal} p */
  proposal(p) {
    const met = p.counted >= p.required;
    const box = el("div", { class: "org-demande" }, [
      el("p", { class: "org-type", text: t("org.pending", { counted: p.counted, required: p.required }) }),
      p.sent ? null : note(t("org.pendingNotSent")),
      p.declined > 0 ? el("p", { class: "org-expire", text: tp("org.pendingDeclined", p.declined) }) : null,
      policyText(p.rules),
    ]);
    const approvals = this.kit.approvals;
    if (!approvals) {
      box.append(note(t("org.pendingElsewhere")));
      return box;
    }
    const step = (/** @type {ProposalStep} */ s, /** @type {string} */ said) =>
      this.run(box, async () => {
        await approvals.proceed(p.request, s);
        return said;
      });
    const cancel = async () => {
      if (await this.kit.confirm(t("org.cancelTitle"), t("org.cancelText"), t("org.cancel"), true)) await step("cancel", t("org.cancelled"));
    };
    box.append(
      el("div", { class: "org-actions" }, [
        met
          ? button(t("org.apply"), "bouton-principal", () => void step("apply", t("org.applied")))
          : button(t("org.sendAgain"), "bouton-secondaire", () => void step("send", t("org.sent"))),
        button(t("org.cancel"), "bouton-secondaire bouton-danger", () => void cancel()),
      ]),
    );
    return box;
  }

  /** A policy proposed by another owner. @param {PolicyReceived} r @param {OrgApprovals} approvals */
  received(r, approvals) {
    const name = label(r.issuer_name, r.issuer);
    const box = el("div", { class: "org-demande" }, [
      el("p", { class: "org-type", text: t("org.receivedFrom", { name }) }),
      r.issuer_fingerprint ? el("p", { class: "org-note mono", text: groups(r.issuer_fingerprint) }) : null,
      policyText(r.rules),
      note(r.issuer_verified ? t("org.checkVoice", { name }) : t("org.checkVoiceUnverified", { name })),
    ]);
    const answer = async (/** @type {boolean} */ accept) => {
      const ok = accept
        ? await this.kit.confirm(t("org.approveTitle"), t("org.checkVoice", { name }), t("org.approve"))
        : await this.kit.confirm(t("org.declineTitle"), t("org.declineText", { name }), t("org.decline"), true);
      if (!ok) return;
      await this.run(box, async () => {
        await approvals.respond(r.locker, r.request, accept);
        return accept ? t("org.approved", { name }) : t("org.declined", { name });
      });
    };
    const approve = button(t("org.approve"), "bouton-principal", () => void answer(true));
    approve.disabled = !r.can_sign;
    box.append(el("div", { class: "org-actions" }, [approve, button(t("org.decline"), "bouton-secondaire", () => void answer(false))]));
    return box;
  }
}
