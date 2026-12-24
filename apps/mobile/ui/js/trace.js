// @ts-check
// What the back gesture of Android undoes: a folder entered, a search, a sheet, a screen. The
// web view goes back in its history when it has one, and leaves the application otherwise;
// this module keeps one entry of that history per step, and no more.

/** One step: `revenir` undoes it on screen. @typedef {{ nom: string, revenir: () => void }} Pas */

export class Trace {
  constructor() {
    /** @type {Pas[]} */
    this.pas = [];
    /** Entries of the browser's history above the first one. */
    this.position = Number(history.state?.n ?? 0);
    /** The history is moving to where this module asked. */
    this.attente = false;
    window.addEventListener("popstate", (ev) => this.surRetour(Number(ev.state?.n ?? 0)));
    this.accorder();
  }

  /** @param {Pas} pas */
  ajouter(pas) {
    this.pas.push(pas);
    this.accorder();
  }

  /** Forgets a step already undone on screen, with those above it. @param {Pas | undefined} pas */
  oter(pas) {
    const i = pas ? this.pas.indexOf(pas) : -1;
    if (i >= 0) this.garder(i);
  }

  /** Keeps the `n` first steps only; what they show is the caller's. @param {number} n */
  garder(n) {
    if (n < this.pas.length) this.pas.length = n;
    this.accorder();
  }

  /** The browser's history follows the steps. */
  accorder() {
    if (this.attente) return;
    while (this.position < this.pas.length) {
      this.position += 1;
      history.pushState({ n: this.position }, "");
    }
    if (this.position > this.pas.length) {
      this.attente = true;
      history.go(this.pas.length - this.position);
    }
  }

  /** @param {number} n */
  surRetour(n) {
    this.position = n;
    if (this.attente) {
      this.attente = false;
      this.accorder();
      return;
    }
    for (const p of this.pas.splice(n).reverse()) p.revenir();
    this.accorder();
  }
}
