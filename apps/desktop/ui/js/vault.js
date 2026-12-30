// @ts-check
// The open vault: lockers, list of secrets, search and the record of one secret.

import { api } from "./api.js";
import { announce, asApiError, byId, confirmCopy, confirmDialog, h, icon, mask, textButton } from "./dom.js";
import { FolderDialog, SEPARATOR, Trees } from "./folders.js";
import { fold, locale, lower, t, tp } from "./i18n.js";
import { slide, still } from "./motion.js";
import { profileCountry, profileRows } from "./profile.js";
import { TransferDialog } from "./transfer.js";

/** @typedef {import("./api.js").Entry} Entry */
/** @typedef {import("./api.js").Locker} Locker */
/** @typedef {import("./api.js").FieldName} FieldName */

/** Types of secret that have a name in the catalog (`kind.<type>`); any other is « Secret ». */
const KIND_NAMES = ["password", "note", "ssh_key", "ssh_connection", "rdp_connection", "totp", "passkey", "file", "profile"];

/**
 * Name of a type of secret, in the language of the window.
 * @param {string} kind
 * @returns {string}
 */
function typeName(kind) {
  // i18n-keys: kind.
  return t(KIND_NAMES.includes(kind) ? `kind.${kind}` : "kind.unknown");
}

/**
 * A field name inside a sentence (« Copier : mot de passe »): in lower case, except in German,
 * where nouns keep their capital.
 * @param {string} label
 */
export function inline(label) {
  return locale() === "de" ? label : lower(label);
}

/** Icon of each type of secret (sprite of index.html). */
const TYPE_ICONS = /** @type {Record<string, string>} */ ({
  password: "identifiant",
  note: "note",
  ssh_key: "cle",
  ssh_connection: "terminal",
  rdp_connection: "ecran",
  totp: "totp",
  passkey: "cle",
  file: "fichier",
  profile: "profil",
  unknown: "secret",
});

/** Types the list can be narrowed to (chips above the list), with the kinds each one gathers. */
const TYPE_FILTERS = /** @type {Record<string, string[]>} */ ({
  password: ["password", "totp"],
  ssh_key: ["ssh_key"],
  connexion: ["ssh_connection", "rdp_connection"],
  note: ["note"],
  profile: ["profile"],
});

/** Types the form can change. */
const EDITABLE = ["password", "note", "totp", "ssh_connection", "rdp_connection", "profile"];

/** Names of the fields copied without their record on screen (catalog keys). */
const COPY_LABELS = /** @type {Record<string, string>} */ ({
  username: "common.username",
  password: "common.password",
  ssh_public_key: "record.publicKey",
  notes: "record.content",
});

/** States of a link of a connection that is not usable (catalog keys `link.<state>`). */
const LINK_STATES = ["broken", "trashed", "wrong_type", "loop"];

/**
 * What the core says of a link that is not usable.
 * @param {string} state
 */
function linkState(state) {
  // i18n-keys: link.
  return t(LINK_STATES.includes(state) ? `link.${state}` : "link.broken");
}

/**
 * @typedef {object} VaultHooks
 * @property {(e: import("./api.js").ApiError) => void} onError  Refusal not handled here.
 * @property {(e: import("./api.js").ApiError) => boolean} handles  Refusals that change the screen.
 * @property {() => number} revealSeconds  How long a revealed value stays visible.
 * @property {(entry: Entry) => void} onEdit  Opens the form on this secret.
 * @property {(title?: string) => void} onNew  Opens the form of a new secret, in the place shown.
 * @property {(locker: string, name: string) => void} onMembers  Opens the members of a shared locker.
 * @property {() => void} onPlace  The place shown changed, or its name did.
 * @property {() => void} onSelection  The line chosen changed: the actions offered may too.
 * @property {(at?: { x: number, y: number }) => void} onMenu  Opens the short menu of the line chosen, at the pointer after a right click.
 * @property {() => boolean} severalVaults  Whether the search also asks the other open vaults.
 * @property {(vault: string, entry: Entry) => void} onOpenIn  Shows a secret of another open vault.
 * @property {(live: Entry[]) => Promise<Step[]>} steps  What is left to do in a new vault.
 * @property {() => void} onSteps  Those steps were read again.
 * @property {() => void} onHideSteps  « Bien démarrer » is not wanted any more.
 * @property {() => void} onImport  Shows the import.
 * @property {() => void} onNewLocker  Creates a shared locker.
 * @property {() => boolean} serverReady  A shared locker can be created.
 * @property {(entry: Entry) => void} onHistory  Shows the versions of this secret.
 * @property {import("./autotype.js").AutoType} autoType  Typing into another application.
 */

/**
 * What the server mode says of a shared locker, ready to show.
 * @typedef {{ role: string | null, access: boolean, writes: boolean, reads: boolean }} SharedInfo
 */

/** @typedef {import("./home.js").Step} Step */

/**
 * A line of the list: a locker or one of its folders (`folder` null: the locker), a secret,
 * a secret of another open vault, or a step of « Bien démarrer ».
 * @typedef {{ type: "folder", locker: string, folder: string | null }
 *   | { type: "secret", entry: Entry }
 *   | { type: "elsewhere", vault: string, alias: string, entry: Entry }
 *   | { type: "step", step: Step }} Row
 */

/**
 * What `Enter` does on the line chosen; `field` when it copies one.
 * @typedef {{ label: string, run: () => void, field?: FieldName | "totp" | "ssh" | "address" | "email" }} Primary
 */

/**
 * What the clipboard holds, copied from here: the secret, its field, and until when.
 * @typedef {{ id: string, field: string, label: string, seconds: number, left: number, at: number }} Copied
 */

/** The place where the vault opens: every secret. */
export const HOME = "tous";
/** The lockers, one line each. */
export const LOCKERS = "accueil";
/** « Bien démarrer »: what is left to do in a new vault. */
export const START = "demarrer";

/** How long the main button says « Copié » (ms). */
const COPIED_MS = 1400;

/** Lines shown in the preview of a locker or of a folder. */
const PREVIEW_LINES = 14;

/** Places kept for « Emplacement précédent ». */
const MAX_HISTORY = 50;

/** Identity of a line, stable from one drawing to the next. @param {Row} r */
function rowKey(r) {
  if (r.type === "secret") return r.entry.id;
  if (r.type === "elsewhere") return `v-${r.vault}-${r.entry.id}`;
  if (r.type === "step") return `e-${r.step.id}`;
  return r.folder ? `d-${r.folder}` : `c-${r.locker}`;
}

/**
 * What a search answers over several vaults: a vault with a true match makes the near ones of
 * the others useless.
 * @param {import("./api.js").Listing | null} found  Of the vault shown; null without a search.
 * @param {import("./api.js").VaultMatches[]} elsewhere
 */
export function bestMatches(found, elsewhere) {
  const near = !!found?.suggested;
  const exact = (!!found && !near && found.entries.length > 0) || elsewhere.some((m) => !m.suggested && m.entries.length > 0);
  return {
    entries: near && exact ? [] : (found?.entries ?? []),
    suggested: near && !exact,
    elsewhere: exact ? elsewhere.filter((m) => !m.suggested) : elsewhere,
  };
}

/**
 * The field a secret is mostly opened for, known from its type alone; null when it has none to
 * copy. A connection is asked for its password, which it may not hold.
 * @param {Entry} e
 * @returns {FieldName | "totp" | null}
 */
export function copiedFirst(e) {
  if (e.kind === "totp") return "totp";
  if (e.kind === "ssh_key") return "ssh_public_key";
  if (e.kind === "note") return "notes";
  return ["password", "ssh_connection", "rdp_connection"].includes(e.kind) ? "password" : null;
}

/** Name of a field that is copied. @param {FieldName | "totp"} field */
export function copyLabel(field) {
  return field === "totp" ? t("common.totpCode") : t(COPY_LABELS[field] ?? "record.content");
}

export class VaultView {
  /** @param {VaultHooks} hooks */
  constructor(hooks) {
    this.hooks = hooks;
    /** @type {Entry[]} Secrets listed: those of the search, of the trash, or the whole vault. */
    this.entries = [];
    /** @type {Entry[]} Every secret out of the trash, whatever is searched. */
    this.live = [];
    /** How many secrets the trash holds. */
    this.trashed = 0;
    /** @type {import("./api.js").VaultMatches[]} What the other open vaults answer to the search. */
    this.elsewhere = [];
    this.suggested = false;
    /** @type {Step[]} */
    this.steps = [];
    /** @type {Locker[]} */
    this.lockers = [];
    /** @type {Map<string, SharedInfo>} Shared lockers, by identifier (server mode). */
    this.shared = new Map();
    /** Folders of each locker (ADR 0076). */
    this.trees = new Trees();
    this.folderDialog = new FolderDialog(hooks.handles);
    this.transferDialog = new TransferDialog({ handles: hooks.handles, onMoved: (select) => this.moved(select), onFolderMoved: () => this.refresh(), onNewFolder: (at, name, done) => this.newFolder(at, name, done) });
    /** @type {Row[]} */
    this.rows = [];
    this.active = -1;
    this.filter = HOME;
    /** @type {string[]} Places visited, and where one is among them. */
    this.visited = [HOME];
    this.at = 0;
    /** @type {string | null} Type the list is narrowed to, within the place shown (a key of TYPE_FILTERS). */
    this.kind = null;
    this.query = "";
    /** @type {string | null} Key of the line chosen (`rowKey`). */
    this.selectedKey = null;
    /** @type {Set<string> | null} Secrets ticked while several are being chosen; null otherwise. */
    this.picked = null;
    /** The user went to the line chosen, instead of typing: what deletes acts on it. */
    this.pointed = false;
    /** @type {Map<string, () => void>} How each field of the record shown is copied. */
    this.copies = new Map();
    /** @type {(() => void) | null} Types the record shown into another application (ADR 0072). */
    this.typeIt = null;
    /** @type {Copied | null} */
    this.copied = null;
    this.copyTimer = 0;
    /** The TOTP code shown, grouped; "" when there is none. */
    this.code = "";
    /** @type {import("./api.js").SecretRef[]} Secrets last put in the trash: what « Annuler » takes out of it. */
    this.lastTrashed = [];
    /** @type {Set<() => void>} Clears revealed values and their timers. */
    this.hiders = new Set();
    /** @type {Set<() => void>} Stops the TOTP codes of the record shown and clears them. */
    this.tickers = new Set();
    this.searchTimer = 0;
    /** Number of the reading under way: an older one, slower, is dropped. */
    this.refreshToken = 0;
    /** @type {Promise<void> | null} The list being read. */
    this.loading = null;
    /** Number of the record being drawn: a record read from the core is dropped when it is no longer the one shown. */
    this.recordToken = 0;
    /** What the record on the right was drawn from: a search that keeps it does not draw it again. */
    this.drawn = "";

    /** @type {Map<string, number>} How many people each shared locker has, read when the table of lockers is shown. */
    this.people = new Map();
    this.search = /** @type {HTMLInputElement} */ (byId("recherche"));
    /** Narrows the table of the lockers, by name. */
    this.lockerFilterField = /** @type {HTMLInputElement} */ (byId("casiers-filtre"));
    this.lockerFilterField.addEventListener("input", () => {
      this.selectedKey = null;
      this.active = 0;
      this.renderList();
    });
    this.lockerFilterField.addEventListener("keydown", (e) => this.lockerFilterKey(e));
    byId("casiers-creer").addEventListener("click", () => this.hooks.onNewLocker());
    this.list = byId("liste-secrets");

    const kinds = /** @type {HTMLSelectElement} */ (byId("filtre-type"));
    kinds.addEventListener("change", () => {
      this.kind = kinds.value || null;
      this.active = 0;
      this.selectedKey = null;
      this.renderList();
      this.search.focus();
    });
    // Back to the text: the keys that erase it do so again.
    this.search.addEventListener("mousedown", () => (this.pointed = false));
    this.search.addEventListener("input", () => {
      this.pointed = false;
      clearTimeout(this.searchTimer);
      this.searchTimer = window.setTimeout(() => this.runSearch(this.search.value), 120);
    });

    byId("fiche-modifier").addEventListener("click", () => this.editSelected());
    byId("fiche-restaurer").addEventListener("click", () => void this.restoreSelected());
    byId("fiche-ouvrir").addEventListener("click", () => {
      const e = this.selected();
      if (e) void this.openSite(e);
      this.search.focus();
    });
    byId("fiche-menu").addEventListener("click", () => this.hooks.onMenu());
    byId("fiche-copier").addEventListener("click", async () => {
      await this.settled();
      this.primary()?.run();
      this.search.focus();
    });
    byId("liste-selection").addEventListener("click", () => this.pickSeveral(this.picked === null));
    byId("lot-deplacer").addEventListener("click", () => this.moveSelected());
    byId("lot-corbeille").addEventListener("click", () => void this.deleteSelected());
    byId("apercu-ouvrir").addEventListener("click", () => this.primary()?.run());
    byId("fiche-lieu").addEventListener("click", () => {
      const e = this.selected();
      if (e) this.goToSecret(e);
    });
    byId("apercu-masquer").addEventListener("click", () => this.hideSteps());
    byId("apercu-membres").addEventListener("click", () => this.openMembers());
    byId("apercu-renommer").addEventListener("click", () => this.renameFolder());
    byId("apercu-deplacer").addEventListener("click", () => this.moveFolder());
    byId("apercu-supprimer").addEventListener("click", () => void this.deleteFolder());
    byId("liste-membres").addEventListener("click", () => {
      const id = this.lockerFilter();
      if (id) this.openMembers(id);
    });
    byId("dossier-nouveau").addEventListener("click", () => this.newFolder());
    byId("vide-creer").addEventListener("click", () => this.hooks.onNew(this.query.trim()));
    byId("vide-importer").addEventListener("click", () => this.hooks.onImport());
  }

  // --- What is shown and chosen ----------------------------------------------------------

  /** The line chosen. @returns {Row | undefined} */
  row() {
    return this.rows[this.active];
  }

  /** The secret chosen, if the line is one. @returns {Entry | undefined} */
  selected() {
    const r = this.row();
    return r?.type === "secret" ? r.entry : undefined;
  }

  /** The folder or the locker chosen in the list. @returns {{ locker: string, folder: string | null } | null} */
  selectedFolder() {
    const r = this.row();
    return r?.type === "folder" ? { locker: r.locker, folder: r.folder } : null;
  }

  /** The place the list draws from: a search looks through the whole vault, wherever one is; the trash is searched alone. */
  scope() {
    return this.query.trim() && this.filter !== "corbeille" ? HOME : this.filter;
  }

  /** The locker shown alone, or the locker of the folder shown, if any. @returns {string | null} */
  lockerFilter() {
    if (this.filter.startsWith("casier:")) return this.filter.slice("casier:".length);
    return this.folderFilter()?.locker ?? null;
  }

  /** The lockers are shown as a table, over the width of the list and of the record. */
  inTable() {
    return this.scope() === LOCKERS;
  }

  /** The table is driven from its own field too: arrows, Enter, Escape. @param {KeyboardEvent} e */
  lockerFilterKey(e) {
    if (e.key === "ArrowDown" || e.key === "ArrowUp") this.move(e.key === "ArrowDown" ? 1 : -1);
    else if (e.key === "Enter") {
      this.enter();
      this.search.focus();
    } else if (e.key === "Escape" && this.lockerFilterField.value) {
      this.lockerFilterField.value = "";
      this.renderList();
    } else if (e.key === "Escape") this.search.focus();
    else return;
    e.preventDefault();
    e.stopPropagation();
  }

  /** The folder shown, if any (`dossier:LOCKER:FOLDER`). @returns {{ locker: string, folder: string } | null} */
  folderFilter() {
    if (!this.filter.startsWith("dossier:")) return null;
    const [locker, folder] = this.filter.slice("dossier:".length).split(":");
    return locker && folder ? { locker, folder } : null;
  }

  /** Filter of a locker or of a folder. @param {string} locker @param {string | null} folder */
  static placeOf(locker, folder) {
    return folder ? `dossier:${locker}:${folder}` : `casier:${locker}`;
  }

  /** Whether this device may write in a locker. @param {string} locker @returns {boolean} */
  writes(locker) {
    const l = this.lockers.find((x) => x.id === locker);
    if (!l) return false;
    if (l.personal) return true;
    const info = this.shared.get(locker);
    return !!info && info.access && info.writes;
  }

  /** Whether this device is known to only read a locker. @param {string} locker @returns {boolean} */
  readOnly(locker) {
    const info = this.shared.get(locker);
    return !!info && !(info.access && info.writes);
  }

  /**
   * New state of the shared lockers (server mode).
   * @param {Map<string, SharedInfo>} shared
   */
  setShared(shared) {
    this.shared = shared;
    this.people.clear();
    if (this.lockers.length > 0) this.renderList();
  }

  /** Icon name of a type of secret. @param {string} kind @returns {string} */
  static iconOf(kind) {
    return TYPE_ICONS[kind] ?? TYPE_ICONS.unknown;
  }

  // --- Moving ------------------------------------------------------------------------------

  /**
   * Shows a place: every secret, the lockers, one of them, a folder, the favourites, the trash.
   * @param {string} filter
   * @param {{ select?: string | null, history?: boolean }} [options]  Line to choose there;
   *   `history` false: a move along the places already visited.
   */
  setFilter(filter, { select = null, history = true } = {}) {
    const from = this.filter;
    if (history && filter !== from) {
      this.visited = [...this.visited.slice(0, this.at + 1), filter].slice(-MAX_HISTORY);
      this.at = this.visited.length - 1;
    }
    clearTimeout(this.searchTimer);
    this.filter = filter;
    this.query = "";
    this.search.value = "";
    this.lockerFilterField.value = "";
    this.kind = null;
    this.picked = null;
    this.selectedKey = select;
    this.active = 0;
    // What is already known is drawn at once; the core is asked for the rest.
    if (filter !== "corbeille" && from !== "corbeille" && this.lockers.length > 0) {
      this.entries = this.live;
      this.elsewhere = [];
    this.suggested = false;
      this.renderList();
    }
    if (from !== filter) slide(this.list, this.depth(filter) >= this.depth(from) ? 1 : -1);
    void this.refresh();
  }

  /** How deep a place is, from the home view. @param {string} filter */
  depth(filter) {
    if (filter === HOME) return 0;
    if (!filter.startsWith("dossier:")) return 1;
    const [locker, folder] = filter.slice("dossier:".length).split(":");
    return 1 + this.trees.chain(locker, folder).length;
  }

  /** One place back (-1) or forward (1). @param {1 | -1} step */
  travel(step) {
    const next = this.visited[this.at + step];
    if (next === undefined) return;
    this.at += step;
    this.setFilter(next, { history: false });
  }

  /** @param {1 | -1} step */
  canTravel(step) {
    return this.visited[this.at + step] !== undefined;
  }

  /** The place above the one shown, the place left staying chosen. */
  up() {
    if (this.filter === HOME) return;
    const ff = this.folderFilter();
    if (ff) {
      const parent = this.trees.get(ff.locker, ff.folder)?.parent ?? null;
      this.setFilter(VaultView.placeOf(ff.locker, parent), { select: `d-${ff.folder}` });
      return;
    }
    this.setFilter(HOME);
  }

  /** Goes into the locker or the folder chosen. */
  enter() {
    const f = this.selectedFolder();
    if (f) this.setFilter(VaultView.placeOf(f.locker, f.folder));
  }

  /**
   * Shows a secret where it is stored.
   * @param {Entry} entry
   */
  goToSecret(entry) {
    if (entry.trash) this.setFilter("corbeille", { select: entry.id });
    else this.setFilter(VaultView.placeOf(entry.locker, this.trees.folderOf(entry.locker, entry.id)), { select: entry.id });
  }

  /**
   * Chooses a line by its rank, kept within the list.
   * @param {number} n
   */
  choose(n) {
    if (this.rows.length === 0) return;
    this.pointed = true;
    const next = Math.max(0, Math.min(n, this.rows.length - 1));
    if (next === this.active) return;
    this.active = next;
    this.selectedKey = rowKey(this.rows[next]);
    this.markActive();
    this.renderSide(true);
  }

  /** @param {number} step */
  move(step) {
    this.choose(this.active + step);
  }

  /** Chooses the secret `id` in the place shown. @param {string} id */
  select(id) {
    const n = this.rows.findIndex((r) => rowKey(r) === id);
    if (n >= 0) this.choose(n);
  }

  /** @param {string} query */
  runSearch(query) {
    clearTimeout(this.searchTimer);
    if (query === this.query) return;
    this.query = query;
    this.active = 0;
    this.selectedKey = null;
    this.pointed = false;
    void this.refresh(false);
  }

  /** Empties the search field. @returns {boolean} False when it was empty already. */
  clearSearch() {
    if (!this.search.value && !this.query) return false;
    this.search.value = "";
    this.runSearch("");
    return true;
  }

  /** Forgets everything shown: called when the vault locks. */
  wipe() {
    this.hideAll();
    this.stopTickers();
    clearTimeout(this.searchTimer);
    this.refreshToken += 1;
    this.recordToken += 1;
    this.entries = [];
    this.live = [];
    this.trashed = 0;
    this.elsewhere = [];
    this.suggested = false;
    this.steps = [];
    this.lockers = [];
    this.shared = new Map();
    this.people.clear();
    this.lockerFilterField.value = "";
    this.trees.clear();
    this.rows = [];
    this.active = -1;
    this.selectedKey = null;
    this.filter = HOME;
    this.visited = [HOME];
    this.at = 0;
    this.query = "";
    this.kind = null;
    this.picked = null;
    this.lastTrashed = [];
    this.copies.clear();
    this.typeIt = null;
    this.code = "";
    this.forgetCopy();
    this.drawn = "";
    this.search.value = "";
    this.search.removeAttribute("aria-activedescendant");
    this.lockerFilterField.removeAttribute("aria-activedescendant");
    this.list.replaceChildren();
    byId("filtre-type").replaceChildren();
    for (const id of ["liste-place", "liste-vide", "fiche-contenu", "apercu", "lot"]) byId(id).hidden = true;
    for (const id of ["fiche-champs", "fiche-copier", "fiche-icone", "apercu-icone", "apercu-contenu"]) byId(id).replaceChildren();
    for (const id of ["liste-titre", "liste-compte", "liste-casier-role", "liste-vide-texte", "vide-creer", "fiche-titre", "fiche-type", "fiche-lieu", "fiche-lecture", "apercu-titre", "apercu-texte", "lot-titre", "lot-noms"]) {
      byId(id).textContent = "";
    }
    byId("fiche-vide").hidden = false;
  }

  hideAll() {
    for (const hide of [...this.hiders]) hide();
    this.hiders.clear();
  }

  /** Stops and clears the TOTP codes shown. */
  stopTickers() {
    for (const stop of [...this.tickers]) stop();
    this.tickers.clear();
  }

  /**
   * Reads the vault again and draws the place shown.
   * @param {boolean} [again]  Draw the record again even if it is still the same secret.
   */
  refresh(again = true) {
    const run = this.load(again).finally(() => {
      if (this.loading === run) this.loading = null;
    });
    this.loading = run;
    return run;
  }

  /**
   * The list that goes with what is typed, while it is not shown yet; null when it is. What
   * acts on the line chosen waits for it: « nas » then Enter, typed fast, must not copy the
   * secret of the former list.
   * @returns {Promise<void> | null}
   */
  settled() {
    this.runSearch(this.search.value);
    return this.loading;
  }

  /** @param {boolean} again */
  async load(again = true) {
    const token = ++this.refreshToken;
    const query = this.query.trim();
    const trash = this.filter === "corbeille";
    const common = query !== "" && !trash && this.hooks.severalVaults();
    let whole;
    let found;
    /** @type {import("./api.js").VaultMatches[]} */
    let elsewhere;
    try {
      [whole, found, elsewhere] = await Promise.all([
        api.list("", true),
        query ? api.list(query, trash) : null,
        // Common search (ADR 0085): a vault that does not answer is left out.
        common ? api.searchVaults(query).catch(() => []) : [],
      ]);
    } catch (e) {
      if (token === this.refreshToken) this.hooks.onError(/** @type {any} */ (e));
      return;
    }
    /** @type {import("./api.js").FolderTree[]} */
    let trees = [];
    try {
      trees = await api.folderTrees();
    } catch (e) {
      // A core older than version 11 has no folders: the vault is shown without them.
      if (/** @type {any} */ (e).code !== "unsupported_version") this.hooks.onError(/** @type {any} */ (e));
    }
    if (token !== this.refreshToken) return;
    this.live = whole.entries.filter((e) => !e.trash);
    this.trashed = whole.entries.length - this.live.length;
    this.lockers = whole.lockers;
    this.entries = found ? found.entries : trash ? whole.entries : this.live;
    const best = bestMatches(found, elsewhere);
    if (found) this.entries = best.entries;
    this.suggested = best.suggested;
    this.elsewhere = best.elsewhere;
    this.trees.set(trees);
    this.leaveGonePlace();
    this.renderList(again);
    this.loading = null;
    if (!query) await this.readSteps(token);
  }

  /** The place shown was deleted or moved away by another device: back to what holds it. */
  leaveGonePlace() {
    const ff = this.folderFilter();
    if (ff && !this.trees.get(ff.locker, ff.folder)) this.filter = `casier:${ff.locker}`;
    const locker = this.lockerFilter();
    if (locker && !this.lockers.some((l) => l.id === locker)) this.filter = HOME;
  }

  /** The steps left read more states of the core: they come after the list. @param {number} token */
  async readSteps(token) {
    const steps = await this.hooks.steps(this.live).catch(() => []);
    if (token !== this.refreshToken || JSON.stringify(steps) === JSON.stringify(this.steps)) return;
    this.steps = steps;
    this.hooks.onSteps();
    if (this.filter === START) this.renderList(false);
  }

  /** The steps of « Bien démarrer »; the recovery kit has its own entry in the sidebar. */
  startSteps() {
    return this.steps.filter((s) => s.id !== "kit");
  }

  /** Removes « Bien démarrer », for good. */
  hideSteps() {
    this.hooks.onHideSteps();
    this.setFilter(HOME);
    this.search.focus();
  }

  // --- The list ----------------------------------------------------------------------------

  /** Number of secrets of a locker or of a folder, those of its folders included. @param {string} locker @param {string | null} folder */
  countIn(locker, folder) {
    return this.inside(this.live, locker, folder).length;
  }

  /**
   * The secrets of `entries` stored in a locker or a folder, at any depth.
   * @param {Entry[]} entries
   * @param {string} locker
   * @param {string | null} folder
   */
  inside(entries, locker, folder) {
    const under = folder ? this.trees.subtree(locker, folder) : null;
    return entries.filter((e) => {
      if (e.locker !== locker) return false;
      if (!under) return true;
      const f = this.trees.folderOf(locker, e.id);
      return f !== null && under.has(f);
    });
  }

  /** The secrets of the place shown, at any depth, before the filter by type. @returns {Entry[]} */
  placeEntries() {
    const place = this.scope();
    if (place === "corbeille") return this.entries.filter((e) => e.trash);
    const live = this.entries.filter((e) => !e.trash);
    if (place === HOME) return live;
    if (place === "favoris") return live.filter((e) => e.favorite);
    const locker = this.lockerFilter();
    return locker ? this.inside(live, locker, this.folderFilter()?.folder ?? null) : live;
  }

  /** Lockers and folders whose name matches the search. @returns {Row[]} */
  matchingFolders() {
    if (this.scope() !== HOME) return [];
    const words = fold(this.query).split(/\s+/).filter(Boolean);
    /** @param {string} name */
    const matches = (name) => words.every((w) => fold(name).includes(w));
    /** @type {Row[]} */
    const out = [];
    for (const l of this.lockers) {
      if (matches(l.name)) out.push({ type: "folder", locker: l.id, folder: null });
      for (const f of this.trees.all(l.id)) if (matches(f.name)) out.push({ type: "folder", locker: l.id, folder: f.id });
    }
    return out;
  }

  /** The lines of the place shown. @returns {{ rows: Row[], groups: string[] }} Each line with the title of its group. */
  buildRows() {
    /** @type {Row[]} */
    const rows = [];
    /** @type {string[]} */
    const groups = [];
    /** @param {string} group @param {Row[]} list */
    const add = (group, list) => {
      for (const r of list) {
        rows.push(r);
        groups.push(group);
      }
    };
    /** @param {Entry[]} list @returns {Row[]} */
    const secrets = (list) => list.map((entry) => ({ type: "secret", entry }));
    const kinds = this.kind ? (TYPE_FILTERS[this.kind] ?? []) : null;
    const place = this.placeEntries();
    const entries = kinds ? place.filter((e) => kinds.includes(e.kind)) : place;
    const locker = this.lockerFilter();
    if (this.query.trim()) {
      if (!kinds) add(t("list.groupPlaces"), this.matchingFolders());
      add(this.suggested ? t("list.groupSuggested") : t("palette.groupSecrets"), secrets(entries));
      for (const m of this.elsewhere) {
        const list = kinds ? m.entries.filter((e) => kinds.includes(e.kind)) : m.entries;
        add(m.suggested ? t("list.groupSuggestedVault", { alias: m.alias }) : t("palette.groupVault", { alias: m.alias }), list.map((entry) => ({ type: "elsewhere", vault: m.vault, alias: m.alias, entry })));
      }
    } else if (this.filter === LOCKERS) {
      const words = fold(this.lockerFilterField.value).split(/\s+/).filter(Boolean);
      const shown = this.lockers.filter((l) => words.every((w) => fold(l.name).includes(w)));
      add(t("common.lockers"), shown.map((l) => ({ type: "folder", locker: l.id, folder: null })));
    } else if (this.filter === START) {
      add(t("home.start"), this.startSteps().map((step) => ({ type: "step", step })));
    } else if (kinds || !locker) {
      add(t("palette.groupSecrets"), secrets(entries));
    } else {
      const folder = this.folderFilter()?.folder ?? null;
      add(t("list.groupFolders"), this.trees.children(locker, folder).map((f) => ({ type: "folder", locker, folder: f.id })));
      // Only what the place holds directly (ADR 0076): the rest is one step further.
      add(t("palette.groupSecrets"), secrets(entries.filter((e) => this.trees.folderOf(locker, e.id) === folder)));
    }
    return { rows, groups };
  }

  /** @returns {string} */
  filterTitle() {
    if (this.filter === LOCKERS) return t("common.lockers");
    if (this.filter === START) return t("home.start");
    if (this.filter === "favoris") return t("common.favorites");
    if (this.filter === "corbeille") return t("nav.trash");
    const ff = this.folderFilter();
    if (ff) return this.trees.get(ff.locker, ff.folder)?.name ?? t("list.folder");
    const locker = this.lockerFilter();
    if (locker) return this.lockerName(locker);
    return t("common.allSecrets");
  }

  /** @param {string} locker */
  lockerName(locker) {
    return this.lockers.find((l) => l.id === locker)?.name ?? t("common.locker");
  }

  /** « Casier › Dossier › Sous-dossier ». @param {string} locker @param {string | null} folder */
  placePath(locker, folder) {
    const name = this.lockerName(locker);
    return folder ? `${name}${SEPARATOR}${this.trees.path(locker, folder)}` : name;
  }

  /** A secret that only comes close to what was typed. @param {Row | undefined} r */
  isSuggestion(r) {
    if (r?.type === "secret") return this.suggested;
    return r?.type === "elsewhere" && !!this.elsewhere.find((m) => m.vault === r.vault)?.suggested;
  }

  /** @param {boolean} [again]  See `refresh`. */
  renderList(again = true) {
    const { rows, groups } = this.buildRows();
    this.rows = rows;
    // The line chosen stays chosen; when it went away, the one that took its rank is.
    const kept = this.selectedKey ? rows.findIndex((r) => rowKey(r) === this.selectedKey) : -1;
    this.active = rows.length === 0 ? -1 : kept >= 0 ? kept : Math.max(0, Math.min(this.active, rows.length - 1));
    // A near match is never chosen for the user: Enter must not copy a password nobody asked for.
    if (kept < 0 && this.isSuggestion(rows[0])) this.active = -1;
    if (this.active >= 0 && !this.selectedKey) this.selectedKey = rowKey(rows[this.active]);

    byId("liste-titre").textContent = this.query.trim() ? t("list.resultsTitle") : this.filterTitle();
    this.renderKinds();
    this.renderPlace();
    this.renderEmpty();
    this.list.hidden = rows.length === 0;
    const table = this.inTable();
    byId("vue-secrets").classList.toggle("en-tableau", table);
    byId("casiers-outils").hidden = !table;
    byId("casiers-creer").hidden = !this.hooks.serverReady();
    /** @type {HTMLElement[]} */
    const lines = [];
    if (table) {
      lines.push(h("li", { class: "casier-colonnes", role: "presentation" }, [t("lockers.name"), t("list.people"), t("lockers.secrets"), t("lockers.access")].map((text) => h("span", { text }))));
      void this.loadPeople();
    }
    // One group alone needs no title: the place has its own.
    let group = new Set(groups).size > 1 || this.isSuggestion(rows[0]) ? "" : (groups[0] ?? "");
    for (const [n, r] of rows.entries()) {
      if (groups[n] !== group) {
        group = groups[n];
        lines.push(h("li", { class: "groupe", role: "presentation", text: group }));
      }
      lines.push(this.renderRow(r, n));
    }
    this.list.replaceChildren(...lines);
    this.markActive();
    this.hooks.onPlace();
    this.renderSide(again);
  }

  /** Reads how many people each shared locker has, once, and writes it in the table. */
  async loadPeople() {
    const token = this.people;
    for (const l of this.lockers) {
      if (l.personal || this.people.has(l.id) || !this.shared.get(l.id)?.access) continue;
      this.people.set(l.id, 0);
      try {
        const n = (await api.lockerMembers(l.id)).members.length;
        // The vault was locked, or its lockers read again, meanwhile.
        if (token !== this.people || !this.people.has(l.id)) return;
        this.people.set(l.id, n);
      } catch {
        // Not known: the cell stays empty.
        continue;
      }
      const cell = document.querySelector(`[data-personnes="${l.id}"]`);
      if (cell) cell.textContent = this.peopleOf(l);
    }
  }

  /** @param {import("./api.js").Locker} l */
  peopleOf(l) {
    return l.personal ? t("lockers.onlyYou") : this.people.get(l.id) ? String(this.people.get(l.id)) : "";
  }

  /** A line of the table: what the locker holds, who is in it, what one may do there. @param {import("./api.js").Locker} l */
  lockerCells(l) {
    const info = this.shared.get(l.id);
    const access = this.writes(l.id) ? t("lockers.edit") : !info ? "" : !info.access ? t("lockers.lost") : info.reads ? t("lockers.read") : (info.role ?? "");
    const lost = !!info && !info.access;
    /** @param {string} label @param {string} text */
    const cell = (label, text) => [h("span", { class: "visuellement-cache", text: `${label}, ` }), h("span", { text })];
    return [
      h("span", { class: "casier-nom" }, [avatar(l.name, this.lockerRank(l.id)), h("span", { class: "element-titre", text: l.name })]),
      h("span", { class: "casier-cellule" }, [h("span", { class: "visuellement-cache", text: `${t("list.people")}, ` }), h("span", { "data-personnes": l.id, text: this.peopleOf(l) })]),
      h("span", { class: "casier-cellule" }, cell(t("lockers.secrets"), String(this.countIn(l.id, null)))),
      h("span", { class: "casier-cellule", "data-perdu": lost ? "" : null }, [lost ? h("span", { class: "forme forme-triangle", "aria-hidden": "true" }) : null, ...cell(t("lockers.access"), access)]),
    ];
  }

  /** @param {Row} r @param {number} n */
  renderRow(r, n) {
    const ticked = r.type === "secret" && !!this.picked?.has(r.entry.id);
    const li = h("li", { id: `opt-${rowKey(r)}`, class: `element${ticked ? " coche" : ""}`, role: "option", "aria-selected": "false", "aria-checked": this.picked && r.type === "secret" ? String(ticked) : null }, this.rowContent(r));
    li.addEventListener("click", () => {
      this.choose(n);
      if (this.picked && r.type === "secret") this.tick(r.entry.id);
      else if (r.type !== "secret") this.primary()?.run();
      this.search.focus();
    });
    li.addEventListener("dblclick", () => {
      if (r.type === "secret" && !this.picked) this.primary()?.run();
    });
    li.addEventListener("contextmenu", (ev) => {
      if (this.picked) return;
      this.choose(n);
      this.hooks.onMenu({ x: ev.clientX, y: ev.clientY });
    });
    return li;
  }

  /** @param {Row} r @returns {(Node | null)[]} */
  rowContent(r) {
    /** @param {string} title @param {string} sub @param {boolean} [spoken]  The second line is read as it is. */
    const text = (title, sub, spoken = true) =>
      h("span", { class: "element-texte" }, [
        h("span", { class: "element-titre", text: title }),
        h("span", { class: "element-sous", "aria-hidden": spoken ? null : "true", text: sub }),
      ]);
    if (r.type === "folder") {
      const count = tp("count.secrets", this.countIn(r.locker, r.folder));
      const folder = r.folder ? this.trees.get(r.locker, r.folder) : null;
      const locker = this.lockers.find((l) => l.id === r.locker);
      if (locker && !folder && this.inTable()) return this.lockerCells(locker);
      const info = this.shared.get(r.locker);
      const parent = folder && this.query.trim() ? this.placePath(r.locker, folder.parent) : null;
      const details = [
        !folder && locker && !locker.personal ? t("nav.sharedLocker") : null,
        !folder && info?.role ? t("nav.role", { role: inline(info.role) }) : null,
        !folder && info && !info.access ? t("nav.accessLost") : null,
        folder ? t("nav.folder") : null,
        count,
      ];
      return [
        folder ? h("span", { class: "tuile tuile-lieu", "aria-hidden": "true" }, [icon("dossier")]) : avatar(locker?.name ?? "", this.lockerRank(r.locker)),
        text(folder?.name ?? this.lockerName(r.locker), parent ?? count, false),
        h("span", { class: "visuellement-cache", text: details.filter(Boolean).join(", ") }),
        !folder && locker && !locker.personal ? icon("membres", "marque-partage") : null,
        !folder && info && !info.access ? h("span", { class: "forme forme-triangle" }) : null,
        icon("chevron", "element-suite"),
      ];
    }
    if (r.type === "step") {
      return [h("span", { class: "tuile tuile-lieu", "aria-hidden": "true" }, [icon(r.step.icon)]), text(r.step.title, r.step.action), icon("chevron", "element-suite")];
    }
    const e = r.entry;
    const locker = r.type === "secret" ? this.lockers.find((l) => l.id === e.locker) : null;
    const shared = !!locker && !locker.personal && (this.scope() === HOME || !this.lockerFilter());
    return [
      this.picked && r.type === "secret" ? h("span", { class: "case-lot", "aria-hidden": "true" }, [icon("coche")]) : null,
      tile(e),
      text(e.title, r.type === "elsewhere" ? r.alias : this.rowNote(e)),
      e.favorite && this.scope() !== "favoris"
        ? h("span", { class: "element-favori", title: t("common.favorite") }, [icon("favori", "icone-pleine")])
        : null,
      shared
        ? h("span", { class: "element-partage", title: t("nav.sharedLocker") }, [icon("membres", "marque-partage"), h("span", { class: "visuellement-cache", text: t("nav.sharedLocker") })])
        : null,
    ];
  }

  /** The second line of a secret: who it signs in and, in a search, where it is. @param {Entry} e */
  rowNote(e) {
    if (!this.query.trim() && !this.kind) return subtitle(e);
    return `${foundLogin(e, this.query.trim()) ?? subtitle(e)} · ${this.placePath(e.locker, this.trees.folderOf(e.locker, e.id))}`;
  }

  /** Rank of a locker, for the colour of its mark. @param {string} locker */
  lockerRank(locker) {
    return this.lockers.findIndex((l) => l.id === locker);
  }

  /** The lines above the list: how many secrets, what can be done here, the role in a shared locker. */
  renderPlace() {
    const locker = this.lockers.find((l) => l.id === this.lockerFilter());
    const inLocker = !!locker && !this.query.trim();
    const n = this.rows.length;
    // A locker counts what its folders hold too; elsewhere, the lines shown are what counts.
    byId("liste-compte").textContent = this.query.trim()
      ? tp("list.results", this.rows.filter((r) => !this.isSuggestion(r)).length)
      : this.filter === LOCKERS
        ? tp("count.lockers", n)
        : this.filter === START
          ? tp("home.stepsLeft", n)
          : tp("count.secrets", inLocker && !this.kind ? this.countIn(locker.id, this.folderFilter()?.folder ?? null) : n);
    byId("dossier-nouveau").hidden = !inLocker || !this.writes(locker.id) || this.picked !== null;
    const several = byId("liste-selection");
    several.hidden = this.picked === null && !(inLocker && this.writes(locker.id) && this.rows.filter((r) => r.type === "secret").length > 1);
    several.textContent = this.picked ? t("list.pickDone") : t("list.pick");
    const shared = inLocker && !locker.personal;
    byId("liste-place").hidden = !shared;
    byId("liste-membres").hidden = !shared || this.picked !== null;
    byId("liste-casier-role").textContent = shared ? this.roleText(locker.id) : "";
  }

  /** What this device may do in a shared locker. @param {string} locker */
  roleText(locker) {
    const info = this.shared.get(locker);
    if (!info) return t("list.shared");
    if (!info.access) return t("list.accessLost");
    const role = info.role ? inline(info.role) : t("list.roleNone");
    return info.writes ? t("list.sharedRole", { role }) : t("list.sharedRoleReadOnly", { role });
  }

  /** What an empty list says, and what it offers. */
  renderEmpty() {
    const box = byId("liste-vide");
    box.hidden = this.rows.length > 0;
    if (box.hidden) return;
    const query = this.query.trim();
    const fresh = this.live.length === 0 && this.filter === HOME && !query;
    const f = this.scope();
    const typed = this.inTable() ? this.lockerFilterField.value.trim() : "";
    if (typed) {
      byId("liste-vide-texte").textContent = t("lockers.none", { query: typed });
      byId("vide-creer").hidden = true;
      byId("vide-importer").hidden = true;
      return;
    }
    byId("liste-vide-texte").textContent = query
      ? t("list.emptySearch", { query })
      : fresh
        ? t("home.emptyText")
        : this.kind
          ? t("list.emptyKind")
          : f === "corbeille"
            ? t("list.emptyTrash")
            : f === "favoris"
              ? t("list.emptyFavorites")
              : f === START
                ? t("home.allDone")
                : f.startsWith("dossier:")
                  ? t("list.emptyFolder")
                  : t("list.empty");
    const locker = this.lockerFilter();
    const create = byId("vide-creer");
    create.hidden = !!this.kind || ["corbeille", "favoris", START].includes(f) || (!!locker && !this.writes(locker));
    create.textContent = query ? t("list.addNamed", { query }) : t("list.addSecret");
    byId("vide-importer").hidden = !fresh;
  }

  /** The types of the place shown, with the number of secrets of each. */
  renderKinds() {
    const place = this.placeEntries();
    // i18n-keys: list.type.
    const options = Object.entries(TYPE_FILTERS)
      .map(([id, kinds]) => ({ id, n: place.filter((e) => kinds.includes(e.kind)).length }))
      .filter(({ id, n }) => n > 0 || id === this.kind)
      .map(({ id, n }) => h("option", { value: id, text: t("list.typeCount", { type: t(`list.type.${id}`), n }) }));
    const select = /** @type {HTMLSelectElement} */ (byId("filtre-type"));
    select.replaceChildren(h("option", { value: "", text: t("list.typeEvery") }), ...options);
    select.value = this.kind ?? "";
    select.classList.toggle("actif", this.kind !== null);
    // Nothing to narrow with a single type.
    select.hidden = this.picked !== null || (this.kind === null && options.length < 2);
  }

  markActive() {
    const id = this.active >= 0 ? `opt-${rowKey(this.rows[this.active])}` : "";
    for (const li of this.list.children) {
      if (li.getAttribute("role") === "option") li.setAttribute("aria-selected", li.id === id ? "true" : "false");
    }
    for (const field of [this.search, this.lockerFilterField]) {
      if (id) field.setAttribute("aria-activedescendant", id);
      else field.removeAttribute("aria-activedescendant");
    }
    if (this.active === 0) this.list.parentElement?.scrollTo({ top: 0 });
    else document.getElementById(id)?.scrollIntoView({ block: "nearest" });
  }

  // --- The right side: record of a secret, or content of a place ---------------------------

  /** @param {boolean} again */
  renderSide(again) {
    const r = this.row();
    byId("lot").hidden = this.picked === null;
    if (this.picked) {
      this.renderPicked(this.picked);
      this.hooks.onSelection();
      return;
    }
    const from = JSON.stringify([r && rowKey(r), r?.type === "secret" ? r.entry : null, r?.type === "secret" ? this.trees.folderOf(r.entry.locker, r.entry.id) : null]);
    const secret = r?.type === "secret";
    if (again || from !== this.drawn || !secret) {
      this.drawn = from;
      byId("apercu").hidden = !r || secret;
      byId("fiche-vide").hidden = !!r;
      this.renderRecord();
      if (r && !secret) this.renderPreview(r);
    }
    this.hooks.onSelection();
  }

  // --- Several secrets at once ---------------------------------------------------------------

  /** Starts or ends the choice of several secrets of the locker shown. @param {boolean} on */
  pickSeveral(on) {
    this.picked = on ? new Set() : null;
    this.drawn = "";
    this.renderList();
    this.search.focus();
  }

  /** Whether several secrets can be chosen here. */
  canPick() {
    return !byId("liste-selection").hidden;
  }

  /** @param {string} id */
  tick(id) {
    if (!this.picked) return;
    if (!this.picked.delete(id)) this.picked.add(id);
    this.renderList(false);
  }

  /** The secrets ticked. @returns {Entry[]} */
  ticked() {
    return this.live.filter((e) => this.picked?.has(e.id));
  }

  /** @param {Set<string>} picked */
  renderPicked(picked) {
    // What went away meanwhile is not chosen any more.
    for (const id of picked) if (!this.live.some((e) => e.id === id)) picked.delete(id);
    for (const id of ["apercu", "fiche-contenu", "fiche-vide"]) byId(id).hidden = true;
    this.hideAll();
    this.stopTickers();
    this.recordToken += 1;
    this.drawn = "";
    const list = this.ticked();
    byId("lot-titre").textContent = list.length ? tp("list.picked", list.length) : t("list.pickHint");
    byId("lot-noms").textContent = list.length ? listOf(list.map((e) => e.title)) : t("list.pickHintText");
    for (const id of ["lot-deplacer", "lot-corbeille"]) /** @type {HTMLButtonElement} */ (byId(id)).disabled = list.length === 0;
  }

  /** @param {Exclude<Row, { type: "secret" }>} r */
  renderPreview(r) {
    const mark = byId("apercu-icone");
    const actions = byId("apercu-actions");
    const content = byId("apercu-contenu");
    byId("apercu-masquer").hidden = r.type !== "step";
    byId("apercu-ouvrir").textContent = r.type === "step" ? r.step.action : t("actions.open");
    if (r.type !== "folder") {
      for (const id of ["apercu-membres", "apercu-renommer", "apercu-deplacer", "apercu-supprimer"]) byId(id).hidden = true;
      actions.hidden = false;
      mark.replaceChildren(r.type === "step" ? icon(r.step.icon) : tile(r.entry));
      byId("apercu-titre").textContent = r.type === "step" ? r.step.title : r.entry.title;
      byId("apercu-texte").textContent = r.type === "step" ? r.step.text : t("list.inVault", { alias: r.alias });
      content.replaceChildren();
      return;
    }
    const locker = this.lockers.find((l) => l.id === r.locker);
    const folder = r.folder ? this.trees.get(r.locker, r.folder) : null;
    const writes = this.writes(r.locker);
    mark.replaceChildren(folder ? icon("dossier") : avatar(locker?.name ?? "", this.lockerRank(r.locker)));
    byId("apercu-titre").textContent = folder?.name ?? this.lockerName(r.locker);
    const count = tp("count.secrets", this.countIn(r.locker, r.folder));
    byId("apercu-texte").textContent = !folder && locker && !locker.personal ? `${count}. ${this.roleText(r.locker)}` : count;
    byId("apercu-membres").hidden = !!folder || !locker || locker.personal;
    for (const id of ["apercu-renommer", "apercu-deplacer", "apercu-supprimer"]) byId(id).hidden = !folder || !writes;
    actions.hidden = false;
    const lines = [
      ...this.trees.children(r.locker, r.folder).map((f) =>
        h("li", {}, [icon("dossier", "icone-dossier"), h("span", { class: "element-titre", text: f.name }), h("span", { class: "element-sous", text: String(this.countIn(r.locker, f.id)) })]),
      ),
      ...this.live
        .filter((e) => e.locker === r.locker && this.trees.folderOf(r.locker, e.id) === r.folder)
        .map((e) => h("li", {}, [tile(e), h("span", { class: "element-titre", text: e.title })])),
    ];
    const rest = lines.length - PREVIEW_LINES;
    content.replaceChildren(
      ...lines.slice(0, rest > 1 ? PREVIEW_LINES : lines.length),
      ...(rest > 1 ? [h("li", { class: "texte-secondaire", text: tp("list.more", rest) })] : []),
      ...(lines.length === 0 ? [h("li", { class: "texte-secondaire", text: t("list.emptyPlace") })] : []),
    );
  }

  /** What Enter does on the line chosen; null when it does nothing. @returns {Primary | null} */
  primary() {
    const r = this.row();
    if (!r) return null;
    if (r.type === "folder") return { label: t("actions.open"), run: () => this.enter() };
    if (r.type === "step") return { label: r.step.action, run: r.step.go };
    if (r.type === "elsewhere") return { label: t("actions.open"), run: () => this.hooks.onOpenIn(r.vault, r.entry) };
    const e = r.entry;
    if (e.trash) return this.readOnly(e.locker) ? null : { label: t("record.restore"), run: () => void this.restoreSelected() };
    /** @param {FieldName | "totp" | "ssh"} field @param {string} label @returns {Primary} */
    const copies = (field, label) => ({ label, field, run: () => this.copySelected(field) });
    // The password then the code: what a sign-in asks for, in its order.
    const next = this.copied?.id === e.id && this.copied.field === "password" && this.recordHas("totp");
    if (next) return copies("totp", this.code ? t("record.copyCode", { code: this.code }) : t("record.copyTotp"));
    if (e.kind === "password") return copies("password", t("record.copyPassword"));
    if (e.kind === "totp") return copies("totp", t("record.copyTotp"));
    if (e.kind === "ssh_key") return copies("ssh_public_key", t("record.copyPublicKey"));
    if (e.kind === "note") return copies("notes", t("record.copyContent"));
    if (e.kind === "profile") {
      if (this.recordHas("address")) return { label: t("profile.copyAddress"), field: "address", run: () => this.copies.get("address")?.() };
      if (this.recordHas("email")) return { label: t("profile.copyEmail"), field: "email", run: () => this.copies.get("email")?.() };
      return null;
    }
    // The card of a connection says which of them it holds.
    if (this.recordHas("password")) return copies("password", t("record.copyPassword"));
    if (this.recordHas("ssh")) return copies("ssh", t("record.copyCommand"));
    if (this.recordHas("username")) return copies("username", t("record.copyUsername"));
    return null;
  }

  /** Whether the record shown has this field to copy. @param {string} field */
  recordHas(field) {
    return this.copies.has(field);
  }

  /**
   * Copies a field of the secret chosen, without waiting for its record to be drawn.
   * @param {FieldName | "totp" | "ssh"} field
   */
  copySelected(field) {
    const e = this.selected();
    if (!e || e.trash) return;
    const copy = this.copies.get(field);
    if (copy) {
      copy();
      return;
    }
    const ref = { locker: e.locker, id: e.id };
    if (field === "totp") void this.copyTotp(ref);
    else if (field !== "ssh") void this.copy(ref, field, t(COPY_LABELS[field] ?? "record.content"));
  }

  /** Reveals or hides the main secret value of the record. */
  toggleReveal() {
    /** @type {HTMLButtonElement | null} */ (byId("fiche-champs").querySelector("[data-reveler]"))?.click();
  }

  canReveal() {
    return !!this.selected() && byId("fiche-champs").querySelector("[data-reveler]") !== null;
  }

  /** Whether the form can change the secret chosen. */
  canEdit() {
    const e = this.selected();
    return !!e && !e.trash && EDITABLE.includes(e.kind) && !this.readOnly(e.locker);
  }

  editSelected() {
    const e = this.selected();
    if (e && this.canEdit()) this.hooks.onEdit(e);
  }

  /** Whether the secret chosen, or those ticked, can go to another folder or another locker. */
  canMove() {
    if (this.picked) return this.picked.size > 0;
    const e = this.selected();
    return !!e && !e.trash && !this.readOnly(e.locker) && (this.trees.hasFolders(e.locker) || this.lockers.length > 1);
  }

  /** Whether the folder chosen, or else the one shown, can be renamed, moved or deleted. */
  canChangeFolder() {
    const f = this.targetFolder();
    return !!f && this.writes(f.locker);
  }

  /** The folder an action is about: the one chosen in the list. @returns {{ locker: string, folder: string } | null} */
  targetFolder() {
    const f = this.selectedFolder();
    if (f) return f.folder ? { locker: f.locker, folder: f.folder } : null;
    return this.rows.length === 0 ? this.folderFilter() : null;
  }

  /** @param {string} [id]  The locker chosen when absent. */
  openMembers(id = this.selectedFolder()?.locker) {
    const locker = this.lockers.find((l) => l.id === id);
    if (locker && !locker.personal) this.hooks.onMembers(locker.id, locker.name);
  }

  renderRecord() {
    this.recordToken += 1;
    this.hideAll();
    this.stopTickers();
    this.copies.clear();
    this.typeIt = null;
    this.code = "";
    const entry = this.selected();
    byId("fiche-contenu").hidden = !entry;
    const fields = byId("fiche-champs");
    fields.replaceChildren();
    this.renderMain();
    if (!entry) return;
    const locker = this.lockers.find((l) => l.id === entry.locker);
    const shared = !!locker && !locker.personal;
    // A password says nothing of its type: it is what one expects here.
    const type = byId("fiche-type");
    type.textContent = [entry.kind === "password" ? null : typeName(entry.kind), shared ? t("nav.sharedLocker") : null].filter(Boolean).join(" · ");
    byId("fiche-lieu").textContent = this.placePath(entry.locker, this.trees.folderOf(entry.locker, entry.id));
    byId("fiche-icone").replaceChildren(tile(entry));
    byId("fiche-titre").textContent = entry.title;
    const locked = !entry.trash && this.readOnly(entry.locker);
    byId("fiche-lecture").hidden = !locked;
    byId("fiche-lecture").textContent = locked ? t("record.readOnly") : "";
    byId("fiche-modifier").hidden = !this.canEdit();
    byId("fiche-restaurer").hidden = !entry.trash || this.readOnly(entry.locker);
    byId("fiche-ouvrir").hidden = entry.trash || !["password", "totp"].includes(entry.kind) || entry.hosts.length === 0;

    if (entry.trash) {
      fields.append(info(t("record.state"), t("record.inTrash")));
    }
    if (entry.kind === "ssh_connection" || entry.kind === "rdp_connection") {
      void this.renderConnection(entry, this.recordToken);
    } else if (entry.kind === "profile") {
      void this.renderProfile(entry, this.recordToken);
    } else if (entry.kind === "passkey") {
      void this.renderPasskey(entry, this.recordToken);
    } else if (["password", "note", "ssh_key", "totp"].includes(entry.kind)) {
      void this.renderFields(entry, this.recordToken);
    } else {
      fields.append(info(t("record.content"), t("record.unsupported")));
    }
  }

  // --- The main button, and what the clipboard holds ----------------------------------------

  /** The main button of the record: what Enter does, or « Copié » for a moment. */
  renderMain() {
    const e = this.selected();
    const primary = e && !e.trash && !this.picked ? this.primary() : null;
    const button = byId("fiche-copier");
    button.hidden = !primary;
    if (!e || !primary) {
      byId("fiche-copie-texte").textContent = "";
      byId("fiche-copie-reste").hidden = true;
      return;
    }
    const c = this.copied?.id === e.id ? this.copied : null;
    const fresh = !!c && Date.now() - c.at < COPIED_MS && c.field !== "username";
    const next = !!c && c.field === "password" && primary.field === "totp";
    // Drawn again only when it changes: the TOTP code redraws it, the ring does not.
    const label = fresh && !next ? t("common.copied") : primary.label;
    if (button.textContent !== label) button.textContent = label;
    byId("fiche-copie-texte").textContent = c ? t("record.copiedFor", { label: c.label, n: c.left }) : "";
    const rest = byId("fiche-copie-reste");
    rest.hidden = !c;
    if (c) /** @type {HTMLElement} */ (rest.firstElementChild).style.transform = `scaleX(${c.left / c.seconds})`;
  }

  /**
   * A field was copied: the record counts down to the moment the clipboard is emptied. Where the
   * record is not on screen, an announcement says it instead.
   * @param {string} id @param {string} field @param {string} label @param {number} seconds
   */
  showCopied(id, field, label, seconds) {
    this.forgetCopy();
    const copied = { id, field, label, seconds, left: seconds, at: Date.now() };
    this.copied = copied;
    const seen = !byId("fiche-copier").hidden && byId("fiche").offsetParent !== null && this.selected()?.id === id;
    announce(t("record.copied", { label, s: seconds }), 4000, { quiet: seen });
    this.copyTimer = window.setInterval(() => {
      copied.left = Math.max(0, seconds - Math.floor((Date.now() - copied.at) / 1000));
      if (copied.left === 0) this.forgetCopy();
      this.renderMain();
    }, 1000);
    window.setTimeout(() => {
      if (this.copied === copied) this.renderMain();
    }, COPIED_MS + 20);
    this.renderMain();
    this.hooks.onSelection();
  }

  /** The clipboard was emptied, or the vault is locked. */
  forgetCopy() {
    clearInterval(this.copyTimer);
    this.copied = null;
  }

  /**
   * Names of the fields the current version of a secret holds, read from its history: the
   * core lists the fields present, never a value (`docs/api-locale.md` § 16.2). `null` when
   * the core does not tell (older core, refusal): every field is then drawn as before.
   * @param {import("./api.js").SecretRef} ref
   * @returns {Promise<Set<string> | null>}
   */
  async presentFields(ref) {
    try {
      const versions = await api.history(ref);
      return versions.length ? new Set(versions[0].fields) : null;
    } catch {
      return null;
    }
  }

  /**
   * The fields of a password, a note, an SSH key or a TOTP code. An empty optional field
   * (notes, passphrase, TOTP) is left out; an empty main field says so, without reveal or
   * copy buttons.
   * @param {Entry} entry
   * @param {number} token  Drawing this record belongs to; a later one cancels it.
   */
  async renderFields(entry, token) {
    const ref = { locker: entry.locker, id: entry.id };
    const present = await this.presentFields(ref);
    if (token !== this.recordToken) return;
    /** @param {string} f  A field name of the history (`docs/api-locale.md` § 16.2). */
    const has = (f) => present === null || present.has(f);
    const fields = byId("fiche-champs");
    const totp = (entry.kind === "password" || entry.kind === "totp") && has("totp") && !entry.trash;
    if (!entry.trash) {
      /** @type {import("./api.js").TypedWhat[]} */
      const offered = [];
      if (entry.kind === "password") {
        if (entry.username && has("password")) offered.push("username_password");
        if (has("password")) offered.push("password");
        if (entry.username) offered.push("username");
      }
      if ((entry.kind === "password" || entry.kind === "note") && has("notes")) offered.push("notes");
      if (entry.kind === "ssh_key" && has("ssh_passphrase")) offered.push("ssh_passphrase");
      if (entry.kind === "totp" && entry.username) offered.push("username");
      this.typeIt = this.hooks.autoType.offer(ref, entry.title, offered);
    }
    /**
     * @param {string} label
     * @param {FieldName} field
     */
    const required = (label, field) => (has(field) ? this.secretField(label, ref, field) : emptyField(label));
    if (entry.kind === "password") {
      if (entry.username) fields.append(this.plainField(t("common.username"), entry.username, ref, "username"));
      fields.append(...entry.logins.map((l) => this.loginField(l, ref)));
      fields.append(required(t("common.password"), "password"));
      if (totp) fields.append(this.totpField(ref, token));
      fields.append(...this.siteFields(entry));
      if (entry.tags.length) fields.append(listField(t("record.tags"), entry.tags, "etiquette"));
      if (has("notes")) fields.append(this.secretField(t("common.notes"), ref, "notes"));
    } else if (entry.kind === "note") {
      if (entry.tags.length) fields.append(listField(t("record.tags"), entry.tags, "etiquette"));
      fields.append(required(t("record.content"), "notes"));
    } else if (entry.kind === "totp") {
      if (entry.username) fields.append(this.plainField(t("common.username"), entry.username, ref, "username"));
      if (entry.trash || !has("totp")) fields.append(emptyField(t("common.totpCode")));
      else fields.append(this.totpField(ref, token));
      fields.append(...this.siteFields(entry));
      if (entry.tags.length) fields.append(listField(t("record.tags"), entry.tags, "etiquette"));
      if (has("notes")) fields.append(this.secretField(t("common.notes"), ref, "notes"));
    } else if (entry.kind === "ssh_key") {
      if (entry.username) fields.append(this.plainField(t("common.username"), entry.username, ref, "username"));
      fields.append(required(t("record.publicKey"), "ssh_public_key"));
      if (has("ssh_passphrase")) fields.append(this.secretField(t("record.passphrase"), ref, "ssh_passphrase"));
      if (!entry.trash) {
        const state = await api.sshKeyState(ref).catch(() => null);
        if (token !== this.recordToken) return;
        if (state) fields.append(...sshKeyFields(state));
      }
      if (entry.tags.length) fields.append(listField(t("record.tags"), entry.tags, "etiquette"));
    }
    // What the record holds is known now: the actions offered follow.
    this.renderMain();
    this.hooks.onSelection();
  }

  /**
   * A passkey (ADR 0079): the site and the account it signs in to. The private key is never
   * shown: it only signs, in the core, for this site, through the browser extension.
   * @param {Entry} entry
   * @param {number} token  Drawing this record belongs to; a later one cancels it.
   */
  async renderPasskey(entry, token) {
    const ref = { locker: entry.locker, id: entry.id };
    /** @param {FieldName} f */
    const read = async (f) => {
      try {
        return await api.reveal(ref, f);
      } catch {
        return "";
      }
    };
    const [site, display] = [await read("rp_id"), await read("display_name")];
    if (token !== this.recordToken) return;
    const fields = byId("fiche-champs");
    if (site) fields.append(listField(t("record.site"), [site], "mono"));
    if (entry.username) fields.append(this.plainField(t("common.username"), entry.username, ref, "username"));
    if (display) fields.append(info(t("record.displayName"), display));
    fields.append(info(t("record.privateKey"), t("record.passkeyPrivate")));
    fields.append(info(t("record.protection"), t("record.passkeyProtection")));
    if (entry.tags.length) fields.append(listField(t("record.tags"), entry.tags, "etiquette"));
  }

  /**
   * @param {import("./api.js").SecretRef} ref
   * @param {HTMLElement} [button]
   */
  async copyTotp(ref, button) {
    try {
      const s = await api.totpCopy(ref, false);
      if (button) confirmCopy(button, t("common.copied"));
      this.showCopied(ref.id, "totp", t("common.totpCode"), s);
    } catch (e) {
      const err = asApiError(e);
      if (err.code === "not_found") announce(t("record.noTotp"));
      else this.hooks.onError(err);
    }
  }

  /**
   * The TOTP code of a secret: computed by the core, shown grouped (« 287 082 »), with a ring
   * that empties until the code changes. The code is asked again at the end of each period,
   * only while the record is shown; the core does not count it as activity, so an open record
   * does not keep the vault open. The TOTP secret never reaches the page.
   * @param {import("./api.js").SecretRef} ref
   * @param {number} token  Drawing this record belongs to; a later one stops the refresh.
   */
  totpField(ref, token) {
    const value = h("span", { class: "code-totp", text: "··· ···" });
    const ring = svgRing();
    const left = h("span", { class: "totp-reste", "aria-hidden": "true" });
    const meta = h("span", { class: "decompte" });
    const copy = textButton(t("common.copy"), t("record.copyTotp"));
    copy.dataset.copie = "totp";
    copy.addEventListener("click", () => void this.copyTotp(ref, copy));
    this.copies.set("totp", () => copy.click());
    const row = h("div", { class: "champ-fiche" }, [
      h("dt", { text: t("common.totpCode") }),
      h("dd", { class: "valeur-avec-etat" }, [h("span", {}, [value, meta]), h("span", { class: "totp-minuteur" }, [ring.svg, left])]),
      h("dd", { class: "actions-champ" }, [copy]),
    ]);
    copiesOnClick(row, copy);
    let timer = 0;
    let fetchToken = 0;
    let remaining = 0;
    let period = 30;
    const stop = () => {
      clearInterval(timer);
      timer = 0;
      fetchToken += 1;
      value.textContent = "";
      this.code = "";
      this.tickers.delete(stop);
    };
    const draw = () => {
      ring.set(remaining / period, remaining <= 5);
      left.textContent = t("duration.seconds", { n: remaining });
      row.classList.toggle("totp-bientot", remaining <= 5);
    };
    const load = async () => {
      const mine = ++fetchToken;
      /** @type {import("./api.js").TotpCode} */
      let c;
      try {
        c = await api.totpCode(ref);
      } catch (e) {
        if (mine !== fetchToken || token !== this.recordToken) return;
        stop();
        const err = asApiError(e);
        if (err.code === "not_found") {
          this.copies.delete("totp");
          row.replaceWith(emptyField(t("common.totpCode")));
          this.renderMain();
        } else this.hooks.onError(err);
        return;
      }
      if (mine !== fetchToken || token !== this.recordToken) return;
      this.code = groupDigits(c.code);
      value.textContent = this.code;
      value.setAttribute("aria-label", t("record.totpAria", { code: c.code.split("").join(" ") }));
      period = c.period;
      remaining = c.seconds_left;
      const what = [c.issuer, t("record.totpDigits", { n: c.digits }), t("record.totpPeriod", { n: c.period }), c.algorithm === "SHA-1" ? null : c.algorithm];
      meta.textContent = what.filter(Boolean).join(" · ");
      draw();
      this.renderMain();
    };
    timer = window.setInterval(() => {
      if (token !== this.recordToken) {
        stop();
        return;
      }
      if (remaining > 0) remaining -= 1;
      if (remaining === 0) void load();
      else draw();
    }, 1000);
    this.tickers.add(stop);
    void load();
    return row;
  }

  /**
   * The record of a connection: read from the core, which resolves the links to the SSH key
   * and to the jump hosts. The password and the notes are not in the card; they are revealed
   * and copied one by one, like any secret field.
   * @param {Entry} entry
   * @param {number} token  Drawing this record belongs to; a later one cancels it.
   */
  async renderConnection(entry, token) {
    const ref = { locker: entry.locker, id: entry.id };
    const fields = byId("fiche-champs");
    /** @type {import("./api.js").ConnectionCard} */
    let card;
    try {
      card = await api.connectionCard(ref);
    } catch (e) {
      if (token !== this.recordToken) return;
      const err = asApiError(e);
      if (err.code === "not_found") fields.append(info(t("record.connection"), t("record.connectionGone")));
      else this.hooks.onError(err);
      return;
    }
    if (token !== this.recordToken) return;
    if (!entry.trash) {
      /** @type {import("./api.js").TypedWhat[]} */
      const offered = [];
      if (card.username && card.has_password) offered.push("username_password");
      if (card.has_password) offered.push("password");
      if (card.username) offered.push("username");
      this.typeIt = this.hooks.autoType.offer(ref, entry.title, offered);
    }
    const custom = card.port !== null && card.port !== (card.kind === "rdp" ? 3389 : 22);
    fields.append(
      h("div", { class: "champ-fiche" }, [
        h("dt", { text: t("record.host") }),
        h("dd", {}, [
          h("span", { class: "valeur-secrete", text: card.host ?? "" }),
          h("span", {
            class: "maillon-sous",
            text: ` · ${custom ? t("record.port", { port: card.effective_port }) : t("record.portDefault", { port: card.effective_port })}`,
          }),
        ]),
        ...(entry.trash ? [] : [h("dd", { class: "actions-champ" }, [this.connectionCopy(ref, "host", t("record.host"))])]),
      ]),
    );
    if (card.username) fields.append(this.plainField(t("common.username"), card.username, ref, "username"));
    if (card.domain) fields.append(info(t("common.domain"), card.domain));
    if (card.has_password) fields.append(this.secretField(t("common.password"), ref, "password"));
    if (card.ssh_key) {
      fields.append(
        h("div", { class: "champ-fiche" }, [h("dt", { text: t("common.sshKey") }), h("dd", {}, [h("ul", { class: "chaine" }, [this.linkItem(card.ssh_key, "cle")])])]),
      );
    }
    if (card.jumps.length) {
      fields.append(
        h("div", { class: "champ-fiche" }, [
          h("dt", { text: card.jumps.length > 1 ? t("record.jumps") : t("record.jump") }),
          h("dd", {}, [h("ol", { class: "chaine" }, card.jumps.map((j) => this.linkItem(j, "terminal")))]),
        ]),
      );
    }
    for (const [part, label, command] of /** @type {["ssh" | "sftp", string, string | null][]} */ ([
      ["ssh", t("record.commandSsh"), card.ssh_command],
      ["sftp", t("record.commandSftp"), card.sftp_command],
    ])) {
      if (!command || entry.trash) continue;
      const copy = this.connectionCopy(ref, part, label);
      const row = h("div", { class: "champ-fiche" }, [
        h("dt", { text: label }),
        h("dd", { class: "valeur-secrete", text: command }),
        h("dd", { class: "actions-champ" }, [this.connectionOpen(entry, part, label), copy]),
      ]);
      copiesOnClick(row, copy);
      fields.append(row);
    }
    if (card.host_key) {
      fields.append(
        h("div", { class: "champ-fiche" }, [h("dt", { text: t("record.hostKey") }), h("dd", { class: "valeur-secrete", text: card.host_key })]),
      );
    }
    if (card.tags.length) fields.append(listField(t("record.tags"), card.tags, "etiquette"));
    if (card.has_notes) fields.append(this.secretField(t("common.notes"), ref, "notes"));
    this.renderMain();
    this.hooks.onSelection();
  }

  /**
   * The record of a profile (ADR 0108): each detail with its « Copier », and the postal address
   * as a whole on the main button. Shown without a mask: hiding a name or a city one by one
   * would be in the way without protecting anything.
   * @param {Entry} entry
   * @param {number} token  Drawing this record belongs to; a later one cancels it.
   */
  async renderProfile(entry, token) {
    const ref = { locker: entry.locker, id: entry.id };
    const fields = byId("fiche-champs");
    /** @type {import("./api.js").ProfileCard} */
    let card;
    try {
      card = await api.profileCard(ref);
    } catch (e) {
      if (token === this.recordToken) this.hooks.onError(asApiError(e));
      return;
    }
    if (token !== this.recordToken) return;
    const rows = profileRows(card);
    for (const r of rows) {
      const copy = entry.trash ? null : this.profileCopy(ref, r.part, r.label);
      const row = h("div", { class: "champ-fiche" }, [
        h("dt", { text: r.label }),
        h("dd", { class: "valeur-lignes", text: r.value }),
        ...(copy ? [h("dd", { class: "actions-champ" }, [copy])] : []),
      ]);
      if (copy) copiesOnClick(row, copy);
      fields.append(row);
    }
    const country = profileCountry(card);
    if (country) fields.append(info(t("profile.country"), country));
    if (rows.length === 0 && !country) fields.append(emptyField(t("profile.details")));
    if (card.address && !entry.trash) this.profileCopy(ref, "address", t("profile.address"));
    if (card.tags.length) fields.append(listField(t("record.tags"), card.tags, "etiquette"));
    if (card.has_notes) fields.append(this.secretField(t("common.notes"), ref, "notes"));
    this.renderMain();
    this.hooks.onSelection();
  }

  /**
   * « Copier » of a detail, or of the postal address, of a profile.
   * @param {import("./api.js").SecretRef} ref
   * @param {import("./api.js").ProfileText | "address"} part
   * @param {string} label
   */
  profileCopy(ref, part, label) {
    const copy = textButton(t("common.copy"), t("record.copyField", { label: inline(label) }));
    copy.addEventListener("click", async () => {
      try {
        const s = await api.copyProfile(ref, part);
        confirmCopy(copy, t("common.copied"));
        this.showCopied(ref.id, part, label, s);
      } catch (e) {
        this.hooks.onError(asApiError(e));
      }
    });
    this.copies.set(part, () => copy.click());
    return copy;
  }

  /**
   * « Copier » of the host or of a command of a connection.
   * @param {import("./api.js").SecretRef} ref
   * @param {"host" | "ssh" | "sftp"} part
   * @param {string} label
   */
  connectionCopy(ref, part, label) {
    const copy = textButton(t("common.copy"), t("record.copyField", { label: inline(label) }));
    copy.addEventListener("click", async () => {
      try {
        const s = await api.copyConnection(ref, part);
        confirmCopy(copy, t("common.copied"));
        this.showCopied(ref.id, part, label, s);
      } catch (e) {
        const err = asApiError(e);
        if (err.code === "not_found") announce(t("record.noValue", { label }));
        else this.hooks.onError(err);
      }
    });
    this.copies.set(part, () => copy.click());
    return copy;
  }

  /**
   * « Ouvrir » of a connection: the system's client, in a terminal.
   * @param {Entry} entry
   * @param {"ssh" | "sftp"} client
   * @param {string} label
   */
  connectionOpen(entry, client, label) {
    const open = textButton(t("actions.open"), t("record.openConnection", { title: entry.title, label }));
    open.addEventListener("click", async () => {
      open.disabled = true;
      try {
        const use = await api.openConnection({ locker: entry.locker, id: entry.id }, client);
        // i18n-keys: ssh.opened.
        if (use === "none" || use === "agent") announce(t("record.connectionOpened", { title: entry.title }));
        else announce(t(`ssh.opened.${use}`, { title: entry.title }), 8000);
      } catch (e) {
        this.hooks.onError(asApiError(e));
      } finally {
        open.disabled = false;
      }
    });
    return open;
  }

  /**
   * One link of a connection: the title of its target, which opens its record, and what the
   * core says of it when it is not usable.
   * @param {import("./api.js").ResolvedLink} link
   * @param {string} iconName
   */
  linkItem(link, iconName) {
    const where = link.host ? `${link.username ? `${link.username}@` : ""}${link.host}${link.port ? `:${link.port}` : ""}` : "";
    const known = this.live.some((e) => e.id === link.id);
    /** @type {HTMLElement} */
    let name;
    if (link.title && known) {
      name = h("button", { class: "lien", type: "button", text: link.title });
      name.addEventListener("click", () => this.showSecret(link.id));
    } else {
      name = h("span", { text: link.title ?? t("record.unknownTarget") });
    }
    return h("li", { class: "maillon" }, [
      icon(iconName),
      name,
      where ? h("span", { class: "maillon-sous mono", text: where }) : null,
      link.state === "valid"
        ? null
        : h("span", { class: "etat etat-alerte" }, [h("span", { class: "forme forme-triangle", "aria-hidden": "true" }), linkState(link.state)]),
    ]);
  }

  /**
   * Shows the record of a secret of the vault, where it is stored.
   * @param {string} id
   */
  showSecret(id) {
    const entry = this.live.find((e) => e.id === id);
    if (entry) this.goToSecret(entry);
  }

  /**
   * A field from the index (user name): shown, with a copy button.
   * @param {string} label
   * @param {string} value
   * @param {import("./api.js").SecretRef} ref
   * @param {FieldName} field
   */
  plainField(label, value, ref, field) {
    const copy = textButton(t("common.copy"), t("record.copyField", { label: inline(label) }));
    copy.dataset.copie = field;
    copy.addEventListener("click", () => void this.copy(ref, field, label, copy));
    this.copies.set(field, () => copy.click());
    const row = h("div", { class: "champ-fiche" }, [
      h("dt", { text: label }),
      h("dd", { class: "valeur-secrete", text: value }),
      h("dd", { class: "actions-champ" }, [copy]),
    ]);
    copiesOnClick(row, copy);
    return row;
  }

  /**
   * Another login of the same account (ADR 0107), under the name the user gave it.
   * @param {import("./api.js").Login} login
   * @param {import("./api.js").SecretRef} ref
   */
  loginField(login, ref) {
    const label = login.label ?? t("record.otherLogin");
    const copy = textButton(t("common.copy"), t("record.copyField", { label: `${inline(label)}, ${login.value}` }));
    copy.addEventListener("click", async () => {
      try {
        const s = await api.copyLogin(ref, login.value);
        confirmCopy(copy, t("common.copied"));
        this.showCopied(ref.id, "username", label, s);
      } catch (e) {
        this.hooks.onError(asApiError(e));
      }
    });
    const row = h("div", { class: "champ-fiche" }, [
      h("dt", { text: label }),
      h("dd", { class: "valeur-secrete", text: login.value }),
      h("dd", { class: "actions-champ" }, [copy]),
    ]);
    copiesOnClick(row, copy);
    return row;
  }

  /**
   * A secret field: masked; revealed on request for a few seconds; copied without being
   * shown.
   * @param {string} label
   * @param {import("./api.js").SecretRef} ref
   * @param {FieldName} field
   */
  secretField(label, ref, field) {
    const value = h("span", { class: "valeur-secrete valeur-masquee", text: mask() });
    const countdown = h("span", { class: "decompte", "aria-live": "polite" });
    const shape = h("span", { class: "etat etat-scelle" }, [
      h("span", { class: "forme forme-carre", "aria-hidden": "true" }),
      t("record.sealed"),
    ]);
    const revealLabel = t("record.revealField", { label: inline(label) });
    const hideLabel = t("record.hideField", { label: inline(label) });
    const reveal = textButton(t("record.reveal"), revealLabel);
    const copy = textButton(t("common.copy"), t("record.copyField", { label: inline(label) }));
    // A line along the bottom of the row that empties until the value is sealed again.
    const rest = h("span", { class: "scellement-reste", "aria-hidden": "true" });

    let timer = 0;
    let left = 0;
    const gone = () => {
      this.copies.delete(field);
      row.replaceWith(emptyField(label));
    };
    const hide = () => {
      clearInterval(timer);
      timer = 0;
      value.textContent = mask();
      value.classList.add("valeur-masquee");
      settle(value);
      row.classList.remove("descelle");
      rest.style.transition = "none";
      countdown.textContent = "";
      reveal.textContent = t("record.reveal");
      reveal.setAttribute("aria-label", revealLabel);
      shape.className = "etat etat-scelle";
      shape.replaceChildren(h("span", { class: "forme forme-carre", "aria-hidden": "true" }), t("record.sealed"));
      this.hiders.delete(hide);
    };
    reveal.addEventListener("click", async () => {
      if (timer) {
        hide();
        return;
      }
      let text;
      try {
        text = await api.reveal(ref, field);
      } catch (e) {
        const err = asApiError(e);
        if (err.code === "not_found") {
          gone();
          return;
        }
        this.hooks.onError(err);
        return;
      }
      if (text === "") {
        // Present but empty (written by an older client or an import): nothing to show.
        gone();
        return;
      }
      value.textContent = text;
      text = "";
      value.classList.remove("valeur-masquee");
      reveal.textContent = t("common.hide");
      reveal.setAttribute("aria-label", hideLabel);
      shape.className = "etat etat-ouvert";
      shape.replaceChildren(h("span", { class: "forme forme-rond", "aria-hidden": "true" }), t("record.unsealed"));
      left = this.hooks.revealSeconds();
      settle(value);
      row.classList.add("descelle");
      rest.style.transition = "none";
      rest.style.transform = "scaleX(1)";
      void rest.getBoundingClientRect();
      rest.style.transition = `transform ${left}s linear`;
      rest.style.transform = "scaleX(0)";
      countdown.textContent = t("record.hiddenIn", { n: left });
      this.hiders.add(hide);
      timer = window.setInterval(() => {
        left -= 1;
        if (left <= 0) hide();
        else countdown.textContent = t("record.hiddenIn", { n: left });
      }, 1000);
    });
    copy.dataset.copie = field;
    reveal.dataset.reveler = field;
    copy.addEventListener("click", () => void this.copy(ref, field, label, copy));
    const row = h("div", { class: "champ-fiche" }, [
      h("dt", { text: label }),
      h("dd", { class: "valeur-avec-etat" }, [h("span", {}, [value, countdown]), shape, rest]),
      h("dd", { class: "actions-champ" }, [reveal, copy]),
    ]);
    this.copies.set(field, () => copy.click());
    copiesOnClick(row, copy);
    return row;
  }

  /**
   * @param {import("./api.js").SecretRef} ref
   * @param {FieldName} field
   * @param {string} label
   * @param {HTMLElement} [button]  The button pressed: it says « Copié » for a moment.
   */
  async copy(ref, field, label, button) {
    try {
      const s = await api.copyField(ref, field);
      if (button) confirmCopy(button, t("common.copied"));
      this.showCopied(ref.id, field, label, s);
    } catch (e) {
      const err = asApiError(e);
      if (err.code === "not_found") announce(t("record.noValue", { label }));
      else this.hooks.onError(err);
    }
  }

  /**
   * The sites of a record, a line each: a link, and a button that says what it does. A secret in
   * the trash shows them as plain text, since it opens nothing.
   * @param {Entry} entry
   * @returns {HTMLElement[]}
   */
  siteFields(entry) {
    if (entry.trash) return entry.hosts.length ? [listField(t("record.sites"), entry.hosts, "mono")] : [];
    return entry.hosts.map((host) => {
      const link = h("button", { type: "button", class: "lien lien-site", title: t("record.openSite"), text: host });
      const open = textButton(t("actions.open"), t("record.openSiteName", { host }));
      for (const b of [link, open]) b.addEventListener("click", () => void this.openSite(entry, host));
      return h("div", { class: "champ-fiche" }, [h("dt", { text: t("record.site") }), h("dd", {}, [link]), h("dd", { class: "actions-champ" }, [open])]);
    });
  }

  /**
   * Opens a web address of a secret in the default browser: the first one (double click in
   * the list), or the first one on `host` (a site of the record). The application reads the
   * address from the vault: the interface names only the secret and a site it shows.
   * @param {Entry} entry
   * @param {string} [host]
   */
  async openSite(entry, host) {
    if (entry.trash) return;
    try {
      await api.openSite({ locker: entry.locker, id: entry.id }, host);
      announce(t("record.siteOpened", { title: entry.title }));
    } catch (e) {
      const err = /** @type {import("./api.js").ApiError} */ (e);
      if (err.code === "no_web_address") announce(err.message);
      else this.hooks.onError(err);
    }
  }

  async toggleFavorite() {
    const entry = this.selected();
    if (!entry) return;
    try {
      await api.update({ locker: entry.locker, id: entry.id }, { favorite: !entry.favorite });
      announce(entry.favorite ? t("record.unfavorited") : t("record.favorited"));
      await this.refresh();
    } catch (e) {
      this.hooks.onError(/** @type {any} */ (e));
    }
  }

  async restoreSelected() {
    const entry = this.selected();
    if (!entry || !entry.trash) return;
    try {
      await api.restore({ locker: entry.locker, id: entry.id });
      announce(t("record.restored", { title: entry.title }));
      this.selectedKey = null;
      await this.refresh();
    } catch (e) {
      this.hooks.onError(/** @type {any} */ (e));
    }
  }

  /** Shows the versions of the selected secret. */
  openHistory() {
    const entry = this.selected();
    if (entry) this.hooks.onHistory(entry);
  }

  /** Moves the selected secret, or those ticked, to another folder or another locker (ADR 0103). */
  moveSelected() {
    const one = this.selected();
    const list = this.picked ? this.ticked() : one && !one.trash ? [one] : [];
    if (list.length === 0) return;
    void this.transferDialog.open(list, this.lockers, this.trees);
  }

  /** What was moved is elsewhere now. @param {{ locker: string, folder: string | null, id: string | null } | null} to */
  async moved(to) {
    this.picked = null;
    // A secret moved alone is followed only in a list that shows it still.
    this.selectedKey = to?.id ?? null;
    await this.refresh();
  }

  /**
   * Where a new folder goes: the place shown; in a list of several lockers, the place chosen or
   * the locker of the secret chosen; else the personal locker.
   */
  newFolderPlace() {
    if (this.filter === "corbeille") return null;
    const shown = this.lockerFilter();
    const near = this.selected()?.locker ?? this.lockers.find((l) => l.personal)?.id;
    const at = shown ? { locker: shown, folder: this.folderFilter()?.folder ?? null } : (this.selectedFolder() ?? (near ? { locker: near, folder: null } : null));
    return at && this.writes(at.locker) ? at : null;
  }

  /**
   * @param {{ locker: string, folder: string | null } | null} [at]
   * @param {string} [suggested]  Name to start from.
   * @param {(id: string, name: string) => void} [done]
   */
  newFolder(at = this.newFolderPlace(), suggested = "", done) {
    if (!at) return;
    const { locker, folder: parent } = at;
    const lockerName = this.lockers.find((l) => l.id === locker)?.name ?? t("common.locker");
    this.folderDialog.open({
      title: t("list.newFolder"),
      // The locker is always named: it may not be the one shown.
      text: t("folder.newIn", { path: [lockerName, parent ? this.trees.path(locker, parent) : ""].filter(Boolean).join(SEPARATOR) }),
      submit: t("folder.create"),
      name: suggested,
      run: async (name) => {
        const made = await api.createFolder(locker, name, parent);
        if (!done && this.lockerFilter() === locker) this.selectedKey = `d-${made}`;
        announce(t("folder.created", { name }));
        await this.refresh();
        done?.(made, name);
      },
    });
  }

  renameFolder() {
    const ff = this.targetFolder();
    const folder = ff && this.trees.get(ff.locker, ff.folder);
    if (!ff || !folder) return;
    this.folderDialog.open({
      title: t("folder.renameTitle"),
      text: this.trees.path(ff.locker, ff.folder),
      submit: t("common.rename"),
      name: folder.name,
      run: async (name) => {
        await api.renameFolder(ff.locker, ff.folder, name);
        announce(t("folder.renamed"));
        await this.refresh();
      },
    });
  }

  moveFolder() {
    const ff = this.targetFolder();
    const folder = ff && this.trees.get(ff.locker, ff.folder);
    if (!ff || !folder) return;
    this.transferDialog.openFolder(ff.locker, folder, this.lockers, this.trees);
  }

  async deleteFolder() {
    const ff = this.targetFolder();
    const folder = ff && this.trees.get(ff.locker, ff.folder);
    if (!ff || !folder) return;
    const subs = this.trees.subtree(ff.locker, ff.folder).size - 1;
    const secrets = this.countIn(ff.locker, ff.folder);
    const what = secrets === 0 ? t("folder.noSecretToTrash") : tp("folder.secretsToTrash", secrets);
    const path = this.trees.path(ff.locker, ff.folder);
    const ok = await confirmDialog(
      t("folder.deleteTitle"),
      subs > 0 ? tp("folder.deleteWithSubs", subs, { path, what }) : t("folder.deleteText", { path, what }),
      t("common.delete"),
    );
    if (!ok) return;
    try {
      const n = await api.deleteFolder(ff.locker, ff.folder);
      announce(n === 0 ? t("folder.deleted") : tp("folder.deletedWithSecrets", n));
      this.selectedKey = null;
      this.pointed = false;
      await this.refresh();
    } catch (e) {
      this.hooks.onError(/** @type {any} */ (e));
    }
  }

  /** Puts the secret chosen, or those ticked, in the trash; from the trash, deletes it for good. */
  async deleteSelected() {
    const one = this.selected();
    const list = this.picked ? this.ticked() : one ? [one] : [];
    if (list.length === 0) return;
    if (!this.picked && one?.trash) return this.purge(one);
    /** @type {import("./api.js").SecretRef[]} */
    const done = [];
    try {
      for (const e of list) {
        const ref = { locker: e.locker, id: e.id };
        await api.remove(ref, false);
        done.push(ref);
      }
    } catch (e) {
      this.hooks.onError(/** @type {any} */ (e));
    }
    if (done.length === 0) return;
    this.lastTrashed = done;
    const text = done.length === 1 ? t("record.trashedNamed", { title: list[0].title }) : tp("record.trashedMany", done.length);
    announce(text, 8000, { action: { label: t("common.undo"), run: () => void this.undoTrash() } });
    this.picked = null;
    this.selectedKey = null;
    // The next one is chosen by the list, not by the user.
    this.pointed = false;
    await this.refresh();
  }

  /** Takes back out of the trash what was just put there. */
  async undoTrash() {
    const refs = this.lastTrashed;
    this.lastTrashed = [];
    if (refs.length === 0) return;
    try {
      for (const [n, ref] of refs.entries()) {
        await api.restore(ref).catch((e) => {
          // What is still in the trash can be asked for again.
          this.lastTrashed = refs.slice(n);
          throw e;
        });
      }
      this.selectedKey = refs[0].id;
      announce(tp("record.untrashed", refs.length));
    } catch (e) {
      this.hooks.onError(/** @type {any} */ (e));
    }
    await this.refresh();
  }

  /** Deletes a secret of the trash for good, once confirmed. @param {Entry} entry */
  async purge(entry) {
    if (!(await confirmDialog(t("record.purgeTitle"), t("record.purgeText", { title: entry.title }), t("common.delete")))) return;
    try {
      await api.remove({ locker: entry.locker, id: entry.id }, true);
      announce(t("record.purged"));
      this.selectedKey = null;
      await this.refresh();
    } catch (e) {
      this.hooks.onError(/** @type {any} */ (e));
    }
  }
}

/** Several names in one phrase, as the language writes a list (« A, B et C »). @param {string[]} names */
export function listOf(names) {
  return new Intl.ListFormat(locale(), { type: "conjunction" }).format(names);
}

/**
 * A value that changes in place (masked ↔ revealed) settles from a slight blur, so the two
 * states blend instead of swapping abruptly. Opacity only when motion is reduced.
 * @param {Element} el
 */
function settle(el) {
  el.animate(
    still() ? [{ opacity: 0.4 }, { opacity: 1 }] : [{ opacity: 0.4, filter: "blur(3px)" }, { opacity: 1, filter: "blur(0)" }],
    { duration: 200, easing: "cubic-bezier(0.23, 1, 0.32, 1)" },
  );
}

/**
 * A code with its digits grouped by three (six digits) or four (seven or eight), easier to read
 * and to type: « 287 082 », « 9428 7082 ».
 * @param {string} code
 */
function groupDigits(code) {
  const cut = code.length === 6 ? 3 : code.length > 6 ? 4 : 0;
  return cut ? `${code.slice(0, cut)} ${code.slice(cut)}` : code;
}

/**
 * The ring of a TOTP code: full at the start of a period, empty when the code changes.
 * @returns {{ svg: SVGSVGElement, set: (fraction: number, soon: boolean) => void }}
 */
function svgRing() {
  const ns = "http://www.w3.org/2000/svg";
  const svg = /** @type {SVGSVGElement} */ (document.createElementNS(ns, "svg"));
  svg.setAttribute("class", "totp-anneau");
  svg.setAttribute("viewBox", "0 0 36 36");
  svg.setAttribute("aria-hidden", "true");
  svg.setAttribute("focusable", "false");
  const track = document.createElementNS(ns, "circle");
  const arc = document.createElementNS(ns, "circle");
  for (const c of [track, arc]) {
    c.setAttribute("cx", "18");
    c.setAttribute("cy", "18");
    c.setAttribute("r", "15");
  }
  track.setAttribute("class", "totp-anneau-fond");
  arc.setAttribute("class", "totp-anneau-arc");
  const length = 2 * Math.PI * 15;
  arc.setAttribute("stroke-dasharray", String(length));
  svg.append(track, arc);
  return {
    svg,
    set: (fraction, soon) => {
      const f = Math.max(0, Math.min(1, fraction));
      arc.setAttribute("stroke-dashoffset", String(length * (1 - f)));
      svg.classList.toggle("totp-anneau-bientot", soon);
    },
  };
}

/**
 * The whole row of a field copies it, as its button does; not while a text is being selected,
 * nor on a button or a link of the row.
 * @param {HTMLElement} row
 * @param {HTMLButtonElement} copy
 */
function copiesOnClick(row, copy) {
  row.classList.add("champ-copiable");
  row.addEventListener("click", (e) => {
    if (/** @type {HTMLElement} */ (e.target).closest("button") || String(getSelection() ?? "")) return;
    copy.click();
  });
}

/** Letters of a name, for its mark: « PostgreSQL principal » gives « PP ». @param {string} name */
function initials(name) {
  const words = name.split(/[\s.\-–—_/]+/).filter((w) => /[\p{L}\p{N}]/u.test(w));
  const long = words.filter((w) => [...w].length > 2);
  const from = long.length > 1 ? long : words;
  const letters = from.length > 1 ? [[...from[0]][0], [...from[1]][0]] : [...(from[0] ?? "?")].slice(0, 2);
  return letters.join("").toLocaleUpperCase(locale());
}

/** The mark of a secret: its letters for a password, the icon of its type for the others. @param {Entry} e */
function tile(e) {
  if (e.kind !== "password") return h("span", { class: "tuile tuile-type", "aria-hidden": "true" }, [icon(TYPE_ICONS[e.kind] ?? TYPE_ICONS.unknown)]);
  const letters = initials(e.title);
  // A stable tone per title, among the neutral ones of the charter.
  const tone = [...e.title].reduce((n, c) => n + (c.codePointAt(0) ?? 0), 0) % 4;
  return h("span", { class: `tuile ton-${tone}`, "aria-hidden": "true", text: letters });
}

/** The mark of a locker. @param {string} name @param {number} rank */
export function avatar(name, rank) {
  return h("span", { class: `tuile avatar avatar-${Math.max(0, rank) % 4}`, "aria-hidden": "true", text: ([...name.trim()][0] ?? "·").toLocaleUpperCase(locale()) });
}

/** The other login a search found, when the main one does not match. @param {Entry} e @param {string} query */
function foundLogin(e, query) {
  const q = query.toLowerCase();
  if (!q || e.username?.toLowerCase().includes(q)) return null;
  return e.logins.find((l) => l.value.toLowerCase().includes(q))?.value ?? null;
}

/** Who a secret signs in, or what it is. @param {Entry} e */
export function subtitle(e) {
  if (e.kind === "password") return e.username || e.hosts[0] || typeName("password");
  if (e.kind === "totp") return e.username ? `${typeName("totp")} · ${e.username}` : typeName("totp");
  if (e.kind === "passkey") return e.username ? `${typeName("passkey")} · ${e.username}` : typeName("passkey");
  if (e.kind === "ssh_connection" || e.kind === "rdp_connection") {
    const where = `${e.username ? `${e.username}@` : ""}${e.hosts[0] ?? ""}`;
    return where ? `${e.kind === "rdp_connection" ? "RDP" : "SSH"} · ${where}` : typeName(e.kind);
  }
  return typeName(e.kind);
}

/**
 * A field the secret does not hold: its name and "Vide", with nothing to reveal or copy.
 * @param {string} label
 */
function emptyField(label) {
  return h("div", { class: "champ-fiche" }, [h("dt", { text: label }), h("dd", { class: "valeur-vide", text: t("record.emptyValue") })]);
}

/** Names of the key types, as people write them. @type {Record<string, string>} */
const KEY_TYPES = { "ssh-ed25519": "Ed25519", "ecdsa-sha2-nistp256": "ECDSA P-256", "ecdsa-sha2-nistp384": "ECDSA P-384" };

/**
 * What an SSH key is and, when the agent cannot sign with it, why (ADR 0109).
 * @param {import("./api.js").SshKeyState} state
 */
function sshKeyFields(state) {
  const fields = [];
  if (state.key_type) {
    const type = info(t("ssh.key.type"), KEY_TYPES[state.key_type] ?? state.key_type);
    if (state.below_threshold) type.querySelector("dd")?.append(h("p", { class: "aide", text: t("ssh.key.belowThreshold") }));
    fields.push(type);
  }
  // i18n-keys: ssh.key.
  if (["passphrase_missing", "type_refused", "unreadable"].includes(state.state)) fields.push(info(t("ssh.key.use"), t(`ssh.key.${state.state}`)));
  return fields;
}

/**
 * @param {string} label
 * @param {string} text
 */
function info(label, text) {
  return h("div", { class: "champ-fiche" }, [h("dt", { text: label }), h("dd", { text })]);
}

/**
 * @param {string} label
 * @param {string[]} items
 * @param {string} cls
 */
function listField(label, items, cls) {
  return h("div", { class: "champ-fiche" }, [
    h("dt", { text: label }),
    h("dd", {}, items.map((t) => h("span", { class: cls === "etiquette" ? "etiquette" : "mono etiquette", text: t }))),
  ]);
}
