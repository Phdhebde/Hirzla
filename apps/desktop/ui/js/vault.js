// @ts-check
// The open vault: lockers, list of secrets, search and the record of one secret.

import { api } from "./api.js";
import { announce, asApiError, byId, confirmCopy, confirmDialog, h, icon, iconButton, mask, setIconButton } from "./dom.js";
import { FolderDialog, SEPARATOR, Trees } from "./folders.js";
import { formatDate, locale, lower, t, tp } from "./i18n.js";
import { slide, still } from "./motion.js";

/** @typedef {import("./api.js").Entry} Entry */
/** @typedef {import("./api.js").Locker} Locker */
/** @typedef {import("./api.js").FieldName} FieldName */

/** Types of secret that have a name in the catalog (`kind.<type>`); any other is « Secret ». */
const KIND_NAMES = ["password", "note", "ssh_key", "ssh_connection", "rdp_connection", "totp", "passkey", "file"];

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
function inline(label) {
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
  unknown: "secret",
});

/** Types the list can be narrowed to (chips above the list), with the kinds each one gathers. */
const TYPE_FILTERS = /** @type {Record<string, string[]>} */ ({
  password: ["password", "totp"],
  ssh_key: ["ssh_key"],
  connexion: ["ssh_connection", "rdp_connection"],
  note: ["note"],
});

/** Types the form can change. */
const EDITABLE = ["password", "note", "totp", "ssh_connection", "rdp_connection"];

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

/** Fields a version may name as changed (catalog keys `field.<name>`, lower case). */
const FIELD_LABELS = ["title", "username", "password", "notes", "favorite", "totp", "ssh_private_key", "ssh_public_key", "ssh_passphrase", "passkey", "other"];

/** Secret fields of a version that may be revealed or copied, with the catalog keys of their labels. */
const VERSION_SECRETS = /** @type {[FieldName, string][]} */ ([
  ["password", "common.password"],
  ["notes", "common.notes"],
  ["ssh_passphrase", "record.passphrase"],
]);

/**
 * @typedef {object} VaultHooks
 * @property {(e: import("./api.js").ApiError) => void} onError  Refusal not handled here.
 * @property {(e: import("./api.js").ApiError) => boolean} handles  Refusals that change the screen.
 * @property {() => number} revealSeconds  How long a revealed value stays visible.
 * @property {(entry: Entry) => void} onEdit  Opens the form on this secret.
 * @property {() => void} onNew  Opens the form of a new secret, in the place shown.
 * @property {(locker: string, name: string) => void} onMembers  Opens the members of a shared locker.
 * @property {() => void} onPlace  The place shown changed, or its name did.
 * @property {() => void} onSelection  The line chosen changed: the actions offered may too.
 * @property {() => void} onActions  Opens the actions of the line chosen.
 * @property {() => boolean} severalVaults  Whether the search also asks the other open vaults.
 * @property {(vault: string, entry: Entry) => void} onOpenIn  Shows a secret of another open vault.
 * @property {(live: Entry[]) => Promise<Step[]>} steps  What is left of « Bien démarrer ».
 * @property {() => void} onHideSteps  « Bien démarrer » is not wanted any more.
 * @property {() => void} onImport  Shows the import.
 * @property {import("./autotype.js").AutoType} autoType  Typing into another application.
 */

/**
 * What the server mode says of a shared locker, ready to show.
 * @typedef {{ role: string | null, access: boolean, writes: boolean }} SharedInfo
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

/** What `Enter` does on the line chosen. @typedef {{ label: string, run: () => void }} Primary */

/** The place where the vault opens: its lockers and its favourites. */
export const HOME = "accueil";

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

export class VaultView {
  /** @param {VaultHooks} hooks */
  constructor(hooks) {
    this.hooks = hooks;
    /** @type {Entry[]} Secrets listed: those of the search, of the trash, or the whole vault. */
    this.entries = [];
    /** @type {Entry[]} Every secret out of the trash, whatever is searched. */
    this.live = [];
    /** @type {import("./api.js").VaultMatches[]} What the other open vaults answer to the search. */
    this.elsewhere = [];
    /** @type {Step[]} */
    this.steps = [];
    /** @type {Locker[]} */
    this.lockers = [];
    /** @type {Map<string, SharedInfo>} Shared lockers, by identifier (server mode). */
    this.shared = new Map();
    /** Folders of each locker (ADR 0076). */
    this.trees = new Trees();
    this.folderDialog = new FolderDialog(hooks.handles);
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

    this.search = /** @type {HTMLInputElement} */ (byId("recherche"));
    this.list = byId("liste-secrets");

    const kinds = /** @type {HTMLSelectElement} */ (byId("filtre-type"));
    kinds.addEventListener("change", () => {
      this.kind = kinds.value || null;
      this.active = 0;
      this.selectedKey = null;
      this.renderList();
      this.search.focus();
    });
    this.search.addEventListener("input", () => {
      clearTimeout(this.searchTimer);
      this.searchTimer = window.setTimeout(() => this.runSearch(this.search.value), 120);
    });

    byId("fiche-modifier").addEventListener("click", () => this.editSelected());
    byId("fiche-favori").addEventListener("click", () => void this.toggleFavorite());
    byId("fiche-restaurer").addEventListener("click", () => void this.restoreSelected());
    byId("fiche-deplacer").addEventListener("click", () => this.moveSelected());
    byId("fiche-menu").addEventListener("click", () => this.hooks.onActions());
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
    byId("vide-creer").addEventListener("click", () => this.hooks.onNew());
    byId("vide-importer").addEventListener("click", () => this.hooks.onImport());
    byId("dialogue-historique").addEventListener("close", () => {
      this.hideAll();
      byId("historique-liste").replaceChildren();
    });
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

  /** The locker shown alone, or the locker of the folder shown, if any. @returns {string | null} */
  lockerFilter() {
    if (this.filter.startsWith("casier:")) return this.filter.slice("casier:".length);
    return this.folderFilter()?.locker ?? null;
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

  /**
   * New state of the shared lockers (server mode).
   * @param {Map<string, SharedInfo>} shared
   */
  setShared(shared) {
    this.shared = shared;
    if (this.lockers.length > 0) this.renderList();
  }

  /** Icon name of a type of secret. @param {string} kind @returns {string} */
  static iconOf(kind) {
    return TYPE_ICONS[kind] ?? TYPE_ICONS.unknown;
  }

  // --- Moving ------------------------------------------------------------------------------

  /**
   * Shows a place: the home view, a locker, a folder, the favourites, every secret, the trash.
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
    this.kind = null;
    this.selectedKey = select;
    this.active = 0;
    // What is already known is drawn at once; the core is asked for the rest.
    if (filter !== "corbeille" && from !== "corbeille" && this.lockers.length > 0) {
      this.entries = this.live;
      this.elsewhere = [];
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
    const locker = this.lockerFilter();
    this.setFilter(HOME, { select: locker ? `c-${locker}` : null });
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
    this.elsewhere = [];
    this.steps = [];
    this.lockers = [];
    this.shared = new Map();
    this.trees.clear();
    this.rows = [];
    this.active = -1;
    this.selectedKey = null;
    this.filter = HOME;
    this.visited = [HOME];
    this.at = 0;
    this.query = "";
    this.kind = null;
    this.drawn = "";
    this.search.value = "";
    this.search.removeAttribute("aria-activedescendant");
    this.list.replaceChildren();
    byId("filtre-type").replaceChildren();
    for (const id of ["liste-place", "liste-vide", "fiche-contenu", "apercu"]) byId(id).hidden = true;
    for (const id of ["fiche-champs", "fiche-principales", "fiche-icone", "apercu-icone", "apercu-contenu"]) byId(id).replaceChildren();
    for (const id of ["liste-titre", "liste-compte", "liste-casier-role", "liste-vide-texte", "fiche-titre", "fiche-type", "fiche-lieu", "apercu-titre", "apercu-texte"]) {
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
    const common = query !== "" && this.filter === HOME && this.hooks.severalVaults();
    let whole;
    let found;
    /** @type {import("./api.js").VaultMatches[]} */
    let elsewhere;
    try {
      [whole, found, elsewhere] = await Promise.all([
        api.list("", false),
        query || trash ? api.list(query, trash) : null,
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
    this.lockers = whole.lockers;
    this.entries = found ? found.entries : this.live;
    this.elsewhere = elsewhere;
    this.trees.set(trees);
    this.leaveGonePlace();
    this.renderList(again);
    this.loading = null;
    if (this.filter === HOME && !query) await this.readSteps(token);
  }

  /** The place shown was deleted or moved away by another device: back to what holds it. */
  leaveGonePlace() {
    const ff = this.folderFilter();
    if (ff && !this.trees.get(ff.locker, ff.folder)) this.filter = `casier:${ff.locker}`;
    const locker = this.lockerFilter();
    if (locker && !this.lockers.some((l) => l.id === locker)) this.filter = HOME;
  }

  /** « Bien démarrer » reads more states of the core: it comes after the list. @param {number} token */
  async readSteps(token) {
    const steps = await this.hooks.steps(this.live).catch(() => []);
    if (token !== this.refreshToken || JSON.stringify(steps) === JSON.stringify(this.steps)) return;
    this.steps = steps;
    this.renderList(false);
  }

  /** Removes « Bien démarrer » from the home view, for good. */
  hideSteps() {
    this.hooks.onHideSteps();
    this.steps = [];
    this.selectedKey = null;
    this.active = 0;
    this.renderList();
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
    if (this.filter === "corbeille") return this.entries.filter((e) => e.trash);
    const live = this.entries.filter((e) => !e.trash);
    if (this.filter === "favoris") return live.filter((e) => e.favorite);
    const locker = this.lockerFilter();
    return locker ? this.inside(live, locker, this.folderFilter()?.folder ?? null) : live;
  }

  /** Lockers and folders whose name matches the search, in the place shown. @returns {Row[]} */
  matchingFolders() {
    if (this.filter !== HOME && !this.lockerFilter()) return [];
    const words = lower(this.query).split(/\s+/).filter(Boolean);
    /** @param {string} name */
    const matches = (name) => words.every((w) => lower(name).includes(w));
    const here = this.lockerFilter();
    const at = this.folderFilter()?.folder ?? null;
    /** @type {Row[]} */
    const out = [];
    for (const l of this.lockers) {
      if (here && l.id !== here) continue;
      if (!here && matches(l.name)) out.push({ type: "folder", locker: l.id, folder: null });
      const under = at ? this.trees.subtree(l.id, at) : null;
      for (const f of this.trees.all(l.id)) {
        if (f.id !== at && (!under || under.has(f.id)) && matches(f.name)) out.push({ type: "folder", locker: l.id, folder: f.id });
      }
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
      add(t("palette.groupSecrets"), secrets(entries));
      for (const m of this.elsewhere) {
        const list = kinds ? m.entries.filter((e) => kinds.includes(e.kind)) : m.entries;
        add(t("palette.groupVault", { alias: m.alias }), list.map((entry) => ({ type: "elsewhere", vault: m.vault, alias: m.alias, entry })));
      }
    } else if (kinds || (!locker && this.filter !== HOME)) {
      add(t("palette.groupSecrets"), secrets(entries));
    } else if (locker) {
      const folder = this.folderFilter()?.folder ?? null;
      add(t("list.groupFolders"), this.trees.children(locker, folder).map((f) => ({ type: "folder", locker, folder: f.id })));
      // Only what the place holds directly (ADR 0076): the rest is one step further.
      add(t("palette.groupSecrets"), secrets(entries.filter((e) => this.trees.folderOf(locker, e.id) === folder)));
    } else {
      add(t("common.lockers"), this.lockers.map((l) => ({ type: "folder", locker: l.id, folder: null })));
      add(t("common.favorites"), secrets(entries.filter((e) => e.favorite)));
      add(t("home.start"), this.steps.map((step) => ({ type: "step", step })));
    }
    return { rows, groups };
  }

  /** @returns {string} */
  filterTitle() {
    if (this.filter === HOME) return t("common.lockers");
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

  /** @param {boolean} [again]  See `refresh`. */
  renderList(again = true) {
    const { rows, groups } = this.buildRows();
    this.rows = rows;
    // The line chosen stays chosen; when it went away, the one that took its rank is.
    const kept = this.selectedKey ? rows.findIndex((r) => rowKey(r) === this.selectedKey) : -1;
    this.active = rows.length === 0 ? -1 : kept >= 0 ? kept : Math.max(0, Math.min(this.active, rows.length - 1));
    if (this.active >= 0 && !this.selectedKey) this.selectedKey = rowKey(rows[this.active]);

    byId("liste-titre").textContent = this.filterTitle();
    this.renderKinds();
    this.renderPlace();
    this.renderEmpty();
    this.list.hidden = rows.length === 0;
    /** @type {HTMLElement[]} */
    const lines = [];
    let group = "";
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

  /** @param {Row} r @param {number} n */
  renderRow(r, n) {
    const li = h("li", { id: `opt-${rowKey(r)}`, class: "element", role: "option", "aria-selected": "false" }, this.rowContent(r));
    li.addEventListener("click", () => {
      this.choose(n);
      if (r.type !== "secret") this.primary()?.run();
      this.search.focus();
    });
    li.addEventListener("dblclick", () => {
      if (r.type === "secret") void this.openSite(r.entry);
    });
    li.addEventListener("contextmenu", () => {
      this.choose(n);
      this.hooks.onActions();
    });
    return li;
  }

  /** @param {Row} r @returns {(Node | null)[]} */
  rowContent(r) {
    /** @param {string} title */
    const name = (title) => h("span", { class: "element-titre", text: title });
    if (r.type === "folder") {
      const count = this.countIn(r.locker, r.folder);
      const folder = r.folder ? this.trees.get(r.locker, r.folder) : null;
      const locker = this.lockers.find((l) => l.id === r.locker);
      const info = this.shared.get(r.locker);
      const parent = folder && this.query.trim() ? this.placePath(r.locker, folder.parent) : null;
      const details = [
        !folder && locker && !locker.personal ? t("nav.sharedLocker") : null,
        !folder && info?.role ? t("nav.role", { role: inline(info.role) }) : null,
        !folder && info && !info.access ? t("nav.accessLost") : null,
        folder ? t("nav.folder") : null,
        tp("count.secrets", count),
      ];
      return [
        folder ? icon("dossier", "icone-dossier") : avatar(locker?.name ?? "", this.lockerRank(r.locker)),
        name(folder?.name ?? this.lockerName(r.locker)),
        !folder && locker && !locker.personal ? icon("membres", "marque-partage") : null,
        !folder && info && !info.access ? h("span", { class: "forme forme-triangle" }) : null,
        h("span", { class: "visuellement-cache", text: details.filter(Boolean).join(", ") }),
        h("span", { class: "element-sous", "aria-hidden": "true", text: parent ?? String(count) }),
        icon("chevron", "element-suite"),
      ];
    }
    if (r.type === "step") {
      return [icon(r.step.icon), name(r.step.title), h("span", { class: "element-sous", text: r.step.action }), icon("chevron", "element-suite")];
    }
    const e = r.entry;
    return [
      tile(e),
      name(e.title),
      e.favorite && this.filter !== "favoris" && this.filter !== HOME
        ? h("span", { class: "element-favori", title: t("common.favorite") }, [icon("favori", "icone-pleine")])
        : null,
      h("span", { class: "element-sous", text: r.type === "elsewhere" ? r.alias : this.rowNote(e) }),
    ];
  }

  /** What a line says of a secret: who it signs in where one browses, where it is elsewhere. @param {Entry} e */
  rowNote(e) {
    if (this.lockerFilter() && !this.query.trim() && !this.kind) return subtitle(e);
    return this.placePath(e.locker, this.trees.folderOf(e.locker, e.id));
  }

  /** Rank of a locker, for the colour of its mark. @param {string} locker */
  lockerRank(locker) {
    return this.lockers.findIndex((l) => l.id === locker);
  }

  /** The line above the list: role in a shared locker, new folder. */
  renderPlace() {
    const locker = this.lockers.find((l) => l.id === this.lockerFilter());
    byId("liste-place").hidden = !locker;
    if (!locker) return;
    const count = this.countIn(locker.id, this.folderFilter()?.folder ?? null);
    byId("liste-compte").textContent = tp("count.secrets", count);
    byId("liste-membres").hidden = locker.personal;
    byId("dossier-nouveau").hidden = !this.writes(locker.id);
    byId("liste-casier-role").textContent = locker.personal ? "" : this.roleText(locker.id);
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
    box.hidden = this.rows.length > 0 && !(this.filter === HOME && this.live.length === 0 && !this.query);
    if (box.hidden) return;
    const query = this.query.trim();
    const fresh = this.live.length === 0 && this.filter === HOME && !query;
    const f = this.filter;
    byId("liste-vide-texte").textContent = query
      ? t("list.emptySearch")
      : fresh
        ? t("home.emptyText")
        : this.kind
          ? t("list.emptyKind")
          : f === "corbeille"
            ? t("list.emptyTrash")
            : f === "favoris"
              ? t("list.emptyFavorites")
              : f.startsWith("dossier:")
                ? t("list.emptyFolder")
                : t("list.empty");
    const locker = this.lockerFilter();
    byId("vide-creer").hidden = !!query || !!this.kind || f === "corbeille" || f === "favoris" || (!!locker && !this.writes(locker));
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
  }

  markActive() {
    const id = this.active >= 0 ? `opt-${rowKey(this.rows[this.active])}` : "";
    for (const li of this.list.children) {
      if (li.getAttribute("role") === "option") li.setAttribute("aria-selected", li.id === id ? "true" : "false");
    }
    if (id) this.search.setAttribute("aria-activedescendant", id);
    else this.search.removeAttribute("aria-activedescendant");
    if (this.active === 0) this.list.parentElement?.scrollTo({ top: 0 });
    else document.getElementById(id)?.scrollIntoView({ block: "nearest" });
  }

  // --- The right side: record of a secret, or content of a place ---------------------------

  /** @param {boolean} again */
  renderSide(again) {
    const r = this.row();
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

  /** @param {Exclude<Row, { type: "secret" }>} r */
  renderPreview(r) {
    const mark = byId("apercu-icone");
    const actions = byId("apercu-actions");
    const content = byId("apercu-contenu");
    byId("apercu-masquer").hidden = r.type !== "step";
    if (r.type !== "folder") {
      for (const id of ["apercu-membres", "apercu-renommer", "apercu-deplacer", "apercu-supprimer"]) byId(id).hidden = true;
      actions.hidden = r.type !== "step";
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
    actions.hidden = [...actions.children].every((b) => /** @type {HTMLElement} */ (b).hidden);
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
    if (e.trash) return { label: t("record.restore"), run: () => void this.restoreSelected() };
    if (e.kind === "password") return { label: t("record.copyPassword"), run: () => this.copySelected("password") };
    if (e.kind === "totp") return { label: t("record.copyTotp"), run: () => this.copySelected("totp") };
    if (e.kind === "ssh_key") return { label: t("record.copyPublicKey"), run: () => this.copySelected("ssh_public_key") };
    if (e.kind === "note") return { label: t("record.copyContent"), run: () => this.copySelected("notes") };
    // The card of a connection says which of them it holds.
    if (this.recordHas("password")) return { label: t("record.copyPassword"), run: () => this.copySelected("password") };
    if (this.recordHas("username")) return { label: t("record.copyUsername"), run: () => this.copySelected("username") };
    return null;
  }

  /** The copy button of a field of the record shown. @param {string} field @returns {HTMLButtonElement | null} */
  copyButton(field) {
    return byId("fiche-champs").querySelector(`[data-copie="${field}"]`);
  }

  /** Whether the record shown has this field to copy. @param {string} field */
  recordHas(field) {
    return this.copyButton(field) !== null;
  }

  /**
   * Copies a field of the secret chosen, without waiting for its record to be drawn.
   * @param {FieldName | "totp"} field
   */
  copySelected(field) {
    const e = this.selected();
    if (!e || e.trash) return;
    const button = this.copyButton(field);
    if (button) {
      button.click();
      return;
    }
    const ref = { locker: e.locker, id: e.id };
    if (field === "totp") void this.copyTotp(ref);
    else void this.copy(ref, field, t(COPY_LABELS[field] ?? "record.content"));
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
    return !!e && !e.trash && EDITABLE.includes(e.kind);
  }

  editSelected() {
    const e = this.selected();
    if (e && this.canEdit()) this.hooks.onEdit(e);
  }

  /** Whether the secret chosen can go to another folder of its locker. */
  canMove() {
    const e = this.selected();
    return !!e && !e.trash && this.trees.hasFolders(e.locker) && this.writes(e.locker);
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
    const entry = this.selected();
    byId("fiche-contenu").hidden = !entry;
    const fields = byId("fiche-champs");
    fields.replaceChildren();
    if (!entry) return;
    const locker = this.lockers.find((l) => l.id === entry.locker);
    byId("fiche-type").textContent = [
      typeName(entry.kind),
      locker && !locker.personal ? t("nav.sharedLocker") : null,
    ]
      .filter(Boolean)
      .join(" · ");
    byId("fiche-lieu").textContent = this.placePath(entry.locker, this.trees.folderOf(entry.locker, entry.id));
    byId("fiche-deplacer").hidden = !this.canMove();
    byId("fiche-icone").replaceChildren(tile(entry));
    byId("fiche-titre").textContent = entry.title;
    const fav = byId("fiche-favori");
    fav.setAttribute("aria-pressed", entry.favorite ? "true" : "false");
    fav.setAttribute("aria-label", entry.favorite ? t("record.unfavorite") : t("record.favorite"));
    fav.title = entry.favorite ? t("record.unfavorite") : t("record.favorite");
    fav.hidden = entry.trash;
    byId("fiche-modifier").hidden = !this.canEdit();
    byId("fiche-restaurer").hidden = !entry.trash;

    byId("fiche-principales").replaceChildren();
    if (entry.trash) {
      fields.append(info(t("record.state"), t("record.inTrash")));
    }
    if (entry.kind === "ssh_connection" || entry.kind === "rdp_connection") {
      void this.renderConnection(entry, this.recordToken);
    } else if (entry.kind === "passkey") {
      void this.renderPasskey(entry, this.recordToken);
    } else if (["password", "note", "ssh_key", "totp"].includes(entry.kind)) {
      void this.renderFields(entry, this.recordToken);
    } else {
      fields.append(info(t("record.content"), t("record.unsupported")));
    }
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
    const main = byId("fiche-principales");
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
      const type = this.hooks.autoType.button(ref, entry.title, offered);
      if (type) main.append(type);
    }
    /**
     * @param {string} label
     * @param {FieldName} field
     */
    const required = (label, field) => (has(field) ? this.secretField(label, ref, field) : emptyField(label));
    if (entry.kind === "password") {
      if (entry.username) fields.append(this.plainField(t("common.username"), entry.username, ref, "username"));
      fields.append(required(t("common.password"), "password"));
      if (totp) fields.append(this.totpField(ref, token));
      if (entry.hosts.length) fields.append(this.sitesField(entry));
      if (entry.tags.length) fields.append(listField(t("record.tags"), entry.tags, "etiquette"));
      if (has("notes")) fields.append(this.secretField(t("common.notes"), ref, "notes"));
    } else if (entry.kind === "note") {
      if (entry.tags.length) fields.append(listField(t("record.tags"), entry.tags, "etiquette"));
      fields.append(required(t("record.content"), "notes"));
    } else if (entry.kind === "totp") {
      if (entry.username) fields.append(this.plainField(t("common.username"), entry.username, ref, "username"));
      if (entry.trash || !has("totp")) fields.append(emptyField(t("common.totpCode")));
      else fields.append(this.totpField(ref, token));
      if (entry.hosts.length) fields.append(this.sitesField(entry));
      if (entry.tags.length) fields.append(listField(t("record.tags"), entry.tags, "etiquette"));
      if (has("notes")) fields.append(this.secretField(t("common.notes"), ref, "notes"));
    } else if (entry.kind === "ssh_key") {
      if (entry.username) fields.append(this.plainField(t("common.username"), entry.username, ref, "username"));
      fields.append(required(t("record.publicKey"), "ssh_public_key"));
      if (has("ssh_passphrase")) fields.append(this.secretField(t("record.passphrase"), ref, "ssh_passphrase"));
      if (entry.tags.length) fields.append(listField(t("record.tags"), entry.tags, "etiquette"));
    }
    // What the record holds is known now: the actions offered follow.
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
      if (button) confirmCopy(button);
      announce(t("record.totpCopied", { s }));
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
    const copy = iconButton("copier", t("record.copyTotp"));
    copy.dataset.copie = "totp";
    copy.addEventListener("click", () => void this.copyTotp(ref, copy));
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
        if (err.code === "not_found") row.replaceWith(emptyField(t("common.totpCode")));
        else this.hooks.onError(err);
        return;
      }
      if (mine !== fetchToken || token !== this.recordToken) return;
      value.textContent = groupDigits(c.code);
      value.setAttribute("aria-label", t("record.totpAria", { code: c.code.split("").join(" ") }));
      period = c.period;
      remaining = c.seconds_left;
      const what = [c.issuer, t("record.totpDigits", { n: c.digits }), t("record.totpPeriod", { n: c.period }), c.algorithm === "SHA-1" ? null : c.algorithm];
      meta.textContent = what.filter(Boolean).join(" · ");
      draw();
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
    const main = byId("fiche-principales");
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
      const type = this.hooks.autoType.button(ref, entry.title, offered);
      if (type) main.append(type);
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
    if (card.host_key) {
      fields.append(
        h("div", { class: "champ-fiche" }, [h("dt", { text: t("record.hostKey") }), h("dd", { class: "valeur-secrete", text: card.host_key })]),
      );
    }
    if (card.tags.length) fields.append(listField(t("record.tags"), card.tags, "etiquette"));
    if (card.has_notes) fields.append(this.secretField(t("common.notes"), ref, "notes"));
    this.hooks.onSelection();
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
    const copy = iconButton("copier", t("record.copyField", { label: inline(label) }));
    copy.dataset.copie = field;
    copy.addEventListener("click", () => void this.copy(ref, field, label, copy));
    const row = h("div", { class: "champ-fiche" }, [
      h("dt", { text: label }),
      h("dd", { class: "valeur-secrete", text: value }),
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
    const reveal = iconButton("oeil", revealLabel);
    reveal.setAttribute("aria-pressed", "false");
    const copy = iconButton("copier", t("record.copyField", { label: inline(label) }));
    // A line along the bottom of the row that empties until the value is sealed again.
    const rest = h("span", { class: "scellement-reste", "aria-hidden": "true" });

    let timer = 0;
    let left = 0;
    const hide = () => {
      clearInterval(timer);
      timer = 0;
      value.textContent = mask();
      value.classList.add("valeur-masquee");
      settle(value);
      row.classList.remove("descelle");
      rest.style.transition = "none";
      countdown.textContent = "";
      setIconButton(reveal, "oeil", revealLabel);
      reveal.setAttribute("aria-pressed", "false");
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
          row.replaceWith(emptyField(label));
          return;
        }
        this.hooks.onError(err);
        return;
      }
      if (text === "") {
        // Present but empty (written by an older client or an import): nothing to show.
        row.replaceWith(emptyField(label));
        return;
      }
      value.textContent = text;
      text = "";
      value.classList.remove("valeur-masquee");
      setIconButton(reveal, "oeil-barre", hideLabel);
      reveal.setAttribute("aria-pressed", "true");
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
    copiesOnClick(row, copy);
    return row;
  }

  /**
   * @param {import("./api.js").SecretRef} ref
   * @param {FieldName} field
   * @param {string} label
   * @param {HTMLElement} [button]  The button pressed: its icon turns into a tick for a moment.
   */
  async copy(ref, field, label, button) {
    try {
      const s = await api.copyField(ref, field);
      if (button) confirmCopy(button);
      announce(t("record.copied", { label, s }));
    } catch (e) {
      const err = asApiError(e);
      if (err.code === "not_found") announce(t("record.noValue", { label }));
      else this.hooks.onError(err);
    }
  }

  /**
   * The sites of a record: each one a link that opens the secret's address on that site. A
   * secret in the trash shows them as plain text, since it opens nothing.
   * @param {Entry} entry
   */
  sitesField(entry) {
    if (entry.trash) return listField(t("record.sites"), entry.hosts, "mono");
    return h("div", { class: "champ-fiche" }, [
      h("dt", { text: t("record.sites") }),
      h(
        "dd",
        {},
        entry.hosts.map((host) => {
          const b = h("button", {
            type: "button",
            class: "lien lien-site mono",
            title: t("record.openSite"),
            "aria-label": t("record.openSiteName", { host }),
            text: host,
          });
          b.addEventListener("click", () => void this.openSite(entry, host));
          return b;
        }),
      ),
    ]);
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
  async openHistory() {
    const entry = this.selected();
    if (!entry) return;
    const ref = { locker: entry.locker, id: entry.id };
    /** @type {import("./api.js").Version[]} */
    let versions;
    try {
      versions = await api.history(ref);
    } catch (e) {
      this.hooks.onError(/** @type {any} */ (e));
      return;
    }
    byId("historique-titre").textContent = t("history.title", { title: entry.title });
    // Numbered like `hirzla history`: 1 is the current version.
    byId("historique-liste").replaceChildren(
      ...versions.map((v, i) => this.versionItem(ref, v, i + 1, i === 0)),
    );
    const dialog = /** @type {HTMLDialogElement} */ (byId("dialogue-historique"));
    if (!dialog.open) dialog.showModal();
  }

  /**
   * One version in the history dialog.
   * @param {import("./api.js").SecretRef} ref
   * @param {import("./api.js").Version} v
   * @param {number} number  1 for the current version.
   * @param {boolean} current
   */
  versionItem(ref, v, number, current) {
    const when = v.wall_ms > 0 ? formatDate(v.wall_ms) : t("history.unknownDate");
    const state = v.state === "trash" ? ` · ${t("history.inTrash")}` : v.state === "purged" ? ` · ${t("history.purged")}` : "";
    // i18n-keys: field.
    const changed = v.changed.length ? v.changed.map((f) => (FIELD_LABELS.includes(f) ? t(`field.${f === "other" ? "another" : f}`) : f)).join(", ") : t("history.state");
    const value = h("span", { class: "valeur-secrete" });
    /** @type {HTMLElement[]} */
    const actions = [];
    for (const [field, labelKey] of VERSION_SECRETS) {
      if (!v.fields.includes(field)) continue;
      const label = t(labelKey);
      const reveal = h("button", { class: "bouton bouton-secondaire bouton-petit", type: "button", text: t("history.reveal", { label: inline(label) }) });
      reveal.addEventListener("click", () => void this.revealVersion(ref, v.version, field, label, value));
      const copy = h("button", { class: "bouton bouton-secondaire bouton-petit", type: "button", text: t("history.copy", { label: inline(label) }) });
      copy.addEventListener("click", () => void this.copyVersion(ref, v.version, field, label));
      actions.push(reveal, copy);
    }
    if (!current && v.state !== "purged") {
      const restore = h("button", { class: "bouton bouton-principal bouton-petit", type: "button", text: t("history.restoreThis") });
      restore.addEventListener("click", () => void this.restoreVersion(ref, v, number));
      actions.push(restore);
    }
    return h("li", { class: "version" }, [
      h("p", { class: "version-titre", text: `${current ? t("history.versionCurrent", { n: number }) : t("history.version", { n: number })} · ${when}${state}` }),
      h("p", { text: `${v.title}${v.username ? ` · ${v.username}` : ""}` }),
      h("p", { class: "texte-secondaire", text: t("history.changed", { fields: changed }) }),
      value,
      h("div", { class: "actions-champ" }, actions),
    ]);
  }

  /**
   * @param {import("./api.js").SecretRef} ref
   * @param {string} version
   * @param {FieldName} field
   * @param {string} label
   * @param {HTMLElement} out
   */
  async revealVersion(ref, version, field, label, out) {
    this.hideAll();
    let text;
    try {
      text = await api.revealVersion(ref, version, field);
    } catch (e) {
      const err = asApiError(e);
      if (err.code === "not_found") announce(t("history.noValue", { label }));
      else this.hooks.onError(err);
      return;
    }
    // The value is put next to its label, never into a catalog text.
    out.textContent = `${t("history.valueLabel", { label })} ${text}`;
    text = "";
    const hide = () => {
      clearTimeout(timer);
      out.textContent = "";
      this.hiders.delete(hide);
    };
    const timer = window.setTimeout(hide, this.hooks.revealSeconds() * 1000);
    this.hiders.add(hide);
  }

  /**
   * @param {import("./api.js").SecretRef} ref
   * @param {string} version
   * @param {FieldName} field
   * @param {string} label
   */
  async copyVersion(ref, version, field, label) {
    try {
      const s = await api.copyVersion(ref, version, field);
      announce(t("record.copied", { label, s }));
    } catch (e) {
      const err = asApiError(e);
      if (err.code === "not_found") announce(t("history.noValue", { label }));
      else this.hooks.onError(err);
    }
  }

  /**
   * @param {import("./api.js").SecretRef} ref
   * @param {import("./api.js").Version} v
   * @param {number} number
   */
  async restoreVersion(ref, v, number) {
    const history = /** @type {HTMLDialogElement} */ (byId("dialogue-historique"));
    history.close();
    const ok = await confirmDialog(
      t("history.restoreTitle", { n: number }),
      t("history.restoreText"),
      t("history.restore"),
    );
    if (!ok) return;
    try {
      await api.restoreVersion(ref, v.version);
      announce(t("history.restored", { n: number }));
      await this.refresh();
      await this.openHistory();
    } catch (e) {
      this.hooks.onError(/** @type {any} */ (e));
    }
  }

  /** Puts the selected secret in a folder of its locker, or at its root. */
  moveSelected() {
    const entry = this.selected();
    if (!entry || entry.trash) return;
    const ref = { locker: entry.locker, id: entry.id };
    this.folderDialog.open({
      title: t("folder.moveTitle", { name: entry.title }),
      text: t("folder.moveSecretText"),
      submit: t("folder.move"),
      places: this.trees.places(entry.locker),
      place: this.trees.folderOf(entry.locker, entry.id) ?? "",
      run: async (_, place) => {
        await api.moveSecret(ref, place);
        announce(place ? t("folder.movedTo", { path: this.trees.path(entry.locker, place) }) : t("folder.movedToRoot"));
        await this.refresh();
      },
    });
  }

  /** Where a new folder goes: the place shown, or the locker chosen on the home view. */
  newFolderPlace() {
    const locker = this.lockerFilter();
    const at = locker ? { locker, folder: this.folderFilter()?.folder ?? null } : this.selectedFolder();
    return at && this.writes(at.locker) ? at : null;
  }

  /** @param {{ locker: string, folder: string | null } | null} [at] */
  newFolder(at = this.newFolderPlace()) {
    if (!at) return;
    const { locker, folder: parent } = at;
    this.folderDialog.open({
      title: t("list.newFolder"),
      text: parent ? t("folder.newIn", { path: this.trees.path(locker, parent) }) : t("folder.newAtRoot"),
      submit: t("folder.create"),
      name: "",
      run: async (name) => {
        const made = await api.createFolder(locker, name, parent);
        if (this.lockerFilter() === locker) this.selectedKey = `d-${made}`;
        announce(t("folder.created", { name }));
        await this.refresh();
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
    this.folderDialog.open({
      title: t("folder.moveTitle", { name: folder.name }),
      text: t("folder.moveFolderText"),
      submit: t("folder.move"),
      places: this.trees.places(ff.locker, this.trees.subtree(ff.locker, ff.folder)),
      place: folder.parent ?? "",
      run: async (_, place) => {
        await api.moveFolder(ff.locker, ff.folder, place);
        announce(t("folder.moved"));
        await this.refresh();
      },
    });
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
      await this.refresh();
    } catch (e) {
      this.hooks.onError(/** @type {any} */ (e));
    }
  }

  async deleteSelected() {
    const entry = this.selected();
    if (!entry) return;
    const purge = entry.trash;
    const ok = await confirmDialog(
      purge ? t("record.purgeTitle") : t("record.toTrashTitle"),
      purge ? t("record.purgeText", { title: entry.title }) : t("record.toTrashText", { title: entry.title }),
      purge ? t("common.delete") : t("record.toTrash"),
    );
    if (!ok) return;
    try {
      await api.remove({ locker: entry.locker, id: entry.id }, purge);
      announce(purge ? t("record.purged") : t("record.trashed"));
      this.selectedKey = null;
      await this.refresh();
    } catch (e) {
      this.hooks.onError(/** @type {any} */ (e));
    }
  }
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

/** @param {Entry} e */
function subtitle(e) {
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
