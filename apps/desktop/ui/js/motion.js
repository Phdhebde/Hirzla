// @ts-check
// Motion of the interface. What the keyboard triggers answers at once; movement goes with the
// pointer and with the confirmation of an action. The setting « Animations » widens this to
// the keyboard, or turns every movement off; the system's « reduce motion » always wins.

/** @typedef {"aucune" | "discretes" | "partout"} Motion */

/** Strong ease-out, the same as `--hz-ease-out`. */
const EASE = "cubic-bezier(0.23, 1, 0.32, 1)";

/** @type {Motion} */
let motion = "discretes";
/** Whether the last thing the user touched was the keyboard. */
let keyboard = false;

/** Follows what the user acts with; the style sheet reads it on the root (`data-source`). */
export function watchSource() {
  const root = document.documentElement;
  /** @param {boolean} k */
  const set = (k) => {
    keyboard = k;
    root.dataset.source = k ? "clavier" : "pointeur";
  };
  document.addEventListener("pointerdown", () => set(false), true);
  document.addEventListener("keydown", () => set(true), true);
  set(false);
}

/** @param {Motion} m */
export function applyMotion(m) {
  motion = m;
  document.documentElement.dataset.mouvement = m;
}

/** Nothing may move: the setting is off, or the system asks for less motion. */
export function still() {
  return motion === "aucune" || matchMedia("(prefers-reduced-motion: reduce)").matches;
}

/**
 * Plays an entrance on `el`, unless the keyboard asked for it (and the setting does not widen
 * the motion to the keyboard).
 * @param {Element | null} el
 * @param {Keyframe[]} frames
 * @param {number} ms
 */
export function play(el, frames, ms) {
  if (!el || still() || (keyboard && motion !== "partout")) return;
  el.animate(frames, { duration: keyboard ? Math.min(ms, 110) : ms, easing: EASE });
}

/**
 * A list or a record that comes from the side one goes to: deeper from the right, back from
 * the left.
 * @param {Element | null} el
 * @param {1 | -1} side
 */
export function slide(el, side) {
  play(el, [{ transform: `translateX(${side * 16}px)`, opacity: 0.2 }, { transform: "none", opacity: 1 }], 190);
}
