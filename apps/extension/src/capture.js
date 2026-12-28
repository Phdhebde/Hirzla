// Offers to save a login typed in a page (ADR 0111): runs in the extension's isolated world of
// the page, top frame only, registered only while the mode is on.
//
// It reads the user name and the password once, when the user submits a sign-in form, and
// hands them to the background script, which decides. It listens to no key, shows nothing in
// the page and takes no message from it.
(() => {
  'use strict';
  const api = globalThis.browser ?? globalThis.chrome;
  if (window.top !== window || location.protocol !== 'https:') return;
  // Injected again into an open tab when the mode is turned on: once is enough.
  if (globalThis.hirzlaCapture) return;
  globalThis.hirzlaCapture = true;

  const MIN_SIZE = 8;
  const MIN_OPACITY = 0.5;
  /** Passwords that are not the one of an account. */
  const OTHER_SECRETS = ['one-time-code', 'cc-csc'];
  /** Whether the mode is still on, as last told: a form is read at once, or not at all. */
  let on = false;

  const hints = (el) => (el.autocomplete || '').toLowerCase().split(/\s+/);

  /** Whether the user can see `el`: the rules of `signal.js` (ADR 0026 § 3). */
  function visible(el) {
    if (el.disabled || el.readOnly) return false;
    if (!el.checkVisibility({ opacityProperty: true, visibilityProperty: true, contentVisibilityAuto: true })) return false;
    let opacity = 1;
    for (let n = el; n; n = n.parentElement) {
      const s = getComputedStyle(n);
      opacity *= Number.parseFloat(s.opacity);
      if (s.clipPath && s.clipPath !== 'none') return false;
    }
    const { clip } = getComputedStyle(el);
    if (!(opacity >= MIN_OPACITY) || (clip && clip !== 'auto')) return false;
    const r = el.getBoundingClientRect();
    if (r.width < MIN_SIZE || r.height < MIN_SIZE) return false;
    if (r.right + window.scrollX <= 0 || r.bottom + window.scrollY <= 0) return false;
    // The label of `signal.js` may be drawn over a field beside its own: it hides nothing.
    const [hit = null] = document
      .elementsFromPoint(r.left + r.width / 2, r.top + r.height / 2)
      .filter((e) => e !== globalThis.hirzlaLabel);
    return hit === null || hit === el || hit.closest('label')?.control === el;
  }

  /** The login typed in `form`, or null when it is not one, or not for sure. */
  function read(form) {
    const inputs = Array.from(form.elements).filter((e) => e instanceof HTMLInputElement);
    const passwords = inputs.filter(
      (e) => e.type === 'password' && e.value !== '' && !hints(e).some((h) => OTHER_SECRETS.includes(h)) && visible(e),
    );
    // A password and its confirmation are one; an old and a new one are a change of password.
    if (new Set(passwords.map((e) => e.value)).size !== 1) return null;
    const [pw] = passwords;
    const before = inputs.filter(
      (e) =>
        ['text', 'email', 'tel'].includes(e.type) &&
        (e.compareDocumentPosition(pw) & Node.DOCUMENT_POSITION_FOLLOWING) !== 0 &&
        visible(e),
    );
    const user = before.findLast((e) => hints(e).includes('username')) ?? before.at(-1);
    return { username: user?.value ?? '', password: pw.value };
  }

  async function refresh() {
    try {
      on = (await api.runtime.sendMessage({ capture: 'on' }))?.on === true;
    } catch {
      // The extension was updated or removed meanwhile.
      on = false;
    }
  }

  // First on the way down: the page may empty the form or stop the event.
  window.addEventListener(
    'submit',
    (ev) => {
      // A form the page submits on its own is not the user's.
      if (!on || !ev.isTrusted || !navigator.userActivation?.isActive) return;
      if (!(ev.target instanceof HTMLFormElement)) return;
      const login = read(ev.target);
      if (login) api.runtime.sendMessage({ capture: 'login', ...login }).catch(() => {});
    },
    true,
  );
  document.addEventListener(
    'focusin',
    (ev) => {
      if (ev.target instanceof HTMLInputElement && ev.target.type === 'password') refresh();
    },
    true,
  );
  refresh();
})();
