// @ts-check
// Home view: where the open vault lands. A greeting with a summary, « Bien démarrer » (the
// steps that make a new vault safe and useful, until they are done or hidden), favourites and
// lockers as cards. Built from the listing and the states the core already gives; nothing
// secret is shown here.

import { api } from "./api.js";
import { byId, h, icon } from "./dom.js";
import { savePrefs } from "./prefs.js";

/** @typedef {import("./api.js").Entry} Entry */
/** @typedef {import("./api.js").Locker} Locker */

/** Icon of each kind of secret on a card (same as the list). */
const KIND_ICONS = /** @type {Record<string, string>} */ ({
  password: "identifiant",
  totp: "totp",
  ssh_key: "cle",
  ssh_connection: "terminal",
  rdp_connection: "ecran",
  note: "note",
});

/** Hardware methods that open the vault without the master password (ADR 0075). */
const QUICK_METHODS = ["hello", "touchid", "fido2"];

/** How many favourites the home view shows before « Tout voir ». */
const FAVOURITES_SHOWN = 8;

/**
 * @typedef {object} HomeHooks
 * @property {(entry: Entry) => void} openSecret  Shows the record of a secret.
 * @property {(filter: string) => void} openList  Shows the list with this filter.
 * @property {(section: string) => void} openSettings  Shows a section of the settings (heading id).
 * @property {() => void} openServer  Shows the server view.
 * @property {() => void} newSecret  Opens the form of a new secret.
 * @property {(e: import("./api.js").ApiError) => boolean} onError
 */

/**
 * @typedef {object} Step
 * @property {string} id
 * @property {string} icon
 * @property {string} title
 * @property {string} text
 * @property {string} action  Label of the link.
 * @property {boolean} done
 * @property {() => void} go
 */

export class HomeView {
  /**
   * @param {import("./prefs.js").Prefs} prefs
   * @param {HomeHooks} hooks
   */
  constructor(prefs, hooks) {
    this.prefs = prefs;
    this.hooks = hooks;
    /** Number of the rendering under way: a slower, older one is dropped. */
    this.token = 0;
    byId("accueil-masquer").addEventListener("click", () => {
      prefs.start_hidden = true;
      savePrefs(prefs);
      byId("accueil-demarrer").hidden = true;
    });
    byId("accueil-favoris-tout").addEventListener("click", () => hooks.openList("favoris"));
    byId("accueil-vide-creer").addEventListener("click", () => hooks.newSecret());
    byId("accueil-vide-importer").addEventListener("click", () => hooks.openSettings("reglages-import"));
  }

  /** Reads the listing and the states of the vault, then draws the view. */
  async refresh() {
    const token = ++this.token;
    byId("accueil-titre").textContent = new Date().getHours() >= 18 ? "Bonsoir" : "Bonjour";
    let listing;
    try {
      listing = await api.list("", false);
    } catch (e) {
      this.hooks.onError(/** @type {any} */ (e));
      return;
    }
    if (token !== this.token) return;
    const live = listing.entries.filter((e) => !e.trash);
    this.renderSummary(live, listing.lockers);
    this.renderFavourites(live);
    this.renderLockers(live, listing.lockers);
    byId("accueil-vide").hidden = live.length > 0;
    // The steps read three more states; a failure there only leaves the steps out.
    const steps = await this.steps(live).catch(() => null);
    if (token !== this.token) return;
    this.renderSteps(steps);
  }

  /** Forgets everything shown: called when the vault locks. */
  wipe() {
    this.token++;
    for (const id of ["accueil-resume", "accueil-progression"]) byId(id).textContent = "";
    for (const id of ["accueil-etapes", "accueil-favoris", "accueil-casiers"]) byId(id).replaceChildren();
    for (const id of ["accueil-demarrer", "accueil-favoris-bloc", "accueil-casiers-bloc", "accueil-vide"]) byId(id).hidden = true;
  }

  /**
   * @param {Entry[]} live
   * @param {Locker[]} lockers
   */
  renderSummary(live, lockers) {
    const n = live.length;
    const favourites = live.filter((e) => e.favorite).length;
    const parts = [
      n === 0 ? "Aucun secret" : n === 1 ? "1 secret" : `${n} secrets`,
      lockers.length === 1 ? "1 casier" : `${lockers.length} casiers`,
    ];
    if (favourites) parts.push(favourites === 1 ? "1 favori" : `${favourites} favoris`);
    byId("accueil-resume").textContent = parts.join(" · ");
  }

  /** @param {Entry[]} live */
  renderFavourites(live) {
    const favourites = live.filter((e) => e.favorite);
    byId("accueil-favoris-bloc").hidden = favourites.length === 0;
    byId("accueil-favoris-tout").hidden = favourites.length <= FAVOURITES_SHOWN;
    byId("accueil-favoris").replaceChildren(
      ...favourites.slice(0, FAVOURITES_SHOWN).map((e) => {
        const card = h("button", { class: "carte-secret", type: "button" }, [
          h("span", { class: "vignette vignette-carte", "aria-hidden": "true" }, [icon(KIND_ICONS[e.kind] ?? "secret")]),
          h("span", { class: "carte-secret-titre", text: e.title }),
          h("span", { class: "carte-secret-sous", text: e.username || e.hosts[0] || "" }),
        ]);
        card.addEventListener("click", () => this.hooks.openSecret(e));
        return h("li", {}, [card]);
      }),
    );
  }

  /**
   * @param {Entry[]} live
   * @param {Locker[]} lockers
   */
  renderLockers(live, lockers) {
    byId("accueil-casiers-bloc").hidden = lockers.length === 0;
    byId("accueil-casiers").replaceChildren(
      ...lockers.map((l) => {
        const n = live.filter((e) => e.locker === l.id).length;
        const card = h("button", { class: "carte-casier", type: "button" }, [
          h("span", { class: "vignette", "aria-hidden": "true" }, [icon("casier")]),
          h("span", { class: "carte-casier-texte" }, [
            h("span", { class: "carte-casier-nom", text: l.name }),
            h("span", {
              class: "texte-secondaire",
              text: `${n === 1 ? "1 secret" : `${n} secrets`}${l.personal ? " · personnel" : ""}`,
            }),
          ]),
        ]);
        card.addEventListener("click", () => this.hooks.openList(`casier:${l.id}`));
        return h("li", {}, [card]);
      }),
    );
  }

  /**
   * The steps of « Bien démarrer », each done or not, from what the core says.
   * @param {Entry[]} live
   * @returns {Promise<Step[]>}
   */
  async steps(live) {
    const [kit, methods, server] = await Promise.all([api.recoveryStatus(), api.unlockMethods(), api.serverStatus()]);
    /** @type {Step[]} */
    const steps = [
      {
        id: "kit",
        icon: "secret",
        title: "Kit de recouvrement",
        text: "Rouvrez le coffre si vous oubliez le mot de passe maître.",
        action: "Créer le kit",
        done: !!kit,
        go: () => this.hooks.openSettings("reglages-recouvrement"),
      },
    ];
    const quick = methods.methods.some((m) => QUICK_METHODS.includes(m.kind));
    if (quick || methods.enrollable.some((k) => QUICK_METHODS.includes(k))) {
      steps.push({
        id: "rapide",
        icon: "verrou",
        title: "Ouverture rapide",
        text: "Ouvrez le coffre avec Touch ID, Windows Hello ou une clé FIDO2.",
        action: "Configurer",
        done: quick,
        go: () => this.hooks.openSettings("reglages-methodes"),
      });
    }
    steps.push(
      {
        id: "secrets",
        icon: "fichier",
        title: "Vos premiers secrets",
        text: "Importez depuis Bitwarden, Chrome, Firefox, KeePass…",
        action: "Importer",
        done: live.length > 0,
        go: () => this.hooks.openSettings("reglages-import"),
      },
      {
        id: "serveur",
        icon: "membres",
        title: "Votre organisation",
        text: "Rejoignez un serveur Hirzla pour partager des casiers.",
        action: "Rejoindre",
        done: server.joined,
        go: () => this.hooks.openServer(),
      },
    );
    return steps;
  }

  /** @param {Step[] | null} steps */
  renderSteps(steps) {
    const box = byId("accueil-demarrer");
    const done = steps ? steps.filter((s) => s.done).length : 0;
    box.hidden = !steps || this.prefs.start_hidden || done === steps.length;
    if (box.hidden || !steps) return;
    byId("accueil-progression").textContent = `${done} sur ${steps.length}`;
    // What is left first, what is done after.
    const ordered = [...steps.filter((s) => !s.done), ...steps.filter((s) => s.done)];
    byId("accueil-etapes").replaceChildren(
      ...ordered.map((s) => {
        const link = /** @type {HTMLButtonElement} */ (
          h("button", { class: "lien carte-demarrer-action", type: "button", disabled: s.done }, [s.done ? "Fait" : s.action, !s.done && icon("fleche")])
        );
        link.addEventListener("click", s.go);
        return h("li", { class: `carte-demarrer${s.done ? " fait" : ""}`, "data-etape": s.id }, [
          h("span", { class: "vignette", "aria-hidden": "true" }, [icon(s.done ? "coche" : s.icon)]),
          h("strong", { class: "carte-demarrer-titre", text: s.title }),
          h("span", { class: "texte-secondaire", text: s.text }),
          link,
        ]);
      }),
    );
  }
}
