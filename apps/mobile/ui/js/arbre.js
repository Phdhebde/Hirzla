// @ts-check
// Where the secrets are (ADR 0076): the folders of each locker, as the core gives them. A
// folder only arranges; the list, the path and the counts are read from here.

/** A place of the vault: a locker, or a folder of it. @typedef {{ locker: string, folder: string | null }} Lieu */
/** @typedef {{ id: string, name: string, parent: string | null }} Dossier */
/** @typedef {{ locker: string, folders: Dossier[], placements: [string, string][] }} ArbreCasier */
/** @typedef {{ locker: string, id: string }} Reference */

/** @param {Lieu | null} a @param {Lieu | null} b */
export const memeLieu = (a, b) => a === b || (!!a && !!b && a.locker === b.locker && a.folder === b.folder);

export class Arbre {
  /** @param {ArbreCasier[]} [casiers] */
  constructor(casiers = []) {
    /** @type {Map<string, { dossiers: Map<string, Dossier>, places: Map<string, string> }>} */
    this.casiers = new Map(
      casiers.map((c) => [c.locker, { dossiers: new Map(c.folders.map((d) => [d.id, d])), places: new Map(c.placements) }]),
    );
  }

  /** @param {Lieu} lieu @returns {Dossier | undefined} */
  dossier(lieu) {
    return lieu.folder === null ? undefined : this.casiers.get(lieu.locker)?.dossiers.get(lieu.folder);
  }

  /** The folders right under a place, in the core's order. @param {Lieu} lieu @returns {Dossier[]} */
  sous(lieu) {
    return [...(this.casiers.get(lieu.locker)?.dossiers.values() ?? [])].filter((d) => d.parent === lieu.folder);
  }

  /** Where a secret is. @param {Reference} e @returns {Lieu} */
  lieuDe(e) {
    return { locker: e.locker, folder: this.casiers.get(e.locker)?.places.get(e.id) ?? null };
  }

  /** A place and those above it, the locker first. @param {Lieu} lieu @returns {Lieu[]} */
  chemin(lieu) {
    /** @type {Lieu[]} */
    const haut = [];
    const vus = new Set();
    for (let d = this.dossier(lieu); d && !vus.has(d.id); d = this.dossier({ locker: lieu.locker, folder: d.parent })) {
      vus.add(d.id);
      haut.unshift({ locker: lieu.locker, folder: d.id });
    }
    return [{ locker: lieu.locker, folder: null }, ...haut];
  }

  /** Whether a secret is in a place, at any depth. @param {Reference} e @param {Lieu} lieu */
  dans(e, lieu) {
    return e.locker === lieu.locker && this.chemin(this.lieuDe(e)).some((l) => l.folder === lieu.folder);
  }

  /** Every folder of a locker, each followed by those it holds. @param {string} locker @returns {Lieu[]} */
  tous(locker) {
    /** @param {Lieu} lieu @returns {Lieu[]} */
    const suite = (lieu) => this.sous(lieu).flatMap((d) => [{ locker, folder: d.id }, ...suite({ locker, folder: d.id })]);
    return suite({ locker, folder: null });
  }
}
