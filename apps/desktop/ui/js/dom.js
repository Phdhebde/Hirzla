// @ts-check
// DOM helpers. Text always goes through textContent: nothing from the vault is ever parsed
// as HTML.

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
}

/**
 * Short announcement, read by screen readers and shown for a few seconds.
 * @param {string} text
 * @param {number} [ms]
 */
export function announce(text, ms = 4000) {
  const region = byId("annonces");
  const item = h("div", { class: "annonce", text });
  region.append(item);
  setTimeout(() => {
    // Leaves faster than it came, then goes away.
    item.classList.add("sortie");
    setTimeout(() => item.remove(), 150);
  }, ms);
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
