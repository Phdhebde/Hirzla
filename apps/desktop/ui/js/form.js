// @ts-check
// Creating and changing a secret. The form never loads an existing password or note: to
// change one, the user types or generates a new value; left empty, it stays as it is.
// A connection (SSH, RDP) is stored and shown; the application opens no session (ADR 0067).
// A TOTP is set from the otpauth:// address or the base32 key the site gives, sent to the core,
// which keeps it sealed and computes the codes; the form never loads it back (ADR 0078).
// Web addresses and tags are loaded when the form opens on a secret; what the user changes in
// them goes to the core as elements to add and to remove, never as a whole new list (ADR 0082).

import { api } from "./api.js";
import { announce, asApiError, busy, byId, h, iconButton, showError } from "./dom.js";
import { t } from "./i18n.js";
import { still } from "./motion.js";
import { profileName } from "./generator.js";
import { clearProfile, fillProfile, profileChanges } from "./profile.js";

/** @typedef {import("./api.js").Entry} Entry */
/** @typedef {"password" | "note" | "ssh" | "rdp" | "ssh_key" | "totp" | "profile"} FormKind */

const KINDS = /** @type {FormKind[]} */ (["password", "note", "ssh", "rdp", "ssh_key", "totp"]);

/**
 * Whether a typed TOTP looks like something the core may accept: an otpauth:// address, or at
 * least 16 base32 characters (10 bytes). The core decides; this only catches a slip early.
 * @param {string} text
 */
function looksLikeTotp(text) {
  const t = text.trim();
  if (/^otpauth:\/\/totp\//i.test(t)) return true;
  const b32 = t.replace(/[\s=-]/g, "");
  return b32.length >= 16 && /^[A-Za-z2-7]+$/.test(b32);
}


/** @param {string} text One web address per line. */
const urlList = (text) => text.split("\n").map((u) => u.trim()).filter(Boolean);
/** @param {string} text Tags separated by commas. */
const tagList = (text) => text.split(",").map((t) => t.trim()).filter(Boolean);

/**
 * What to add and what to remove to turn `before` into `after`, each element once.
 * @param {string[]} before @param {string[]} after
 * @returns {{ add: string[], remove: string[] }}
 */
function listChanges(before, after) {
  const add = [...new Set(after.filter((x) => !before.includes(x)))];
  const remove = [...new Set(before.filter((x) => !after.includes(x)))];
  return { add, remove };
}

/** Kind of the form that changes an entry of the list. @param {Entry | null} entry @returns {FormKind} */
function kindOf(entry) {
  if (entry?.kind === "note") return "note";
  if (entry?.kind === "ssh_connection") return "ssh";
  if (entry?.kind === "rdp_connection") return "rdp";
  if (entry?.kind === "totp") return "totp";
  if (entry?.kind === "profile") return "profile";
  return "password";
}

/** @param {import("./api.js").SecretRef} ref */
const linkValue = (ref) => `${ref.locker}:${ref.id}`;

/** @param {string} value @returns {import("./api.js").SecretRef | null} */
function linkOf(value) {
  const [locker, id] = value.split(":");
  return locker && id ? { locker, id } : null;
}

/** Most other logins written on a secret (`docs/format.md` § 8.3). */
const MAX_LOGINS = 8;

/** @param {import("./api.js").Login} a @param {import("./api.js").Login} b */
const sameLogin = (a, b) => a.value === b.value && a.label === b.label;

/**
 * @typedef {object} FormHooks
 * @property {(e: import("./api.js").ApiError) => boolean} onError  True when handled globally.
 * @property {(ref: import("./api.js").SecretRef | null) => void} onSaved
 */

export class SecretForm {
  /** @param {FormHooks} hooks */
  constructor(hooks) {
    this.hooks = hooks;
    this.dialog = /** @type {HTMLDialogElement} */ (byId("dialogue-secret"));
    this.form = /** @type {HTMLFormElement} */ (byId("form-secret"));
    /** @type {Entry | null} */
    this.editing = null;
    this.title = /** @type {HTMLInputElement} */ (byId("secret-titre"));
    this.username = /** @type {HTMLInputElement} */ (byId("secret-identifiant"));
    /** The rows of the other logins (ADR 0107). */
    this.logins = byId("secret-autres");
    byId("secret-autre-ajouter").addEventListener("click", () => this.addLogin().focus());
    this.password = /** @type {HTMLInputElement} */ (byId("secret-mdp"));
    this.urls = /** @type {HTMLTextAreaElement} */ (byId("secret-urls"));
    this.tags = /** @type {HTMLInputElement} */ (byId("secret-etiquettes"));
    this.notes = /** @type {HTMLTextAreaElement} */ (byId("secret-notes"));
    this.favorite = /** @type {HTMLInputElement} */ (byId("secret-favori"));
    this.locker = /** @type {HTMLSelectElement} */ (byId("secret-casier"));
    this.host = /** @type {HTMLInputElement} */ (byId("secret-hote"));
    this.port = /** @type {HTMLInputElement} */ (byId("secret-port"));
    this.domain = /** @type {HTMLInputElement} */ (byId("secret-domaine"));
    this.sshKey = /** @type {HTMLSelectElement} */ (byId("secret-cle"));
    this.jump = /** @type {HTMLSelectElement} */ (byId("secret-rebond"));
    this.hostKey = /** @type {HTMLInputElement} */ (byId("secret-empreinte"));
    this.passphrase = /** @type {HTMLInputElement} */ (byId("secret-phrase"));
    /** Ticked: the current password is cleared, not kept. */
    this.clearPassword = /** @type {HTMLInputElement} */ (byId("secret-mdp-effacer"));
    /** Ticked: the current notes are cleared, not kept. */
    this.clearNotes = /** @type {HTMLInputElement} */ (byId("secret-notes-effacer"));
    this.totp = /** @type {HTMLInputElement} */ (byId("secret-totp"));
    /** Ticked: the current TOTP is removed. */
    this.clearTotp = /** @type {HTMLInputElement} */ (byId("secret-totp-effacer"));
    /** @type {import("./api.js").ConnectionCard | null} Card of the connection being changed. */
    this.card = null;
    /** @type {import("./api.js").ProfileCard | null} The profile being changed. */
    this.profile = null;
    /** True once a private key file was chosen for this form. */
    this.keyChosen = false;
    /**
     * Web addresses and tags of the secret being changed, as loaded and as shown; null when
     * they could not be read (an older core): the form then hides them.
     * @type {{ urls: string[], tags: string[], urlsText: string, tagsText: string } | null}
     */
    this.sets = null;
    /** @type {{ id: string, name: string, personal: boolean }[]} Lockers a new secret may go to. */
    this.lockers = [];
    this.locker.addEventListener("change", () => this.syncLogins());
    this.error = byId("secret-erreur");
    this.saving = false;
    /** Every field is shown, not only those of a plain password. */
    this.full = false;
    /**
     * What the form was opened for: a connection offers only the kinds of connection, and a
     * profile no other type.
     * @type {FormKind}
     */
    this.start = "password";
    /** The password proposed for a new secret, until it is saved or replaced. */
    this.suggested = "";
    byId("secret-plus").addEventListener("click", () => {
      this.full = true;
      this.syncType();
      const kind = this.kind();
      const next = kind === "profile" ? byId("profil-civilite") : kind === "ssh" || kind === "rdp" ? this.jump : this.form.querySelector('input[name="secret-type"]:checked');
      /** @type {HTMLElement | null} */ (next)?.focus();
    });
    this.password.addEventListener("input", () => {
      byId("secret-mdp-propose").hidden = !this.suggested || this.password.value !== this.suggested;
    });
    // An address pasted as the name fills both.
    this.title.addEventListener("change", () => {
      const name = this.title.value.trim();
      if (this.editing || this.urls.value || !/^https?:/i.test(name) || !URL.canParse(name)) return;
      this.urls.value = name;
      this.title.value = new URL(name).hostname;
    });

    this.form.addEventListener("submit", (e) => {
      e.preventDefault();
      void this.save();
    });
    this.form.addEventListener("change", (e) => {
      if (/** @type {HTMLElement} */ (e.target).getAttribute("name") === "secret-type") this.changeType();
      else if (/** @type {HTMLElement} */ (e.target).getAttribute("name") === "secret-auth") this.syncAuth();
    });
    for (const b of this.form.querySelectorAll("[data-fermer]")) {
      b.addEventListener("click", () => this.dialog.close());
    }
    this.dialog.addEventListener("close", () => this.clear());
    const show = byId("secret-mdp-voir");
    show.addEventListener("click", () => {
      const visible = this.password.type === "text";
      this.password.type = visible ? "password" : "text";
      show.textContent = visible ? t("common.show") : t("common.hide");
      show.setAttribute("aria-pressed", visible ? "false" : "true");
    });
    byId("secret-mdp-generer").addEventListener("click", () => void this.toggleGenerator());
    byId("generateur-rapide-autre").addEventListener("click", () => void this.generate());
    byId("generateur-rapide-utiliser").addEventListener("click", () => this.useGenerated());
    /** @type {{ id: string, target_bits: number, spec: any }[] | null} Profiles of the generator, read once. */
    this.profiles = null;
    /** @type {any} Spec of the profile chosen in the panel. */
    this.spec = null;
    /** The value shown in the panel, until used or the panel closes. */
    this.generated = "";
    // An empty input keeps the current value: clearing it takes an explicit choice.
    for (const [box, input] of /** @type {[HTMLInputElement, HTMLInputElement | HTMLTextAreaElement][]} */ ([
      [this.clearPassword, this.password],
      [this.clearNotes, this.notes],
      [this.clearTotp, this.totp],
    ])) {
      box.addEventListener("change", () => {
        if (box.checked) input.value = "";
        input.disabled = box.checked;
      });
    }
    byId("secret-fichier-choisir").addEventListener("click", () => void this.chooseKey());
  }

  /**
   * Lockers a new secret may be created in: the personal one, and the shared ones where the
   * member writes.
   * @param {{ id: string, name: string, personal: boolean }[]} lockers
   */
  setLockers(lockers) {
    this.lockers = lockers;
  }

  /** @returns {FormKind} */
  kind() {
    if (this.start === "profile") return "profile";
    const checked = /** @type {HTMLInputElement | null} */ (
      this.form.querySelector('input[name="secret-type"]:checked')
    );
    return KINDS.find((k) => k === checked?.value) ?? "password";
  }

  /** Another type: the password proposed is for a plain password only, never saved elsewhere. */
  changeType() {
    const plain = this.kind() === "password";
    if (!plain && this.password.value === this.suggested) this.password.value = "";
    else if (plain && !this.password.value && !this.editing) this.password.value = this.suggested;
    this.syncType();
  }

  /** Shows the fields of the chosen type: `data-pour` lists the types a field belongs to. */
  syncType() {
    const kind = this.kind();
    const connection = kind === "ssh" || kind === "rdp";
    const short = !this.full && (kind === "password" || kind === "profile" || connection);
    for (const el of this.form.querySelectorAll("[data-pour], [data-ensembles], [data-creation], [data-suite]")) {
      const kinds = el.getAttribute("data-pour");
      const foreign = kinds !== null && !kinds.split(" ").includes(kind);
      // `data-creation`: only for a new secret; `data-ensembles`: web addresses and tags,
      // shown on a secret being changed only when the core could read them.
      // `data-suite`: what a new password or a new connection seldom needs, shown once asked for.
      if (el.hasAttribute("data-suite") && short) {
        /** @type {HTMLElement} */ (el).hidden = true;
        continue;
      }
      const unavailable = !!this.editing
        && (el.hasAttribute("data-creation") || (el.hasAttribute("data-ensembles") && !this.sets));
      /** @type {HTMLElement} */ (el).hidden = foreign || unavailable;
    }
    // A choice of locker only when there is one to make.
    byId("secret-casier-champ").hidden = !!this.editing || this.lockers.length < 2;
    byId("secret-plus-ligne").hidden = !short;
    byId("secret-plus").textContent = connection ? t("form.moreConnection") : kind === "profile" ? t("profile.more") : t("form.more");
    const among = this.start === "ssh";
    byId("secret-type-groupe").hidden = !!this.editing || !(among || (this.full && this.start === "password"));
    for (const r of this.form.querySelectorAll('input[name="secret-type"]')) {
      const value = /** @type {HTMLInputElement} */ (r).value;
      /** @type {HTMLElement} */ (r.parentElement).hidden = among && value !== "ssh" && value !== "rdp";
    }
    byId("secret-mdp-propose").hidden = !this.suggested || this.password.value !== this.suggested;
    this.port.placeholder = kind === "rdp" ? "3389" : "22";
    if (kind === "ssh") this.syncAuth();
  }

  /** What an SSH connection signs in with. @returns {"password" | "key" | "both"} */
  auth() {
    const checked = /** @type {HTMLInputElement | null} */ (this.form.querySelector('input[name="secret-auth"]:checked'));
    return checked?.value === "key" || checked?.value === "both" ? checked.value : "password";
  }

  /** @param {"password" | "key" | "both"} value */
  setAuth(value) {
    for (const r of this.form.querySelectorAll('input[name="secret-auth"]')) {
      /** @type {HTMLInputElement} */ (r).checked = /** @type {HTMLInputElement} */ (r).value === value;
    }
  }

  /** Shows the password, the key or both, and says what saving would take away. */
  syncAuth() {
    const auth = this.auth();
    byId("secret-mdp-champ").hidden = auth === "key";
    byId("secret-cle-champ").hidden = auth === "password";
    byId("secret-cle-aide").textContent = this.sshKey.options.length > 1 ? t("form.keyUnused") : t("form.keyNone");
    const drops = auth === "key" && this.card?.has_password
      ? t("form.authDropsPassword")
      : auth === "password" && this.card?.ssh_key
        ? t("form.authDropsKey")
        : "";
    const word = byId("secret-auth-avis");
    word.textContent = drops;
    word.hidden = !drops;
  }

  /**
   * Fills the choices of an SSH key and of a jump host with the live secrets of the vault.
   * A link the connection already carries stays in the list even when its target is gone.
   * @returns {Promise<boolean>} False when the list could not be read (the error is reported).
   */
  async loadLinks() {
    /** @type {Entry[]} */
    let entries;
    try {
      entries = (await api.list("", false)).entries;
    } catch (e) {
      this.hooks.onError(asApiError(e));
      return false;
    }
    const self = this.editing?.id;
    /** @param {HTMLSelectElement} select @param {string} none @param {string} kind @param {import("./api.js").ResolvedLink | null} current */
    const fill = (select, none, kind, current) => {
      const options = [h("option", { value: "", text: none })];
      for (const e of entries) {
        if (e.kind !== kind || e.id === self) continue;
        const where = e.kind === "ssh_connection" && e.hosts[0] ? ` · ${e.username ? `${e.username}@` : ""}${e.hosts[0]}` : "";
        options.push(h("option", { value: linkValue(e), text: `${e.title}${where}` }));
      }
      if (current && !options.some((o) => o.getAttribute("value") === linkValue(current))) {
        options.push(h("option", { value: linkValue(current), text: current.title ?? t("form.linkMissing") }));
      }
      select.replaceChildren(...options);
      select.value = current ? linkValue(current) : "";
    };
    fill(this.sshKey, t("form.noKey"), "ssh_key", this.card?.ssh_key ?? null);
    fill(this.jump, t("form.noJump"), "ssh_connection", this.card?.jumps[0] ?? null);
    return true;
  }

  /**
   * @param {Entry | null} entry  null: a new secret.
   * @param {string | null} [locker]  Locker proposed for a new secret.
   * @param {{ title?: string, password?: string, kind?: FormKind }} [given]  What a new secret starts with.
   */
  async open(entry, locker = null, given = {}) {
    this.clear();
    this.full = !!entry;
    this.start = kindOf(entry) === "profile" ? "profile" : entry ? "password" : (given.kind ?? "password");
    this.editing = entry;
    if (entry && ["ssh", "rdp", "profile"].includes(kindOf(entry))) {
      const ref = { locker: entry.locker, id: entry.id };
      try {
        if (this.start === "profile") this.profile = await api.profileCard(ref);
        else this.card = await api.connectionCard(ref);
      } catch (e) {
        const err = asApiError(e);
        if (!this.hooks.onError(err)) announce(err.message, 6000);
        return;
      }
    }
    /** @type {Set<string> | null} Fields the secret holds, as far as the core tells. */
    let present = null;
    if (this.profile) {
      present = new Set(this.profile.has_notes ? ["notes"] : []);
    } else if (this.card) {
      present = new Set();
      if (this.card.has_password) present.add("password");
      if (this.card.has_notes) present.add("notes");
    } else if (entry) {
      try {
        const versions = await api.history({ locker: entry.locker, id: entry.id });
        if (versions.length) present = new Set(versions[0].fields);
      } catch {
        // Unknown: no clearing offered, an empty input keeps the value as before.
      }
    }
    if (entry) {
      try {
        const sets = await api.secretSets({ locker: entry.locker, id: entry.id });
        const urlsText = sets.urls.join("\n");
        const tagsText = sets.tags.join(", ");
        this.sets = { urls: sets.urls, tags: sets.tags, urlsText, tagsText };
        this.urls.value = urlsText;
        this.tags.value = tagsText;
      } catch {
        // An older core: addresses and tags stay as they are, and are not shown.
        this.sets = null;
      }
    }
    if (this.start === "profile") fillProfile(this.profile);
    else if (!(await this.loadLinks())) return;
    this.locker.replaceChildren(
      ...this.lockers.map((l) =>
        h("option", { value: l.id, text: l.personal ? t("form.lockerPersonal", { name: l.name }) : t("form.lockerShared", { name: l.name }) }),
      ),
    );
    if (locker && this.lockers.some((l) => l.id === locker)) this.locker.value = locker;
    byId("dialogue-secret-titre").textContent = entry
      ? t("form.editTitle")
      : this.start === "ssh" ? t("form.newConnection") : this.start === "ssh_key" ? t("form.newKey") : this.start === "profile" ? t("profile.new") : t("common.newSecret");
    byId("secret-mdp-aide").hidden = !entry;
    byId("secret-notes-aide").hidden = !entry;
    byId("secret-totp-aide").hidden = !entry || !present?.has("totp");
    const kind = given.kind ?? kindOf(entry);
    for (const r of this.form.querySelectorAll('input[name="secret-type"]')) {
      /** @type {HTMLInputElement} */ (r).checked = /** @type {HTMLInputElement} */ (r).value === kind;
    }
    if (entry) {
      this.title.value = entry.title;
      this.username.value = entry.username ?? "";
      for (const l of entry.logins) this.addLogin(l);
      this.favorite.checked = entry.favorite;
    }
    if (this.card) {
      this.host.value = this.card.host ?? "";
      this.port.value = this.card.port === null ? "" : String(this.card.port);
      this.username.value = this.card.username ?? "";
      this.domain.value = this.card.domain ?? "";
      this.hostKey.value = this.card.host_key ?? "";
      if (this.card.ssh_key) this.setAuth(this.card.has_password ? "both" : "key");
    }
    if (!entry) {
      this.title.value = given.title ?? "";
      if (kind === "password") this.password.value = given.password || (await this.suggestion());
    }
    this.syncType();
    // Clearing is offered only for a field the secret holds; the content of a note stays.
    byId("secret-mdp-effacer-case").hidden = !present?.has("password");
    byId("secret-notes-effacer-case").hidden = kind === "note" || !present?.has("notes");
    byId("secret-totp-effacer-case").hidden = !present?.has("totp");
    this.dialog.showModal();
    (this.title.value ? (this.start === "profile" ? byId("profil-prenom") : this.username) : this.title).focus();
  }

  /** Empties every input, so that no typed secret stays in the page. */
  clear() {
    for (const el of [
      this.title, this.username, this.password, this.urls, this.tags, this.notes,
      this.host, this.port, this.domain, this.hostKey, this.passphrase, this.totp,
    ]) {
      el.value = "";
    }
    this.logins.replaceChildren();
    this.syncLogins();
    this.setAuth("password");
    clearProfile();
    this.profile = null;
    this.card = null;
    this.keyChosen = false;
    this.sets = null;
    this.suggested = "";
    for (const box of [this.clearPassword, this.clearNotes, this.clearTotp]) box.checked = false;
    this.password.disabled = false;
    this.notes.disabled = false;
    this.totp.disabled = false;
    byId("secret-mdp-effacer-case").hidden = true;
    byId("secret-notes-effacer-case").hidden = true;
    byId("secret-totp-effacer-case").hidden = true;
    byId("secret-totp-aide").hidden = true;
    const file = byId("secret-fichier-nom");
    file.textContent = t("form.noFile");
    file.classList.remove("choisi");
    this.password.type = "password";
    byId("secret-mdp-voir").textContent = t("common.show");
    byId("secret-mdp-voir").setAttribute("aria-pressed", "false");
    this.favorite.checked = false;
    this.closeGenerator();
    showError(this.error, null);
  }

  /**
   * A row for another login: the name the user gives it, its value, and what to do with it.
   * @param {import("./api.js").Login} [login]
   * @returns {HTMLInputElement}  The input of its value.
   */
  addLogin(login) {
    const input = (/** @type {string} */ cls, /** @type {string} */ name, /** @type {number} */ max, /** @type {string} */ value) => {
      const el = /** @type {HTMLInputElement} */ (
        h("input", { class: cls, type: "text", maxlength: max, autocomplete: "off", spellcheck: "false", "aria-label": name })
      );
      el.value = value;
      return el;
    };
    const value = input("saisie saisie-mono", t("record.otherLogin"), 1024, login?.value ?? "");
    const label = input("saisie", t("form.loginLabel"), 128, login?.label ?? "");
    label.placeholder = t("form.loginLabelShort");
    const remove = iconButton("fermer", t("form.removeLogin"));
    const main = iconButton("haut", t("form.loginMain"));
    main.classList.add("rendre-principal");
    const row = h("li", { class: "autre-identifiant" }, [label, value, main, remove]);
    remove.addEventListener("click", () => {
      const next = /** @type {HTMLElement | null} */ ((row.nextElementSibling ?? row.previousElementSibling)?.querySelector("input:last-of-type"));
      row.remove();
      this.syncLogins();
      (next ?? byId("secret-autre-ajouter")).focus();
    });
    main.addEventListener("click", () => {
      if (!value.value.trim()) {
        value.focus();
        return;
      }
      // The two values trade places; a name goes with its value, and the main one has none.
      const former = this.username.value;
      this.username.value = value.value;
      value.value = former;
      label.value = "";
      if (!former) row.remove();
      this.syncLogins();
      // The form shows it; nothing is written before « Enregistrer ».
      announce(t("form.loginMainDone", { login: this.username.value }), 4000, { quiet: true });
      this.username.focus();
    });
    this.logins.append(row);
    this.syncLogins();
    return value;
  }

  /** What goes with the rows: no ninth login, and the word about older versions. */
  syncLogins() {
    const n = this.logins.childElementCount;
    byId("secret-autre-ajouter").hidden = n >= MAX_LOGINS;
    const id = this.editing?.locker ?? this.locker.value;
    const shared = this.lockers.some((l) => l.id === id && !l.personal);
    byId("secret-autres-avis").hidden = !(n > 0 && shared && !this.editing?.logins.length);
  }

  /**
   * The other logins typed: rows left empty are no login.
   * @returns {import("./api.js").Login[] | null}  null: one is there twice (the error is shown).
   */
  typedLogins() {
    /** @type {import("./api.js").Login[]} */
    const out = [];
    for (const row of this.logins.children) {
      const [label, value] = /** @type {NodeListOf<HTMLInputElement>} */ (row.querySelectorAll("input"));
      if (!value.value.trim()) continue;
      if (value.value === this.username.value || out.some((l) => l.value === value.value)) {
        showError(this.error, t("form.loginTwice", { login: value.value }));
        value.focus();
        return null;
      }
      out.push({ value: value.value, label: label.value.trim() || null });
    }
    return out;
  }

  /** A password for a new secret, from the first profile; "" when the generator refuses. */
  async suggestion() {
    try {
      this.profiles ??= await api.generatorProfiles();
      const spec = this.profiles[0]?.spec;
      this.suggested = spec ? ((await api.generateWith(spec, 1)).values[0] ?? "") : "";
    } catch {
      this.suggested = "";
    }
    return this.suggested;
  }

  /** Opens or closes the generator under the password field. */
  async toggleGenerator() {
    const panel = byId("generateur-rapide");
    if (!panel.hidden) {
      this.closeGenerator();
      return;
    }
    if (!this.profiles) {
      try {
        this.profiles = await api.generatorProfiles();
      } catch (e) {
        const err = asApiError(e);
        if (!this.hooks.onError(err)) showError(this.error, err.message);
        return;
      }
    }
    if (!byId("generateur-rapide-profils").firstChild) {
      byId("generateur-rapide-profils").replaceChildren(
        ...(this.profiles ?? []).map((p) => {
          const b = h("button", { class: "pastille", type: "button", "data-profil": p.id, "aria-pressed": "false", text: profileName(p.id) });
          b.addEventListener("click", () => {
            this.chooseProfile(p.id);
            void this.generate();
          });
          return b;
        }),
      );
    }
    if (!this.spec && this.profiles?.[0]) this.chooseProfile(this.profiles[0].id);
    panel.hidden = false;
    byId("secret-mdp-generer").setAttribute("aria-expanded", "true");
    await this.generate();
  }

  /** @param {string} id */
  chooseProfile(id) {
    this.spec = this.profiles?.find((p) => p.id === id)?.spec ?? null;
    for (const b of byId("generateur-rapide-profils").querySelectorAll("[data-profil]")) {
      b.setAttribute("aria-pressed", String(b.getAttribute("data-profil") === id));
    }
  }

  /** A value of the chosen profile, shown in the panel with its strength. */
  async generate() {
    if (!this.spec) return;
    await busy({ onError: this.hooks.onError, errorBox: this.error }, async () => {
      const r = await api.generateWith(this.spec, 1);
      this.generated = r.values[0] ?? "";
      const out = byId("generateur-rapide-valeur");
      out.textContent = this.generated;
      out.animate([{ opacity: 0.4, filter: "blur(2px)" }, { opacity: 1, filter: "blur(0)" }], {
        duration: still() ? 0 : 180,
        easing: "cubic-bezier(0.23, 1, 0.32, 1)",
      });
      byId("generateur-rapide-force").textContent = t("form.entropy", { n: Math.floor(r.strength.entropy_millibits / 1000) });
    });
  }

  /** Puts the value shown into the password field and closes the panel. */
  useGenerated() {
    if (!this.generated) return;
    this.password.value = this.generated;
    this.closeGenerator();
    announce(t("form.generated"));
    this.password.focus();
  }

  /** Closes the panel and forgets the value it showed. */
  closeGenerator() {
    byId("generateur-rapide").hidden = true;
    byId("secret-mdp-generer").setAttribute("aria-expanded", "false");
    byId("generateur-rapide-valeur").textContent = "";
    byId("generateur-rapide-force").textContent = "";
    this.generated = "";
  }

  /** Asks the application for a private key file: the page only learns its name. */
  async chooseKey() {
    showError(this.error, null);
    await busy({ onError: this.hooks.onError, errorBox: this.error, quiet: "cancelled" }, async () => {
      const name = await api.chooseSshKeyFile();
      const file = byId("secret-fichier-nom");
      file.textContent = name;
      file.classList.add("choisi");
      this.keyChosen = true;
      if (!this.title.value) this.title.value = name;
    });
  }

  /**
   * The port typed: null when empty.
   * @returns {number | null | undefined} undefined: not a port (the error is shown).
   */
  typedPort() {
    const text = this.port.value.trim();
    if (!text) return null;
    const n = /^[0-9]{1,5}$/.test(text) ? Number(text) : 0;
    if (n < 1 || n > 65535) {
      showError(this.error, t("form.badPort"));
      this.port.focus();
      return undefined;
    }
    return n;
  }

  /**
   * What to send for a connection: the fields to set and, when changing one, those to clear.
   * @param {FormKind} kind
   * @param {string} title
   * @returns {{ set: import("./api.js").ConnectionFields, clear: import("./api.js").ConnectionClear[] } | null}
   *   null: an input is refused (the error is shown).
   */
  connectionChanges(kind, title) {
    const host = this.host.value.trim();
    if (!host) {
      showError(this.error, t("form.hostRequired"));
      this.host.focus();
      return null;
    }
    const port = this.typedPort();
    if (port === undefined) return null;
    const c = this.card;
    /** @type {import("./api.js").ConnectionFields} */
    const set = {};
    /** @type {import("./api.js").ConnectionClear[]} */
    const clear = [];
    /** @param {"username" | "domain" | "host_key"} key @param {string} value */
    const text = (key, value) => {
      if (value === ((c && c[key]) ?? "")) return;
      if (value) set[key] = value;
      else clear.push(key);
    };
    /** @param {"ssh_key" | "jump"} key @param {string} value @param {import("./api.js").ResolvedLink | null} current */
    const link = (key, value, current) => {
      if (value === (current ? linkValue(current) : "")) return;
      const ref = linkOf(value);
      if (ref) set[key] = ref;
      else clear.push(key);
    };
    if (title !== (c?.title ?? "")) set.title = title;
    if (host !== (c?.host ?? "")) set.host = host;
    if (port !== (c?.port ?? null)) {
      if (port === null) clear.push("port");
      else set.port = port;
    }
    text("username", this.username.value.trim());
    if (kind === "rdp") text("domain", this.domain.value.trim());
    text("host_key", this.hostKey.value.trim());
    // What the choice « Se connecter avec » hides is not kept: the notice said so.
    const auth = kind === "ssh" ? this.auth() : "password";
    if (kind === "ssh") link("ssh_key", auth === "password" ? "" : this.sshKey.value, c?.ssh_key ?? null);
    link("jump", this.jump.value, c?.jumps[0] ?? null);
    if (auth === "key") {
      if (c?.has_password) clear.push("password");
    } else if (this.clearPassword.checked) clear.push("password");
    else if (this.password.value) set.password = this.password.value;
    if (this.clearNotes.checked) clear.push("notes");
    else if (this.notes.value) set.notes = this.notes.value;
    if (this.favorite.checked !== (c?.favorite ?? false)) set.favorite = this.favorite.checked;
    return { set, clear };
  }

  /**
   * Creates the profile, or changes the one opened.
   * @param {string} title @param {string | null} locker @param {string[]} tags
   * @returns {Promise<import("./api.js").SecretRef | "same" | null>}  "same": nothing to write; null: an input is refused.
   */
  async saveProfile(title, locker, tags) {
    const changes = profileChanges(this.profile);
    if ("refused" in changes) {
      showError(this.error, changes.refused);
      changes.field.focus();
      return null;
    }
    /** @type {import("./api.js").ProfileFields} */
    const set = { texts: { ...changes.texts } };
    /** @type {(import("./api.js").ProfileText | "notes")[]} */
    const clear = [...changes.clear];
    if (title !== (this.profile?.title ?? "")) set.texts.title = title;
    if (this.clearNotes.checked) clear.push("notes");
    else if (this.notes.value) set.texts.notes = this.notes.value;
    if (this.favorite.checked !== (this.profile?.favorite ?? false)) set.favorite = this.favorite.checked;
    if (!this.editing) {
      const ref = await api.createProfile({ locker, fields: set, tags });
      announce(t("profile.created"));
      return ref;
    }
    const ref = { locker: this.editing.locker, id: this.editing.id };
    const sets = this.setChanges();
    const written = Object.keys(set.texts).length > 0 || set.favorite !== undefined || clear.length > 0;
    if (!written && Object.keys(sets).length === 0) return "same";
    if (written) await api.updateProfile(ref, set, clear);
    if (Object.keys(sets).length) await api.update(ref, sets);
    announce(t("profile.changed"));
    return ref;
  }

  /**
   * Web addresses and tags to add and remove on the secret being changed. An input left as it
   * was loaded changes nothing, even when splitting it again would not give the same list.
   * @returns {Record<string, string[]>}
   */
  setChanges() {
    /** @type {Record<string, string[]>} */
    const out = {};
    const s = this.sets;
    if (!s) return out;
    const put = (/** @type {string} */ name, /** @type {{ add: string[], remove: string[] }} */ c) => {
      if (c.add.length) out[`add_${name}`] = c.add;
      if (c.remove.length) out[`remove_${name}`] = c.remove;
    };
    const kind = this.kind();
    if ((kind === "password" || kind === "totp") && this.urls.value !== s.urlsText) {
      put("urls", listChanges(s.urls, urlList(this.urls.value)));
    }
    if (this.tags.value !== s.tagsText) put("tags", listChanges(s.tags, tagList(this.tags.value)));
    return out;
  }

  async save() {
    if (this.saving) return;
    const title = this.title.value.trim();
    if (!title) {
      showError(this.error, t("form.titleRequired"));
      this.title.focus();
      return;
    }
    const kindNow = this.kind();
    const typedTotp = (kindNow === "password" || kindNow === "totp") && !this.clearTotp.checked ? this.totp.value : "";
    if (kindNow === "totp" && !this.editing && !typedTotp.trim()) {
      showError(this.error, t("form.totpHelp"));
      this.totp.focus();
      return;
    }
    if (typedTotp.trim() && !looksLikeTotp(typedTotp)) {
      showError(this.error, t("form.totpHelp"));
      this.totp.focus();
      return;
    }
    const logins = kindNow === "password" ? this.typedLogins() : [];
    if (!logins) return;
    this.saving = true;
    byId("secret-enregistrer").setAttribute("disabled", "");
    await busy({ onError: this.hooks.onError, dialog: this.dialog, errorBox: this.error }, async () => {
      let ref = null;
      const kind = this.kind();
      const tags = () => tagList(this.tags.value);
      const target = this.lockers.find((l) => l.id === this.locker.value);
      const locker = target && !target.personal ? target.id : null;
      if (kind === "profile") {
        const saved = await this.saveProfile(title, locker, tags());
        if (!saved) return;
        if (saved === "same") {
          this.dialog.close();
          return;
        }
        ref = saved;
      } else if (kind === "ssh" || kind === "rdp") {
        const changes = this.connectionChanges(kind, title);
        if (!changes) return;
        const e = this.editing;
        if (e) {
          const sets = this.setChanges();
          const fieldsChanged = Object.keys(changes.set).length > 0 || changes.clear.length > 0;
          if (!fieldsChanged && Object.keys(sets).length === 0) {
            this.dialog.close();
            return;
          }
          ref = { locker: e.locker, id: e.id };
          if (fieldsChanged) await api.updateConnection(ref, changes.set, changes.clear);
          if (Object.keys(sets).length) await api.update(ref, sets);
          announce(t("form.connectionChanged"));
        } else {
          ref = await api.createConnection({ kind, locker, fields: changes.set, tags: tags() });
          announce(t("form.connectionCreated"));
        }
      } else if (kind === "ssh_key") {
        if (!this.keyChosen) {
          showError(this.error, t("form.chooseKey"));
          byId("secret-fichier-choisir").focus();
          return;
        }
        /** @type {{ locker: string | null, title: string, passphrase?: string, username?: string, tags: string[] }} */
        const key = { locker, title, tags: tags() };
        if (this.passphrase.value) key.passphrase = this.passphrase.value;
        if (this.username.value.trim()) key.username = this.username.value.trim();
        ref = await api.createSshKey(key);
        announce(t("form.keyStored"));
      } else if (kind === "totp" && !this.editing) {
        /** @type {{ locker: string | null, title: string, input: string, username?: string, tags: string[] }} */
        const totp = { locker, title, input: typedTotp, tags: tags() };
        if (this.username.value.trim()) totp.username = this.username.value.trim();
        ref = await api.totpCreate(totp);
        // Notes and favourite are written next, as on any secret.
        /** @type {Record<string, unknown>} */
        const rest = {};
        if (this.notes.value) rest.notes = this.notes.value;
        if (this.favorite.checked) rest.favorite = true;
        const urls = urlList(this.urls.value);
        if (urls.length) rest.add_urls = [...new Set(urls)];
        if (Object.keys(rest).length) await api.update(ref, rest);
        announce(t("form.totpStored"));
      } else if (this.editing) {
        /** @type {Record<string, unknown>} */
        const changes = {};
        /** @type {string[]} */
        const clear = [];
        const e = this.editing;
        const target = { locker: e.locker, id: e.id };
        // The TOTP first: it is the change most likely to be refused, and nothing else is
        // written when it is.
        let totpChanged = false;
        if (this.clearTotp.checked) {
          await api.totpClear(target);
          totpChanged = true;
        } else if (typedTotp.trim()) {
          await api.totpSet(target, typedTotp);
          totpChanged = true;
        }
        if (title !== e.title) changes.title = title;
        if (e.kind === "password" || e.kind === "totp") {
          const u = this.username.value;
          if (u !== (e.username ?? "")) {
            if (u) changes.username = u;
            else clear.push("username");
          }
        }
        if (e.kind === "password") {
          const added = logins.filter((l) => !e.logins.some((x) => sameLogin(l, x)));
          const removed = e.logins.filter((l) => !logins.some((x) => sameLogin(l, x)));
          if (added.length) changes.add_logins = added;
          if (removed.length) changes.remove_logins = removed;
          if (this.clearPassword.checked) clear.push("password");
          else if (this.password.value) changes.password = this.password.value;
        }
        if (this.clearNotes.checked) clear.push("notes");
        else if (this.notes.value) changes.notes = this.notes.value;
        if (this.favorite.checked !== e.favorite) changes.favorite = this.favorite.checked;
        if (clear.length) changes.clear = clear;
        Object.assign(changes, this.setChanges());
        if (Object.keys(changes).length === 0 && !totpChanged) {
          this.dialog.close();
          return;
        }
        if (Object.keys(changes).length) await api.update(target, changes);
        ref = target;
        announce(t("form.changed"));
      } else {
        /** @type {Record<string, unknown>} */
        const secret = {
          kind,
          locker,
          title,
          notes: this.notes.value || null,
          tags: tags(),
          favorite: this.favorite.checked,
        };
        if (kind === "password") {
          secret.username = this.username.value || null;
          if (logins.length) {
            secret.logins = logins;
            secret.locker = target?.id ?? null;
          }
          secret.password = this.password.value || null;
          secret.urls = urlList(this.urls.value);
        }
        ref = await api.create(secret);
        if (typedTotp.trim()) {
          try {
            await api.totpSet(ref, typedTotp);
          } catch (e) {
            // The secret exists: say what was not stored, and let the user fix it from its record.
            const err = asApiError(e);
            this.dialog.close();
            this.hooks.onSaved(ref);
            announce(t("form.createdWithoutTotp", { error: err.message }), 8000);
            return;
          }
        }
        announce(t("form.created"));
      }
      this.dialog.close();
      this.hooks.onSaved(ref);
    });
    this.saving = false;
    byId("secret-enregistrer").removeAttribute("disabled");
  }
}
