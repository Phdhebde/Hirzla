// @ts-check
// A sheet from the bottom of the screen. It follows the finger down and closes on a flick, on
// the backdrop, or with the back gesture. What is under it can neither be read nor touched.

/** @typedef {import("./trace.js").Trace} Trace */

export class Feuille {
  /** @param {HTMLElement} hote @param {Trace} trace @param {() => void} [fermee] */
  constructor(hote, trace, fermee = () => {}) {
    this.hote = hote;
    this.trace = trace;
    this.fermee = fermee;
    this.panneau = /** @type {HTMLElement} */ (hote.querySelector(".feuille-panneau"));
    this.ouverte = false;
    this.pas = { nom: "feuille", revenir: () => this.cacher() };
    /** The element that had the focus, given back on close. @type {HTMLElement | null} */
    this.retour = null;
    /** What this sheet put out of reach. @type {HTMLElement[]} */
    this.dessous = [];
    hote.querySelector(".feuille-fond")?.addEventListener("click", () => this.fermer());
    hote.addEventListener("keydown", (ev) => {
      if (ev.key !== "Escape" || !this.ouverte) return;
      ev.stopPropagation();
      this.fermer();
    });
    this.glisser();
  }

  /** @param {HTMLElement | null} [cible]  What takes the focus. */
  ouvrir(cible = null) {
    if (this.ouverte) return;
    this.retour = /** @type {HTMLElement | null} */ (document.activeElement);
    this.panneau.style.transform = "";
    this.hote.hidden = false;
    // Over another sheet, which had put this one out of reach.
    this.hote.inert = false;
    this.panneau.scrollTop = 0;
    // The closed position must be laid out before the class moves the panel up.
    void this.panneau.offsetHeight;
    this.mesurer();
    this.hote.classList.add("ouverte");
    this.ouverte = true;
    this.dessous = /** @type {HTMLElement[]} */ ([...document.body.children]).filter((e) => e !== this.hote && !e.inert && e.id !== "annonce");
    for (const e of this.dessous) e.inert = true;
    this.trace.ajouter(this.pas);
    (cible ?? this.panneau).focus({ preventScroll: true });
  }

  /** A content longer than the panel scrolls: the sheet is then dragged by its head only. */
  mesurer() {
    this.panneau.classList.toggle("defile", this.panneau.scrollHeight > this.panneau.clientHeight);
  }

  fermer() {
    if (!this.ouverte) return;
    this.trace.oter(this.pas);
    this.cacher();
  }

  /** Closes on screen only: the back gesture already did the rest. */
  cacher() {
    if (!this.ouverte) return;
    this.ouverte = false;
    this.hote.classList.remove("ouverte", "glisse");
    this.panneau.style.transform = "";
    const fin = () => {
      if (!this.ouverte) this.hote.hidden = true;
    };
    this.panneau.addEventListener("transitionend", fin, { once: true });
    // No transition to wait for (reduced motion, hidden page): hide anyway.
    setTimeout(fin, 320);
    for (const e of this.dessous) e.inert = false;
    this.dessous = [];
    this.retour?.focus({ preventScroll: true });
    this.fermee();
  }

  /** The sheet follows the finger 1:1, closes past a third of its height or on a quick flick,
   * and comes back otherwise. Upwards it resists (friction, not a wall). */
  glisser() {
    const { hote, panneau } = this;
    /** @type {{ id: number, y0: number, t0: number, dy: number } | null} */
    let geste = null;
    panneau.addEventListener("pointerdown", (ev) => {
      // One finger only, and only when the content is at its top (else it is a scroll).
      if (geste || !this.ouverte || panneau.scrollTop > 0) return;
      geste = { id: ev.pointerId, y0: ev.clientY, t0: performance.now(), dy: 0 };
    });
    panneau.addEventListener("pointermove", (ev) => {
      if (!geste || ev.pointerId !== geste.id) return;
      const dy = ev.clientY - geste.y0;
      if (!hote.classList.contains("glisse")) {
        // A few pixels before deciding it is a drag: a tap on a row stays a tap.
        if (Math.abs(dy) < 6) return;
        hote.classList.add("glisse");
        panneau.setPointerCapture(ev.pointerId);
      }
      geste.dy = dy;
      const y = dy >= 0 ? dy : -Math.sqrt(-dy) * 2;
      panneau.style.transform = `translateY(${y}px)`;
    });
    const lacher = (/** @type {PointerEvent} */ ev) => {
      if (!geste || ev.pointerId !== geste.id) return;
      const { dy, t0 } = geste;
      geste = null;
      if (!hote.classList.contains("glisse")) return;
      const vitesse = dy / Math.max(1, performance.now() - t0);
      hote.classList.remove("glisse");
      panneau.style.transform = "";
      if (dy > panneau.offsetHeight / 3 || (dy > 10 && vitesse > 0.11)) this.fermer();
    };
    panneau.addEventListener("pointerup", lacher);
    panneau.addEventListener("pointercancel", lacher);
  }
}
