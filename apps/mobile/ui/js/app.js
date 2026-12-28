// @ts-check
// Hirzla Android — the screens (ADR 0080 § 8). The only door out of the web view is the
// application's Rust commands (src-tauri/src/commands.rs): no fetch, no network, no file.
// Text is set with textContent only, from the catalogs of ../locales (ADR 0096).

import { Arbre, memeLieu } from "./arbre.js";
import { Feuille } from "./feuille.js";
import { locale, setLocale, systemLocale, t, tp, translateDom } from "./i18n.js";
import { OrganisationPanel } from "./organisation.js";
import { rapprocher } from "./rapprocher.js";
import { Trace } from "./trace.js";

setLocale(systemLocale());
translateDom();

/** @type {(cmd: string, args?: object) => Promise<any>} */
// @ts-ignore -- injected by Tauri (withGlobalTauri)
const invoke = window.__TAURI__.core.invoke;
// The refusals and the fingerprint prompts, written by the Rust side, take the same language.
invoke("set_language", { language: locale() }).catch(() => {});

/** @param {string} id */
const $ = (id) => /** @type {HTMLElement} */ (document.getElementById(id));
/** @param {string} id */
const input = (id) => /** @type {HTMLInputElement} */ (document.getElementById(id));

const ECRANS = ["attente", "creation", "rejoindre", "ouverture", "coffres", "nouveau", "liste", "remplir", "ajout", "dossier", "totp", "totp-qr", "totp-export", "reglages", "organisation", "suppression"];

/** The screens the back gesture leaves, with the button that does the same. @type {Record<string, string>} */
const RETOURS = {
  coffres: "coffres-retour", nouveau: "nouveau-retour", ajout: "ajout-retour", dossier: "dossier-retour", totp: "totp-retour", "totp-qr": "totp-qr-retour", "totp-export": "totp-export-retour",
  reglages: "reglages-retour", organisation: "organisation-retour", suppression: "suppression-retour",
};

/** What the back gesture undoes, the last step first. */
const trace = new Trace();

/** @param {string} nom */
function montrer(nom) {
  fiche.fermer();
  feuille.fermer();
  if (nom === "liste") {
    // Back on the list: the screens over it are done with, the folder and the search stay.
    const i = trace.pas.findIndex((p) => p.nom in RETOURS);
    if (i >= 0) trace.garder(i);
  } else if (nom in RETOURS) {
    const i = trace.pas.findIndex((p) => p.nom === nom);
    if (i >= 0) trace.garder(i + 1);
    else trace.ajouter({ nom, revenir: () => $(RETOURS[nom]).click() });
  } else if (nom === "ouverture" || nom === "creation") oublierListe();
  for (const e of ECRANS) $(`ecran-${e}`).hidden = e !== nom;
  // Whatever leads elsewhere (back, lock, a link received), its content does not stay behind.
  if (nom !== "organisation") organisation.wipe();
  window.scrollTo(0, 0);
}

/** @param {unknown} e */
function message(e) {
  if (e && typeof e === "object" && "message" in e) return String(e.message);
  return t("app.unexpected");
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

/** The first letters of a name, for its mark: « PostgreSQL principal » gives « PP ». @param {string} nom */
function initiales(nom) {
  const mots = nom.split(/[\s.\-–—_/]+/).filter((m) => /[\p{L}\p{N}]/u.test(m));
  const longs = mots.filter((m) => [...m].length > 2);
  const de = longs.length > 1 ? longs : mots;
  const lettres = de.length > 1 ? [[...de[0]][0], [...de[1]][0]] : [...(de[0] ?? "?")].slice(0, 2);
  return lettres.join("").toLocaleUpperCase(locale());
}

/** The mark of a row: letters or an icon in a square. @param {string} classe @param {string | Node} contenu */
function tuile(classe, contenu) {
  const m = document.createElement("span");
  m.className = `tuile ${classe}`;
  m.setAttribute("aria-hidden", "true");
  m.append(contenu);
  return m;
}

/** The name and the icon of each type of secret (docs/format.md § 8.1). @type {Record<number, [string, string]>} */
const TYPES = {
  1: ["password", "cle"], 2: ["ssh_key", "cle"], 3: ["totp", "totp"], 4: ["passkey", "cle"],
  5: ["note", "note"], 6: ["file", "fichier"], 7: ["ssh_connection", "terminal"], 8: ["rdp_connection", "ecran"],
  9: ["profile", "profil"],
};
const [MOT_DE_PASSE, TOTP, NOTE, SSH, RDP, PROFIL] = [1, 3, 5, 7, 8, 9];

/** @param {number} type */
function nomType(type) {
  // i18n-keys: kind.
  return t(`kind.${TYPES[type]?.[0] ?? "unknown"}`);
}

/** The mark of a secret: its letters for a password, the icon of its type for the others. @param {Entree} e */
function marqueSecret(e) {
  if (e.secret_type !== MOT_DE_PASSE) return tuile("tuile-type", icone(TYPES[e.secret_type]?.[1] ?? "cle"));
  // A stable tone per title, among the neutral ones of the charter.
  const ton = [...e.title].reduce((n, c) => n + (c.codePointAt(0) ?? 0), 0) % 4;
  return tuile(`ton-${ton}`, initiales(e.title));
}

/** The mark of a locker. @param {string} id */
function marqueCasier(id) {
  const rang = casiers.findIndex((c) => c.id === id);
  const nom = casiers[rang]?.name.trim() ?? "";
  return tuile(`avatar-${Math.max(0, rang) % 4}`, ([...nom][0] ?? "·").toLocaleUpperCase(locale()));
}

/** A row of a list: a mark, a title and a line under it, and what the row leads to.
 * @param {Node} marque @param {string} titre @param {string} sousTitre @param {() => void} choisir
 * @param {(Node | null)[]} [fin] */
function ligne(marque, titre, sousTitre, choisir, fin = [icone("chevron", "chevron")]) {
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
  b.append(marque, texte, ...fin.filter((n) => n !== null));
  b.addEventListener("click", choisir);
  li.append(b);
  return li;
}

/** Puts a mark in its place. @param {string} id @param {Node} marque */
const poser = (id, marque) => $(id).replaceChildren(marque);

/** How many forms wait for their answer. */
let enCours = 0;

/** Runs `f` with the form's submit button disabled. @param {HTMLFormElement} form @param {() => Promise<void>} f */
async function occupe(form, f) {
  const boutons = form.querySelectorAll("button");
  enCours += 1;
  boutons.forEach((b) => (b.disabled = true));
  try {
    erreur(form, null);
    await f();
  } catch (e) {
    erreur(form, e);
  } finally {
    enCours -= 1;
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
  $("liste-coffre-nom").textContent = nom;
  $("liste-coffre-marque").textContent = nom ? initiales(nom) : "";
  $("liste-coffre").hidden = !plusieurs;
  // The name takes the place of the state, which goes without saying on the list.
  $("liste-etat").hidden = plusieurs;
  // On a narrow phone the name of the vault takes the room of the words beside it.
  $("ecran-liste").classList.toggle("plusieurs-coffres", plusieurs);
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
  const avant = liensMontres;
  montrer("attente");
  $("attente-texte").textContent = t("waiting.connecting");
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
  // A QR code read by the camera is what the user is doing now; on a locked vault, the screen
  // that opens it says it waits.
  if (await recevoirTotp(true)) return;
  // Here or meanwhile (the focus event below), a link received comes first.
  if ((await recevoirLien()) || liensMontres !== avant) return;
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
    if ((await afficherRemplir()) || liensMontres !== avant) return;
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
    if (dire) annoncer(tp("sync.done", n));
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
/** `request`: the number of the request, given back with its answer. `linkable`: the
 * application can be registered in a secret (ADR 0092 § 3).
 * @typedef {{ request: number, app: string, package: string, domain: string | null, linkable: boolean, matches: Proposition[] }} Demande */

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
  const coffre = e.alias && etat && etat.vaults > 1 ? t("list.vaultOf", { alias: e.alias }) : null;
  const sous = [e.username, e.hosts[0], casier && !casier.personal ? casier.name : null, coffre].filter(Boolean).join(" · ");
  return ligne(marqueSecret(e), e.title, sous, () => choisir(e));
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
  $("remplir-titre").textContent = t("autofill.title", { app: demande.app });
  $("remplir-cible").textContent = demande.domain
    ? t("autofill.site", { domain: demande.domain })
    : t("autofill.application", { package: demande.package });
  const ul = $("remplir-correspondances");
  ul.replaceChildren();
  // A secret registered for exactly this site, or linked to exactly this application, is
  // filled at once, as the extension does.
  for (const e of demande.matches) ul.append(ligneSecret(e, (s) => void remplir(s, false)));
  $("remplir-aucun").textContent = demande.domain ? t("autofill.none") : t("autofill.noneApp");
  $("remplir-aucun").hidden = !(demande.domain || demande.linkable) || demande.matches.length > 0;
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
  $("remplir-avertissement").textContent = t("autofill.warning", { title: e.title, app: demande.app });
  $("remplir-avertissement-cible").textContent = demande.domain ?? demande.package;
  // The target can be stored in the secret (ADR 0092): a site by its exact host (§ 2), an
  // application by its package name and its signing certificate (§ 3).
  $("remplir-memoriser").hidden = !memorisable(demande);
  $("remplir-memoriser-texte").textContent = demande.domain
    ? t("autofill.remember", { domain: demande.domain })
    : t("autofill.rememberApp", { app: demande.app, package: demande.package });
  input("remplir-memoriser-case").checked = true;
  erreur($("remplir-confirmation"), null);
  $("remplir-choix").hidden = true;
  $("remplir-confirmation").hidden = false;
  window.scrollTo(0, 0);
}

/** Whether the target of the request can be stored in a secret. @param {Demande} d */
const memorisable = (d) => !!d.domain || d.linkable;

/** @param {Proposition} e @param {boolean} confirme */
async function remplir(e, confirme) {
  const memoriser = confirme && !!demande && memorisable(demande) && input("remplir-memoriser-case").checked;
  /** @type {boolean} */
  let enregistre;
  const vue = demande;
  if (!vue) return;
  try {
    enregistre = await invoke("autofill_fill", {
      request: vue.request,
      target: { locker: e.locker, id: e.id },
      vault: e.vault ?? null,
      confirmed: confirme,
      remember: memoriser,
    });
  } catch (err) {
    // Another request replaced the one on screen (Hirzla stayed visible beside the other
    // application): nothing was filled, and the screen now shows the request in progress.
    /** @type {Demande | null} */
    let actuelle = null;
    try {
      actuelle = await invoke("autofill_request");
    } catch {
      // The refusal below says enough.
    }
    if (actuelle?.request !== vue.request) {
      annoncer(message(err));
      if (!(await afficherRemplir())) await afficherListe();
    } else if (confirme) erreur($("remplir-confirmation"), err);
    else annoncer(message(err));
    return;
  }
  // The form is filled either way: only the storing failed (read-only shared locker, 32 URLs
  // or 32 applications).
  if (memoriser && !enregistre) annoncer(t("autofill.notRemembered"));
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

/** The link received from another application, until its vault has a name (ADR 0098).
 * @type {string | null} */
let lienRecu = null;
/** How many links received changed the screen. */
let liensMontres = 0;
const champLien = () => /** @type {HTMLTextAreaElement} */ ($("lien-saisie"));

/** Step 1 with an empty field, or with the link received. @param {string | null} lien */
function saisirLien(lien) {
  lienRecu = null;
  champLien().value = lien ?? "";
  $("lien-recu").hidden = lien === null;
  $("lien-serveur").hidden = true;
  erreur($("form-lien"), null);
  etape("form-lien");
  montrer("rejoindre");
  void montrerServeur();
}

/** Shows the server the link of the field designates, if it is well formed. */
async function montrerServeur() {
  const lien = champLien().value;
  /** @type {string | null} */
  let serveur = null;
  try {
    if (lien.trim()) serveur = await invoke("invitation_server", { link: lien });
  } catch {
    // Display only: `enrol_start` says what is wrong with the link.
  }
  // The field changed meanwhile: its own call answers.
  if (champLien().value !== lien) return;
  $("lien-serveur-adresse").textContent = serveur ?? "";
  $("lien-serveur").hidden = !serveur;
}

champLien().addEventListener("input", () => {
  $("lien-recu").hidden = true;
  void montrerServeur();
});

/** « Add a vault », empty; `lien`: the link received, for « join an account instead ».
 * @param {string | null} lien */
function ajouterCoffre(lien) {
  lienRecu = lien;
  $("nouveau-lien").hidden = lien === null;
  for (const id of ["nouveau-nom", "nouveau-mdp", "nouveau-confirmation"]) input(id).value = "";
  erreur($("form-nouveau"), null);
  montrer("nouveau");
}

/** Takes the invitation link another application opened, if any (ADR 0098 § 3): it prefills
 * the field, and the user goes on. True when it changed the screen. @returns {Promise<boolean>} */
async function recevoirLien() {
  // Without the state of the phone, the link waits: it is given only once.
  if (!etat) return false;
  /** @type {{ link: string, autofill: boolean } | null} */
  let recu = null;
  try {
    recu = await invoke("invitation_take");
  } catch {
    // Nothing received that can be read.
  }
  if (!recu) return false;
  const rejoindre = !$("ecran-rejoindre").hidden;
  // An enrolment in progress is never replaced, nor an operation that awaits an answer.
  if (rejoindre && ($("form-lien").hidden || enCours > 0)) {
    annoncer(t("join.busy"), 6000);
    return false;
  }
  if (recu.autofill || enCours > 0 || !$("ecran-remplir").hidden || !$("ecran-suppression").hidden) {
    annoncer(t("join.linkDropped"), 6000);
    return false;
  }
  liensMontres += 1;
  feuille.fermer();
  fiche.fermer();
  if (rejoindre) saisirLien(recu.link);
  else if (!$("ecran-nouveau").hidden) {
    // The name already typed stays.
    lienRecu = recu.link;
    $("nouveau-lien").hidden = false;
  } else if (etat.state === "absent" && etat.vaults < 1) {
    nouveauNom = null;
    saisirLien(recu.link);
  } else ajouterCoffre(recu.link);
  return true;
}

$("creation-rejoindre").addEventListener("click", () => {
  nouveauNom = null;
  saisirLien(null);
});

$("lien-retour").addEventListener("click", () => montrer(nouveauNom === null ? "creation" : "nouveau"));

$("form-lien").addEventListener("submit", (ev) => {
  ev.preventDefault();
  const form = /** @type {HTMLFormElement} */ (ev.currentTarget);
  occupe(form, async () => {
    const code = await invoke("enrol_start", {
      link: champLien().value,
      alias: nouveauNom,
    });
    $("rejoindre-code-valeur").textContent = grouper(code);
    $("rejoindre-attente").textContent = t("join.waiting");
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
      $("rejoindre-attente").textContent = t("join.retrying");
      releve = setTimeout(relever, 3000);
      return;
    }
    arreterReleve();
    erreur($("rejoindre-code"), e);
    $("rejoindre-attente").textContent = "";
    return;
  }
  $("rejoindre-attente").textContent = t("join.waiting");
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
      nouveauNom === null ? t("join.done") : t("join.doneOther"),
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
    // The mark carries the state by its shape: a round open vault, a square locked one.
    const ouvert = c.state === "unlocked";
    const forme = document.createElement("span");
    forme.className = ouvert ? "forme forme-rond" : "forme forme-carre";
    const sous = [ouvert ? t("vaults.unlocked") : t("vaults.locked"), c.active ? t("vaults.shown") : null, c.default ? t("vaults.default") : null]
      .filter(Boolean).join(" · ");
    ul.append(ligne(tuile("tuile-etat", forme), c.alias, sous, () => void choisirCoffre(c)));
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
  oublierListe();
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
    annoncer(t("vaults.allLocked"));
  } catch (e) {
    annoncer(message(e));
  }
  await afficherCoffres();
});

$("coffres-ajouter").addEventListener("click", () => ajouterCoffre(null));

$("nouveau-retour").addEventListener("click", () => {
  lienRecu = null;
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
    lienRecu = null;
    synchronise = false;
    annoncer(t("newVault.done"));
    await demarrer();
  });
});

$("nouveau-rejoindre").addEventListener("click", () => {
  const nom = input("nouveau-nom").value.trim();
  if (!nom) {
    erreur($("form-nouveau"), { message: t("newVault.nameMissing") });
    return;
  }
  input("nouveau-mdp").value = "";
  input("nouveau-confirmation").value = "";
  nouveauNom = nom;
  saisirLien(lienRecu);
});

// ---- List ----------------------------------------------------------------------------

/** @typedef {{ locker: string, id: string, title: string, username: string | null, hosts: string[], secret_type: number, favorite: boolean }} Entree */
/** @typedef {{ id: string, name: string, personal: boolean }} Casier */
/** @typedef {import("./arbre.js").Lieu} Lieu */

/** @type {Casier[]} */
let casiers = [];
/** @type {Entree[]} */
let entrees = [];
let arbre = new Arbre();
/** Where the list is; `null`: at the top, where the lockers are. @type {Lieu | null} */
let lieu = null;

/** @type {number | undefined} */
let rechercheMinuteur;
/** Count the readings of the vault and what the list was asked to draw: an answer that comes
 * after a more recent one is dropped. */
let tourLecture = 0;
let tour = 0;

async function afficherListe() {
  montrer("liste");
  await chargerListe();
}

/** Nothing of a vault stays on screen once it is locked, erased or left for another one. */
function oublierListe() {
  clearTimeout(rechercheMinuteur);
  tour += 1;
  tourLecture += 1;
  casiers = [];
  entrees = [];
  arbre = new Arbre();
  lieu = null;
  input("liste-recherche").value = "";
  $("liste").replaceChildren();
  $("liste-chemin").replaceChildren();
  trace.garder(0);
}

/** The place the list shows: with a single locker, the top is that locker. @returns {Lieu | null} */
const ici = () => lieu ?? (casiers.length === 1 ? { locker: casiers[0].id, folder: null } : null);

/** @param {Lieu} l */
const nomLieu = (l) => arbre.dossier(l)?.name ?? casiers.find((c) => c.id === l.locker)?.name ?? "";
/** @param {Lieu} l */
const nomChemin = (l) => arbre.chemin(l).map(nomLieu).join(" › ");

async function chargerListe() {
  const mien = ++tourLecture;
  try {
    const [liste, arbres] = await Promise.all([invoke("list_secrets", { query: null }), invoke("folder_trees")]);
    if (mien !== tourLecture) return;
    entrees = liste.entries;
    casiers = liste.lockers;
    arbre = new Arbre(arbres);
  } catch (e) {
    if (mien !== tourLecture) return;
    annoncer(message(e));
    await demarrer();
    return;
  }
  // Deleted meanwhile from another device: back to what is left of the way there.
  if (lieu && !(lieu.folder === null ? casiers.some((c) => c.id === lieu?.locker) : arbre.dossier(lieu))) {
    lieu = null;
    trace.garder(0);
  }
  await dessinerListe();
}

/** Draws the place shown, or what the search finds from there. */
async function dessinerListe() {
  const recherche = input("liste-recherche").value.trim();
  const la = ici();
  montrerChemin(la);
  if (recherche) {
    await chercher(recherche, la);
    return;
  }
  /** @type {[string, Node[]][]} */
  const groupes = [];
  const favoris = entrees.filter((e) => e.favorite).map((e) => ligneFiche(e, true));
  if (la === null) {
    groupes.push([t("list.lockers"), casiers.map((c) => ligneLieu({ locker: c.id, folder: null }))]);
    groupes.push([t("list.favorites"), favoris]);
  } else {
    if (lieu === null) groupes.push([t("list.favorites"), favoris]);
    groupes.push([t("list.folders"), arbre.sous(la).map((d) => ligneLieu({ locker: la.locker, folder: d.id }))]);
    groupes.push([t("list.secrets"), entrees.filter((e) => memeLieu(arbre.lieuDe(e), la)).map((e) => ligneFiche(e, false))]);
  }
  montrerGroupes(groupes);
  // An empty vault invites to add; an empty folder only says so.
  const vide = groupes.every(([, lignes]) => lignes.length === 0);
  $("liste-vide").hidden = entrees.length > 0 || !(la === null || vide);
  $("liste-lieu-vide").hidden = !vide || entrees.length === 0;
  $("liste-sans-resultat").hidden = true;
}

/** What the core finds, here first; the rest of the vault comes after, never hidden.
 * @param {string} recherche @param {Lieu | null} la */
async function chercher(recherche, la) {
  const mien = ++tour;
  /** @type {Entree[]} */
  let trouves;
  try {
    trouves = (await invoke("list_secrets", { query: recherche })).entries;
  } catch (e) {
    if (mien !== tour) return;
    annoncer(message(e));
    await demarrer();
    return;
  }
  if (mien !== tour) return;
  const mot = plat(recherche);
  const lieux = casiers.flatMap((c) => [...(casiers.length > 1 ? [{ locker: c.id, folder: null }] : []), ...arbre.tous(c.id)])
    .filter((l) => plat(nomLieu(l)).includes(mot));
  const dedans = (/** @type {Lieu} */ l) => la === null || (!memeLieu(l, la) && arbre.chemin(l).some((x) => memeLieu(x, la)));
  /** @param {boolean} oui @returns {Node[]} */
  const lignes = (oui) => [
    ...lieux.filter((l) => dedans(l) === oui).map((l) => ligneLieu(l, true)),
    ...trouves.filter((e) => (la === null || arbre.dans(e, la)) === oui).map((e) => ligneFiche(e, true)),
  ];
  const partout = la === null || lieu === null;
  const [ici_, ailleurs] = [lignes(true), lignes(false)];
  montrerGroupes(partout ? [[t("list.results"), [...ici_, ...ailleurs]]] : [[nomLieu(la), ici_], [t("list.elsewhere"), ailleurs]]);
  $("liste-vide").hidden = true;
  $("liste-lieu-vide").hidden = true;
  $("liste-sans-resultat").hidden = ici_.length + ailleurs.length > 0;
}

/** A text without accents or case, to compare names. @param {string} texte */
const plat = (texte) => texte.normalize("NFD").replace(/\p{M}/gu, "").toLocaleLowerCase(locale());

/** @param {[string, Node[]][]} groupes  A heading and its rows; an empty group is left out. */
function montrerGroupes(groupes) {
  $("liste").replaceChildren(
    ...groupes.filter(([, lignes]) => lignes.length > 0).map(([nom, lignes]) => {
      const section = document.createElement("section");
      const titre = document.createElement("h2");
      titre.className = "groupe-titre";
      titre.textContent = nom;
      const ul = document.createElement("ul");
      ul.className = "liste";
      ul.append(...lignes);
      section.append(titre, ul);
      return section;
    }),
  );
}

/** A locker or a folder, with how many secrets it holds. @param {Lieu} l @param {boolean} [avecChemin] */
function ligneLieu(l, avecChemin = false) {
  const n = entrees.filter((e) => (l.folder === null ? e.locker === l.locker : arbre.dans(e, l))).length;
  const compte = document.createElement("span");
  compte.className = "compte";
  compte.textContent = String(n);
  const lu = document.createElement("span");
  lu.className = "visuellement-cache";
  lu.textContent = tp("count.secrets", n);
  compte.setAttribute("aria-hidden", "true");
  const dessus = arbre.chemin(l).slice(0, -1);
  return ligne(
    l.folder === null ? marqueCasier(l.locker) : tuile("tuile-dossier", icone("dossier")),
    nomLieu(l),
    avecChemin && dessus.length ? nomChemin(dessus[dessus.length - 1]) : "",
    () => allerA(l),
    [lu, compte, icone("chevron", "chevron")],
  );
}

/** A secret of the list; under its title, where it is or who it is for. @param {Entree} e @param {boolean} avecChemin */
function ligneFiche(e, avecChemin) {
  const qui = e.secret_type === MOT_DE_PASSE ? (e.username ?? e.hosts[0] ?? "") : [nomType(e.secret_type), e.username ?? e.hosts[0]].filter(Boolean).join(" · ");
  return ligne(marqueSecret(e), e.title, avecChemin ? nomChemin(arbre.lieuDe(e)) : qui, () => afficherDetail(e), []);
}

/** The way to the place shown, each step a button. @param {Lieu | null} la */
function montrerChemin(la) {
  const champ = input("liste-recherche");
  const invite = lieu ? t("list.searchHere") : t("list.search");
  champ.placeholder = invite;
  champ.setAttribute("aria-label", invite);
  $("liste-lieu").hidden = la === null;
  const nav = $("liste-chemin");
  nav.replaceChildren();
  if (!la) return;
  /** @param {Lieu | null} vers @param {Node[]} contenu @param {string} [nom] */
  const etape = (vers, contenu, nom) => {
    const b = document.createElement("button");
    b.type = "button";
    b.className = "bouton bouton-etape";
    if (nom) b.setAttribute("aria-label", nom);
    if (memeLieu(vers, la)) b.setAttribute("aria-current", "location");
    b.append(...contenu);
    b.addEventListener("click", () => allerA(vers));
    nav.append(b);
  };
  const chemin = arbre.chemin(la);
  if (lieu) {
    const dessus = chemin.length > 1 ? chemin[chemin.length - 2] : null;
    etape(casiers.length === 1 && dessus?.folder === null ? null : dessus, [icone("retour")], t("list.up"));
  }
  for (const l of chemin) {
    const nom = document.createElement("span");
    nom.textContent = nomLieu(l);
    etape(casiers.length === 1 && l.folder === null ? null : l, l.folder === null ? [marqueCasier(l.locker), nom] : [nom]);
  }
  nav.scrollLeft = nav.scrollWidth;
}

/** The steps of the back gesture that are places. @type {WeakMap<import("./trace.js").Pas, Lieu>} */
const lieuxTraces = new WeakMap();

/** Goes to a place. One already on the way there is come back to. @param {Lieu | null} vers */
function allerA(vers) {
  viderRecherche();
  if (vers === null) trace.garder(0);
  else {
    const i = trace.pas.findIndex((p) => memeLieu(lieuxTraces.get(p) ?? null, vers));
    if (i >= 0) trace.garder(i + 1);
    else {
      const avant = lieu;
      const pas = { nom: "lieu", revenir: () => { viderRecherche(); lieu = avant; void dessinerListe(); window.scrollTo(0, 0); } };
      lieuxTraces.set(pas, vers);
      trace.ajouter(pas);
    }
  }
  lieu = vers;
  void dessinerListe();
  window.scrollTo(0, 0);
}

/** A search is one step: the back gesture clears it first. @type {import("./trace.js").Pas} */
const pasRecherche = {
  nom: "recherche",
  revenir: () => {
    input("liste-recherche").value = "";
    void dessinerListe();
  },
};

function viderRecherche() {
  clearTimeout(rechercheMinuteur);
  // A search still running must not draw over the place.
  tour += 1;
  input("liste-recherche").value = "";
  trace.oter(pasRecherche);
}

$("liste-recherche").addEventListener("input", () => {
  clearTimeout(rechercheMinuteur);
  if (!input("liste-recherche").value.trim()) {
    viderRecherche();
    void dessinerListe();
    return;
  }
  if (!trace.pas.includes(pasRecherche)) trace.ajouter(pasRecherche);
  rechercheMinuteur = setTimeout(() => { void dessinerListe(); window.scrollTo(0, 0); }, 200);
});

// The keyboard may cover the page instead of shrinking it: the bar at the bottom goes above.
{
  const vue = window.visualViewport;
  const suivre = () => {
    if (!vue) return;
    const couvert = Math.max(0, window.innerHeight - vue.height - vue.offsetTop);
    document.documentElement.style.setProperty("--clavier", `${Math.round(couvert)}px`);
  };
  vue?.addEventListener("resize", suivre);
  vue?.addEventListener("scroll", suivre);
}

$("liste-verrouiller").addEventListener("click", async () => {
  try {
    await invoke("lock");
  } catch (e) {
    annoncer(message(e));
  }
  oublierListe();
  synchronise = false;
  $("liste-hors-ligne").hidden = true;
  await demarrer();
});

/** Where the new login goes. @type {Lieu | null} */
let lieuAjout = null;

$("liste-ajouter").addEventListener("click", () => {
  for (const id of ["ajout-titre", "ajout-identifiant", "ajout-mdp", "ajout-url"]) input(id).value = "";
  choisirLieuAjout(ici() ?? (casiers[0] ? { locker: casiers[0].id, folder: null } : null));
  erreur($("form-ajout"), null);
  montrer("ajout");
});

/** @param {string} locker */
const portee = (locker) => (casiers.find((c) => c.id === locker)?.personal ? t("add.scopePersonal") : t("add.scopeShared"));

/** @param {Lieu | null} l */
function choisirLieuAjout(l) {
  lieuAjout = l;
  $("ajout-lieu-valeur").textContent = l ? nomChemin(l) : "—";
  $("ajout-lieu-portee").textContent = l ? portee(l.locker) : "";
  $("ajout-lieu-marque").replaceChildren(...(l ? [marqueCasier(l.locker)] : []));
}

/** The places of some lockers, as the lines of a sheet. @param {string[]} lesCasiers @returns {Option[]} */
function options(lesCasiers) {
  return lesCasiers
    .flatMap((id) => [{ locker: id, folder: null }, ...arbre.tous(id)])
    .map((l) => ({
      valeur: cle(l),
      titre: nomLieu(l),
      sousTitre: l.folder === null ? portee(l.locker) : nomChemin(arbre.chemin(l).slice(-2)[0]),
      marque: l.folder === null ? marqueCasier(l.locker) : tuile("tuile-dossier", icone("dossier")),
    }));
}
/** @param {Lieu} l */
const cle = (l) => `${l.locker}/${l.folder ?? ""}`;
/** @param {string} valeur @returns {Lieu} */
const depuisCle = (valeur) => ({ locker: valeur.split("/")[0], folder: valeur.split("/")[1] || null });

$("ajout-lieu").addEventListener("click", () => {
  ouvrirFeuille(t("add.place"), t("add.lockerHelp"), options(casiers.map((c) => c.id)), lieuAjout ? cle(lieuAjout) : "", (v) => choisirLieuAjout(depuisCle(v)));
});

// ---- New folder ------------------------------------------------------------------------

/** Where the new folder goes. @type {Lieu | null} */
let lieuDossier = null;

$("liste-dossier").addEventListener("click", () => {
  lieuDossier = ici();
  if (!lieuDossier) return;
  $("dossier-texte").textContent = t("folder.newIn", { path: nomChemin(lieuDossier) });
  input("dossier-nom").value = "";
  erreur($("form-dossier"), null);
  montrer("dossier");
  input("dossier-nom").focus();
});

$("dossier-retour").addEventListener("click", () => void afficherListe());

$("form-dossier").addEventListener("submit", (ev) => {
  ev.preventDefault();
  const nom = input("dossier-nom").value.trim();
  const dans = lieuDossier;
  if (!dans) return;
  void occupe(/** @type {HTMLFormElement} */ (ev.currentTarget), async () => {
    if (!nom) throw { message: t("folder.nameRequired") };
    await invoke("create_folder", { locker: dans.locker, name: nom, parent: dans.folder });
    annoncer(t("folder.created", { name: nom }));
    await afficherListe();
  });
});

// ---- Organisation (ADR 0086) ----------------------------------------------------------

/** The Android method in the rules of an organisation (ADR 0086 § 3). */
const METHODE_ANDROID = 7;

/** Asks before acting. Closing the sheet declines: nothing is done without a press on its only
 * line. @param {string} titre @param {string} texte @param {string} bouton @returns {Promise<boolean>} */
const confirmer = async (titre, texte, bouton) =>
  (await choisirFeuille(titre, texte, [{ valeur: "oui", titre: bouton, sousTitre: "", marque: tuile("tuile-type", icone("coche")) }], "")) === "oui";

const organisation = new OrganisationPanel($("organisation"), {
  api: {
    overview: () => invoke("org_overview"),
    create: () => invoke("org_create"),
    confirm: (fingerprint) => invoke("org_confirm", { fingerprint }),
    management: () => invoke("org_management"),
    find: (text) => invoke("org_find", { text }),
    setKind: (member, kind, notAfterMs) => invoke("org_set_kind", { member, kind, not_after_ms: notAfterMs }),
    removeExpired: (member) => invoke("org_remove_expired", { member }),
    propose: (kinds) => invoke("org_propose", { kinds }),
  },
  confirm: (titre, texte, bouton) => confirmer(titre, texte, bouton),
  announce: (texte) => annoncer(texte, 6000),
  refusal: message,
  approvals: {
    respond: (locker, request, accept) => invoke("org_respond", { locker, request, accept }),
    proceed: (request, step) => invoke("org_proceed", { request, step }),
  },
});

/** The organisation in the settings: nothing before the account is joined. */
async function afficherOrganisation() {
  /** @type {import("./organisation.js").OrgOverview | null} */
  let vue = null;
  try {
    vue = await invoke("org_overview");
  } catch (e) {
    annoncer(message(e));
  }
  $("reglages-organisation").hidden = !vue;
  $("reglages-organisation-type").textContent = vue?.kind_name ?? "";
  const permises = vue?.limits.methods ?? null;
  const interdite = permises !== null && !permises.includes(METHODE_ANDROID);
  $("empreinte-interdite").hidden = !interdite || $("empreinte-ajout").hidden;
  if (interdite) $("empreinte-ajout").hidden = true;
}

$("organisation-ouvrir").addEventListener("click", async () => {
  montrer("organisation");
  await organisation.load();
});

/** Back in the application on this screen: what was typed stays, if the vault is still open. */
async function reprendreOrganisation() {
  try {
    if ((await invoke("app_status"))?.state === "unlocked") return;
  } catch {
    // Said by the restart below.
  }
  await demarrer();
}

$("organisation-retour").addEventListener("click", async () => {
  await afficherOrganisation();
  montrer("reglages");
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
    ? t("settings.fingerprintOn")
    : etat.can_enrol
      ? t("settings.fingerprintOff")
      : t("settings.fingerprintUnsupported");
  $("empreinte-ajout").hidden = etat.fingerprint || !etat.can_enrol;
  await afficherOrganisation();
  await afficherSaisie();
  await afficherAppareil();
  montrer("reglages");
});

// ---- The sheets -----------------------------------------------------------------------

/** One choice among a few. */
const feuille = new Feuille($("feuille"), trace, () => $("feuille").dispatchEvent(new Event("feuille-fermee")));
/** One secret: closed, it is sealed again and forgotten. */
const fiche = new Feuille($("fiche"), trace, () => {
  courant = null;
  masquer();
  arreterTotp();
  oublierProfil();
});

// ---- One secret ----------------------------------------------------------------------

/** @type {Entree | null} */
let courant = null;

/** The sealed field of each type this phone can read, with the catalog keys of its texts.
 * @type {Record<number, { champ: "password" | "notes", voir: () => string, cacher: () => string, copier: () => string, nom: () => string }>} */
const SCELLES = {};
for (const type of [MOT_DE_PASSE, SSH, RDP]) {
  SCELLES[type] = {
    champ: "password", nom: () => t("common.password"),
    voir: () => t("detail.show"), cacher: () => t("detail.hide"), copier: () => t("detail.copyPassword"),
  };
}
SCELLES[NOTE] = {
  champ: "notes", nom: () => t("kind.note"),
  voir: () => t("detail.showNote"), cacher: () => t("detail.hideNote"), copier: () => t("detail.copyNote"),
};

// The notes of a profile; its main button copies the postal address.
SCELLES[PROFIL] = { ...SCELLES[NOTE], nom: () => t("profile.notes"), copier: () => t("profile.copyAddress") };

/** @param {Entree} e */
function afficherDetail(e) {
  courant = e;
  $("detail-titre").textContent = e.title;
  poser("detail-vignette", marqueSecret(e));
  $("detail-chemin").textContent = nomChemin(arbre.lieuDe(e));
  // A field the secret does not have has no row: nothing to read, nothing to copy.
  $("detail-identifiant").textContent = e.username ?? "";
  $("detail-ligne-identifiant").hidden = !e.username;
  $("detail-hotes").replaceChildren(...e.hosts.map((hote) => lienSite(e, hote)));
  $("detail-ligne-site").hidden = e.hosts.length === 0;
  const scelle = SCELLES[e.secret_type];
  $("detail-ligne-secret").hidden = !scelle;
  $("detail-secret-libelle").textContent = scelle?.nom() ?? "";
  // A secret that is only a code: the code is what the main button copies.
  const code = e.secret_type === TOTP;
  $("detail-copier-mdp").hidden = !scelle && !code;
  $("detail-copier-texte").textContent = code ? t("detail.copyTotp") : (scelle?.copier() ?? "");
  const profil = e.secret_type === PROFIL;
  $("detail-poste").hidden = !!scelle || code || profil;
  $("fiche").querySelector(".groupe")?.toggleAttribute("hidden", !scelle && !code && !profil && !e.username && e.hosts.length === 0);
  // Without a folder in its locker or another locker, there is nowhere to move it.
  $("detail-deplacer").hidden = arbre.tous(e.locker).length === 0 && casiers.length < 2;
  masquer();
  $("detail-applications").hidden = true;
  fiche.ouvrir();
  void chargerApplications(e);
  arreterTotp();
  if (code || e.secret_type === MOT_DE_PASSE) void chargerTotp(e);
  oublierProfil();
  if (profil) void chargerProfil(e);
}

/** A profile as the core shows it (ADR 0108).
 * @typedef {{ rows: { detail: string, value: string }[], address: boolean, has_notes: boolean }} Profil */

/** Removes the details from the page. */
function oublierProfil() {
  $("detail-profil").replaceChildren();
  $("detail-profil").hidden = true;
}

/** The name of a detail, and its value: a country by its name. @param {string} detail @param {string} value */
function ligneProfil(detail, value) {
  // i18n-keys: profile.
  const nom = t(`profile.${detail}`);
  const ligne = document.createElement("div");
  ligne.className = "ligne-champ";
  const texte = document.createElement("div");
  const libelle = document.createElement("span");
  libelle.className = "libelle";
  libelle.textContent = nom;
  const valeur = document.createElement("span");
  valeur.className = "valeur";
  valeur.textContent = detail === "country" ? (new Intl.DisplayNames([locale()], { type: "region" }).of(value) ?? value) : value;
  texte.append(libelle, valeur);
  const b = document.createElement("button");
  b.type = "button";
  b.className = "bouton bouton-icone";
  b.setAttribute("aria-label", t("profile.copy", { name: nom }));
  b.append(icone("copier"));
  b.addEventListener("click", () => copierProfil(detail, b));
  ligne.append(texte, b);
  return ligne;
}

/** @param {Entree} e */
async function chargerProfil(e) {
  try {
    /** @type {Profil} */
    const p = await invoke("profile_card", { target: { locker: e.locker, id: e.id } });
    // Closed, or another secret opened meanwhile.
    if (courant !== e) return;
    $("detail-profil").replaceChildren(...p.rows.map((r) => ligneProfil(r.detail, r.value)));
    $("detail-profil").hidden = p.rows.length === 0;
    $("detail-ligne-secret").hidden = !p.has_notes;
    $("detail-copier-mdp").hidden = !p.address;
    fiche.mesurer();
  } catch (err) {
    annoncer(message(err));
  }
}

/** @param {string} partName @param {HTMLElement} b */
function copierProfil(partName, b) {
  return copierPar(b, (target) => invoke("copy_profile", { target, partName }));
}

/** A site of the record: opens in the browser. The page names the secret and the site; the
 * application reads the address in the vault. @param {Entree} e @param {string} hote */
function lienSite(e, hote) {
  const b = document.createElement("button");
  b.type = "button";
  b.className = "lien-site";
  b.setAttribute("aria-label", t("detail.openSite", { host: hote }));
  const nom = document.createElement("span");
  nom.textContent = hote;
  b.append(nom, icone("ouvrir"));
  b.addEventListener("click", async () => {
    masquer();
    try {
      await invoke("open_site", { target: { locker: e.locker, id: e.id }, host: hote });
    } catch (err) {
      signaler(err);
    }
  });
  return b;
}

/** What the core says of a move to another locker (ADR 0103).
 * @typedef {{ id: string, fingerprint: string, name: string | null }} Lecteur
 * @typedef {{ locker: string, refusal: string | null, message: string | null, gains: Lecteur[], loses: Lecteur[], stays: string[] }} Arrivee
 * @typedef {{ targets: Arrivee[], blocked: { id: string, code: string, message: string }[] }} Apercu
 * @typedef {{ results: { outcome: "moved" | "kept" | "refused", message: string | null }[], links_left: number }} Deplacement */

$("detail-deplacer").addEventListener("click", async () => {
  const e = courant;
  if (!e) return;
  masquer();
  const avant = arbre.lieuDe(e);
  /** @type {Apercu} */
  let apercu = { targets: [], blocked: [] };
  if (casiers.length > 1) {
    try {
      apercu = await invoke("transfer_preview", { from: e.locker, ids: [e.id] });
    } catch (err) {
      // The folders of its own locker stay offered.
      signaler(err);
    }
    // Closed, or another secret opened meanwhile.
    if (courant !== e) return;
  }
  const refus = apercu.blocked[0]?.message;
  const arrivees = refus ? [] : apercu.targets;
  const aide = refus ?? (arrivees.length > 0 ? t("folder.moveText") : t("folder.moveSecretText"));
  const choix = await choisirFeuille(
    t("folder.moveTitle", { name: e.title }), aide, [...options([e.locker]), ...arrivees.flatMap(optionsArrivee)], cle(avant),
  );
  if (choix === null) return;
  const vers = depuisCle(choix);
  if (memeLieu(avant, vers)) return;
  if (vers.locker === e.locker) {
    await deplacer(e, vers);
    return;
  }
  let arrivee = arrivees.find((a) => a.locker === vers.locker);
  let avis = "";
  while (arrivee && (await accepterDeplacement(e, vers, arrivee, avis))) {
    // Nothing was written: the members changed since they were shown. They are told again.
    const change = await changerCasier(e, vers, arrivee.gains);
    if (change === null) return;
    avis = change;
    try {
      apercu = await invoke("transfer_preview", { from: e.locker, ids: [e.id] });
    } catch (err) {
      signaler(err);
      return;
    }
    arrivee = apercu.targets.find((a) => a.locker === vers.locker);
  }
});

/** The places of another locker; a single line that says why when it takes nothing.
 * @param {Arrivee} a @returns {Option[]} */
function optionsArrivee(a) {
  const refus = a.message ?? (a.stays.length > 0 ? t("folder.moveAttachment") : null);
  const lignes = options([a.locker]);
  return refus === null ? lignes : [{ ...lignes[0], sousTitre: refus, refus: true }];
}

/** Without a verified name, the start of the fingerprint. @param {Lecteur[]} lecteurs */
const nomsLecteurs = (lecteurs) => lecteurs.map((l) => l.name ?? l.fingerprint.slice(0, 16)).join(", ");

/** Who will read the secret and who already could, told before the move.
 * @param {Entree} e @param {Lieu} vers @param {Arrivee} arrivee
 * @param {string} avis  Why it is asked again, if it is. @returns {Promise<boolean>} */
async function accepterDeplacement(e, vers, { gains, loses }, avis) {
  if (gains.length === 0 && loses.length === 0) return true;
  const texte = [
    avis,
    gains.length > 0 ? t("folder.moveGains", { names: nomsLecteurs(gains) }) : "",
    loses.length > 0 ? t("folder.moveLoses", { names: nomsLecteurs(loses) }) : "",
    t("folder.moveHistory", { locker: nomLieu({ locker: e.locker, folder: null }) }),
  ];
  return confirmer(
    t("folder.moveToTitle", { path: nomChemin(vers) }), texte.filter(Boolean).join(" "),
    gains.length > 0 ? t("folder.shareAndMove") : t("folder.moveConfirm"),
  );
}

/** Moves a secret to another locker, where it is a new one: its sheet closes.
 * @param {Entree} e @param {Lieu} vers @param {Lecteur[]} acceptes  Those told as gaining access.
 * @returns {Promise<string | null>} Why the answer is to be asked again, if it is. */
async function changerCasier(e, vers, acceptes) {
  const path = nomChemin(vers);
  /** @type {Deplacement} */
  let fait;
  try {
    fait = await invoke("transfer_secrets", {
      from: e.locker, ids: [e.id], to: vers.locker, folder: vers.folder,
      approved: acceptes.map((l) => ({ id: l.id, fingerprint: l.fingerprint })),
    });
  } catch (err) {
    if (err && typeof err === "object" && "code" in err && err.code === "readers_changed") return message(err);
    signaler(err);
    return null;
  }
  const { outcome, message: raison } = fait.results[0];
  if (outcome === "moved") {
    if (courant === e) fiche.fermer();
    const liens = fait.links_left > 0 ? ` ${tp("folder.linksLeft", fait.links_left)}` : "";
    annoncer(t("folder.movedTo", { path }) + liens, liens ? 6000 : undefined);
  } else if (outcome === "kept") {
    annoncer(t("folder.moveKept", { path, reason: raison ?? "" }), 8000);
  } else {
    annoncer(raison ?? "", 6000);
  }
  await chargerListe();
  return null;
}

/** @param {Entree} e @param {Lieu} vers */
async function deplacer(e, vers) {
  try {
    await invoke("move_secret", { target: { locker: e.locker, id: e.id }, folder: vers.folder });
  } catch (err) {
    signaler(err);
    return;
  }
  annoncer(t("folder.movedTo", { path: nomChemin(vers) }));
  await chargerListe();
  if (courant === e) $("detail-chemin").textContent = nomChemin(arbre.lieuDe(e));
}

/** An application registered in a secret (ADR 0092 § 3).
 * @typedef {{ package: string, fingerprint: string }} Application */

/** Shows the applications registered in the secret, each with its removal.
 * @param {Entree} e */
async function chargerApplications(e) {
  const cible = { locker: e.locker, id: e.id };
  /** @type {Application[]} */
  let applications;
  try {
    applications = await invoke("list_app_links", { target: cible });
  } catch {
    // The secret stays readable without them.
    applications = [];
  }
  // Another secret was opened meanwhile.
  if (courant !== e) return;
  const liste = $("detail-applications-liste");
  liste.replaceChildren();
  for (const a of applications) {
    const rang = document.createElement("div");
    rang.className = "ligne-champ";
    const texte = document.createElement("div");
    const nom = document.createElement("span");
    nom.className = "valeur mono";
    nom.textContent = a.package;
    // The start of the fingerprint tells two namesakes apart; the whole of it is compared.
    const empreinte = document.createElement("span");
    empreinte.className = "libelle mono";
    empreinte.textContent = t("detail.appFingerprint", { start: a.fingerprint.slice(0, 16) });
    texte.append(nom, empreinte);
    const retirer = document.createElement("button");
    retirer.type = "button";
    retirer.className = "bouton bouton-icone";
    retirer.setAttribute("aria-label", t("detail.removeApp", { package: a.package }));
    retirer.append(icone("corbeille"));
    retirer.addEventListener("click", async () => {
      retirer.disabled = true;
      try {
        await invoke("remove_app_link", { target: cible, app: a });
        annoncer(t("detail.appRemoved"));
      } catch (err) {
        signaler(err);
      }
      if (courant === e) await chargerApplications(e);
    });
    rang.append(texte, retirer);
    liste.append(rang);
  }
  $("detail-applications").hidden = applications.length === 0;
  fiche.mesurer();
}

// The TOTP code (ADR 0078): computed by the core, asked again at the end of each period, only
// while the secret is shown. The core does not count it as activity: a secret left open does
// not keep the vault open.

/** @type {number | undefined} */
let totpMinuteur;
/** Counts the readings of the code: an answer for a secret no longer shown is dropped. */
let tourTotp = 0;

function arreterTotp() {
  clearInterval(totpMinuteur);
  tourTotp += 1;
  $("detail-totp").textContent = "";
  $("detail-totp").removeAttribute("aria-label");
  $("detail-ligne-totp").hidden = true;
  $("detail-ajouter-totp").hidden = true;
}

/** « 287082 » → « 287 082 », in two halves. @param {string} c */
const enDeux = (c) => `${c.slice(0, Math.floor(c.length / 2))} ${c.slice(Math.floor(c.length / 2))}`;

/** @param {Entree} e */
async function chargerTotp(e) {
  clearInterval(totpMinuteur);
  const mien = ++tourTotp;
  /** @type {{ code: string, seconds_left: number, period: number }} */
  let c;
  try {
    c = await invoke("totp_code", { target: { locker: e.locker, id: e.id } });
  } catch (err) {
    if (mien !== tourTotp) return;
    arreterTotp();
    const absent = !!err && typeof err === "object" && "code" in err && err.code === "not_found";
    $("detail-ajouter-totp").hidden = !absent;
    if (!absent) signaler(err);
    fiche.mesurer();
    return;
  }
  if (mien !== tourTotp) return;
  // The main button copies it already when there is nothing else.
  $("detail-copier-totp").hidden = e.secret_type === TOTP;
  $("detail-totp").textContent = enDeux(c.code);
  $("detail-totp").setAttribute("aria-label", c.code.split("").join(" "));
  $("detail-ligne-totp").hidden = false;
  const fin = performance.now() + c.seconds_left * 1000;
  const dessiner = () => {
    const reste = Math.max(0, Math.ceil((fin - performance.now()) / 1000));
    $("detail-totp-reste").textContent = t("detail.totpLeft", { s: reste });
    $("detail-totp-arc").style.strokeDashoffset = String(1 - reste / c.period);
    $("detail-ligne-totp").classList.toggle("totp-bientot", reste <= 5);
    if (reste === 0) void chargerTotp(e);
  };
  totpMinuteur = setInterval(dessiner, 1000);
  dessiner();
  fiche.mesurer();
}

/** The secret a code is being added to. @type {Entree | null} */
let totpPour = null;

$("detail-ajouter-totp").addEventListener("click", () => {
  totpPour = courant;
  if (!totpPour) return;
  $("totp-texte").textContent = t("totp.for", { title: totpPour.title });
  input("totp-cle").value = "";
  erreur($("form-totp"), null);
  montrer("totp");
  input("totp-cle").focus();
});

$("totp-retour").addEventListener("click", () => {
  input("totp-cle").value = "";
  totpPour = null;
  void afficherListe();
});

$("form-totp").addEventListener("submit", (ev) => {
  ev.preventDefault();
  const e = totpPour;
  if (!e) return;
  void occupe(/** @type {HTMLFormElement} */ (ev.currentTarget), async () => {
    await invoke("totp_add", { target: { locker: e.locker, id: e.id }, input: input("totp-cle").value });
    input("totp-cle").value = "";
    await afficherListe();
    // The site asks for a first code to finish: it is shown at once.
    afficherDetail(e);
    annoncer(t("totp.added"), 6000);
  });
});

// ---- A TOTP read by the camera (ADR 0106) ------------------------------------------------
// Rust keeps the address, and its key: this screen knows the issuer, the account and a number,
// and answers with that number and the secret chosen.

/** @typedef {{ request: number, issuer: string | null, account: string | null, seconds_left: number }} CodeLu */

/** `read` codes of the export were read, of `count`.
 * @typedef {{ request: number, issuer: string | null, account: string | null, place: "waiting" | "placed" | "refused" }} Compte
 * @typedef {{ read: number, count: number, accounts: Compte[], seconds_left: number }} Export */

/** The QR code waiting for a choice, or the account of an export being placed. @type {{ request: number, issuer: string | null, account: string | null } | null} */
let codeLu = null;
/** @type {number | undefined} */
let codeLuMinuteur;
/** @type {number | undefined} */
let totpQrMinuteur;
let tourTotpQr = 0;
/** The export of Google Authenticator being placed. @type {Export | null} */
let exportLu = null;

/** @param {{ issuer: string | null, account: string | null }} c */
const nomCode = (c) => c.issuer ?? c.account ?? t("kind.totp");

/** Only these carry a TOTP (docs/format.md § 8.3). @param {Entree} e */
const porteTotp = (e) => e.secret_type === MOT_DE_PASSE || e.secret_type === TOTP;

function oublierCodeLu() {
  clearTimeout(totpQrMinuteur);
  codeLu = null;
  tourTotpQr += 1;
  $("ouverture-totp").hidden = true;
  $("totp-qr-suggestions").replaceChildren();
  $("totp-qr-resultats").replaceChildren();
}

/** Asks Rust for the QR code the camera read, and shows where to put it. True when its screen
 * is the one shown. `reprise`: the screens start again, as they do at the end of the form that
 * opens the vault; no operation is left to protect. @param {boolean} [reprise]
 * @returns {Promise<boolean>} */
async function recevoirTotp(reprise = false) {
  // Without the state of the phone, the code waits: Rust keeps it.
  if (!etat) return false;
  const avant = codeLu;
  const [avantExport, exportAvant] = [exportLu !== null, exportLu?.read];
  /** @type {CodeLu | null} */
  let lu = null;
  /** @type {Export | null} */
  let ex = null;
  try {
    lu = await invoke("totp_qr");
  } catch (e) {
    signaler(e);
  }
  try {
    ex = await invoke("totp_export");
  } catch (e) {
    signaler(e);
  }
  const dessus = !$("ecran-totp-qr").hidden;
  const surExport = !$("ecran-totp-export").hidden;
  clearTimeout(codeLuMinuteur);
  if (!lu && !ex) {
    if (!avant && !avantExport) return false;
    oublierCodeLu();
    exportLu = null;
    if (dessus || surExport) {
      annoncer(avantExport ? t("totp.exportExpired") : t("totp.qrExpired"), 6000);
      await afficherListe();
    }
    return false;
  }
  // Never over an operation that awaits an answer, nor over an enrolment or an erasure.
  const pris = (enCours > 0 && !reprise) || ["rejoindre", "nouveau", "suppression"].some((e) => !$(`ecran-${e}`).hidden);
  if (pris || etat.state === "absent") {
    oublierCodeLu();
    exportLu = null;
    await invoke("totp_qr_cancel").catch(() => {});
    annoncer(pris ? t("totp.qrBusy") : t("totp.qrNoVault"), 6000);
    return false;
  }
  exportLu = ex;
  codeLuMinuteur = setTimeout(() => void recevoirTotp(), Math.min(...[lu, ex].map((x) => x?.seconds_left ?? Infinity)) * 1000);
  if (!lu && ex) {
    if (etat.state === "locked") {
      $("ouverture-totp").textContent = t("totp.exportUnlock");
      $("ouverture-totp").hidden = false;
      return false;
    }
    // An account is being placed, and no other code was read meanwhile: its screen stays.
    if (dessus && avant && exportAvant === ex.read && ex.accounts.some((c) => c.request === avant.request && c.place === "waiting")) return true;
    oublierCodeLu();
    return montrerExport();
  }
  if (!lu) return false;
  codeLu = lu;
  if (etat.state === "locked") {
    $("ouverture-totp").textContent = t("totp.qrUnlock", { name: nomCode(lu) });
    $("ouverture-totp").hidden = false;
    return false;
  }
  if (dessus && avant?.request === lu.request) return true;
  await montrerCodeLu(lu, avant?.request !== lu.request);
  return codeLu !== null;
}

/** Reads again where the accounts of the export are. */
async function relireExport() {
  exportLu = await invoke("totp_export");
  if (exportLu) {
    clearTimeout(codeLuMinuteur);
    codeLuMinuteur = setTimeout(() => void recevoirTotp(), exportLu.seconds_left * 1000);
  }
}

/** The accounts of the export, the ones to place first. @returns {Promise<boolean>} */
async function montrerExport() {
  const ex = exportLu;
  if (!ex) return false;
  // The names of the lockers, for what follows.
  try {
    const liste = await invoke("list_secrets", { query: null });
    entrees = liste.entries;
    casiers = liste.lockers;
  } catch (e) {
    demanderOuverture(e, t("totp.exportUnlock"));
    return true;
  }
  const attend = ex.accounts.filter((c) => c.place === "waiting");
  $("totp-export-compte").textContent = tp("totp.exportLeft", attend.length);
  $("totp-export-suite").textContent = t("totp.exportNext", { read: ex.read, count: ex.count });
  $("totp-export-suite").hidden = ex.read >= ex.count;
  $("totp-export-tout").replaceChildren(...(attend.length > 0
    ? [ligne(tuile("tuile-type", icone("plus")), t("totp.exportAll"), t("totp.exportAllHelp"), toutCreer)] : []));
  const rang = { waiting: 0, refused: 1, placed: 2 };
  $("totp-export-liste").replaceChildren(...[...ex.accounts].sort((a, b) => rang[a.place] - rang[b.place]).map((c) => {
    const place = c.place === "placed";
    const sous = place ? t("totp.exportPlaced") : c.place === "refused" ? t("totp.exportRefused") : (c.issuer && c.account) ?? "";
    const li = ligne(tuile("ton-0", initiales(nomCode(c))), nomCode(c), sous, () => {
      codeLu = c;
      void montrerCodeLu(c, true);
    }, place ? [icone("coche", "coche")] : c.place === "refused" ? [] : undefined);
    /** @type {HTMLButtonElement} */ (li.firstChild).disabled = c.place !== "waiting";
    return li;
  }));
  montrer("totp-export");
  return true;
}

/** Everything is placed and read: back to the list. @param {string} fait  What was just done. */
async function apresCompte(fait) {
  await relireExport();
  const ex = exportLu;
  if (ex && (ex.read < ex.count || ex.accounts.some((c) => c.place === "waiting"))) {
    await montrerExport();
    annoncer(fait, 6000);
    return;
  }
  const n = ex ? ex.accounts.filter((c) => c.place === "placed").length : 0;
  await quitterExport();
  await afficherListe();
  annoncer(tp("totp.exportDone", n), 8000);
}

async function quitterExport() {
  exportLu = null;
  clearTimeout(codeLuMinuteur);
  oublierCodeLu();
  await invoke("totp_qr_cancel").catch(() => {});
}

/** One new secret for each account left, all in one locker. */
function toutCreer() {
  if (reponse || !exportLu) return;
  const restent = exportLu.accounts.filter((c) => c.place === "waiting");
  reponse = true;
  void (async () => {
    let n = 0;
    try {
      const locker = await choisirCasier(t("totp.exportAll"));
      if (!locker) return;
      for (const c of restent) {
        await invoke("totp_qr_create", { request: c.request, title: nomCode(c), locker });
        n += 1;
      }
      await apresCompte(tp("totp.exportDone", n));
    } catch (e) {
      // The ones already created are marked so: nothing is created twice.
      signaler(e);
      if (n > 0) await relireExport().then(montrerExport).catch(() => {});
    } finally {
      reponse = false;
    }
  })();
}

$("totp-export-retour").addEventListener("click", () => {
  const n = exportLu?.accounts.filter((c) => c.place === "waiting").length ?? 0;
  void quitterExport();
  void afficherListe();
  if (n > 0) annoncer(tp("totp.exportDropped", n), 6000);
});

/** Locked meanwhile: the vault is opened first, and what was read still waits.
 * @param {unknown} e @param {string} texte */
function demanderOuverture(e, texte) {
  annoncer(message(e));
  if (etat) etat.state = "locked";
  codeLu = null;
  montrer("ouverture");
  $("ouverture-totp").textContent = texte;
  $("ouverture-totp").hidden = false;
}

/** The locker of a new secret; asked only when there are several. @param {string} titre
 * @returns {Promise<string | null>} */
async function choisirCasier(titre) {
  const choix = casiers.map((c) => ({ valeur: c.id, titre: c.name, sousTitre: portee(c.id), marque: marqueCasier(c.id) }));
  return choix.length === 1 ? choix[0].valeur : choisirFeuille(titre, t("add.lockerHelp"), choix, "");
}

/** @param {{ request: number, issuer: string | null, account: string | null }} lu @param {boolean} nouveau  Otherwise what was searched stays. */
async function montrerCodeLu(lu, nouveau) {
  $("ouverture-totp").hidden = true;
  $("totp-qr-titre").textContent = t("totp.qrTitle", { name: nomCode(lu) });
  const compte = lu.issuer ? lu.account : null;
  $("totp-qr-compte").textContent = compte ?? "";
  $("totp-qr-compte").hidden = !compte;
  if (nouveau) input("totp-qr-recherche").value = "";
  // The whole list first: the suggestions come from it, and the names of the lockers.
  try {
    const liste = await invoke("list_secrets", { query: null });
    if (codeLu?.request !== lu.request) return;
    entrees = liste.entries;
    casiers = liste.lockers;
  } catch (e) {
    demanderOuverture(e, exportLu ? t("totp.exportUnlock") : t("totp.qrUnlock", { name: nomCode(lu) }));
    return;
  }
  const possibles = entrees.filter(porteTotp);
  // Read from the screen of a secret: that one comes first.
  const pour = possibles.find((e) => e.id === totpPour?.id && e.locker === totpPour?.locker);
  const proches = rapprocher(possibles, lu).filter((e) => e !== pour);
  const suggestions = pour ? [pour, ...proches] : proches;
  $("totp-qr-suggestions").replaceChildren(...suggestions.map((e) => ligneSecret(e, choisirPourCode)));
  $("totp-qr-creer").replaceChildren(ligne(tuile("tuile-type", icone("plus")), t("totp.qrCreate"), "", creerPourCode));
  $("totp-qr-proches").hidden = suggestions.length === 0;
  montrer("totp-qr");
  await chercherPourCode();
}

async function chercherPourCode() {
  const mien = ++tourTotpQr;
  const recherche = input("totp-qr-recherche").value.trim();
  /** @type {Entree[]} */
  let trouves = [];
  // Nothing close: the whole list, to choose from.
  if (recherche || $("totp-qr-proches").hidden) {
    try {
      trouves = (await invoke("list_secrets", { query: recherche || null })).entries.filter(porteTotp);
    } catch (e) {
      if (mien === tourTotpQr) annoncer(message(e));
      return;
    }
    if (mien !== tourTotpQr) return;
  }
  $("totp-qr-resultats").replaceChildren(...trouves.map((e) => ligneSecret(e, choisirPourCode)));
  $("totp-qr-aucun").hidden = !recherche || trouves.length > 0;
}

$("totp-qr-recherche").addEventListener("input", () => {
  clearTimeout(totpQrMinuteur);
  totpQrMinuteur = setTimeout(() => void chercherPourCode(), 200);
});

/** An answer to the QR code is on its way, or waits for a sheet. */
let reponse = false;

/** Runs an answer to the QR code, one at a time. @param {() => Promise<{ locker: string, id: string } | null>} f */
async function repondreCode(f) {
  if (reponse) return;
  reponse = true;
  try {
    const ou = await f();
    if (!ou) return;
    const [nom, deLExport] = [codeLu ? nomCode(codeLu) : "", exportLu?.accounts.some((c) => c.request === codeLu?.request)];
    oublierCodeLu();
    totpPour = null;
    if (deLExport) {
      await apresCompte(t("totp.exportOne", { name: nom }));
      return;
    }
    await afficherListe();
    // The site asks for a first code to finish: it is shown at once.
    const e = entrees.find((x) => x.id === ou.id && x.locker === ou.locker);
    if (e) afficherDetail(e);
    annoncer(t("totp.added"), 6000);
  } catch (e) {
    signaler(e);
  } finally {
    reponse = false;
  }
}

/** @param {Entree} e */
function choisirPourCode(e) {
  const lu = codeLu;
  if (!lu) return;
  const target = { locker: e.locker, id: e.id };
  void repondreCode(async () => {
    let replace = false;
    try {
      await invoke("totp_code", { target });
      // One is there: it would stop working, and the site may still ask for it.
      if (!(await confirmer(t("totp.replaceTitle"), t("totp.replaceText", { title: e.title }), t("totp.replace")))) return null;
      replace = true;
    } catch (err) {
      if (!(err && typeof err === "object" && "code" in err && err.code === "not_found")) throw err;
    }
    await invoke("totp_qr_set", { request: lu.request, target, replace });
    return target;
  });
}

function creerPourCode() {
  const lu = codeLu;
  if (!lu) return;
  void repondreCode(async () => {
    const locker = await choisirCasier(t("totp.qrCreate"));
    if (!locker) return null;
    return invoke("totp_qr_create", { request: lu.request, title: nomCode(lu), locker });
  });
}

$("totp-qr-retour").addEventListener("click", () => {
  const deLExport = exportLu?.accounts.some((c) => c.request === codeLu?.request);
  oublierCodeLu();
  totpPour = null;
  if (deLExport) {
    void montrerExport();
    return;
  }
  void invoke("totp_qr_cancel").catch(() => {});
  void afficherListe();
});

/** Counts what is asked to be shown: an answer that comes after the field was sealed again, or
 * after the sheet closed, is dropped. */
let tourVoir = 0;

function masquer() {
  tourVoir += 1;
  const b = $("detail-afficher");
  $("detail-mdp").textContent = "••••••••••••";
  $("detail-mdp").classList.remove("valeur-note");
  b.setAttribute("aria-pressed", "false");
  b.setAttribute("aria-label", (courant && SCELLES[courant.secret_type]?.voir()) ?? t("detail.show"));
  changerIcone(b, "oeil");
}

$("detail-afficher").addEventListener("click", async () => {
  const scelle = courant ? SCELLES[courant.secret_type] : undefined;
  if (!courant || !scelle) return;
  const b = $("detail-afficher");
  if (b.getAttribute("aria-pressed") === "true") {
    masquer();
    return;
  }
  const mien = ++tourVoir;
  try {
    const v = await invoke("reveal_field", { target: { locker: courant.locker, id: courant.id }, field: scelle.champ });
    if (mien !== tourVoir) return;
    $("detail-mdp").textContent = v;
    $("detail-mdp").classList.toggle("valeur-note", scelle.champ === "notes");
    b.setAttribute("aria-pressed", "true");
    b.setAttribute("aria-label", scelle.cacher());
    changerIcone(b, "oeil-barre");
    fiche.mesurer();
  } catch (e) {
    annoncer(message(e));
  }
});

/** @type {Map<HTMLElement, number>} */
const copieMinuteurs = new Map();

/** @param {"username" | "password" | "notes" | "totp"} field @param {HTMLElement} b */
function copier(field, b) {
  return copierPar(b, (target) => (field === "totp" ? invoke("totp_copy", { target }) : invoke("copy_field", { target, field })));
}

/** Copies from the open sheet. @param {HTMLElement} b @param {(target: { locker: string, id: string }) => Promise<number>} demande */
async function copierPar(b, demande) {
  if (!courant) return;
  try {
    const delai = await demande({ locker: courant.locker, id: courant.id });
    // The button itself says it worked: a check for a moment, then the copy icon again.
    b.classList.add("copie");
    changerIcone(b, "coche");
    clearTimeout(copieMinuteurs.get(b));
    copieMinuteurs.set(b, setTimeout(() => {
      b.classList.remove("copie");
      changerIcone(b, "copier");
    }, 1600));
    annoncer(t("detail.copied", { s: delai }));
  } catch (e) {
    annoncer(message(e));
  }
}

$("detail-copier-identifiant").addEventListener("click", () => copier("username", $("detail-copier-identifiant")));
$("detail-copier-mdp").addEventListener("click", () => {
  if (courant?.secret_type === PROFIL) {
    void copierProfil("address", $("detail-copier-mdp"));
    return;
  }
  const scelle = courant ? SCELLES[courant.secret_type] : undefined;
  if (scelle) void copier(scelle.champ, $("detail-copier-mdp"));
  else if (courant?.secret_type === TOTP) void copier("totp", $("detail-copier-mdp"));
});
$("detail-copier-totp").addEventListener("click", () => copier("totp", $("detail-copier-totp")));

// ---- New login -----------------------------------------------------------------------

$("ajout-retour").addEventListener("click", () => {
  input("ajout-mdp").value = "";
  void afficherListe();
});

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
        locker: lieuAjout?.locker ?? null,
        folder: lieuAjout?.folder ?? null,
      },
    });
    input("ajout-mdp").value = "";
    annoncer(t("add.saved"));
    await afficherListe();
  });
});

// ---- Sheet: one choice among a few --------------------------------------------------------

/** `refus`: shown, with the reason under it, but not to be chosen.
 * @typedef {{ valeur: string, titre: string, sousTitre: string, marque: Node, refus?: boolean }} Option */

/** The value chosen on a sheet once it is closed, or null: another sheet may open then.
 * @param {string} titre @param {string} aide @param {Option[]} options @param {string} actuelle
 * @returns {Promise<string | null>} */
const choisirFeuille = (titre, aide, options, actuelle) =>
  new Promise((repondre) => {
    /** @type {string | null} */
    let choix = null;
    ouvrirFeuille(titre, aide, options, actuelle, (v) => (choix = v));
    $("feuille").addEventListener("feuille-fermee", () => repondre(choix), { once: true });
  });

/** @param {string} titre @param {string} aide @param {Option[]} options @param {string} actuelle
 * @param {(valeur: string) => void} choisir */
function ouvrirFeuille(titre, aide, options, actuelle, choisir) {
  $("feuille-titre").textContent = titre;
  $("feuille-aide").textContent = aide;
  const ul = $("feuille-liste");
  ul.replaceChildren();
  for (const o of options) {
    const choisi = o.valeur === actuelle;
    // The chosen one carries a check where the others have nothing.
    const li = ligne(o.marque, o.titre, o.sousTitre, () => {
      choisir(o.valeur);
      feuille.fermer();
    }, choisi ? [icone("coche", "coche")] : []);
    const b = /** @type {HTMLButtonElement} */ (li.firstChild);
    b.setAttribute("role", "option");
    b.setAttribute("aria-selected", String(choisi));
    b.disabled = !!o.refus;
    ul.append(li);
  }
  feuille.ouvrir(ul.querySelector('[aria-selected="true"]') ?? ul.querySelector("button:not(:disabled)"));
}

// ---- Settings: fingerprint, autofill -------------------------------------------------

async function afficherSaisie() {
  const bouton = /** @type {HTMLButtonElement} */ ($("saisie-activer"));
  try {
    const s = await invoke("autofill_state");
    $("saisie-etat").textContent = !s.supported
      ? t("settings.autofillUnsupported")
      : s.enabled
        ? t("settings.autofillOn")
        : t("settings.autofillOff");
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
    annoncer(t("settings.fingerprintAdded"));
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
  $("suppression-titre").textContent = etat.alias ? t("erase.titleAlias", { alias: etat.alias }) : t("erase.title");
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
  confirmer.textContent = t("erase.countdown", { n: reste });
  clearInterval(decompte);
  decompte = setInterval(() => {
    reste -= 1;
    if (reste > 0) {
      confirmer.textContent = t("erase.countdown", { n: reste });
      return;
    }
    clearInterval(decompte);
    confirmer.textContent = t("erase.confirm");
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
      throw { message: t("erase.failed", { error: message(e) }) };
    }
    quitterSuppression();
    oublierListe();
    synchronise = false;
    annoncer(t("erase.done"));
    await demarrer();
  });
}

$("form-suppression").addEventListener("submit", (ev) => {
  ev.preventDefault();
  const mdp = input("suppression-mdp").value;
  if (!mdp) {
    erreur($("form-suppression"), { message: t("erase.enterPassword") });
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
  const visible = document.visibilityState === "visible";
  // Not while joining: the user leaves the application to copy the link. Nor while naming one
  // more vault, for the same reason. Nor under the fingerprint prompt of an erasure: its
  // refusal stays on screen. Only a link received meanwhile is looked for (ADR 0098).
  if (["rejoindre", "nouveau", "suppression"].some((e) => !$(`ecran-${e}`).hidden)) {
    if (visible) void recevoirTotp().then((pris) => pris || recevoirLien());
    return;
  }
  // Nor on the organisation, whose fingerprint is read in another application, unless the
  // vault locked meanwhile.
  if (!$("ecran-organisation").hidden) {
    if (visible) void reprendreOrganisation();
    return;
  }
  if (visible) demarrer();
  else masquer();
});

// A link opened beside Hirzla (split screen) gives it the focus without hiding it first.
window.addEventListener("focus", () => void recevoirTotp().then((pris) => pris || recevoirLien()));

demarrer();
