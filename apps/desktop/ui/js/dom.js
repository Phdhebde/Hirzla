// @ts-check
// DOM helpers. Text always goes through textContent: nothing from the vault is ever parsed
// as HTML.

import { still } from "./motion.js";

/**
 * @template {HTMLElement} T
 * @param {string} id
 * @returns {T}
 */
export function byId(id) {
  const el = document.getElementById(id);
  if (!el) {
    throw new Error(`missing element: ${id}`);
  }
  return /** @type {T} */ (el);
}

/**
 * Creates an element.
 * @param {string} tag
 * @param {Record<string, string | boolean | number | null | undefined>} [attrs]
 * @param {(Node | string | null | undefined | false)[]} [children]
 * @returns {HTMLElement}
 */
export function h(tag, attrs = {}, children = []) {
  const el = document.createElement(tag);
  for (const [k, v] of Object.entries(attrs)) {
    if (v === null || v === undefined || v === false) continue;
    if (k === "class") el.className = String(v);
    else if (k === "text") el.textContent = String(v);
    else el.setAttribute(k, v === true ? "" : String(v));
  }
  for (const c of children) {
    if (c === null || c === undefined || c === false) continue;
    el.append(typeof c === "string" ? document.createTextNode(c) : c);
  }
  return el;
}

/**
 * Shows an error in an `.alerte` block, or hides it.
 * @param {HTMLElement} box
 * @param {string | null} message
 */
export function showError(box, message) {
  const p = box.querySelector("p");
  if (p) p.textContent = message ?? "";
  box.hidden = !message;
  // A refusal at the end of a long form or dialog is brought into view; one already in
  // view does not move anything.
  if (message) box.scrollIntoView({ block: "nearest" });
}

/**
 * Short announcement, read by screen readers and shown for a few seconds.
 * @param {string} text
 * @param {number} [ms]
 * @param {{ quiet?: boolean, action?: { label: string, run: () => void } }} [options]  `quiet`:
 *   read only, the screen says it already; `action`: a button beside the text (« Annuler »).
 */
export function announce(text, ms = 4000, { quiet = false, action } = {}) {
  const region = byId("annonces");
  const item = h("div", { class: quiet ? "visuellement-cache" : "annonce" }, [h("span", { text })]);
  if (action) {
    const b = h("button", { class: "annonce-action", type: "button", text: action.label });
    b.addEventListener("click", () => {
      item.remove();
      action.run();
    });
    item.append(b);
  }
  region.append(item);
  setTimeout(() => {
    // Leaves faster than it came, then goes away.
    item.classList.add("sortie");
    setTimeout(() => item.remove(), 150);
  }, ms);
}

/**
 * Removes every announcement at once. An announcement may name a secret, a locker or a
 * member: none of them stays on a screen that no longer shows the vault.
 */
export function clearAnnouncements() {
  byId("annonces").replaceChildren();
}

/**
 * Masked rendering of a secret, independent of its length.
 * @returns {string}
 */
export function mask() {
  return "••••••••••••";
}

/**
 * An icon of the sprite of index.html (`<symbol id="i-…">`), as a decorative `<svg>`.
 * @param {string} name
 * @param {string} [cls]  Extra class names.
 * @returns {Element}
 */
export function icon(name, cls = "") {
  const template = /** @type {HTMLTemplateElement} */ (byId("gabarit-icone"));
  const svg = /** @type {Element} */ (/** @type {Element} */ (template.content.firstElementChild).cloneNode(true));
  svg.querySelector("use")?.setAttribute("href", `#i-${name}`);
  if (cls) svg.setAttribute("class", `icone ${cls}`);
  return svg;
}

/**
 * Puts a translated sentence into `el`, each `{name}` it holds replaced by the node given for
 * that name (a value in bold, for instance). The sentence itself is text, never HTML.
 * @param {HTMLElement} el
 * @param {string} text  A catalog text whose placeholders were left in (`t(key)` without them).
 * @param {Record<string, Node>} nodes
 */
export function fillText(el, text, nodes) {
  const parts = text.split(/\{([A-Za-z0-9_]+)\}/);
  el.replaceChildren(
    ...parts.map((part, i) => (i % 2 === 1 && nodes[part] ? nodes[part] : document.createTextNode(i % 2 === 1 ? `{${part}}` : part))),
  );
}

/**
 * A refusal caught from the core, as {@link import("./api.js").ApiError}: every command of
 * `api.js` throws one.
 * @param {unknown} e
 * @returns {import("./api.js").ApiError}
 */
export function asApiError(e) {
  return /** @type {import("./api.js").ApiError} */ (e);
}

/**
 * @typedef {object} BusyOptions
 * @property {(e: import("./api.js").ApiError) => boolean} onError  The global handler: true
 *   when it took the refusal (locked vault, lost core).
 * @property {HTMLButtonElement} [button]  Disabled while the action runs.
 * @property {[string, string]} [labels]  Text of `button` while the action runs, then after.
 * @property {HTMLElement} [errorBox]  Where a refusal that `onError` left is shown.
 * @property {HTMLDialogElement} [dialog]  Closed when `onError` took the refusal.
 * @property {(e: import("./api.js").ApiError) => void} [onRefusal]  What to do with a refusal
 *   that `onError` left, instead of showing its message in `errorBox`.
 * @property {string} [quiet]  A refusal code that ends the action without a word (`cancelled`:
 *   the user closed a file chooser).
 */

/**
 * Runs an action of the interface: its button held while it runs, a refusal handed to the
 * global handler first, then shown.
 * @param {BusyOptions} options
 * @param {() => Promise<void>} fn
 * @returns {Promise<boolean>} True when the action ended without a refusal.
 */
export async function busy({ onError, button, labels, errorBox, dialog, onRefusal, quiet }, fn) {
  if (button) {
    button.disabled = true;
    if (labels) button.textContent = labels[0];
  }
  try {
    await fn();
    return true;
  } catch (e) {
    const err = asApiError(e);
    if (quiet !== undefined && err.code === quiet) return false;
    if (onError(err)) dialog?.close();
    else if (onRefusal) onRefusal(err);
    else if (errorBox) showError(errorBox, err.message);
    return false;
  } finally {
    if (button) {
      button.disabled = false;
      if (labels) button.textContent = labels[1];
    }
  }
}

/**
 * Shows a modal dialog whose form answers « oui » or something else.
 * @param {HTMLDialogElement} dialog
 * @returns {Promise<boolean>} True when it closed on « oui ».
 */
export function modalAnswer(dialog) {
  dialog.returnValue = "";
  dialog.showModal();
  return new Promise((resolve) => {
    dialog.addEventListener("close", () => resolve(dialog.returnValue === "oui"), { once: true });
  });
}

/**
 * Asks for confirmation in a modal dialog.
 * @param {string} title
 * @param {string} text
 * @param {string} yes
 * @returns {Promise<boolean>}
 */
export function confirmDialog(title, text, yes) {
  byId("confirmation-titre").textContent = title;
  byId("confirmation-texte").textContent = text;
  byId("confirmation-oui").textContent = yes;
  return modalAnswer(/** @type {HTMLDialogElement} */ (byId("dialogue-confirmation")));
}

/**
 * A button that shows only an icon; its name is its `aria-label` and its tooltip.
 * @param {string} name  Icon.
 * @param {string} label
 * @returns {HTMLButtonElement}
 */
export function iconButton(name, label) {
  const b = /** @type {HTMLButtonElement} */ (h("button", { class: "bouton bouton-icone bouton-discret", type: "button" }));
  setIconButton(b, name, label);
  return b;
}

/**
 * @param {HTMLButtonElement} b
 * @param {string} name
 * @param {string} label
 */
export function setIconButton(b, name, label) {
  b.replaceChildren(icon(name));
  b.setAttribute("aria-label", label);
  b.title = label;
}

/**
 * A quiet button that says what it does in a word; `label` names what it does it to.
 * @param {string} text
 * @param {string} label  Starts with `text`, for those who speak to the screen.
 * @returns {HTMLButtonElement}
 */
export function textButton(text, label) {
  return /** @type {HTMLButtonElement} */ (h("button", { class: "bouton bouton-discret bouton-texte", type: "button", "aria-label": label, text }));
}

/** The row copied lights up for a moment, whatever copied it. @param {Element | null} row */
export function flash(row) {
  row?.classList.remove("fait");
  void row?.getBoundingClientRect();
  row?.classList.add("fait");
}

/**
 * Feedback of a copy on the button pressed: its icon becomes a tick, or its word becomes
 * `done`, then comes back. The swap of icons is blurred so that it reads as one icon changing,
 * not two icons trading places.
 * @param {HTMLElement} button
 * @param {string} [done]
 */
export function confirmCopy(button, done) {
  const use = button.querySelector("svg use");
  if (!use && done && button.isConnected) {
    const word = button.dataset.motCopie ?? button.textContent ?? "";
    button.dataset.motCopie = word;
    clearTimeout(Number(button.dataset.minuteurCopie ?? 0));
    button.textContent = done;
    button.classList.add("copie");
    flash(button.closest(".champ-fiche"));
    button.dataset.minuteurCopie = String(
      window.setTimeout(() => {
        button.textContent = word;
        button.classList.remove("copie");
        delete button.dataset.motCopie;
      }, 1600),
    );
    return;
  }
  if (!use) return;
  const svg = use.closest("svg");
  if (!svg) return;
  const back = button.dataset.iconeCopie ?? use.getAttribute("href") ?? "#i-copier";
  button.dataset.iconeCopie = back;
  clearTimeout(Number(button.dataset.minuteurCopie ?? 0));
  const swap = (/** @type {string} */ href) => {
    use.setAttribute("href", href);
    button.classList.toggle("copie", href === "#i-coche");
    if (still()) return;
    svg.animate(
      [
        { opacity: 0.3, filter: "blur(2px)", transform: "scale(0.85)" },
        { opacity: 1, filter: "blur(0)", transform: "scale(1)" },
      ],
      { duration: 200, easing: "cubic-bezier(0.23, 1, 0.32, 1)" },
    );
  };
  swap("#i-coche");
  flash(button.closest(".champ-fiche"));
  button.dataset.minuteurCopie = String(
    window.setTimeout(() => {
      swap(back);
      delete button.dataset.iconeCopie;
    }, 1600),
  );
}
