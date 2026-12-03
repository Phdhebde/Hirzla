// @ts-check
// Hirzla Android — the screens (ADR 0080 § 8). The only door out of the web view is the
// application's Rust commands (src-tauri/src/commands.rs): no fetch, no network, no file.
// Text is set with textContent only.

/** @type {(cmd: string, args?: object) => Promise<any>} */
// @ts-ignore -- injected by Tauri (withGlobalTauri)
const invoke = window.__TAURI__.core.invoke;

/** @param {string} id */
const $ = (id) => /** @type {HTMLElement} */ (document.getElementById(id));
/** @param {string} id */
const input = (id) => /** @type {HTMLInputElement} */ (document.getElementById(id));

const ECRANS = ["attente", "creation", "rejoindre", "ouverture", "coffres", "nouveau", "liste", "remplir", "detail", "ajout", "reglages", "suppression"];

/** @param {string} nom */
function montrer(nom) {
  for (const e of ECRANS) $(`ecran-${e}`).hidden = e !== nom;
  window.scrollTo(0, 0);
}

/** @param {unknown} e */
function message(e) {
  if (e && typeof e === "object" && "message" in e) return String(e.message);
  return "Erreur inattendue.";
}

/** @param {HTMLFormElement | HTMLElement} form @param {unknown} e */
function erreur(form, e) {
  const p = /** @type {HTMLElement} */ (form.querySelector(".erreur"));
  if (e === null) {
    p.hidden = true;
    p.textContent = "";
  } else {
    p.textContent = message(e);
    p.hidden = false;
  }
}

/** @type {number | undefined} */
let annonceMinuteur;
/** A short confirmation at the bottom of the screen; it slides in and leaves on its own.
 * @param {string} texte */
function annoncer(texte, duree = 3200) {
  const a = $("annonce");
  a.textContent = texte;
  a.classList.add("visible");
  clearTimeout(annonceMinuteur);
  annonceMinuteur = setTimeout(() => a.classList.remove("visible"), duree);
}

/** A refusal: longer on screen than a confirmation, it has more to say. @param {unknown} e */
const signaler = (e) => annoncer(message(e), 6000);

/** @param {unknown} e */
const injoignable = (e) => !!e && typeof e === "object" && "code" in e && e.code === "server_unreachable";

const SVG = "http://www.w3.org/2000/svg";
/** An icon of the sprite of index.html. @param {string} nom @param {string} [classe] */
function icone(nom, classe) {
  const svg = document.createElementNS(SVG, "svg");
  svg.setAttribute("class", classe ? `icone ${classe}` : "icone");
  svg.setAttribute("aria-hidden", "true");
  const use = document.createElementNS(SVG, "use");
  use.setAttribute("href", `#i-${nom}`);
  svg.append(use);
  return svg;
}

/** Points the icon of a button to another symbol of the sprite. @param {HTMLElement} b @param {string} nom */
function changerIcone(b, nom) {
  b.querySelector("use")?.setAttribute("href", `#i-${nom}`);
}

/** The first letter of a title, for its disc: a whole character, even outside the BMP.
 * @param {string} titre */
const initiale = (titre) => (Array.from(titre.trim())[0] ?? "").toLocaleUpperCase("fr");

/** A row of a list: a disc, a title and a line under it, a chevron.
 * @param {Node} disque @param {string} titre @param {string} sousTitre @param {() => void} choisir */
function ligne(disque, titre, sousTitre, choisir) {
  const li = document.createElement("li");
  const b = document.createElement("button");
  b.type = "button";
  const texte = document.createElement("span");
  texte.className = "texte";
  const t = document.createElement("span");
  t.className = "titre";
  t.textContent = titre;
  const s = document.createElement("span");
  s.className = "sous-titre";
  s.textContent = sousTitre;
  s.hidden = !sousTitre;
  texte.append(t, s);
  b.append(disque, texte, icone("chevron", "chevron"));
  b.addEventListener("click", choisir);
  li.append(b);
  return li;
}

/** @param {string} titre */
function vignette(titre) {
  const v = document.createElement("span");
  v.className = "vignette";
  v.setAttribute("aria-hidden", "true");
  v.textContent = initiale(titre);
  return v;
}

/** Runs `f` with the form's submit button disabled. @param {HTMLFormElement} form @param {() => Promise<void>} f */
async function occupe(form, f) {
  const boutons = form.querySelectorAll("button");
  boutons.forEach((b) => (b.disabled = true));
  try {
    erreur(form, null);
    await f();
  } catch (e) {
    erreur(form, e);
  } finally {
    boutons.forEach((b) => (b.disabled = false));
  }
}

/** @type {{ state: string, fingerprint: boolean, can_enrol: boolean, clipboard_clear_s: number, joined: boolean, alias: string | null, vaults: number } | null} */
let etat = null;

/** Shows which vault the screens talk to, once the phone holds several (ADR 0085). */
function montrerCoffre() {
  const plusieurs = !!etat && etat.vaults > 1 && !!etat.alias;
  const nom = plusieurs && etat ? (etat.alias ?? "") : "";
  $("ouverture-coffre").textContent = nom;
  $("ouverture-coffre").hidden = !plusieurs;
  $("liste-coffre").textContent = nom;
  $("liste-coffre").hidden = !plusieurs;
  $("remplir-coffre").textContent = nom;
  $("remplir-coffre").hidden = !plusieurs;
  // Without a registered vault there is nothing to choose: the first vault comes first.
  $("ouverture-coffres").hidden = !etat || etat.vaults < 1;
}

/** Groups a code or fingerprint by 5 characters. @param {string} s */
const grouper = (s) => (s.match(/.{1,5}/g) ?? []).join(" ");

/** Whether the shared lockers were synchronised since the vault opened. */
let synchronise = false;

async function demarrer() {
  montrer("attente");
  $("attente-texte").textContent = "Connexion au noyau…";
  $("attente-reessayer").hidden = true;
  try {
    etat = await invoke("app_status");
  } catch (e) {
    $("attente-texte").textContent = message(e);
    $("attente-reessayer").hidden = false;
    return;
  }
  if (!etat) return;
  montrerCoffre();
  if (etat.state === "absent") {
    montrer("creation");
  } else if (etat.state === "locked") {
    $("ouverture-empreinte").hidden = !etat.fingerprint;
    input("ouverture-mdp").value = "";
    erreur($("form-ouverture"), null);
    montrer("ouverture");
  } else {
    $("liste-synchroniser").hidden = !etat.joined;
    // Opened by the autofill service: the form to fill comes first.
    if (await afficherRemplir()) return;
    await afficherListe();
    if (etat.joined && !synchronise) {
      synchronise = true;
      void synchroniser(false);
    }
  }
}

/** Synchronises the shared lockers, then reloads the list. @param {boolean} dire */
async function synchroniser(dire) {
  const b = /** @type {HTMLButtonElement} */ ($("liste-synchroniser"));
  // Already running (the one at opening, or a second tap): one at a time.
  if (b.classList.contains("en-cours")) return;
  b.disabled = true;
  // The server may take a while (up to the core's timeout when it is unreachable): the
  // icon turns until the answer, so the tap is never left without a sign.
  b.classList.add("en-cours");
  b.setAttribute("aria-busy", "true");
  try {
    const n = await invoke("server_sync");
    $("liste-hors-ligne").hidden = true;
    if (dire) annoncer(`${n} casier(s) partagé(s) synchronisé(s).`);
    if (!$("ecran-liste").hidden) await chargerListe();
  } catch (e) {
    // Unreachable: the bar says so until a synchronisation succeeds, a tap tries again.
    $("liste-hors-ligne").hidden = !injoignable(e);
    if (e && typeof e === "object" && "code" in e && e.code === "device_revoked") {
      // Revoked from another device (ADR 0089): its shared lockers are erased; the list is
      // shown again without them, and the synchronisation is gone with the server.
      annoncer(message(e), 10000);
      $("liste-hors-ligne").hidden = true;
      synchronise = false;
      void demarrer();
      return;
    }
    signaler(e);
  } finally {
    b.disabled = false;
    b.classList.remove("en-cours");
    b.removeAttribute("aria-busy");
  }
}

$("liste-synchroniser").addEventListener("click", () => void synchroniser(true));
$("liste-hors-ligne").addEventListener("click", () => void synchroniser(true));

// ---- Autofill (ADR 0080 § 6) -------------------------------------------------------------

/** A secret proposed for a form: `vault` and `alias` name the vault that holds it.
 * @typedef {Entree & { vault?: string, alias?: string }} Proposition */
/** @typedef {{ app: string, package: string, domain: string | null, matches: Proposition[] }} Demande */

/** @type {Demande | null} */
let demande = null;
/** The secret awaiting confirmation. @type {Proposition | null} */
let aRemplir = null;
/** @type {number | undefined} */
let remplirMinuteur;

/** A row of a list of secrets; a proposal of another vault says which one.
 * @param {Proposition} e @param {(e: Proposition) => void} choisir */
function ligneSecret(e, choisir) {
  const casier = casiers.find((c) => c.id === e.locker);
  const coffre = e.alias && etat && etat.vaults > 1 ? `Coffre ${e.alias}` : null;
  const sous = [e.username, e.hosts[0], casier && !casier.personal ? casier.name : null, coffre].filter(Boolean).join(" · ");
  return ligne(vignette(e.title), e.title, sous, () => choisir(e));
}

/** Shows the form to fill, if Hirzla was opened for one. @returns {Promise<boolean>} */
async function afficherRemplir() {
  try {
    demande = await invoke("autofill_request");
  } catch (e) {
    annoncer(message(e));
    demande = null;
  }
  if (!demande) return false;
  aRemplir = null;
  $("remplir-app").textContent = demande.app;
  $("remplir-cible").textContent = demande.domain
    ? `Site : ${demande.domain}`
    : `Application : ${demande.package}`;
  const ul = $("remplir-correspondances");
  ul.replaceChildren();
  // A secret registered for exactly this site is filled at once, as the extension does.
  for (const e of demande.matches) ul.append(ligneSecret(e, (s) => void remplir(s, false)));
  $("remplir-aucun").hidden = !demande.domain || demande.matches.length > 0;
  input("remplir-recherche").value = "";
  $("remplir-resultats").replaceChildren();
  $("remplir-choix").hidden = false;
  $("remplir-confirmation").hidden = true;
  montrer("remplir");
  // Nothing registered for the target: the whole list, to choose from.
  if (demande.matches.length === 0) await chercherRemplir();
  return true;
}

async function chercherRemplir() {
  if (!demande) return;
  const connus = new Set(demande.matches.map((e) => `${e.locker}/${e.id}`));
  try {
    const liste = await invoke("list_secrets", { query: input("remplir-recherche").value || null });
    casiers = liste.lockers;
    const ul = $("remplir-resultats");
    ul.replaceChildren();
    for (const e of /** @type {Entree[]} */ (liste.entries)) {
      if (!connus.has(`${e.locker}/${e.id}`)) ul.append(ligneSecret(e, confirmerRemplir));
    }
  } catch (e) {
    annoncer(message(e));
  }
}

/** The warning before filling a secret that is not registered for the target (ADR 0072 § 3).
 * @param {Proposition} e */
function confirmerRemplir(e) {
  if (!demande) return;
  aRemplir = e;
  $("remplir-avertissement").textContent =
    `Hirzla va remplir l'identifiant et le mot de passe de « ${e.title} » dans « ${demande.app} ».`;
  $("remplir-avertissement-cible").textContent = demande.domain ?? demande.package;
  // A site can be stored in the secret, by its exact host (ADR 0092 § 2); an application
  // not yet (§ 3).
  $("remplir-memoriser").hidden = !demande.domain;
  $("remplir-memoriser-texte").textContent = demande.domain ? `Enregistrer ${demande.domain} pour ce secret` : "";
  input("remplir-memoriser-case").checked = true;
  erreur($("remplir-confirmation"), null);
  $("remplir-choix").hidden = true;
  $("remplir-confirmation").hidden = false;
  window.scrollTo(0, 0);
}

/** @param {Proposition} e @param {boolean} confirme */
async function remplir(e, confirme) {
  const memoriser = confirme && !!demande?.domain && input("remplir-memoriser-case").checked;
  /** @type {boolean} */
  let enregistre;
  try {
    enregistre = await invoke("autofill_fill", {
      target: { locker: e.locker, id: e.id },
      vault: e.vault ?? null,
      confirmed: confirme,
      remember: memoriser,
    });
  } catch (err) {
    if (confirme) erreur($("remplir-confirmation"), err);
    else annoncer(message(err));
    return;
  }
  // The form is filled either way: only the storing failed (read-only shared locker, 32 URLs).
  if (memoriser && !enregistre) annoncer("La cible n'a pas été enregistrée pour ce secret.");
  // Hirzla left the front; the next time it shows, it is the list again.
  demande = null;
  aRemplir = null;
  await afficherListe();
}

$("remplir-recherche").addEventListener("input", () => {
  clearTimeout(remplirMinuteur);
  remplirMinuteur = setTimeout(chercherRemplir, 200);
});

$("remplir-confirmer").addEventListener("click", () => {
  if (aRemplir) void remplir(aRemplir, true);
});

$("remplir-retour").addEventListener("click", () => {
  aRemplir = null;
  $("remplir-confirmation").hidden = true;
  $("remplir-choix").hidden = false;
});

$("remplir-annuler").addEventListener("click", async () => {
  demande = null;
  aRemplir = null;
  try {
    await invoke("autofill_cancel");
  } catch (e) {
    annoncer(message(e));
  }
  await afficherListe();
});

// ---- Joining the member's account (ADR 0081) -------------------------------------------

/** @type {number | undefined} */
let releve;
let rejoindreActif = false;
/** Member fingerprint received with the package, then the one the user confirmed.
 * @type {string | null} */
let empreinteRecue = null;
/** @type {string | null} */
let empreinteConfirmee = null;
/** Name of the vault to come when the phone already holds one; `null` for the first vault.
 * @type {string | null} */
let nouveauNom = null;

/** @param {"form-lien" | "rejoindre-code" | "rejoindre-empreinte" | "form-rejoindre-mdp"} partie */
function etape(partie) {
  for (const id of ["form-lien", "rejoindre-code", "rejoindre-empreinte", "form-rejoindre-mdp"]) $(id).hidden = id !== partie;
}

function arreterReleve() {
  rejoindreActif = false;
  clearTimeout(releve);
}

async function abandonner() {
  arreterReleve();
  try {
    await invoke("enrol_cancel");
  } catch {
    // Nothing to cancel.
  }
  await demarrer();
}

$("creation-rejoindre").addEventListener("click", () => {
  nouveauNom = null;
  /** @type {HTMLTextAreaElement} */ ($("lien-saisie")).value = "";
  erreur($("form-lien"), null);
  etape("form-lien");
  montrer("rejoindre");
});

$("lien-retour").addEventListener("click", () => montrer(nouveauNom === null ? "creation" : "nouveau"));

$("form-lien").addEventListener("submit", (ev) => {
  ev.preventDefault();
  const form = /** @type {HTMLFormElement} */ (ev.currentTarget);
  occupe(form, async () => {
    const code = await invoke("enrol_start", {
      link: /** @type {HTMLTextAreaElement} */ ($("lien-saisie")).value,
      alias: nouveauNom,
    });
    $("rejoindre-code-valeur").textContent = grouper(code);
    $("rejoindre-attente").textContent = "En attente du poste…";
    erreur($("rejoindre-code"), null);
    etape("rejoindre-code");
    rejoindreActif = true;
    relever();
  });
});

async function relever() {
  if (!rejoindreActif) return;
  try {
    const fp = await invoke("enrol_wait");
    if (!rejoindreActif) return;
    if (fp) {
      arreterReleve();
      empreinteConfirmee = null;
      empreinteRecue = fp;
      $("rejoindre-empreinte-valeur").textContent = grouper(fp);
      etape("rejoindre-empreinte");
      return;
    }
  } catch (e) {
    // A network loss (screen off, application in the background) is not the end: the
    // package waits 10 minutes in the mailbox. Anything else stops.
    if (e && typeof e === "object" && "code" in e && e.code === "server_unreachable") {
      $("rejoindre-attente").textContent = "Réseau indisponible, nouvel essai…";
      releve = setTimeout(relever, 3000);
      return;
    }
    arreterReleve();
    erreur($("rejoindre-code"), e);
    $("rejoindre-attente").textContent = "";
    return;
  }
  $("rejoindre-attente").textContent = "En attente du poste…";
  releve = setTimeout(relever, 2000);
}

$("rejoindre-annuler").addEventListener("click", () => void abandonner());
$("rejoindre-different").addEventListener("click", () => void abandonner());
$("rejoindre-identique").addEventListener("click", () => {
  // The fingerprint shown and confirmed goes back to the core, which refuses any other.
  empreinteConfirmee = empreinteRecue;
  input("rejoindre-mdp").value = "";
  input("rejoindre-confirmation").value = "";
  erreur($("form-rejoindre-mdp"), null);
  etape("form-rejoindre-mdp");
});

$("form-rejoindre-mdp").addEventListener("submit", (ev) => {
  ev.preventDefault();
  const form = /** @type {HTMLFormElement} */ (ev.currentTarget);
  occupe(form, async () => {
    await invoke("enrol_finish", {
      password: input("rejoindre-mdp").value,
      confirmation: input("rejoindre-confirmation").value,
      fingerprint: empreinteConfirmee ?? "",
    });
    input("rejoindre-mdp").value = "";
    input("rejoindre-confirmation").value = "";
    synchronise = false;
    annoncer(
      nouveauNom === null
        ? "Coffre créé. Votre poste ajoute ce téléphone à vos casiers partagés."
        : "Coffre créé et inscrit. Ouvrez-le avec son mot de passe.",
    );
    nouveauNom = null;
    await demarrer();
  });
});

// ---- Creation and unlocking ----------------------------------------------------------

$("form-creation").addEventListener("submit", (ev) => {
  ev.preventDefault();
  const form = /** @type {HTMLFormElement} */ (ev.currentTarget);
  occupe(form, async () => {
    await invoke("create_vault", {
      password: input("creation-mdp").value,
      confirmation: input("creation-confirmation").value,
      alias: null,
    });
    input("creation-mdp").value = "";
    input("creation-confirmation").value = "";
    await demarrer();
  });
});

$("form-ouverture").addEventListener("submit", (ev) => {
  ev.preventDefault();
  const form = /** @type {HTMLFormElement} */ (ev.currentTarget);
  occupe(form, async () => {
    await invoke("unlock", { password: input("ouverture-mdp").value });
    input("ouverture-mdp").value = "";
    await demarrer();
  });
});

$("ouverture-empreinte").addEventListener("click", () => {
  const form = /** @type {HTMLFormElement} */ ($("form-ouverture"));
  occupe(form, async () => {
    await invoke("unlock_fingerprint");
    await demarrer();
  });
});

$("attente-reessayer").addEventListener("click", demarrer);

// ---- Vaults of this phone (ADR 0085, docs/api-locale.md § 25.13) ------------------------

/** @typedef {{ id: string, alias: string, default: boolean, active: boolean, state: string }} Coffre */

async function afficherCoffres() {
  /** @type {Coffre[]} */
  let coffres;
  try {
    coffres = await invoke("list_vaults");
  } catch (e) {
    annoncer(message(e));
    return;
  }
  const ul = $("coffres-liste");
  ul.replaceChildren();
  for (const c of coffres) {
    // The disc carries the state by its shape: a round open vault, a square locked one.
    const ouvert = c.state === "unlocked";
    const disque = document.createElement("span");
    disque.className = "vignette";
    disque.setAttribute("aria-hidden", "true");
    const forme = document.createElement("span");
    forme.className = ouvert ? "forme forme-rond" : "forme forme-carre";
    disque.append(forme);
    const sous = [ouvert ? "Ouvert" : "Verrouillé", c.active ? "affiché" : null, c.default ? "par défaut" : null]
      .filter(Boolean).join(" · ");
    ul.append(ligne(disque, c.alias, sous, () => void choisirCoffre(c)));
  }
  // Nothing to choose or to lock without a registered vault; the first vault comes first.
  /** @type {HTMLButtonElement} */ ($("coffres-ajouter")).hidden = coffres.length === 0;
  /** @type {HTMLButtonElement} */ ($("coffres-verrouiller")).hidden = coffres.length === 0;
  montrer("coffres");
}

/** Makes `c` the vault the screens talk to. @param {Coffre} c */
async function choisirCoffre(c) {
  try {
    await invoke("select_vault", { vault: c.id });
  } catch (e) {
    annoncer(message(e));
    return;
  }
  // Nothing of the previous vault stays on screen.
  input("liste-recherche").value = "";
  $("liste").replaceChildren();
  casiers = [];
  courant = null;
  synchronise = false;
  $("liste-hors-ligne").hidden = true;
  await demarrer();
}

$("ouverture-coffres").addEventListener("click", () => void afficherCoffres());
$("liste-coffre").addEventListener("click", () => void afficherCoffres());
// The autofill request stays open while another vault is chosen and opened: `demarrer` comes
// back to it once that vault is open.
$("remplir-coffre").addEventListener("click", () => void afficherCoffres());
$("reglages-coffres").addEventListener("click", () => void afficherCoffres());
$("coffres-retour").addEventListener("click", () => void demarrer());

$("coffres-verrouiller").addEventListener("click", async () => {
  try {
    await invoke("lock_all");
    synchronise = false;
    annoncer("Tous les coffres sont verrouillés.");
  } catch (e) {
    annoncer(message(e));
  }
  await afficherCoffres();
});

$("coffres-ajouter").addEventListener("click", () => {
  for (const id of ["nouveau-nom", "nouveau-mdp", "nouveau-confirmation"]) input(id).value = "";
  erreur($("form-nouveau"), null);
  montrer("nouveau");
});

$("nouveau-retour").addEventListener("click", () => {
  input("nouveau-mdp").value = "";
  input("nouveau-confirmation").value = "";
  void afficherCoffres();
});

$("form-nouveau").addEventListener("submit", (ev) => {
  ev.preventDefault();
  const form = /** @type {HTMLFormElement} */ (ev.currentTarget);
  occupe(form, async () => {
    await invoke("create_vault", {
      password: input("nouveau-mdp").value,
      confirmation: input("nouveau-confirmation").value,
      alias: input("nouveau-nom").value.trim(),
    });
    input("nouveau-mdp").value = "";
    input("nouveau-confirmation").value = "";
    synchronise = false;
    annoncer("Coffre créé. Ouvrez-le avec son mot de passe.");
    await demarrer();
  });
});

$("nouveau-rejoindre").addEventListener("click", () => {
  const nom = input("nouveau-nom").value.trim();
  if (!nom) {
    erreur($("form-nouveau"), { message: "Donnez un nom à ce coffre." });
    return;
  }
  input("nouveau-mdp").value = "";
  input("nouveau-confirmation").value = "";
  nouveauNom = nom;
  /** @type {HTMLTextAreaElement} */ ($("lien-saisie")).value = "";
  erreur($("form-lien"), null);
  etape("form-lien");
  montrer("rejoindre");
});

// ---- List ----------------------------------------------------------------------------

/** @typedef {{ locker: string, id: string, title: string, username: string | null, hosts: string[] }} Entree */
/** @typedef {{ id: string, name: string, personal: boolean }} Casier */

/** @type {Casier[]} */
let casiers = [];

/** @type {number | undefined} */
let rechercheMinuteur;

async function afficherListe() {
  montrer("liste");
  await chargerListe();
}

async function chargerListe() {
  /** @type {Entree[]} */
  let entrees;
  try {
    const liste = await invoke("list_secrets", { query: input("liste-recherche").value || null });
    entrees = liste.entries;
    casiers = liste.lockers;
  } catch (e) {
    annoncer(message(e));
    await demarrer();
    return;
  }
  const ul = $("liste");
  ul.replaceChildren();
  for (const e of entrees) ul.append(ligneSecret(e, afficherDetail));
  $("liste-vide").hidden = entrees.length > 0;
}

$("liste-recherche").addEventListener("input", () => {
  clearTimeout(rechercheMinuteur);
  rechercheMinuteur = setTimeout(chargerListe, 200);
});

$("liste-verrouiller").addEventListener("click", async () => {
  try {
    await invoke("lock");
  } catch (e) {
    annoncer(message(e));
  }
  input("liste-recherche").value = "";
  synchronise = false;
  $("liste-hors-ligne").hidden = true;
  await demarrer();
});

$("liste-ajouter").addEventListener("click", () => {
  for (const id of ["ajout-titre", "ajout-identifiant", "ajout-mdp", "ajout-url"]) input(id).value = "";
  const select = /** @type {HTMLSelectElement} */ ($("ajout-casier"));
  select.replaceChildren();
  for (const c of casiers) {
    const o = document.createElement("option");
    o.value = c.id;
    o.textContent = c.name;
    select.append(o);
  }
  montrerCasier();
  /** @type {HTMLButtonElement} */ ($("ajout-casier-bouton")).disabled = casiers.length < 2;
  erreur($("form-ajout"), null);
  montrer("ajout");
});

/** @param {Casier} c */
const portee = (c) => (c.personal ? "Ce téléphone seulement" : "Partagé");

/** Shows the chosen locker in its field. */
function montrerCasier() {
  const select = /** @type {HTMLSelectElement} */ ($("ajout-casier"));
  const c = casiers.find((k) => k.id === select.value);
  $("ajout-casier-valeur").textContent = c ? c.name : "—";
  $("ajout-casier-portee").textContent = c ? portee(c) : "";
}

$("ajout-casier-bouton").addEventListener("click", () => {
  const select = /** @type {HTMLSelectElement} */ ($("ajout-casier"));
  ouvrirFeuille(
    "Casier",
    "Où ranger ce secret. Un casier partagé est aussi lu par les autres membres qui y ont accès.",
    casiers.map((c) => ({ valeur: c.id, titre: c.name, sousTitre: portee(c), icone: "casier" })),
    select.value,
    (v) => {
      select.value = v;
      montrerCasier();
    },
  );
});

$("liste-reglages").addEventListener("click", async () => {
  try {
    etat = await invoke("app_status");
  } catch (e) {
    annoncer(message(e));
    return;
  }
  if (!etat) return;
  input("empreinte-mdp").value = "";
  erreur($("form-empreinte"), null);
  $("empreinte-etat").textContent = etat.fingerprint
    ? "L'empreinte ouvre ce coffre."
    : etat.can_enrol
      ? "L'empreinte n'est pas encore ajoutée."
      : "Ce téléphone ne permet pas l'empreinte : il faut la puce StrongBox et une empreinte enregistrée dans les réglages d'Android.";
  $("empreinte-ajout").hidden = etat.fingerprint || !etat.can_enrol;
  await afficherSaisie();
  await afficherAppareil();
  montrer("reglages");
});

// ---- One secret ----------------------------------------------------------------------

/** @type {Entree | null} */
let courant = null;

/** @param {Entree} e */
function afficherDetail(e) {
  courant = e;
  $("detail-titre").textContent = e.title;
  $("detail-hotes").textContent = e.hosts.join(", ");
  $("detail-identifiant").textContent = e.username ?? "—";
  $("detail-vignette").textContent = initiale(e.title);
  masquer();
  montrer("detail");
}

function masquer() {
  const b = $("detail-afficher");
  $("detail-mdp").textContent = "••••••••••••";
  b.setAttribute("aria-pressed", "false");
  b.setAttribute("aria-label", "Afficher le mot de passe");
  changerIcone(b, "oeil");
}

$("detail-retour").addEventListener("click", () => {
  masquer();
  courant = null;
  afficherListe();
});

$("detail-afficher").addEventListener("click", async () => {
  if (!courant) return;
  const b = $("detail-afficher");
  if (b.getAttribute("aria-pressed") === "true") {
    masquer();
    return;
  }
  try {
    const v = await invoke("reveal_field", {
      target: { locker: courant.locker, id: courant.id },
      field: "password",
    });
    $("detail-mdp").textContent = v;
    b.setAttribute("aria-pressed", "true");
    b.setAttribute("aria-label", "Masquer le mot de passe");
    changerIcone(b, "oeil-barre");
  } catch (e) {
    annoncer(message(e));
  }
});

/** @type {Map<HTMLElement, number>} */
const copieMinuteurs = new Map();

/** @param {"username" | "password"} field @param {HTMLElement} b */
async function copier(field, b) {
  if (!courant) return;
  try {
    const delai = await invoke("copy_field", {
      target: { locker: courant.locker, id: courant.id },
      field,
    });
    // The button itself says it worked: a check for a moment, then the copy icon again.
    b.classList.add("copie");
    changerIcone(b, "coche");
    clearTimeout(copieMinuteurs.get(b));
    copieMinuteurs.set(b, setTimeout(() => {
      b.classList.remove("copie");
      changerIcone(b, "copier");
    }, 1600));
    annoncer(`Copié. Effacé du presse-papiers dans ${delai} s.`);
  } catch (e) {
    annoncer(message(e));
  }
}

$("detail-copier-identifiant").addEventListener("click", () => copier("username", $("detail-copier-identifiant")));
$("detail-copier-mdp").addEventListener("click", () => copier("password", $("detail-copier-mdp")));

// ---- New login -----------------------------------------------------------------------

$("ajout-retour").addEventListener("click", afficherListe);

$("form-ajout").addEventListener("submit", (ev) => {
  ev.preventDefault();
  const form = /** @type {HTMLFormElement} */ (ev.currentTarget);
  occupe(form, async () => {
    await invoke("create_login", {
      login: {
        title: input("ajout-titre").value,
        username: input("ajout-identifiant").value || null,
        password: input("ajout-mdp").value || null,
        url: input("ajout-url").value || null,
        locker: /** @type {HTMLSelectElement} */ ($("ajout-casier")).value || null,
      },
    });
    input("ajout-mdp").value = "";
    annoncer("Secret enregistré.");
    await afficherListe();
  });
});

// ---- Sheet: one choice among a few --------------------------------------------------------

/** @typedef {{ valeur: string, titre: string, sousTitre: string, icone: string }} Option */

let feuilleOuverte = false;
/** Whether the sheet put an entry in the history, for the back gesture to close it. */
let feuilleHistorique = false;
/** The element that had the focus, given back on close. @type {HTMLElement | null} */
let feuilleRetour = null;

/** @param {string} titre @param {string} aide @param {Option[]} options @param {string} actuelle
 * @param {(valeur: string) => void} choisir */
function ouvrirFeuille(titre, aide, options, actuelle, choisir) {
  const f = $("feuille");
  $("feuille-titre").textContent = titre;
  $("feuille-aide").textContent = aide;
  const ul = $("feuille-liste");
  ul.replaceChildren();
  for (const o of options) {
    const d = document.createElement("span");
    d.className = "vignette";
    d.setAttribute("aria-hidden", "true");
    d.append(icone(o.icone));
    const li = ligne(d, o.titre, o.sousTitre, () => {
      choisir(o.valeur);
      fermerFeuille(false);
    });
    const b = /** @type {HTMLButtonElement} */ (li.firstChild);
    const choisi = o.valeur === actuelle;
    b.setAttribute("role", "option");
    b.setAttribute("aria-selected", String(choisi));
    // The chosen one carries a check where the others have nothing.
    b.lastChild?.remove();
    if (choisi) b.append(icone("coche", "coche"));
    ul.append(li);
  }
  feuilleRetour = /** @type {HTMLElement | null} */ (document.activeElement);
  const panneau = /** @type {HTMLElement} */ (f.querySelector(".feuille-panneau"));
  panneau.style.transform = "";
  f.hidden = false;
  // The closed position must be laid out before the class moves the panel up.
  void panneau.offsetHeight;
  panneau.classList.toggle("defile", panneau.scrollHeight > panneau.clientHeight);
  f.classList.add("ouverte");
  feuilleOuverte = true;
  if (!feuilleHistorique) {
    history.pushState({ feuille: true }, "");
    feuilleHistorique = true;
  }
  /** @type {HTMLElement | null} */ (ul.querySelector('[aria-selected="true"]') ?? ul.querySelector("button"))?.focus({ preventScroll: true });
}

/** @param {boolean} parHistorique closed by the back gesture: the history entry is gone. */
function fermerFeuille(parHistorique) {
  if (!feuilleOuverte) return;
  feuilleOuverte = false;
  const f = $("feuille");
  const panneau = /** @type {HTMLElement} */ (f.querySelector(".feuille-panneau"));
  f.classList.remove("ouverte", "glisse");
  panneau.style.transform = "";
  const fin = () => {
    if (!feuilleOuverte) f.hidden = true;
  };
  panneau.addEventListener("transitionend", fin, { once: true });
  // No transition to wait for (reduced motion, hidden page): hide anyway.
  setTimeout(fin, 320);
  if (feuilleHistorique) {
    feuilleHistorique = false;
    if (!parHistorique) history.back();
  }
  feuilleRetour?.focus({ preventScroll: true });
}

window.addEventListener("popstate", () => {
  if (feuilleOuverte) {
    feuilleHistorique = false;
    fermerFeuille(true);
  }
});
$("feuille").querySelector(".feuille-fond")?.addEventListener("click", () => fermerFeuille(false));
document.addEventListener("keydown", (ev) => {
  if (ev.key === "Escape" && feuilleOuverte) fermerFeuille(false);
});

// Dragging the sheet down: it follows the finger 1:1, closes past a third of its height or on
// a quick flick, and comes back otherwise. Upwards it resists (friction, not a wall).
{
  const f = $("feuille");
  const panneau = /** @type {HTMLElement} */ (f.querySelector(".feuille-panneau"));
  /** @type {{ id: number, y0: number, t0: number, dy: number } | null} */
  let geste = null;
  panneau.addEventListener("pointerdown", (ev) => {
    // One finger only, and only when the content is at its top (else it is a scroll).
    if (geste || !feuilleOuverte || panneau.scrollTop > 0) return;
    geste = { id: ev.pointerId, y0: ev.clientY, t0: performance.now(), dy: 0 };
  });
  panneau.addEventListener("pointermove", (ev) => {
    if (!geste || ev.pointerId !== geste.id) return;
    const dy = ev.clientY - geste.y0;
    if (!f.classList.contains("glisse")) {
      // A few pixels before deciding it is a drag: a tap on a row stays a tap.
      if (Math.abs(dy) < 6) return;
      f.classList.add("glisse");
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
    if (!f.classList.contains("glisse")) return;
    const vitesse = dy / Math.max(1, performance.now() - t0);
    f.classList.remove("glisse");
    if (dy > panneau.offsetHeight / 3 || (dy > 10 && vitesse > 0.11)) {
      panneau.style.transform = "";
      fermerFeuille(false);
    } else {
      panneau.style.transform = "";
    }
  };
  panneau.addEventListener("pointerup", lacher);
  panneau.addEventListener("pointercancel", lacher);
}

// ---- Settings: fingerprint, autofill -------------------------------------------------

async function afficherSaisie() {
  const bouton = /** @type {HTMLButtonElement} */ ($("saisie-activer"));
  try {
    const s = await invoke("autofill_state");
    $("saisie-etat").textContent = !s.supported
      ? "Ce téléphone ne permet pas la saisie automatique."
      : s.enabled
        ? "Hirzla est le service de saisie automatique de ce téléphone."
        : "Hirzla n'est pas encore le service de saisie automatique de ce téléphone.";
    bouton.hidden = !s.supported || s.enabled;
  } catch (e) {
    $("saisie-etat").textContent = message(e);
    bouton.hidden = true;
  }
}

/** The code of this phone, for a computer to find it in its device list (lost, stolen). */
async function afficherAppareil() {
  /** @type {string | null} */
  let code = null;
  try {
    code = await invoke("device_code");
  } catch {
    // Not joined, or the core is busy: the group stays hidden.
  }
  $("reglages-appareil-code").textContent = code ? grouper(code) : "";
  $("reglages-appareil").hidden = !code;
}

$("saisie-activer").addEventListener("click", async () => {
  try {
    await invoke("autofill_settings");
  } catch (e) {
    annoncer(message(e));
  }
});

$("reglages-retour").addEventListener("click", afficherListe);

$("form-empreinte").addEventListener("submit", (ev) => {
  ev.preventDefault();
  const form = /** @type {HTMLFormElement} */ (ev.currentTarget);
  occupe(form, async () => {
    await invoke("enroll_fingerprint", { password: input("empreinte-mdp").value });
    input("empreinte-mdp").value = "";
    annoncer("Empreinte ajoutée.");
    await afficherListe();
  });
});

// ---- Erasing the vault shown (ADR 0091, docs/api-locale.md § 26.2) ------------------------

/** Seconds the first confirmation is held back. */
const ATTENTE_SUPPRESSION = 5;
/** @type {number | undefined} */
let decompte;

function quitterSuppression() {
  clearInterval(decompte);
  input("suppression-mdp").value = "";
}

$("reglages-supprimer").addEventListener("click", () => {
  if (!etat) return;
  const confirmer = /** @type {HTMLButtonElement} */ ($("suppression-confirmer"));
  $("suppression-titre").textContent = etat.alias ? `Supprimer « ${etat.alias} »` : "Supprimer ce coffre";
  $("suppression-serveur").hidden = !etat.joined;
  $("suppression-preuve").hidden = true;
  $("suppression-boutons").hidden = true;
  $("suppression-empreinte").hidden = !etat.fingerprint;
  input("suppression-mdp").value = "";
  erreur($("form-suppression"), null);
  // First confirmation: held back 5 seconds, the count on the button.
  let reste = ATTENTE_SUPPRESSION;
  confirmer.hidden = false;
  confirmer.disabled = true;
  confirmer.textContent = `Supprimer (${reste})`;
  clearInterval(decompte);
  decompte = setInterval(() => {
    reste -= 1;
    if (reste > 0) {
      confirmer.textContent = `Supprimer (${reste})`;
      return;
    }
    clearInterval(decompte);
    confirmer.textContent = "Supprimer";
    confirmer.disabled = false;
  }, 1000);
  montrer("suppression");
});

// Second confirmation: the master password or the fingerprint.
$("suppression-confirmer").addEventListener("click", () => {
  $("suppression-confirmer").hidden = true;
  $("suppression-preuve").hidden = false;
  $("suppression-boutons").hidden = false;
  input("suppression-mdp").focus();
});

/** @param {string | null} motDePasse */
function supprimer(motDePasse) {
  const form = /** @type {HTMLFormElement} */ ($("form-suppression"));
  occupe(form, async () => {
    try {
      await invoke("erase_vault", { password: motDePasse });
    } catch (e) {
      // The vault was locked by this confirmation; the screen stays to try again.
      throw { message: `${message(e)} Rien n'a été supprimé.` };
    }
    quitterSuppression();
    casiers = [];
    courant = null;
    synchronise = false;
    $("liste").replaceChildren();
    annoncer("Coffre supprimé de ce téléphone.");
    await demarrer();
  });
}

$("form-suppression").addEventListener("submit", (ev) => {
  ev.preventDefault();
  const mdp = input("suppression-mdp").value;
  if (!mdp) {
    erreur($("form-suppression"), { message: "Saisissez le mot de passe maître." });
    return;
  }
  supprimer(mdp);
});

$("suppression-empreinte").addEventListener("click", () => supprimer(null));

$("suppression-retour").addEventListener("click", () => {
  quitterSuppression();
  // The vault may have been locked by the second confirmation.
  void demarrer();
});

// Back to the front: the core may have locked the vault, or been stopped by the system.
document.addEventListener("visibilitychange", () => {
  // Not while joining: the user leaves the application to copy the link.
  if (!$("ecran-rejoindre").hidden) return;
  // Nor while naming one more vault, for the same reason.
  if (!$("ecran-nouveau").hidden) return;
  // Nor under the fingerprint prompt of an erasure: its refusal stays on screen.
  if (!$("ecran-suppression").hidden) return;
  if (document.visibilityState === "visible") demarrer();
  else masquer();
});

demarrer();
