// @ts-check
// The page of keyboard shortcuts: every command with its combination, the places and secrets
// that have their own, and the dialog that reads a new combination.

import { commandLabel, GROUPS } from "./commands.js";
import { announce, byId, h, iconButton } from "./dom.js";
import { lower, t } from "./i18n.js";
import { comboOf, comboText, heldModifiers, keyLabels, modifierLabel, onMac, refusal } from "./shortcuts.js";

/** @typedef {import("./commands.js").Command} Command */
/** @typedef {import("./shortcuts.js").Personal} Personal */

/**
 * A shortcut of the system, checked and kept by the application (quick-setting.js): `current` and
 * `shown` are written like the others, `combo` as the application reads it. `store` returns why
 * it is refused, or null.
 * @typedef {{ current: string, read: (e: KeyboardEvent) => { combo: string, shown: string } | null,
 *   store: (combo: string) => Promise<string | null> }} SystemTarget
 */

/** What a recorded combination is for: a command, a place or a secret, or the system.
 * @typedef {{ command: string } | { personal: Omit<Personal, "combo"> } | { system: SystemTarget }} Target */

/**
 * @typedef {object} ShortcutsHooks
 * @property {(p: Omit<Personal, "combo">) => string | null} nameOf  Name of a place or a secret,
 *   null when its vault is not the one shown or it is gone.
 * @property {() => void} onChanged  The combinations changed: what shows them is drawn again.
 */

export class ShortcutsView {
  /**
   * @param {Command[]} commands
   * @param {import("./shortcuts.js").Shortcuts} shortcuts
   * @param {ShortcutsHooks} hooks
   */
  constructor(commands, shortcuts, hooks) {
    this.commands = commands;
    this.shortcuts = shortcuts;
    this.hooks = hooks;
    this.filter = /** @type {HTMLInputElement} */ (byId("raccourcis-recherche"));
    this.dialog = /** @type {HTMLDialogElement} */ (byId("dialogue-raccourci"));
    this.keys = byId("raccourci-touches");
    /** @type {Target | null} */
    this.target = null;
    /** Combination read, waiting for « Remplacer ». */
    this.pending = "";
    this.filter.addEventListener("input", () => this.render());
    byId("raccourcis-retablir").addEventListener("click", () => {
      shortcuts.restoreAll();
      announce(t("shortcuts.restored"));
      this.changed();
    });
    this.keys.addEventListener("keydown", (e) => this.read(e));
    this.keys.addEventListener("keyup", () => {
      if (!this.pending) this.showKeys();
    });
    byId("raccourci-remplacer").addEventListener("click", () => this.assign(this.pending));
    byId("raccourci-retirer").addEventListener("click", () => this.assign(""));
    this.dialog.addEventListener("close", () => {
      this.target = null;
      this.pending = "";
      byId("raccourci-titre").textContent = "";
    });
  }

  open() {
    this.filter.value = "";
    this.render();
  }

  wipe() {
    byId("raccourcis-liste").replaceChildren();
  }

  /** The combinations changed. */
  changed() {
    this.render();
    this.hooks.onChanged();
  }

  render() {
    const words = lower(this.filter.value.trim()).split(/\s+/).filter(Boolean);
    /** @param {string[]} texts */
    const matches = (...texts) => words.every((w) => lower(texts.join(" ")).includes(w));
    /** @type {HTMLElement[]} */
    const out = [];
    const mine = this.shortcuts.personal
      .map((p) => ({ p, name: this.hooks.nameOf(p) }))
      .filter(({ p, name }) => matches(name ?? "", comboText(p.combo)));
    if (mine.length > 0 || words.length === 0) {
      out.push(h("h2", { class: "groupe", text: t("shortcuts.mine") }));
      out.push(
        mine.length > 0
          ? h("ul", { class: "raccourcis" }, mine.map(({ p, name }) => this.line({ personal: p }, name ?? t("shortcuts.elsewhere"), p.combo)))
          : h("p", { class: "aide", text: t("shortcuts.mineEmpty", { actions: comboText(this.shortcuts.of("actions")) }) }),
      );
    }
    for (const group of GROUPS) {
      // i18n-keys: commandGroup.
      const title = t(`commandGroup.${group}`);
      const lines = this.commands
        // A vault that is not registered has nothing to show.
        .filter((c) => group === c.group && (!c.id.startsWith("vault") || (c.when?.() ?? true)))
        .map((c) => ({ c, label: commandLabel(c, false), combo: this.shortcuts.of(c.id) }))
        .filter(({ label, combo }) => matches(label, title, comboText(combo)))
        .map(({ c, label, combo }) => this.line({ command: c.id }, label, combo, c.fixed));
      if (lines.length > 0) out.push(h("h2", { class: "groupe", text: title }), h("ul", { class: "raccourcis" }, lines));
    }
    if (out.length === 0) out.push(h("p", { class: "vide", text: t("shortcuts.none") }));
    byId("raccourcis-liste").replaceChildren(...out);
  }

  /**
   * @param {Target} target
   * @param {string} label
   * @param {string} combo
   * @param {string} [fixed]
   */
  line(target, label, combo, fixed) {
    const text = comboText(combo);
    const change = h(
      "button",
      { class: "raccourci-changer", type: "button", "aria-label": combo ? t("shortcuts.changeName", { name: label, keys: text }) : t("shortcuts.addName", { name: label }) },
      [h("kbd", { class: `touche${combo ? "" : " touche-vide"}`, text: combo ? text : t("common.add") })],
    );
    change.addEventListener("click", () => this.ask(target, label));
    /** @type {HTMLElement} */
    let undo = h("span", { class: "raccourci-vide" });
    if ("command" in target && this.shortcuts.changed(target.command)) {
      undo = iconButton("retour", t("shortcuts.restoreName", { name: label }));
      undo.addEventListener("click", () => {
        this.shortcuts.restore(target.command);
        this.changed();
      });
    } else if ("personal" in target) {
      undo = iconButton("fermer", t("shortcuts.removeName", { name: label }));
      undo.addEventListener("click", () => {
        this.shortcuts.setPersonal(target.personal, "");
        this.changed();
      });
    }
    return h("li", {}, [h("span", { class: "raccourci-nom", text: label }), fixed ? h("kbd", { class: "touche", text: comboText(fixed) }) : null, change, undo]);
  }

  /**
   * Asks for a combination.
   * @param {Target} target
   * @param {string} label
   */
  ask(target, label) {
    this.target = target;
    this.pending = "";
    byId("raccourci-titre").textContent = label;
    byId("raccourci-retirer").hidden = this.current() === "" || "system" in target;
    byId("raccourci-remplacer").hidden = true;
    this.say(this.current() ? t("shortcuts.pressOther") : t("shortcuts.pressHelp", { keys: this.modifierNames() }), false);
    this.showKeys();
    this.dialog.showModal();
    this.keys.focus();
  }

  /** « ⌘, ⌥ ou ⌃ », « Ctrl ou Alt ». */
  modifierNames() {
    return onMac() ? t("shortcuts.modifiersMac") : t("shortcuts.modifiers", { ctrl: modifierLabel("Mod") });
  }

  /** The combination of what is being changed. @returns {string} */
  current() {
    if (!this.target) return "";
    if ("system" in this.target) return this.target.system.current;
    return "command" in this.target ? this.shortcuts.of(this.target.command) : (this.shortcuts.findPersonal(this.target.personal)?.combo ?? "");
  }

  /** @param {string} text @param {boolean} warning */
  say(text, warning) {
    const p = byId("raccourci-message");
    p.classList.toggle("avertissement", warning);
    p.replaceChildren(...(warning ? [h("span", { class: "forme forme-triangle", "aria-hidden": "true" })] : []), text);
  }

  /** @param {string[]} [labels] */
  showKeys(labels) {
    const combo = this.pending || this.current();
    const keys = labels ?? (combo ? keyLabels(combo) : []);
    this.keys.replaceChildren(
      ...(keys.length > 0 ? keys.map((k) => h("kbd", { class: "touche-grande", text: k })) : [h("span", { class: "texte-secondaire", text: t("shortcuts.press") })]),
    );
  }

  /** @param {KeyboardEvent} e */
  read(e) {
    const bare = !e.ctrlKey && !e.altKey && !e.metaKey;
    // Tab leaves the zone, Escape closes the dialog: the keyboard is never held here.
    if (bare && (e.key === "Tab" || e.key === "Escape")) return;
    e.preventDefault();
    e.stopPropagation();
    if (this.target && "system" in this.target) {
      void this.readSystem(this.target.system, e);
      return;
    }
    if (bare && !e.shiftKey && (e.key === "Backspace" || e.key === "Delete")) {
      this.assign("");
      return;
    }
    if (bare && !e.shiftKey && e.key === "Enter" && this.pending) {
      this.assign(this.pending);
      return;
    }
    const combo = comboOf(e);
    if (!combo) {
      this.pending = "";
      byId("raccourci-remplacer").hidden = true;
      this.showKeys(heldModifiers(e).map((m) => modifierLabel(m)));
      return;
    }
    const why = refusal(combo);
    if (why) {
      this.pending = "";
      byId("raccourci-remplacer").hidden = true;
      this.showKeys(keyLabels(combo));
      this.say(why === "alone" ? t("shortcuts.alone", { keys: this.modifierNames() }) : t("shortcuts.reserved"), true);
      return;
    }
    const taken = this.takenBy(combo);
    if (taken) {
      this.pending = combo;
      this.showKeys();
      this.say(t("shortcuts.taken", { name: taken }), true);
      byId("raccourci-remplacer").hidden = false;
      return;
    }
    this.assign(combo);
  }

  /** @param {SystemTarget} system @param {KeyboardEvent} e */
  async readSystem(system, e) {
    const read = system.read(e);
    this.showKeys(read ? keyLabels(read.shown) : heldModifiers(e).map((m) => modifierLabel(m)));
    if (!read) return;
    // A shortcut of the system never reaches the window: it would take the place of that one.
    const taken = read.shown === system.current ? null : this.takenBy(read.shown);
    const refused = taken ? t("shortcuts.taken", { name: taken }) : await system.store(read.combo);
    if (refused) this.say(refused, true);
    else this.dialog.close();
  }

  /** What already uses a combination, by name; null when it is free. @param {string} combo @returns {string | null} */
  takenBy(combo) {
    const own = this.target && "command" in this.target ? this.target.command : null;
    const id = this.shortcuts.commandsFor(combo).find((c) => c !== own);
    const command = this.commands.find((c) => c.id === id);
    if (command) return commandLabel(command, false);
    const mine = this.target && "personal" in this.target ? this.shortcuts.findPersonal(this.target.personal) : undefined;
    const other = this.shortcuts.personal.find((p) => p.combo === combo && p !== mine);
    return other ? (this.hooks.nameOf(other) ?? t("shortcuts.elsewhere")) : null;
  }

  /** Gives the combination to the target, and takes it from what had it. @param {string} combo */
  assign(combo) {
    const target = this.target;
    if (!target || "system" in target) return;
    if (combo) this.shortcuts.free(combo);
    if ("command" in target) this.shortcuts.set(target.command, combo);
    else this.shortcuts.setPersonal(target.personal, combo);
    const name = byId("raccourci-titre").textContent ?? "";
    announce(combo ? t("shortcuts.set", { keys: comboText(combo), name }) : t("shortcuts.removed", { name }));
    this.dialog.close();
    this.changed();
  }
}

