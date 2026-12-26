// @ts-check
// Moving secrets to another folder or to another locker (ADR 0103), in one dialog. Before
// anything is written, it says who will be able to read them and who could already. The core
// decides what is allowed; the page only shows it, with names and never a value.

import { api } from "./api.js";
import { announce, asApiError, byId, h, showError } from "./dom.js";
import { SEPARATOR } from "./folders.js";
import { locale, t, tp } from "./i18n.js";
import { PlacePicker } from "./places.js";

/** @typedef {import("./api.js").Entry} Entry */
/** @typedef {import("./api.js").Locker} Locker */
/** @typedef {import("./api.js").TransferPreview} TransferPreview */
/** @typedef {import("./places.js").Place} Place */
/** @typedef {import("./api.js").TransferTarget} TransferTarget */

/** What trying again cannot change. */
const FINAL = ["unsupported", "forbidden", "policy_enforced", "not_found", "invalid_input"];

/** Someone the page did not name would gain access: nothing was written, and the answer is asked again. */
const READERS_CHANGED = "readers_changed";

/** Secrets in one request, at most (`docs/api-locale.md` § 30). */
const BATCH = 100;

/** @template T @param {T[]} list @returns {T[][]} */
function batches(list) {
  const out = [];
  for (let i = 0; i < list.length; i += BATCH) out.push(list.slice(i, i + BATCH));
  return out;
}

/**
 * What a move of any number of secrets would do: the places are the same for each request.
 * @param {string} from @param {string[]} ids @returns {Promise<TransferPreview>}
 */
async function previewAll(from, ids) {
  /** @type {TransferPreview[]} */
  const parts = [];
  for (const some of batches(ids)) parts.push(await api.transferPreview(from, some));
  return {
    targets: parts[0].targets.map((x) => ({
      ...x,
      stays: parts.flatMap((p) => p.targets.find((y) => y.locker === x.locker)?.stays ?? []),
    })),
    blocked: parts.flatMap((p) => p.blocked),
  };
}

/**
 * The members of a list in one phrase; those without a name by the fingerprint of their key.
 * @param {import("./api.js").Reader[]} members
 */
function people(members) {
  return new Intl.ListFormat(locale(), { type: "conjunction" }).format(members.map((m) => m.name ?? m.fingerprint));
}

/**
 * @typedef {object} TransferHooks
 * @property {(e: import("./api.js").ApiError) => boolean} handles  Refusals that change the screen.
 * @property {(to: { locker: string, folder: string | null, id: string | null } | null) => Promise<void>} onMoved
 * @property {() => Promise<void>} onFolderMoved
 * @property {(at: { locker: string, folder: string | null }, name: string, done: (id: string, name: string) => void) => void} onNewFolder  Asks for its name, creates it.
 */

export class TransferDialog {
  /** @param {TransferHooks} hooks */
  constructor(hooks) {
    this.hooks = hooks;
    this.dialog = /** @type {HTMLDialogElement} */ (byId("dialogue-deplacer"));
    this.go = /** @type {HTMLButtonElement} */ (byId("deplacer-valider"));
    this.create = /** @type {HTMLButtonElement} */ (byId("deplacer-dossier"));
    this.error = byId("deplacer-erreur");
    this.picker = new PlacePicker(() => this.draw());
    /** @type {Entry[]} */
    this.entries = [];
    /** @type {Locker[]} */
    this.lockers = [];
    /** The locker they leave. */
    this.from = "";
    /** @type {import("./folders.js").Folder | null}  The folder moved, instead of secrets. */
    this.folder = null;
    /** @type {TransferPreview} */
    this.preview = { targets: [], blocked: [] };
    /** @type {import("./folders.js").Trees | null} */
    this.trees = null;
    /** Name of the locker they leave. */
    this.lockerName = "";
    this.fromPersonal = false;
    this.running = false;
    /** The members changed: what the dialog says of them is to be read again before a new try. */
    this.stale = false;
    this.staleWhy = "";
    // Enter chooses; when it would also share, the button that says so is pressed for itself.
    this.picker.field.addEventListener("keydown", (e) => {
      const place = this.picker.chosen;
      if (e.key !== "Enter" || e.isComposing || !place || !this.targetOf(place.locker)?.gains.length) return;
      e.preventDefault();
      if (!e.repeat) this.go.focus();
    });
    // The keyboard comes back to the field once the folder is named.
    this.create.addEventListener("mousedown", (e) => e.preventDefault());
    this.create.addEventListener("click", () => this.newFolder());
    byId("form-deplacer").addEventListener("submit", (e) => {
      e.preventDefault();
      if (!this.running && !this.go.disabled) void this.run();
    });
    // What is being written is not left half told.
    this.dialog.addEventListener("cancel", (e) => {
      if (this.running) e.preventDefault();
    });
    this.dialog.addEventListener("close", () => {
      if (!this.dialog.open) this.reset();
    });
  }

  /** Forgets the names shown. */
  reset() {
    this.entries = [];
    this.lockers = [];
    this.from = "";
    this.folder = null;
    this.preview = { targets: [], blocked: [] };
    this.trees = null;
    this.lockerName = "";
    this.fromPersonal = false;
    this.running = false;
    this.stale = false;
    this.picker.clear();
    byId("deplacer-bilan").replaceChildren();
    for (const id of ["deplacer-titre", "deplacer-depuis", "deplacer-vers", "deplacer-consequence", "deplacer-alerte"]) byId(id).textContent = "";
    showError(this.error, null);
  }

  /**
   * @param {Entry[]} entries  Secrets of one locker.
   * @param {Locker[]} lockers
   * @param {import("./folders.js").Trees} trees
   */
  async open(entries, lockers, trees) {
    this.reset();
    const from = entries[0].locker;
    const ids = entries.map((e) => e.id);
    let refused = null;
    if (lockers.length > 1) {
      try {
        this.preview = await previewAll(from, ids);
      } catch (e) {
        refused = asApiError(e);
        if (this.hooks.handles(refused)) return;
      }
    }
    this.entries = entries;
    this.begin(from, lockers, trees, refused?.message ?? null);
  }

  /**
   * A folder with what it holds: it stays in its locker, nobody gains nor loses anything.
   * @param {string} from @param {import("./folders.js").Folder} folder @param {Locker[]} lockers
   * @param {import("./folders.js").Trees} trees
   */
  openFolder(from, folder, lockers, trees) {
    this.reset();
    this.folder = folder;
    this.begin(from, lockers.filter((l) => l.id === from), trees, null);
  }

  /** @param {string} from @param {Locker[]} lockers @param {import("./folders.js").Trees} trees @param {string | null} refused */
  begin(from, lockers, trees, refused) {
    this.from = from;
    this.lockers = lockers;
    this.trees = trees;
    this.lockerName = lockers.find((l) => l.id === from)?.name ?? t("common.locker");
    this.fromPersonal = lockers.find((l) => l.id === from)?.personal ?? false;
    this.show();
    showError(this.error, refused ?? (this.picker.places.every((p) => p.off) ? t("move.nowhere") : null));
    this.dialog.showModal();
    this.picker.field.focus();
  }

  /** The choice of a place, from the last preview. @param {boolean} [again]  The same tree, changed. */
  show(again = false) {
    const trees = /** @type {import("./folders.js").Trees} */ (this.trees);
    const from = this.from;
    this.title(this.entries);
    const folders = this.folder ? [this.folder.parent ?? ""] : this.entries.map((e) => trees.folderOf(from, e.id) ?? "");
    /** Where all of them are already: shown, not a place to go. */
    const at = new Set(folders);
    const here = at.size === 1 ? [...at][0] : null;
    byId("deplacer-depuis").textContent = t("move.from", { path: [this.lockerName, here ? trees.path(from, here) : ""].filter(Boolean).join(SEPARATOR) });
    this.picker.set(this.lockers.flatMap((l) => this.placesOf(l, here)), again);
    for (const id of ["deplacer-choix", "deplacer-depuis", "deplacer-effet"]) byId(id).hidden = false;
    byId("deplacer-bilan").hidden = true;
    byId("deplacer-progres").hidden = true;
    this.draw();
  }

  /**
   * The members of the locker chosen changed: shows them again, the same place still chosen, and
   * waits for a new answer.
   * @param {string} why
   */
  async askAgain(why) {
    const place = this.picker.chosen;
    this.busy(true);
    try {
      this.preview = await previewAll(this.from, this.entries.map((e) => e.id));
    } catch (e) {
      this.busy(false);
      const err = asApiError(e);
      if (this.hooks.handles(err)) this.dialog.close();
      else showError(this.error, err.message);
      return;
    }
    this.busy(false);
    this.stale = false;
    this.show();
    if (place) this.picker.pick(place.locker, place.folder);
    this.picker.field.focus();
    showError(this.error, why);
  }

  /** @param {Entry[]} entries */
  title(entries) {
    const name = this.folder?.name ?? (entries.length === 1 ? entries[0].title : null);
    byId("deplacer-titre").textContent = name !== null ? t("folder.moveTitle", { name }) : tp("move.titleMany", entries.length);
  }

  /** The secrets a locker can receive, and those that stay. @param {TransferTarget} target */
  split(target) {
    const stuck = new Set([...target.stays, ...this.preview.blocked.map((b) => b.id)]);
    return { go: this.entries.filter((e) => !stuck.has(e.id)), stay: this.entries.filter((e) => stuck.has(e.id)) };
  }

  /** Why a secret stays: the words of the core, or its attached file. @param {string} id */
  why(id) {
    return this.preview.blocked.find((b) => b.id === id)?.message ?? t("move.attachment");
  }

  /** What to know of another locker before choosing it, and whether it can be. @param {TransferTarget} target */
  about(target) {
    const { go } = this.split(target);
    if (target.refusal) return { text: target.message ?? "", off: true };
    if (go.length === 0) return { text: this.why(this.entries[0].id), off: true };
    if (target.personal) return { text: t("move.private"), off: false };
    if (target.shared && this.fromPersonal && target.gains.length) return { text: t("move.sharedWith", { people: people(target.gains) }), off: false };
    return { text: t("list.shared"), off: false };
  }

  /**
   * A locker, then its folders, depth first.
   * @param {Locker} locker @param {string | null} here  Where the choice is already (`""`: the root), when it is one place.
   * @returns {Place[]}
   */
  placesOf(locker, here) {
    const trees = /** @type {import("./folders.js").Trees} */ (this.trees);
    const same = locker.id === this.from;
    const target = this.targetOf(locker.id);
    if (!same && !target) return [];
    const { text, off } = target ? this.about(target) : { text: t("move.sameLocker"), off: false };
    /** @param {string | null} folder */
    const current = (folder) => same && here === (folder ?? "");
    /** @type {Place[]} */
    const out = [{ locker: locker.id, folder: null, parent: null, name: locker.name, path: [locker.name], personal: locker.personal, text: current(null) ? t("move.here") : text, off: off || current(null) }];
    if (off) return out;
    const all = same ? trees.all(locker.id) : (target?.folders ?? []);
    /** A folder does not go under itself. */
    const moving = same ? this.folder?.id : undefined;
    /** @param {string | null} parent @param {string[]} path */
    const walk = (parent, path) => {
      if (path.length > 33) return;
      for (const f of all) {
        if (f.parent !== parent || f.id === moving) continue;
        const at = [...path, f.name];
        out.push({ locker: locker.id, folder: f.id, parent, name: f.name, path: at, personal: locker.personal, text: current(f.id) ? t("move.here") : "", off: current(f.id) });
        walk(f.id, at);
      }
    };
    walk(null, [locker.name]);
    return out;
  }

  /** @param {string} locker @returns {TransferTarget | null}  `null`: the locker they are in. */
  targetOf(locker) {
    return this.preview.targets.find((x) => x.locker === locker) ?? null;
  }

  /**
   * Where a new folder would go: the place chosen, or the one chosen before a search that found
   * nothing, or else the locker they are in. `null`: that place takes nothing.
   */
  newFolderPlace() {
    const p = this.picker.active ?? this.picker.last;
    if (!p) return { locker: this.from, folder: null };
    const target = this.targetOf(p.locker);
    return target && this.about(target).off ? null : { locker: p.locker, folder: p.folder };
  }

  /** Creates the folder that is missing, then chooses it. */
  newFolder() {
    const at = this.newFolderPlace();
    if (!at || this.running || this.create.hidden) return;
    const { picker } = this;
    const name = picker.searching && picker.shown.length === 0 ? picker.field.value.trim() : "";
    this.hooks.onNewFolder(at, name, (id, made) => {
      // The vault may have locked, or the dialog closed, meanwhile.
      if (!this.dialog.open) return;
      const target = this.targetOf(at.locker);
      if (target) {
        const folders = [...target.folders, { id, name: made, parent: at.folder }];
        target.folders = folders.sort((a, b) => a.name.localeCompare(b.name, locale(), { sensitivity: "base" }));
      }
      this.show(true);
      picker.pick(at.locker, id);
    });
  }

  /** What the choice means, and the button that does it. */
  draw() {
    const place = this.picker.chosen;
    const target = place && this.targetOf(place.locker);
    const { go, stay } = target ? this.split(target) : { go: this.entries, stay: [] };
    byId("deplacer-vers").textContent = place ? t("move.to", { path: place.path.join(SEPARATOR) }) : t("move.choose");
    /** @type {string[]} */
    const says = [];
    /** @type {string[]} */
    const warns = [];
    if (this.folder) says.push(t("folder.moveFolderText"));
    if (target) {
      if (target.gains.length) says.push(tp("move.gains", go.length, { people: people(target.gains) }));
      says.push(t("move.oldVersions", { locker: this.lockerName }));
      if (target.loses.length) warns.push(tp("move.loses", go.length, { people: people(target.loses) }));
      for (const e of stay) warns.push(t("move.stays", { title: e.title, why: this.why(e.id) }));
    }
    byId("deplacer-consequence").textContent = says.join(" ");
    byId("deplacer-consequence").hidden = says.length === 0;
    byId("deplacer-alerte").textContent = warns.join(" ");
    byId("deplacer-alerte").hidden = warns.length === 0;
    this.go.disabled = !place;
    this.go.hidden = false;
    this.create.hidden = false;
    this.create.disabled = !this.newFolderPlace();
    this.go.textContent = target?.gains.length ? (go.length > 1 ? tp("move.shareMany", go.length) : t("move.share")) : t("folder.move");
    byId("deplacer-fermer").textContent = t("common.cancel");
  }

  /** @param {boolean} on */
  busy(on) {
    this.running = on;
    byId("deplacer-progres").hidden = !on;
    this.go.disabled = on;
    this.create.disabled = on;
    /** @type {HTMLButtonElement} */ (byId("deplacer-fermer")).disabled = on;
    this.picker.lock(on);
  }

  async run() {
    const place = this.picker.chosen;
    if (!place) return;
    const from = this.from;
    showError(this.error, null);
    const target = this.targetOf(place.locker);
    if (target && this.stale) {
      await this.askAgain(this.staleWhy);
      return;
    }
    if (target) {
      const go = this.split(target).go;
      const folder = place.folder;
      byId("deplacer-progres-texte").textContent = t("move.running", { locker: target.name });
      this.busy(true);
      try {
        /** @type {import("./api.js").TransferReport} */
        const r = { results: [], links_left: 0 };
        for (const some of batches(go.map((e) => e.id))) {
          try {
            const part = await api.transferSecrets(from, some, target.locker, folder, target.gains);
            r.results.push(...part.results);
            r.links_left += part.links_left;
          } catch (e) {
            // Nothing of this part was written; what moved before it is still told.
            const { code, message } = asApiError(e);
            if (r.results.length === 0) throw e;
            this.stale ||= code === READERS_CHANGED;
            if (code === READERS_CHANGED) this.staleWhy = message;
            r.results.push(...some.map((id) => ({ id, outcome: /** @type {const} */ ("refused"), new_id: null, code, message })));
          }
        }
        this.busy(false);
        await this.report(r, target, folder);
      } catch (e) {
        this.busy(false);
        const err = asApiError(e);
        if (err.code === READERS_CHANGED) await this.askAgain(err.message);
        else if (this.hooks.handles(err)) this.dialog.close();
        else showError(this.error, err.message);
      }
      return;
    }
    // Within a locker, only the folder changes: nothing is written again.
    this.busy(true);
    try {
      if (this.folder) {
        await api.moveFolder(from, this.folder.id, place.folder);
        this.busy(false);
        this.dialog.close();
        announce(t("folder.moved"));
        await this.hooks.onFolderMoved();
        return;
      }
      for (const e of this.entries) await api.moveSecret({ locker: from, id: e.id }, place.folder);
      this.busy(false);
      const one = this.entries.length === 1 ? this.entries[0].id : null;
      this.dialog.close();
      announce(place.folder ? t("folder.movedTo", { path: this.trees?.path(from, place.folder) ?? "" }) : t("folder.movedToRoot"));
      await this.hooks.onMoved({ locker: from, folder: place.folder, id: one });
    } catch (e) {
      this.busy(false);
      const err = asApiError(e);
      if (this.hooks.handles(err)) this.dialog.close();
      else {
        showError(this.error, err.message);
        await this.hooks.onMoved(null);
      }
    }
  }

  /**
   * What the move did. All of it done: the dialog closes; otherwise it says what stayed and why.
   * @param {import("./api.js").TransferReport} r
   * @param {TransferTarget} target
   * @param {string | null} folder
   */
  async report(r, target, folder) {
    const moved = r.results.filter((x) => x.outcome === "moved");
    const left = r.results.filter((x) => x.outcome !== "moved");
    const links = r.links_left > 0 ? ` ${tp("move.linksLeft", r.links_left)}` : "";
    if (left.length === 0) {
      this.dialog.close();
      announce(tp("move.done", moved.length, { locker: target.name }) + links, links ? 8000 : 4000);
      await this.hooks.onMoved({ locker: target.locker, folder, id: moved.length === 1 ? moved[0].new_id : null });
      return;
    }
    const titles = new Map(this.entries.map((e) => [e.id, e.title]));
    byId("deplacer-titre").textContent = `${tp("move.movedCount", moved.length)}, ${tp("move.leftCount", left.length)}`;
    byId("deplacer-choix").hidden = true;
    byId("deplacer-effet").hidden = true;
    byId("deplacer-depuis").hidden = true;
    const report = byId("deplacer-bilan");
    report.hidden = false;
    report.replaceChildren(
      ...left.map((x) =>
        h("li", { class: "rang" }, [
          h("span", { class: "rang-texte" }, [
            h("span", { class: "rang-nom", text: titles.get(x.id) ?? "" }),
            h("span", { class: "rang-sous", text: x.outcome === "kept" ? [t("move.kept"), x.message].filter(Boolean).join(" ") : (x.message ?? "") }),
          ]),
        ]),
      ),
    );
    // A secret copied already is not sent twice; a refusal that will not change is not tried again.
    const again = new Set(left.filter((x) => x.outcome === "refused" && !FINAL.includes(x.code ?? "")).map((x) => x.id));
    this.entries = this.entries.filter((e) => again.has(e.id));
    this.create.hidden = true;
    this.go.hidden = again.size === 0;
    this.go.disabled = false;
    this.go.textContent = t("move.retry");
    const close = byId("deplacer-fermer");
    close.textContent = t("common.close");
    close.focus();
    await this.hooks.onMoved(null);
  }
}
