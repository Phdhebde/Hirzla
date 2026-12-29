// Signal of Hirzla in sign-in pages (ADR 0104): runs in the extension's isolated world of the
// page, top frame only, registered only while the mode is on. Beside the focused sign-in
// field it shows a label that says "Use Hirzla" and nothing else: the same with or without a
// login for the site, vault open or locked. A click on it asks the background script to open
// the popup, where everything is decided.
//
// It never reads the value of a field, listens to no key and to no message of the page. The
// messages it sends carry no data, and none of them reaches the vault.
(() => {
  'use strict';
  const api = globalThis.browser ?? globalThis.chrome;
  if (window.top !== window || location.protocol !== 'https:') return;
  // Injected again into an open tab when the mode is turned on: once is enough. This world
  // is the extension's own, the page cannot set the mark.
  if (globalThis.hirzlaSignal) return;
  globalThis.hirzlaSignal = true;

  const GAP = 8;
  const MIN_SIZE = 8;
  const MIN_OPACITY = 0.5;
  const SVG = 'http://www.w3.org/2000/svg';
  const t = (key) => api.i18n.getMessage(key);

  /** Hidden by the user: until the page is loaded again, kept nowhere. */
  let dismissed = false;
  /** The label shown now: its host element, its field, its last place. */
  let shown = null;
  /** Counts the focus changes, so that a late answer shows nothing. */
  let turn = 0;

  /**
   * Whether the user can see `el`: the rules of `lib/page.js` (ADR 0026 § 3), without
   * scrolling the page. Out of the window, what covers the field cannot be known.
   */
  function visible(el) {
    if (el.disabled || el.readOnly) return false;
    if (!el.checkVisibility({ opacityProperty: true, visibilityProperty: true, contentVisibilityAuto: true })) return false;
    let opacity = 1;
    for (let n = el; n; n = n.parentElement) {
      const s = getComputedStyle(n);
      opacity *= Number.parseFloat(s.opacity);
      if (s.clipPath && s.clipPath !== 'none') return false;
    }
    const clip = getComputedStyle(el).clip;
    if (!(opacity >= MIN_OPACITY) || (clip && clip !== 'auto')) return false;
    const r = el.getBoundingClientRect();
    if (r.width < MIN_SIZE || r.height < MIN_SIZE) return false;
    if (r.right + window.scrollX <= 0 || r.bottom + window.scrollY <= 0) return false;
    const hit = document.elementFromPoint(r.left + r.width / 2, r.top + r.height / 2);
    return hit === null || hit === el || hit.closest('label')?.control === el;
  }

  /** Whether `el` is where one signs in: a password, or the user name that goes with one. */
  function signInField(el) {
    if (!(el instanceof HTMLInputElement) || !visible(el)) return false;
    if (el.type === 'password') return true;
    if (!['text', 'email', 'tel'].includes(el.type)) return false;
    if ((el.autocomplete || '').split(/\s+/).includes('username')) return true;
    return (
      el.form !== null &&
      Array.from(el.form.elements).some(
        (e) =>
          e instanceof HTMLInputElement &&
          e.type === 'password' &&
          (el.compareDocumentPosition(e) & Node.DOCUMENT_POSITION_FOLLOWING) !== 0 &&
          visible(e),
      )
    );
  }

  /** Styles set one by one, over anything the page says: no style sheet, whatever its policy. */
  function style(el, rules) {
    for (const [name, value] of Object.entries(rules)) el.style.setProperty(name, value, 'important');
  }

  function make(tag, rules, ...children) {
    const el = document.createElement(tag);
    style(el, rules);
    el.append(...children);
    return el;
  }

  function vector(viewBox, size, ...shapes) {
    const svg = document.createElementNS(SVG, 'svg');
    svg.setAttribute('viewBox', viewBox);
    svg.setAttribute('aria-hidden', 'true');
    style(svg, { width: `${size}px`, height: `${size}px`, display: 'block', flex: 'none' });
    for (const [tag, attributes] of shapes) {
      const shape = document.createElementNS(SVG, tag);
      for (const [name, value] of Object.entries(attributes)) shape.setAttribute(name, value);
      svg.append(shape);
    }
    return svg;
  }

  /** A button outside the page's tab order: from the keyboard, the extension's shortcut. */
  function button(rules, hover, ...children) {
    const b = make(
      'button',
      {
        all: 'unset',
        'box-sizing': 'border-box',
        display: 'flex',
        'align-items': 'center',
        cursor: 'pointer',
        'min-height': '32px',
        'border-radius': '6px',
        transition: 'none',
        ...rules,
      },
      ...children,
    );
    b.type = 'button';
    b.tabIndex = -1;
    b.addEventListener('pointerenter', () => style(b, { background: hover }));
    b.addEventListener('pointerleave', () => style(b, { background: 'transparent' }));
    return b;
  }

  /** The label, in a closed shadow root: the page sees an element, not what is in it. */
  function build(shortcut) {
    // Colours of brand/tokens.css, as in the popup.
    const dark = matchMedia('(prefers-color-scheme: dark)').matches;
    const c = dark
      ? { back: '#1b2023', text: '#f5f7f8', second: '#a9b4ba', line: '#5c6870', hover: '#2c3338' }
      : { back: '#ffffff', text: '#1b2023', second: '#5c6870', line: '#a9b4ba', hover: '#eaedee' };
    const host = document.createElement('div');
    host.popover = 'manual';
    style(host, {
      all: 'initial',
      position: 'fixed',
      inset: 'auto',
      left: '0px',
      top: '0px',
      margin: '0px',
      padding: '0px',
      border: '0px',
      background: 'transparent',
      overflow: 'visible',
      'max-width': 'calc(100vw - 16px)',
      'pointer-events': 'auto',
    });
    const text = make('span', {}, t('signal_use'));
    const use = button(
      { gap: '8px', padding: '4px 8px' },
      c.hover,
      vector(
        '0 0 64 64',
        18,
        ['path', { d: 'M32 6 L54.52 19 L54.52 45 L32 58 L9.48 45 L9.48 19 Z', fill: 'none', stroke: c.text, 'stroke-width': '8', 'stroke-dasharray': '33 12 111 0' }],
        ['polygon', { points: '32,22 40.66,27 40.66,37 32,42 23.34,37 23.34,27', fill: '#ef753c' }],
      ),
      text,
    );
    if (shortcut) use.append(make('span', { color: c.second, 'font-size': '12px', 'white-space': 'nowrap' }, shortcut));
    const hide = button(
      { padding: '4px 8px', color: c.second },
      c.hover,
      vector('0 0 24 24', 16, ['path', { d: 'M6 6l12 12M18 6 6 18', stroke: 'currentColor', 'stroke-width': '1.75', 'stroke-linecap': 'round' }]),
    );
    hide.title = t('signal_hide');
    hide.setAttribute('aria-label', t('signal_hide'));
    const status = make('span', { display: 'none', padding: '6px 8px' });
    status.setAttribute('role', 'status');
    const box = make(
      'div',
      {
        display: 'flex',
        'align-items': 'center',
        gap: '2px',
        padding: '3px',
        border: `1px solid ${c.line}`,
        'border-radius': '9px',
        background: c.back,
        color: c.text,
        font: '500 14px/1.3 system-ui, sans-serif',
        'box-shadow': '0 2px 8px rgb(0 0 0 / 0.16)',
        'user-select': 'none',
      },
      use,
      status,
      hide,
    );
    box.lang = api.i18n.getUILanguage();
    // The field keeps the focus: a press on the label takes nothing from the page.
    box.addEventListener('pointerdown', (ev) => ev.preventDefault());
    box.addEventListener('mousedown', (ev) => ev.preventDefault());
    use.addEventListener('click', async (ev) => {
      // A click made by a script is not the user's.
      if (!ev.isTrusted) return;
      let reply = null;
      try {
        reply = await api.runtime.sendMessage({ signal: 'open' });
      } catch {
        // The extension was updated or removed meanwhile.
      }
      if (reply?.opened === true) return;
      // Never a page in place of the popup: the way that always works is named instead.
      style(use, { display: 'none' });
      style(status, { display: 'block' });
      status.textContent = t('signal_icon');
    });
    hide.addEventListener('click', (ev) => {
      if (!ev.isTrusted) return;
      dismissed = true;
      remove();
    });
    host.attachShadow({ mode: 'closed' }).append(box);
    return host;
  }

  function remove() {
    shown?.host.remove();
    shown = null;
    globalThis.hirzlaLabel = null;
  }

  /** Beside the field, else above it, else under it: never over it. */
  function place() {
    if (!shown) return;
    const { host, field } = shown;
    if (!field.isConnected || !host.isConnected || document.activeElement !== field) return remove();
    const f = field.getBoundingClientRect();
    const h = host.getBoundingClientRect();
    const width = document.documentElement.clientWidth;
    let left = f.right + GAP;
    let top = f.top + (f.height - h.height) / 2;
    if (left + h.width + GAP > width) {
      left = Math.max(GAP, Math.min(f.right, width - GAP) - h.width);
      top = f.top - h.height - GAP >= 0 ? f.top - h.height - GAP : f.bottom + GAP;
    }
    const at = `${Math.round(left)},${Math.round(top)}`;
    if (at !== shown.at) {
      shown.at = at;
      style(host, { left: `${Math.round(left)}px`, top: `${Math.round(top)}px` });
    }
    // Followed frame by frame while it is shown: scrolling, resizing, a page that moves.
    requestAnimationFrame(place);
  }

  /** The focus moved: the label goes with it, or goes away. */
  async function update() {
    turn += 1;
    const mine = turn;
    const field = document.activeElement;
    if (shown && shown.field !== field) remove();
    if (shown || dismissed || !signInField(field)) return;
    // The mode may have been turned off since the page was loaded; the shortcut is the one
    // set in the browser. The answer says nothing of the vault, which is not asked.
    let reply = null;
    try {
      reply = await api.runtime.sendMessage({ signal: 'label' });
    } catch {
      return;
    }
    if (reply?.on !== true || mine !== turn || dismissed || document.activeElement !== field) return;
    const host = build(typeof reply.shortcut === 'string' ? reply.shortcut : '');
    // In an open dialog, only what the dialog contains can be clicked.
    (field.closest('dialog[open]') ?? document.documentElement).append(host);
    host.showPopover();
    shown = { host, field, at: '' };
    // For `capture.js`, in this same world: a field under the label is not a hidden one.
    globalThis.hirzlaLabel = host;
    place();
  }

  document.addEventListener('focusin', update, true);
  document.addEventListener('focusout', () => {
    turn += 1;
    remove();
  }, true);
  update();
})();
