// @ts-check
// Moving secrets to another folder or to another locker (ADR 0103), in one dialog. Before
// anything is written, it says who will be able to read them and who could already. The core
// decides what is allowed; the page only shows it, with names and never a value.

import { api } from "./api.js";
import { announce, asApiError, byId, h, showError } from "./dom.js";
import { SEPARATOR } from "./folders.js";
import { locale, t, tp } from "./i18n.js";

/** @typedef {import("./api.js").Entry} Entry */
/** @typedef {import("./api.js").Locker} Locker */
/** @typedef {import("./api.js").TransferPreview} TransferPreview */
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
 * A place to move to: a folder of the same locker (`target` null) or another locker.
 * @typedef {object} Destination
 * @property {string} title
 * @property {string} text
 * @property {string | null} folder
 * @property {TransferTarget | null} target
 * @property {boolean} off
 */

/**
 * @typedef {object} TransferHooks
 * @property {(e: import("./api.js").ApiError) => boolean} handles  Refusals that change the screen.
 * @property {(to: { locker: string, folder: string | null, id: string | null } | null) => Promise<void>} onMoved
 */

export class TransferDialog {
  /** @param {TransferHooks} hooks */
  constructor(hooks) {
    this.hooks = hooks;
    this.dialog = /** @type {HTMLDialogElement} */ (byId("dialogue-deplacer"));
    this.go = /** @type {HTMLButtonElement} */ (byId("deplacer-valider"));
    this.error = byId("deplacer-erreur");
    this.folder = /** @type {HTMLSelectElement} */ (byId("deplacer-dossier"));
    /** @type {Entry[]} */
    this.entries = [];
    /** @type {Destination[]} */
    this.places = [];
    /** @type {Destination | null} */
    this.chosen = null;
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
    this.places = [];
    this.chosen = null;
    this.preview = { targets: [], blocked: [] };
    this.trees = null;
    this.lockerName = "";
    this.fromPersonal = false;
    this.running = false;
    this.stale = false;
    byId("deplacer-destinations").replaceChildren();
    byId("deplacer-bilan").replaceChildren();
    this.folder.replaceChildren();
    for (const id of ["deplacer-titre", "deplacer-consequence", "deplacer-alerte"]) byId(id).textContent = "";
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
    this.trees = trees;
    this.lockerName = lockers.find((l) => l.id === from)?.name ?? t("common.locker");
    this.fromPersonal = lockers.find((l) => l.id === from)?.personal ?? false;
    this.show();
    showError(this.error, refused ? refused.message : this.places.length === 0 ? t("move.nowhere") : null);
    this.dialog.showModal();
    /** @type {HTMLElement | null} */ (this.dialog.querySelector("input:not(:disabled)"))?.focus();
  }

  /** The choice of a place, from the last preview. */
  show() {
    const trees = /** @type {import("./folders.js").Trees} */ (this.trees);
    const from = this.entries[0].locker;
    this.title(this.entries);
    /** Where all of them are already: not a place to go. */
    const at = new Set(this.entries.map((e) => trees.folderOf(from, e.id) ?? ""));
    this.places = [
      ...(trees.hasFolders(from) ? trees.places(from) : [])
        .filter((p) => at.size > 1 || !at.has(p.value))
        .map((p) => ({
          title: p.value ? `${this.lockerName}${SEPARATOR}${p.label}` : this.lockerName,
          text: p.value ? t("move.sameLocker") : t("folder.root"),
          folder: p.value || null,
          target: null,
          off: false,
        })),
      ...this.preview.targets.map((target) => this.destination(target)),
    ];
    this.drawPlaces();
    byId("deplacer-choix").hidden = false;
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
    const locker = this.chosen?.target?.locker;
    const folder = this.folder.value;
    this.busy(true);
    try {
      this.preview = await previewAll(this.entries[0].locker, this.entries.map((e) => e.id));
    } catch (e) {
      this.busy(false);
      const err = asApiError(e);
      if (this.hooks.handles(err)) this.dialog.close();
      else showError(this.error, err.message);
      return;
    }
    this.busy(false);
    this.stale = false;
    this.chosen = null;
    this.show();
    const i = this.places.findIndex((p) => p.target?.locker === locker && !p.off);
    const radio = /** @type {HTMLInputElement | null} */ (this.dialog.querySelector(`input[name="deplacer-vers"][value="${i}"]`));
    if (radio) {
      radio.click();
      if ([...this.folder.options].some((o) => o.value === folder)) this.folder.value = folder;
      radio.focus();
    }
    showError(this.error, why);
  }

  /** @param {Entry[]} entries */
  title(entries) {
    byId("deplacer-titre").textContent = entries.length === 1 ? t("folder.moveTitle", { name: entries[0].title }) : tp("move.titleMany", entries.length);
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

  /** @param {TransferTarget} target @returns {Destination} */
  destination(target) {
    const { go } = this.split(target);
    let text = target.personal ? t("move.private") : t("list.shared");
    if (target.shared && this.fromPersonal && target.gains.length) text = t("move.sharedWith", { people: people(target.gains) });
    if (target.refusal) text = target.message ?? "";
    else if (go.length === 0) {
      const first = this.entries[0].id;
      text = this.why(first);
    }
    return { title: target.name, text, folder: null, target, off: !!target.refusal || go.length === 0 };
  }

  drawPlaces() {
    byId("deplacer-destinations").replaceChildren(
      ...this.places.map((p, i) => {
        const radio = /** @type {HTMLInputElement} */ (h("input", { type: "radio", name: "deplacer-vers", value: i, disabled: p.off }));
        radio.addEventListener("change", () => {
          this.chosen = p;
          const folders = p.target?.folders.length ? this.foldersOf(p.target) : [];
          this.folder.replaceChildren(...folders.map((f) => h("option", { value: f.value, text: f.label })));
          this.draw();
        });
        return h("label", { class: `destination${p.off ? " inactive" : ""}` }, [
          radio,
          h("span", { class: "element-texte" }, [h("span", { class: "destination-nom", text: p.title }), h("span", { class: "element-sous", text: p.text })]),
        ]);
      }),
    );
  }

  /** The folders of another locker, by their path. @param {TransferTarget} target */
  foldersOf(target) {
    const byParent = (/** @type {string | null} */ parent) => target.folders.filter((f) => f.parent === parent);
    const out = [{ value: "", label: t("folder.root") }];
    /** @param {string | null} parent @param {string} path @param {number} depth */
    const walk = (parent, path, depth) => {
      if (depth > 32) return;
      for (const f of byParent(parent)) {
        const label = path ? `${path}${SEPARATOR}${f.name}` : f.name;
        out.push({ value: f.id, label });
        walk(f.id, label, depth + 1);
      }
    };
    walk(null, "", 0);
    return out;
  }

  /** What the choice means, and the button that does it. */
  draw() {
    const target = this.chosen?.target ?? null;
    const { go, stay } = target ? this.split(target) : { go: this.entries, stay: [] };
    byId("deplacer-champ-dossier").hidden = !target || this.folder.options.length === 0;
    /** @type {string[]} */
    const says = [];
    /** @type {string[]} */
    const warns = [];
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
    this.go.disabled = !this.chosen;
    this.go.hidden = false;
    this.go.textContent = target?.gains.length ? (go.length > 1 ? tp("move.shareMany", go.length) : t("move.share")) : t("folder.move");
    byId("deplacer-fermer").textContent = t("common.cancel");
  }

  /** @param {boolean} on */
  busy(on) {
    this.running = on;
    byId("deplacer-progres").hidden = !on;
    this.go.disabled = on;
    /** @type {HTMLButtonElement} */ (byId("deplacer-fermer")).disabled = on;
    /** @type {HTMLFieldSetElement} */ (byId("deplacer-choix")).disabled = on;
  }

  async run() {
    const place = this.chosen;
    if (!place) return;
    const from = this.entries[0].locker;
    showError(this.error, null);
    const target = place.target;
    if (target && this.stale) {
      await this.askAgain(this.staleWhy);
      return;
    }
    if (target) {
      const go = this.split(target).go;
      const folder = this.folder.value || null;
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
    for (const id of ["deplacer-consequence", "deplacer-alerte"]) byId(id).hidden = true;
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
    this.go.hidden = again.size === 0;
    this.go.disabled = false;
    this.go.textContent = t("move.retry");
    const close = byId("deplacer-fermer");
    close.textContent = t("common.close");
    close.focus();
    await this.hooks.onMoved(null);
  }
}
