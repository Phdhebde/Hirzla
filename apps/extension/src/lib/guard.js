// The popup opened by the signal of a page (ADR 0104 § 5). The page may have provoked that
// click, and the popup opens over it: a second click at the same place, or an Enter still
// held, must not confirm anything. For 500 ms after its content is shown, filling, saving
// and using a generated password do nothing; a key or a pointer pressed before the end of
// the delay does not count afterwards either.
//
// Until the background script has clearly said that the popup was opened otherwise, these
// rules apply.

/** How long the confirming actions stay without effect, in milliseconds. */
export const HOLD_MS = 500;

const CONFIRM_KEYS = ['Enter', ' '];

/**
 * @param {{ onChange?: (held: boolean) => void, later?: (fn: () => void, ms: number) => void }} [options]
 */
export function createGuard({ onChange = () => {}, later = (fn, ms) => setTimeout(fn, ms) } = {}) {
  let guarded = true;
  let held = true;
  let started = false;
  /** Presses that began too early, or that are repetitions: they confirm nothing. */
  const stale = new Set();

  function release() {
    if (!held) return;
    held = false;
    onChange(false);
  }

  return {
    /** Whether these rules apply to this opening. */
    get guarded() {
      return guarded;
    },
    /** Whether a confirming action must do nothing now. */
    blocked() {
      return held || (guarded && stale.size > 0);
    },
    get held() {
      return held;
    },
    /** What the background script answered: only a clear `false` lifts the rules. */
    opened(reply) {
      if (reply?.bySignal !== false) return;
      guarded = false;
      release();
    },
    /** The content is on screen: the delay starts, once. */
    shown() {
      if (started || !guarded) return;
      started = true;
      later(release, HOLD_MS);
    },
    /**
     * Listens to a key pressed, before anything else does.
     * @param {KeyboardEvent} ev
     */
    keydown(ev) {
      if (!guarded || !CONFIRM_KEYS.includes(ev.key)) return;
      // A space typed in a field is text.
      if (ev.key === ' ' && ['INPUT', 'TEXTAREA'].includes(ev.target?.tagName) && ev.target.type !== 'checkbox') return;
      if (!held && !ev.repeat) {
        stale.delete(ev.key);
        return;
      }
      stale.add(ev.key);
      ev.preventDefault();
      ev.stopImmediatePropagation();
    },
    /** A key released. A button reacts to the space bar right after this event. */
    keyup(ev) {
      if (stale.has(ev.key)) later(() => stale.delete(ev.key), 0);
    },
    pointerdown() {
      if (guarded && held) stale.add('pointer');
      else stale.delete('pointer');
    },
    /** The click comes right after the release. */
    pointerup() {
      if (stale.has('pointer')) later(() => stale.delete('pointer'), 0);
    },
  };
}
