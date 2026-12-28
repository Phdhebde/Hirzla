// Screenshots of the main screens in both themes, against the fake core of
// tests/mock-core.js, with Playwright (not a dependency of the project: install it or use a
// global installation, e.g. `NODE_PATH="$(npm root -g)" node scripts/captures.mjs DIR`; set
// CHROME_PATH to use an installed Chrome or Chromium instead of Playwright's own).
// Also checks that every screen loads without a script error and that the keyboard reaches
// the main controls.
import { createRequire } from "node:module";
import { createServer } from "node:http";
import { readFile } from "node:fs/promises";
import { mkdirSync, readFileSync } from "node:fs";
import { extname, join, normalize, dirname } from "node:path";
import { fileURLToPath } from "node:url";

const require = createRequire(import.meta.url);
const { chromium } = require("playwright");

const here = dirname(fileURLToPath(import.meta.url));
const ui = join(here, "..", "ui");
const mock = await readFile(join(here, "..", "tests", "mock-core.js"), "utf8");
const out = process.argv[2] || join(here, "..", "captures");
mkdirSync(out, { recursive: true });
// Optional second argument: "self", "serveur", "gouvernance" or "coffres" to take only the screens of
// one part (the checks of the others are then skipped too).
const only = process.argv[3] || "";
// Optional third argument: "clair" or "sombre", to run the two themes side by side.
const themes = process.argv[4] ? [process.argv[4]] : ["clair", "sombre"];

const TYPES = { ".html": "text/html", ".css": "text/css", ".js": "text/javascript", ".svg": "image/svg+xml", ".ttf": "font/ttf" };
const server = createServer(async (req, res) => {
  const path = normalize(decodeURIComponent(new URL(req.url, "http://x").pathname)).replace(/^([/\\])+/, "");
  if (path === "favicon.ico") {
    // Asked by a full Chrome (CHROME_PATH), not by the application's web view.
    res.writeHead(204).end();
    return;
  }
  const file = join(ui, path || "index.html");
  if (!file.startsWith(ui)) {
    res.writeHead(403).end();
    return;
  }
  try {
    const body = await readFile(file);
    // The same policy as tauri.conf.json, minus the Tauri IPC origins.
    res.writeHead(200, {
      "content-type": TYPES[extname(file)] || "application/octet-stream",
      "content-security-policy":
        "default-src 'none'; script-src 'self'; style-src 'self'; font-src 'self'; img-src 'self'; connect-src 'none'; base-uri 'none'; form-action 'none'; frame-ancestors 'none'; object-src 'none'",
    });
    res.end(body);
  } catch {
    res.writeHead(404).end();
  }
});
await new Promise((r) => server.listen(0, "127.0.0.1", r));
const base = `http://127.0.0.1:${server.address().port}/index.html`;

const browser = await chromium.launch(process.env.CHROME_PATH ? { executablePath: process.env.CHROME_PATH } : {});
const errors = [];
const shots = [];

/** The page in use: on a failure, what it shows helps more than the stack. */
let current;
process.on("uncaughtException", async (e) => {
  console.error(e.message, e.stack?.match(/captures\.mjs:\d+/g)?.pop());
  for (const m of errors) console.error(m);
  await current?.screenshot({ path: join(out, `echec-${only || "tout"}-${themes[0]}.png`) }).catch(() => {});
  process.exit(1);
});

async function page(theme, state, server, vaults) {
  const context = await browser.newContext({
    viewport: { width: 1280, height: 800 },
    deviceScaleFactor: 2,
    colorScheme: theme === "sombre" ? "dark" : "light",
    locale: "fr-FR",
  });
  const p = await context.newPage();
  // The fake core answers at once: a wait that lasts is a failure.
  p.setDefaultTimeout(8000);
  current = p;
  p.on("pageerror", (e) => errors.push(`${theme}/${state}: ${e.message}`));
  p.on("console", (m) => {
    if (m.type() === "error") errors.push(`${theme}/${state}: ${m.text()}`);
  });
  p.on("request", (r) => {
    if (!r.url().startsWith("http://127.0.0.1")) errors.push(`requête externe : ${r.url()}`);
  });
  await p.addInitScript(`window.__HIRZLA_MOCK__ = ${JSON.stringify({ state, server, vaults })};`);
  await p.addInitScript(mock);
  await p.goto(base);
  await p.evaluate(() => document.fonts.ready);
  return p;
}

/** Shows a place or a page with its shortcut. */
const keys = { lockers: "Alt+KeyC", all: "Alt+KeyT", trash: "Alt+KeyB", settings: "ControlOrMeta+Comma" };

/** Selects a secret in the list of all secrets. */
async function pick(p, id) {
  await p.keyboard.press(keys.all);
  await p.click(`[id^='opt-'][id*='${id}']`);
}

async function shot(p, name, theme) {
  await p.waitForTimeout(250);
  // The open vault scrolls inside its columns, never as a whole page.
  const beyond = await p.evaluate(() => (document.querySelector("#ecran-coffre:not([hidden])") ? document.scrollingElement.scrollHeight - innerHeight : 0));
  if (beyond > 0) errors.push(`${theme}/${name}: la page entière défile de ${beyond} px`);
  const file = join(out, `${name}-${theme}.png`);
  await p.screenshot({ path: file });
  shots.push(file);
}

for (const theme of only && only !== "self" ? [] : themes) {
  // First launch.
  // Onboarding: welcome, master password, recovery kit, first secrets, then the list.
  let p = await page(theme, "absent");
  await p.waitForSelector("#ecran-creation:not([hidden]) [data-etape='bienvenue']:not([hidden])");
  await shot(p, "01-bienvenue", theme);
  await p.click("#parcours-commencer");
  await p.waitForSelector("[data-etape='mot-de-passe']:not([hidden])");
  await p.keyboard.type("cheval agrafe batterie");
  await shot(p, "01b-creation-du-coffre", theme);
  await p.fill("#creation-confirmation", "cheval agrafe batterie");
  await p.click("#form-creation button[type=submit]");
  await p.waitForSelector("[data-etape='reprendre']:not([hidden])");
  await shot(p, "01c-reprendre-ses-mots-de-passe", theme);
  await p.click("#parcours-ouvrir");
  await p.waitForSelector("#vue-secrets:not([hidden]) #liste-secrets [role=option]");
  await shot(p, "01d-nouveau-coffre", theme);
  // The recovery kit is offered in the sidebar until it is made.
  await p.click("#nav-kit");
  await p.waitForSelector("#vue-kit:not([hidden]) #kit-avant");
  await shot(p, "01e-kit", theme);
  await p.click("#kit-creer");
  await p.waitForSelector("#kit-apres:not([hidden])");
  await p.waitForSelector("#nav-kit", { state: "hidden" });
  await shot(p, "01f-kit-cree", theme);
  await p.click("#kit-fermer");
  await p.waitForSelector("#vue-secrets:not([hidden])");
  await p.close();

  // A vault that exists elsewhere: created here first, then the server to join.
  p = await page(theme, "absent");
  await p.click("#parcours-existant");
  await p.waitForSelector("[data-etape='existant']:not([hidden])");
  await shot(p, "01g-coffre-existant", theme);
  await p.click("#parcours-serveur");
  await p.fill("#creation-mdp", "cheval agrafe batterie");
  await p.fill("#creation-confirmation", "cheval agrafe batterie");
  await p.click("#form-creation button[type=submit]");
  await p.waitForSelector("#vue-serveur:not([hidden])");
  await p.close();

  // Unlock, with a refused password.
  p = await page(theme, "locked");
  await p.waitForSelector("#ecran-deverrouillage:not([hidden])");
  await p.keyboard.type("mauvais mot de passe");
  await p.keyboard.press("Enter");
  await p.waitForSelector("#deverrouillage-erreur:not([hidden])");
  await shot(p, "02-deverrouillage", theme);

  // Open the vault with the keyboard only.
  await p.keyboard.type("démonstration");
  await p.keyboard.press("Enter");
  await p.waitForSelector("#ecran-coffre:not([hidden])");
  // The vault opens on all the secrets, the search has the focus.
  await p.waitForSelector("#vue-secrets:not([hidden]) #fiche-contenu:not([hidden])");
  await p.waitForFunction(() => document.activeElement?.id === "recherche");
  await shot(p, "02b-accueil", theme);
  // Enter copies the password and says so.
  await p.keyboard.press("Enter");
  await p.waitForSelector("#fiche-copie-reste:not([hidden])");
  await shot(p, "02c-mot-de-passe-copie", theme);
  // Into the first locker, then down to its first secret, from the keyboard only.
  await p.keyboard.press(keys.lockers);
  await p.waitForSelector("#vue-secrets.en-tableau #liste-secrets [aria-selected=true]");
  await p.keyboard.press("ArrowRight");
  await p.waitForFunction(() => document.querySelector("#liste-titre").textContent === "Personnel");
  // Three folders come first.
  for (let i = 0; i < 3; i++) await p.keyboard.press("ArrowDown");
  await p.waitForSelector("#fiche-contenu:not([hidden])");
  await shot(p, "03-liste-et-fiche", theme);

  // Reveal the password (timed) — the first "Révéler" button of the record.
  await p.click("#fiche-champs button[aria-label^='Révéler : mot de passe']");
  await p.waitForSelector("#fiche-champs .etat-ouvert");
  await shot(p, "04-secret-revele", theme);

  // Search.
  await p.keyboard.press(keys.lockers);
  await p.keyboard.press("ControlOrMeta+KeyF");
  await p.keyboard.type("routeur");
  await p.waitForFunction(() => document.querySelectorAll("#liste-secrets [role=option]").length === 1);
  await shot(p, "05-recherche", theme);
  // A secret without notes: no "Notes" row, so nothing to reveal or copy there.
  await p.waitForSelector("#fiche-champs button[aria-label^='Révéler : mot de passe']");
  if (await p.$("#fiche-champs button[aria-label^='Révéler : notes']")) {
    errors.push(`${theme} : la fiche d'un secret sans notes propose de les révéler`);
  }
  await p.keyboard.press("Escape");
  if ((await p.inputValue("#recherche")) !== "") errors.push(`${theme} : Échap ne vide pas la recherche`);
  // A typing mistake: the near secret is offered apart, and Enter copies nothing until it is chosen.
  await p.keyboard.type("routuer");
  await p.waitForFunction(() => document.querySelector("#liste-secrets .groupe")?.textContent === "Vouliez-vous dire");
  if (await p.$("#liste-secrets [aria-selected=true]")) errors.push(`${theme} : une suggestion est choisie d'office`);
  await shot(p, "05-recherche-suggestion", theme);
  await p.keyboard.press("ArrowDown");
  await p.waitForSelector("#liste-secrets [aria-selected=true]");
  await p.keyboard.press("Escape");

  // Clearing the notes of a secret in edit mode: an explicit choice, then no "Notes" row.
  await pick(p, "00000000000000000000000000000004");
  await p.waitForSelector("#fiche-champs button[aria-label^='Révéler : notes']");
  await p.click("#fiche-modifier");
  await p.waitForSelector("#dialogue-secret[open] #secret-notes-effacer-case:not([hidden])");
  await p.check("#secret-notes-effacer");
  await p.click("#secret-enregistrer");
  await p.waitForSelector("#dialogue-secret:not([open])", { state: "attached" });
  await p.waitForFunction(
    () => document.getElementById("fiche-champs")?.textContent?.includes("Identifiant") &&
      !document.querySelector("#fiche-champs button[aria-label^='Révéler : notes']"),
  );

  // Actions on the line chosen, then every command, from the keyboard.
  await p.keyboard.press("ControlOrMeta+KeyK");
  await p.waitForSelector("#panneau-actions[open]");
  await shot(p, "05b-actions", theme);
  await p.keyboard.type("verr");
  await p.waitForFunction(() => document.querySelectorAll("#panneau-actions-liste [role=option]").length === 1);
  await p.keyboard.press("Escape");
  await p.waitForSelector("#panneau-actions:not([open])", { state: "attached" });

  // A shortcut of one's own for this secret, then the page of shortcuts.
  await p.keyboard.press("ControlOrMeta+KeyK");
  await p.click("#panneau-actions-liste [role=option]:has-text('Attribuer un raccourci')");
  await p.waitForSelector("#dialogue-raccourci[open]");
  await p.keyboard.press("Alt+Shift+KeyR");
  await shot(p, "05c-attribuer-un-raccourci", theme);
  if (await p.evaluate(() => document.querySelector("#dialogue-raccourci").open)) await p.keyboard.press("Escape");
  await p.keyboard.press("ControlOrMeta+Shift+KeyK");
  await p.waitForSelector("#reglages-raccourcis:not([hidden]) .raccourcis li");
  await shot(p, "05d-raccourcis", theme);
  // The first Escape leaves the search field, the second one the settings.
  await p.keyboard.press("Escape");
  await p.keyboard.press("Escape");
  await p.waitForSelector("#vue-secrets:not([hidden])");

  // What can be added; with a single vault, its name opens nothing.
  if (!(await p.isDisabled("#bouton-coffre"))) errors.push(`${theme} : le nom d'un coffre seul ouvre un menu`);
  await p.click("#bouton-nouveau");
  await p.waitForSelector("#panneau-ajouter[open]");
  await shot(p, "05e-ajouter", theme);
  await p.click("#panneau-ajouter-liste [role=option]:has-text('SFTP')");
  await p.waitForSelector("#dialogue-secret[open] #secret-hote", { state: "visible" });
  await p.keyboard.press("Escape");
  await p.waitForSelector("#dialogue-secret:not([open])", { state: "attached" });

  // A right click opens « Plus » at the pointer, narrowed by its field; a double click copies.
  const line = await p.locator("#liste-secrets [role=option]").first().boundingBox();
  await p.mouse.click(line.x + 160, line.y + 20, { button: "right" });
  await p.waitForSelector("#panneau-fiche[open]");
  await shot(p, "05f-clic-droit", theme);
  const corner = await p.$eval("#panneau-fiche", (e) => [e.offsetLeft, e.offsetTop]);
  if (Math.abs(corner[0] - line.x - 160) > 1 || Math.abs(corner[1] - line.y - 20) > 1) errors.push(`${theme} : le menu ne s'ouvre pas au pointeur : ${corner}`);
  if (!(await p.locator("#panneau-fiche-liste [role=option]").last().getAttribute("class")).includes("action-danger")) errors.push(`${theme} : la corbeille n'est pas en dernier`);
  await p.keyboard.type("hist");
  await p.waitForFunction(() => document.querySelectorAll("#panneau-fiche-liste [role=option]").length === 1);
  await p.keyboard.press("Escape");
  await p.waitForSelector("#panneau-fiche:not([open])", { state: "attached" });

  // New secret.
  await p.keyboard.press("ControlOrMeta+KeyN");
  await p.waitForSelector("#dialogue-secret[open]");
  // A password is proposed; it is for a plain password only.
  if (!(await p.inputValue("#secret-mdp"))) errors.push(`${theme} : aucun mot de passe proposé`);
  await shot(p, "06a-ajouter", theme);
  await p.keyboard.type("Compte EDF");
  await p.fill("#secret-identifiant", "m.durand@exemple.fr");
  await p.click("#secret-mdp-generer");
  await p.click("#secret-plus");
  await p.fill("#secret-urls", "https://particulier.edf.fr");
  await p.fill("#secret-etiquettes", "maison, énergie");
  await shot(p, "06-nouveau-secret", theme);
  await p.keyboard.press("Escape");

  // TOTP codes (ADR 0078): the code of a password, the record of a TOTP secret, then a
  // TOTP refused by the edit form before anything is written.
  await p.waitForSelector("#dialogue-secret:not([open])", { state: "attached" });
  await pick(p, "00000000000000000000000000000002");
  await p.waitForFunction(() => document.querySelector("#fiche-champs .code-totp")?.textContent === "287 082");
  if (!(await p.$("#fiche-champs button[aria-label^='Copier le code TOTP'], #fiche-champs [data-copie='totp']"))) {
    errors.push(`${theme} : la fiche d'un mot de passe avec TOTP ne propose pas de copier le code`);
  }
  await shot(p, "06h-code-totp", theme);
  // Other logins of the same account (ADR 0107): shown with their name, found by a search,
  // one of them made the main one, twice the same refused.
  await p.fill("#recherche", "06 12");
  await p.waitForFunction(() => document.querySelector("#liste-secrets [role=option]")?.textContent.includes("06 12 34 56 78"));
  await shot(p, "06j-identifiant-trouve", theme);
  await p.fill("#recherche", "");
  await pick(p, "00000000000000000000000000000002");
  await p.click("#fiche-modifier");
  await p.waitForSelector("#dialogue-secret[open]");
  await p.click("#secret-autre-ajouter");
  await p.keyboard.type("m.durand");
  await p.click("#secret-enregistrer");
  if (await p.isHidden("#secret-erreur")) errors.push(`${theme} : un identifiant en double est accepté`);
  await p.keyboard.press("ControlOrMeta+KeyA");
  await p.keyboard.type("client-204518");
  await p.keyboard.press("Shift+Tab");
  await p.keyboard.type("numéro client");
  await shot(p, "06k-autres-identifiants", theme);
  await p.click("#secret-autres > li:first-child .rendre-principal");
  if ((await p.inputValue("#secret-identifiant")) !== "06 12 34 56 78") errors.push(`${theme} : le principal ne change pas`);
  await p.click("#secret-enregistrer");
  await p.waitForSelector("#dialogue-secret:not([open])", { state: "attached" });
  await p.waitForFunction(() => {
    const rows = [...document.querySelectorAll("#fiche-champs .valeur-secrete")].map((e) => e.textContent);
    return ["06 12 34 56 78", "m.durand", "marie.durand@proton.me", "client-204518"].every((l, i) => rows[i] === l);
  });
  await shot(p, "06l-fiche-identifiants", theme);
  await pick(p, "00000000000000000000000000000019");
  await p.waitForFunction(() => document.querySelector("#fiche-champs .code-totp")?.textContent === "4091 7253");
  await shot(p, "06i-secret-totp", theme);
  await p.click("#fiche-modifier");
  await p.waitForSelector("#dialogue-secret[open] #secret-totp-effacer-case:not([hidden])");
  await p.fill("#secret-totp", "pas une clé");
  await p.click("#secret-enregistrer");
  await p.waitForSelector("#secret-erreur:not([hidden])");
  await shot(p, "06j-totp-refuse", theme);
  await p.keyboard.press("Escape");

  // Connections: the record of an SSH connection through a jump host, then an RDP one.
  await p.waitForSelector("#dialogue-secret:not([open])", { state: "attached" });
  await p.selectOption("#filtre-type", "connexion");
  await p.click("[id^='opt-'][id*='00000000000000000000000000000016']");
  await p.waitForSelector("#fiche-champs .chaine");
  await shot(p, "06b-connexion-ssh", theme);
  await p.click("[id^='opt-'][id*='00000000000000000000000000000017']");
  await p.waitForFunction(() => document.getElementById("fiche-champs")?.textContent?.includes("ATELIER"));
  await shot(p, "06c-connexion-rdp", theme);

  // Typing the RDP password into another application: the choice, then the warning that
  // names the application (ADR 0072).
  await p.click("#fiche-menu");
  await p.waitForSelector("#panneau-fiche[open]");
  await shot(p, "06k-menu-de-la-fiche", theme);
  await p.click("#panneau-fiche-liste [role=option]:has-text('Saisir dans une application')");
  await p.waitForSelector("#dialogue-saisie[open]");
  await shot(p, "06f-saisie-choix", theme);
  await p.click("#saisie-valider");
  await p.waitForSelector("#saisie-etape-avertissement:not([hidden])");
  await shot(p, "06g-saisie-avertissement", theme);
  await p.check("#saisie-ne-plus");
  await p.click("#saisie-valider");
  await p.waitForSelector("#dialogue-saisie:not([open])", { state: "attached" });

  // Changing how a connection signs in says what saving takes away, and takes it away.
  await pick(p, "00000000000000000000000000000016");
  await p.waitForFunction(() => document.getElementById("fiche-champs")?.textContent?.includes("sftp -J marie@bastion.atelier-durand.fr:2222 sauvegarde@10.20.0.14"));
  await p.click("#fiche-modifier");
  await p.waitForSelector("#dialogue-secret[open]");
  if (!(await p.isChecked("input[name='secret-auth'][value='both']"))) errors.push(`${theme} : mot de passe et clé ne sont pas « Les deux »`);
  await p.check("input[name='secret-auth'][value='key']");
  await p.waitForSelector("#secret-auth-avis:not([hidden])");
  await shot(p, "06l-connexion-par-cle", theme);
  await p.click("#secret-enregistrer");
  await p.waitForSelector("#dialogue-secret:not([open])", { state: "attached" });
  await p.waitForFunction(() => !document.getElementById("fiche-champs")?.textContent?.includes("Scellé") && document.getElementById("fiche-copier")?.textContent === "Copier la commande SSH");
  await shot(p, "06m-connexion-sans-mot-de-passe", theme);

  // From « Ajouter »: the short form of a connection.
  await p.click("#bouton-nouveau");
  await p.click("#panneau-ajouter [role=option]:has-text('SFTP')");
  await p.waitForSelector("#dialogue-secret[open]");
  if (await p.isVisible("#secret-rebond")) errors.push(`${theme} : le formulaire court montre le rebond`);
  await shot(p, "06n-ajouter-une-connexion", theme);
  await p.click("#secret-plus");
  if (!(await p.isVisible("#secret-rebond"))) errors.push(`${theme} : le rebond reste caché`);
  await p.keyboard.press("Escape");
  await p.waitForSelector("#dialogue-secret:not([open])", { state: "attached" });

  // A profile: the short form, everything it can hold, then its record.
  await p.click("#bouton-nouveau");
  await p.click("#panneau-ajouter [role=option]:has-text('Profil')");
  await p.waitForSelector("#dialogue-secret[open]");
  if (await p.isVisible("#profil-societe")) errors.push(`${theme} : le formulaire court montre la société`);
  await p.fill("#secret-titre", "Personnel");
  await p.fill("#profil-prenom", "Marie");
  await p.fill("#profil-nom", "Durand");
  await p.fill("#profil-mail", "marie.durand@exemple.fr");
  await p.fill("#profil-telephone", "+33 6 12 34 56 78");
  await p.fill("#profil-adresse", "12 rue des Lilas\nBâtiment B");
  await p.fill("#profil-code-postal", "01000");
  await p.fill("#profil-ville", "Bourg-en-Bresse");
  await p.selectOption("#profil-pays", "FR");
  await shot(p, "06o-nouveau-profil", theme);
  await p.click("#secret-plus");
  await p.fill("#profil-naissance", "1988-02-29");
  await p.fill("#profil-societe", "Atelier Durand");
  await shot(p, "06p-profil-complet", theme);
  await p.click("#secret-enregistrer");
  await p.waitForSelector("#dialogue-secret:not([open])", { state: "attached" });
  await p.waitForSelector("#fiche-champs dt:has-text('Prénom')");
  if (!(await p.textContent("#fiche-copier"))?.includes("adresse postale")) errors.push(`${theme} : la fiche ne propose pas l'adresse postale`);
  await shot(p, "06q-fiche-profil", theme);
  // Changed: only what the user touched is sent, and a detail is cleared by emptying it.
  await p.click("#fiche-modifier");
  await p.waitForSelector("#dialogue-secret[open]");
  if ((await p.inputValue("#profil-ville")) !== "Bourg-en-Bresse") errors.push(`${theme} : le profil n'est pas relu dans le formulaire`);
  await p.fill("#profil-telephone", "");
  await p.click("#secret-enregistrer");
  await p.waitForSelector("#dialogue-secret:not([open])", { state: "attached" });
  await p.waitForSelector("#fiche-champs dt:has-text('Téléphone')", { state: "detached" });

  // A new SSH connection, linked to a key of the vault and to a jump host.
  await p.keyboard.press("ControlOrMeta+KeyN");
  await p.waitForSelector("#dialogue-secret[open]");
  await p.click("#secret-plus");
  await p.check("input[name='secret-type'][value='ssh']");
  if (await p.inputValue("#secret-mdp")) errors.push(`${theme} : le mot de passe proposé passe dans une connexion`);
  await p.fill("#secret-titre", "Serveur web de préproduction");
  await p.fill("#secret-hote", "preprod.atelier-durand.fr");
  await p.fill("#secret-identifiant", "deploiement");
  await p.check("input[name='secret-auth'][value='key']");
  if (await p.isVisible("#secret-mdp")) errors.push(`${theme} : une connexion par clé demande un mot de passe`);
  await p.selectOption("#secret-cle", { index: 1 });
  await p.selectOption("#secret-rebond", { index: 1 });
  await shot(p, "06d-nouvelle-connexion-ssh", theme);

  // An existing SSH key, read from a file chosen with the system's file picker.
  await p.check("input[name='secret-type'][value='ssh_key']");
  await p.fill("#secret-titre", "");
  await p.click("#secret-fichier-choisir");
  await p.waitForSelector("#secret-fichier-nom.choisi");
  await shot(p, "06e-nouvelle-cle-ssh", theme);
  await p.keyboard.press("Escape");
  await p.waitForSelector("#dialogue-secret:not([open])", { state: "attached" });
  await p.selectOption("#filtre-type", "");

  // Generator.
  await p.keyboard.press("ControlOrMeta+KeyG");
  await p.waitForFunction(() => document.querySelector("#generateur-resultat").textContent.length > 0);
  await shot(p, "07-generateur", theme);
  await p.click("#generateur-modes [data-mode='passphrase']");
  await p.waitForFunction(() => document.querySelector("#generateur-resultat").textContent.includes("-"));
  await p.click("#generateur-lot");
  await p.waitForSelector("#generateur-lot-liste li");
  await shot(p, "07b-generateur-phrase-de-passe", theme);

  // Settings, then an import.
  await p.keyboard.press(keys.settings);
  await p.waitForSelector("#reglage-durcissement tr", { state: "attached" });
  await p.waitForFunction(() => document.querySelector("#recouvrement-etat").textContent !== "");
  await shot(p, "08-reglages", theme);
  await p.evaluate(() => document.querySelector("#reglages-poste").scrollIntoView({ block: "start" }));
  await shot(p, "08b-reglages-sur-ce-poste", theme);
  // Unlock methods: Windows Hello behind its toggle, then the warning (ADR 0075 § 4).
  await section(p, "reglages", "securite");
  await p.evaluate(() => document.querySelector("#reglages-methodes").scrollIntoView({ block: "start" }));
  await p.waitForSelector("#methodes-classiques:not([hidden])");
  if ((await p.locator("#methodes-ajouter button", { hasText: "Windows Hello" }).count()) !== 0) {
    errors.push(`${theme}: Windows Hello offered before the toggle`);
  }
  await shot(p, "08c-reglages-deverrouillage", theme);
  await p.click("#reglage-classiques");
  await p.waitForSelector("#dialogue-classiques[open]");
  if (!(await p.isDisabled("#classiques-autoriser"))) errors.push(`${theme}: enabled without the confirmation`);
  await p.check("#classiques-compris");
  await shot(p, "08d-autoriser-windows-hello", theme);
  await p.click("#classiques-autoriser");
  await p.waitForSelector("#dialogue-classiques:not([open])", { state: "attached" });
  await p.waitForSelector("#methodes-ajouter button:has-text('Windows Hello')");
  await section(p, "reglages", "effacement");
  await shot(p, "08e-reglages-suppression", theme);
  // A page opened from the settings comes back to them, on the same section.
  await section(p, "reglages", "donnees");
  await p.click("#import-ouvrir");
  await p.waitForSelector("#vue-import:not([hidden])");
  await p.click("#bouton-retour");
  await p.waitForSelector("#reglages-donnees:not([hidden])");
  await p.click("#import-ouvrir");
  await p.waitForSelector("#vue-import:not([hidden])");
  await section(p, "import", "bitwarden");
  await p.click("#import-source-bitwarden [data-import-csv]");
  await p.waitForSelector("#import-resultat:not([hidden])");
  await p.waitForTimeout(4200); // let the earlier announcement fade
  await shot(p, "09-import-csv", theme);

  // KeePass import: choose the base, refused password, then the report.
  await section(p, "import", "keepass");
  if (!(await p.isHidden("#import-resultat"))) errors.push(`${theme}: le compte rendu d'un import reste sur une autre provenance`);
  await p.click("#kdbx-choisir");
  await p.waitForFunction(() => document.querySelector("#kdbx-fichier").textContent.length > 0);
  await p.keyboard.type("faux");
  await p.keyboard.press("Enter");
  await p.waitForSelector("#kdbx-erreur:not([hidden])");
  await shot(p, "10-import-kdbx", theme);
  await p.keyboard.type("keepass");
  await p.keyboard.press("Enter");
  await p.waitForSelector("#import-resultat:not([hidden])");
  if (await p.inputValue("#kdbx-mdp")) errors.push(`${theme}: le mot de passe de la base reste saisi après l'import`);
  await shot(p, "11-import-kdbx-compte-rendu", theme);

  // Vault settings, password change and recovery kit.
  await p.keyboard.press(keys.settings);
  await p.waitForFunction(() => document.querySelector("#reglage-auto").value === "300");
  await section(p, "reglages", "securite");
  await shot(p, "12-reglages-du-coffre", theme);
  // Saved at once, with no button: the value is still there when the settings open again.
  await p.selectOption("#reglage-auto", "600");
  await p.waitForSelector(".annonce:has-text('Réglages du coffre enregistrés')");
  await p.keyboard.press(keys.all);
  await p.keyboard.press(keys.settings);
  await p.waitForFunction(() => document.querySelector("#reglage-auto").value === "600");
  await section(p, "reglages", "securite");
  await p.fill("#recouvrement-parts", "5");
  await p.fill("#recouvrement-seuil", "3");
  await p.click("#recouvrement-creer");
  await p.waitForSelector("#dialogue-confirmation[open]");
  await p.click("#confirmation-oui");
  await p.waitForSelector("#recouvrement-resultat:not([hidden])");
  await p.evaluate(() => document.querySelector("#reglages-recouvrement").scrollIntoView({ block: "start" }));
  await p.waitForTimeout(4200);
  await shot(p, "13-kit-de-recouvrement", theme);

  // History of a secret, then the trash.
  await p.keyboard.press(keys.all);
  await p.click("#liste-secrets [role=option]");
  await p.click("#fiche-menu");
  await p.click("#panneau-fiche-liste [role=option]:has-text('Historique')");
  await p.waitForSelector("#vue-historique:not([hidden]) #historique-liste [role=tab]");
  await p.keyboard.press("ArrowDown");
  await p.waitForSelector("#historique-version .bouton-principal");
  await p.click("#historique-version .bouton-icone");
  await p.waitForSelector("#historique-version .valeur-secrete:not(.valeur-masquee)");
  await shot(p, "14-historique", theme);
  await p.keyboard.press("Escape");
  await p.keyboard.press(keys.trash);
  await p.waitForFunction(() => document.querySelector("#liste-titre").textContent === "Corbeille");
  await p.click("#liste-secrets [role=option]");
  await p.waitForSelector("#fiche-restaurer:not([hidden])");
  await shot(p, "15-corbeille", theme);
  await p.click("#fiche-restaurer");
  await p.waitForSelector("#liste-vide:not([hidden])");

  // Several secrets at once, moved to a folder; then the trash, undone.
  await p.click("#nav-casiers button");
  await p.click("#liste-selection");
  for (const n of [0, 1]) await p.locator("#liste-secrets [role=option]:has(.case-lot)").nth(n).click();
  await p.waitForFunction(() => document.querySelector("#lot-titre").textContent.startsWith("2 "));
  await shot(p, "15d-plusieurs-secrets", theme);
  await p.click("#lot-deplacer");
  await p.waitForSelector("#dialogue-deplacer[open]");
  await p.locator("#deplacer-destinations label:not(.inactive)").first().click();
  await p.click("#deplacer-valider");
  await p.waitForSelector("#dialogue-deplacer:not([open])", { state: "attached" });
  await p.keyboard.press(keys.all);
  const live = await p.locator("#nav-tous-compte").textContent();
  await p.click("#liste-secrets [role=option]");
  await p.keyboard.press("ControlOrMeta+Backspace");
  await p.waitForFunction((n) => document.querySelector("#nav-tous-compte").textContent !== n, live);
  await shot(p, "15e-corbeille-annuler", theme);
  await p.click(".annonce-action");
  await p.waitForFunction((n) => document.querySelector("#nav-tous-compte").textContent === n, live);

  // Folders of a locker (ADR 0076): a folder shown, its actions, then moving it.
  await p.keyboard.press(keys.lockers);
  await p.keyboard.type("finances");
  await p.waitForSelector("#apercu:not([hidden]) #apercu-renommer:not([hidden])");
  await shot(p, "15b-dossier", theme);
  await p.keyboard.press("ArrowRight");
  await p.waitForFunction(() => document.querySelector("#liste-titre").textContent === "Finances");
  await p.keyboard.press("ArrowLeft");
  await p.click("#apercu-deplacer");
  await p.waitForSelector("#dialogue-dossier[open] #dossier-destination");
  await shot(p, "15c-deplacer-un-dossier", theme);
  await p.keyboard.press("Escape");

  // Lock: everything shown is wiped.
  await p.keyboard.press("ControlOrMeta+KeyL");
  await p.waitForSelector("#ecran-deverrouillage:not([hidden])");
  const leftovers = await p.evaluate(() => document.querySelectorAll("#liste-secrets li").length);
  if (leftovers !== 0) errors.push(`${theme}: la liste reste affichée après verrouillage`);

  // Open with the recovery kit.
  await p.waitForSelector("#lien-recouvrement:not([hidden])");
  await p.click("#lien-recouvrement");
  await p.waitForSelector("#dialogue-recouvrement[open]");
  await p.click("#recouvrement-choisir");
  await p.waitForSelector("#recouvrement-fichiers li");
  await p.fill("#recouvrement-mdp", "nouveau mot de passe maître");
  await p.fill("#recouvrement-confirmation", "nouveau mot de passe maître");
  await shot(p, "16-ouvrir-avec-le-kit", theme);
  await p.click("#recouvrement-ouvrir");
  await p.waitForSelector("#ecran-coffre:not([hidden])");
  await p.close();
}

/** Opens the server view. */
async function serverView(p) {
  await p.waitForSelector("#liste-secrets [role=option]", { state: "attached" });
  await p.keyboard.press("Alt+KeyS");
  await p.waitForSelector("#vue-serveur:not([hidden])");
  await p.waitForFunction(() => document.querySelector("#identite-membre").textContent.length > 0);
}

/** Shows a section of a page in sections. */
async function section(p, page, id) {
  await p.click(`#${page}-rubrique-${id}`);
  await p.waitForSelector(`#${page}-rubrique-${id}[aria-selected=true]`);
}

/** Opens a locker from the list of lockers. */
async function openLocker(p, n) {
  await p.keyboard.press(keys.lockers);
  await p.locator("#liste-secrets [role=option]:has(.avatar)").nth(n).click();
  await p.waitForSelector("#nav-casiers [aria-current=page]");
}

/** Waits for the announcements to fade. */
async function quiet(p) {
  await p.waitForFunction(() => document.querySelectorAll("#annonces .annonce").length === 0, null, { timeout: 15000 });
}

/** What a core answers for an organisation, with dates and names fit for a screenshot. */
function organisation() {
  const o = JSON.parse(readFileSync(new URL("../../../crates/hirzla-screens/tests/organisation.json", import.meta.url), "utf8"));
  const end = Date.UTC(2027, 2, 31, 21, 59);
  o.overview.not_after_ms = end;
  o.overview.alerts = o.overview.alerts.slice(0, 1);
  o.management.accounts.filter((a) => a.not_after_ms !== null).forEach((a) => (a.not_after_ms = Date.UTC(2026, 10, 1)));
  return o;
}

const SYNCED = { joined: true, verified: true, synced: true, lastSync: Date.UTC(2026, 10, 15, 13, 42) };

for (const theme of only && only !== "serveur" ? [] : themes) {
  // Self mode: join a server. An invitation fingerprint that does not match is refused.
  let p = await page(theme, "unlocked");
  await p.waitForSelector("#ecran-coffre:not([hidden])");
  if (!(await p.isHidden("#etat-serveur"))) errors.push(`${theme}: état du serveur affiché en mode Self`);
  await serverView(p);
  await p.click("#serveur-rejoindre summary");
  await p.fill("#rejoindre-adresse", "coffre.atelier-durand.fr");
  await p.click("#rejoindre-ac");
  await p.waitForFunction(() => document.querySelector("#rejoindre-ac-nom").textContent.length > 0);
  await shot(p, "17-rejoindre-un-serveur", theme);
  await p.fill("#rejoindre-empreinte", "AAAAA BBBBB CCCCC DDDDD");
  await p.click("#rejoindre-envoyer");
  await p.waitForSelector("#rejoindre-erreur:not([hidden])");
  await shot(p, "18-empreinte-inattendue", theme);

  // Without the fingerprint: it is shown, to compare out of band and type again.
  await p.fill("#rejoindre-empreinte", "");
  await p.click("#rejoindre-envoyer");
  await p.waitForSelector("#serveur-confirmer:not([hidden])");
  await p.waitForSelector("#bandeau-serveur:not([hidden])");
  await quiet(p);
  await shot(p, "19-confirmer-l-empreinte", theme);
  await p.fill("#confirmer-saisie", "m7qkx-r4pzd-2vnbt-l6wea");
  await p.click("#form-confirmer button[type=submit]");
  await p.waitForSelector("#serveur-connexion:not([hidden])");

  // First synchronisation: shared lockers arrive.
  await p.click("#connexion-synchroniser");
  await p.waitForSelector("#connexion-resultat:not([hidden])");
  await p.waitForSelector("#casiers-lignes li", { state: "attached" });
  await quiet(p);
  await shot(p, "20-serveur-synchronise", theme);

  // The devices of the member: this computer, the phone that joined, an old revoked one.
  await section(p, "serveur", "appareils");
  await p.waitForSelector("#appareils-lignes li");
  await shot(p, "20b-vos-appareils", theme);

  // The phone was stolen: revoked from its row, then the secrets it could read, to change.
  await p.click("#appareils-lignes li:nth-child(2) .bouton-danger");
  await p.waitForSelector("#dialogue-confirmation[open]");
  await p.click("#confirmation-oui");
  await p.waitForSelector("#appareils-a-changer:not([hidden])");
  await quiet(p);
  await shot(p, "20c-appareil-revoque", theme);
  await p.close();

  // Shared lockers in the list, distinguished; the record of one.
  p = await page(theme, "unlocked", SYNCED);
  await p.waitForSelector("#liste-secrets .marque-partage");
  // The table of the lockers: who is in them, what one may do there; its field narrows it.
  await p.click("#nav-casiers-titre");
  await p.waitForFunction(() => [...document.querySelectorAll("[data-personnes]")].every((e) => e.textContent !== ""));
  await shot(p, "20d-tous-les-casiers", theme);
  await p.fill("#casiers-filtre", "compta");
  if ((await p.$$("#liste-secrets [role=option]")).length !== 1) errors.push(`${theme} : le filtre des casiers ne filtre pas`);
  await p.fill("#casiers-filtre", "");
  await openLocker(p, 1);
  await p.waitForSelector("#liste-membres:not([hidden])");
  await p.click("#liste-secrets [role=option]:has(.tuile)");
  await p.waitForSelector("#fiche-contenu:not([hidden])");
  await shot(p, "21-casiers-partages", theme);

  // Moving a secret to a shared locker: who will read it, before anything is written (ADR 0103).
  await pick(p, "00000000000000000000000000000001");
  await p.click("#fiche-menu");
  await p.click("#panneau-fiche-liste [role=option]:has-text('Déplacer')");
  await p.waitForSelector("#dialogue-deplacer[open]");
  if (!(await p.isDisabled("#deplacer-destinations label:has-text('Comptabilité') input"))) errors.push(`${theme}: un casier en lecture seule accepte un secret`);
  await p.click("#deplacer-destinations label:has-text('Atelier')");
  await p.waitForSelector("#deplacer-consequence:not([hidden])");
  await shot(p, "21b-deplacer-vers-un-casier-partage", theme);
  await p.click("#deplacer-valider");
  await p.waitForSelector("#dialogue-deplacer:not([open])", { state: "attached" });
  await p.waitForFunction(() => document.querySelector("#fiche-lieu").textContent.startsWith("Atelier"));
  await openLocker(p, 1);

  // New secret: the locker can be chosen.
  await p.keyboard.press("ControlOrMeta+KeyN");
  await p.waitForSelector("#dialogue-secret[open] #secret-casier-champ:not([hidden])");
  await p.fill("#secret-titre", "Imprimante de l'atelier");
  await shot(p, "22-nouveau-secret-casier-partage", theme);
  await p.keyboard.press("Escape");

  // New shared locker.
  await p.keyboard.press("ControlOrMeta+KeyK");
  await p.keyboard.type("nouveau casier");
  await p.keyboard.press("Enter");
  await p.waitForSelector("#dialogue-casier[open]");
  await p.keyboard.type("Chantiers 2027");
  await shot(p, "23-nouveau-casier-partage", theme);
  await p.keyboard.press("Enter");
  await p.waitForSelector("#dialogue-casier", { state: "hidden" });
  await p.waitForFunction(() => document.querySelector("#liste-titre").textContent === "Chantiers 2027");

  // Members as the owner: every control enabled, except for the last owner.
  await openLocker(p, 1);
  await p.click("#liste-membres");
  await p.waitForSelector("#dialogue-membres[open] #membres-lignes tr");
  // Adding a member found by its display name: its fingerprint is compared once (ADR 0069).
  await p.fill("#ajout-recherche", "inès");
  await p.click("#ajout-chercher");
  await p.waitForSelector("#ajout-resultats li");
  await p.check("#ajout-resultats li:first-child input");
  await shot(p, "24-membres-proprietaire", theme);
  await p.click("#ajout-envoyer");
  await p.waitForSelector("#dialogue-empreinte[open]");
  await shot(p, "24b-comparer-l-empreinte", theme);
  await p.click("#dialogue-empreinte button[value='oui']");
  await p.waitForFunction(() => document.querySelectorAll("#membres-lignes tr").length === 5);
  await p.keyboard.press("Escape");

  // Members as a reader: disabled, with the reason.
  await openLocker(p, 2);
  await p.click("#liste-membres");
  await p.waitForSelector("#dialogue-membres[open] #membres-lignes tr");
  if (!(await p.evaluate(() => document.querySelector("#membres-ajout").disabled))) errors.push(`${theme}: un lecteur peut ajouter un membre`);
  await quiet(p);
  await shot(p, "25-membres-lecteur", theme);
  await p.keyboard.press("Escape");

  // Server unreachable at the next synchronisation.
  await p.evaluate(() => (window.__HIRZLA_MOCK_SERVER__.failSync = "server_unreachable"));
  await p.click("#bouton-synchroniser");
  await p.waitForSelector("#etat-serveur.etat-alerte");
  await serverView(p);
  await p.waitForSelector("#connexion-erreur:not([hidden])");
  await quiet(p);
  await shot(p, "26-serveur-injoignable", theme);
  await p.close();

  // Access lost to a locker.
  p = await page(theme, "unlocked", { ...SYNCED, lost: true });
  await p.waitForSelector("#bandeau-serveur:not([hidden])");
  await openLocker(p, 2);
  await p.waitForSelector("#liste-place:not([hidden])");
  await shot(p, "27-acces-perdu", theme);
  await p.close();

  // Suspect key log, and an alert about the member's own keys.
  p = await page(theme, "unlocked", {
    ...SYNCED,
    suspect: true,
    alerts: [{ kind: "unknown_device", index: 131, device: "77c2e0a9b1d34f5e6a7b8c9d0e1f2a3b" }],
  });
  await p.waitForSelector("#bandeau-serveur:not([hidden])");
  await serverView(p);
  await section(p, "serveur", "registre");
  await p.waitForSelector("#registre-alertes li");
  await shot(p, "28-registre-suspect", theme);
  // Sharing is refused while the log is suspect.
  await section(p, "serveur", "casiers");
  await p.click("#casiers-lignes li:first-child button:has-text('Membres')");
  await p.waitForSelector("#dialogue-membres[open] #membres-lignes tr");
  await p.click("#membres-ajout summary");
  await p.fill("#ajout-membre", "0d1c2b3a4f5e6d7c8b9a0f1e2d3c4b5a");
  await p.click("#ajout-envoyer");
  await p.waitForSelector("#membres-erreur:not([hidden])");
  await shot(p, "29-partage-refuse-registre-suspect", theme);
  await p.keyboard.press("Escape");

  // Lock: nothing of the server mode stays shown.
  await p.keyboard.press("ControlOrMeta+KeyL");
  await p.waitForSelector("#ecran-deverrouillage:not([hidden])");
  const left = await p.evaluate(() => document.querySelector("#identite-membre").textContent + document.querySelector("#casiers-lignes").childElementCount);
  if (left !== "0") errors.push(`${theme}: l'état du serveur reste affiché après verrouillage`);
  await p.close();
}

// Governance (ADR 0044 to 0048): invitation link, approvals, quarantine, frozen locker.
for (const theme of only && only !== "gouvernance" ? [] : themes) {
  // Join with an invitation link; an altered one is refused.
  let p = await page(theme, "unlocked");
  await p.waitForSelector("#ecran-coffre:not([hidden])");
  await serverView(p);
  const link =
    "hirzla-invitation:pQEBAngmaGlyemxhOi8vY29mZnJlLmF0ZWxpZXItZHVyYW5kLmZyOjc0NDMDWQK3LS0tLS1CRUdJTiBDRVJUSUZJQ0FURS0tLS0t" +
    "TUlJQjZqQ0NBVytnQXdJQkFnSVVSbWNkYjRxVjJ6RTdLeFhwTjNGaDlWYlRvT1V3Q2dZSUtvWkl6ajBFQXdNd0hqRWNNQm9HQTFVRUF3d1QiTTdRS1hSNFBaRDJWTkJUTDZXRUEi";
  await p.fill("#lien-saisie", link.slice(0, 60) + "XX" + link.slice(62));
  await p.click("#lien-envoyer");
  await p.waitForSelector("#lien-erreur:not([hidden])");
  await shot(p, "30-lien-d-invitation-altere", theme);
  await p.fill("#lien-saisie", link);
  await shot(p, "31-rejoindre-par-lien", theme);
  await p.click("#lien-envoyer");
  await p.waitForSelector("#serveur-connexion:not([hidden])");
  await p.close();

  // A senior owner: removing her takes approvals. Prepare the request from the members.
  p = await page(theme, "unlocked", { ...SYNCED, senior: true });
  await serverView(p);
  await section(p, "serveur", "casiers");
  await p.click("#casiers-lignes li:first-child button:has-text('Membres')");
  await p.waitForSelector("#dialogue-membres[open] #membres-lignes tr");
  await quiet(p);
  await shot(p, "32-membres-accord-requis", theme);
  await p.click("#membres-lignes tr:first-child button:has-text('pour le retirer')");
  await p.waitForSelector("#dialogue-accord-preparer[open]");
  await p.click("#preparer-envoyer");
  await p.waitForSelector("#preparer-resultat:not([hidden])");
  await quiet(p);
  await shot(p, "33-demande-preparee", theme);
  await p.keyboard.press("Escape");

  // Another owner signs a request received: inspect, then sign.
  await section(p, "serveur", "accords");
  await p.click("#serveur-accords summary");
  await p.click("#accords-signer");
  await p.waitForSelector("#dialogue-accord-signer[open]");
  await p.fill("#signer-saisie", "hirzla-demande:pGEBYQKCUGofDC6bjU8Xo8XgLSL6jBQAx7Kq3mZp9TfR2wVbN4cHdL8sJ6gYkE1uQ0oA5iX");
  await p.click("#signer-examiner");
  await p.waitForSelector("#signer-detail:not([hidden])");
  await shot(p, "34-examiner-une-demande", theme);
  await p.click("#signer-envoyer");
  await p.waitForSelector("#signer-resultat:not([hidden])");
  await quiet(p);
  await shot(p, "35-accord-signe", theme);
  await p.keyboard.press("Escape");

  // Back on the requester's side: add the approval, the quorum is met.
  await p.fill("#accord-ajout-saisie", "hirzla-accord:pGEBYQJQah8MLpuNTxejxeAtIvqMFFBkVt3Hq9ZpL2xR7wNcB6mJ4dK8sY1gE5uA0oQ");
  await p.click("#accord-ajout-envoyer");
  await p.waitForFunction(() => document.querySelector("#accords-lignes button.bouton-principal:not(:disabled)"));
  await quiet(p);
  await p.evaluate(() => document.querySelector("#accords-lignes").scrollIntoView({ block: "center" }));
  await shot(p, "36-accords-quorum-atteint", theme);
  await p.close();

  // Quarantine: two writes of a member removed meanwhile.
  p = await page(theme, "unlocked", { ...SYNCED, quarantine: true });
  await serverView(p);
  await section(p, "serveur", "casiers");
  await p.click("#casiers-lignes li:first-child button:has-text('en quarantaine')");
  await p.waitForSelector("#quarantaine:not([hidden]) #quarantaine-lignes li");
  await p.check("#quarantaine-lignes li:first-child input");
  await shot(p, "37-quarantaine", theme);
  // Escape: the lockers first, then the list of secrets.
  await p.focus("#quarantaine-retour");
  await p.keyboard.press("Escape");
  await p.waitForSelector("#casiers-bloc:not([hidden])");
  await p.keyboard.press("Escape");
  await p.waitForSelector("#vue-secrets:not([hidden])");
  await p.close();

  // A removal announced and withheld: writes frozen, alert, automatic synchronisation shown.
  p = await page(theme, "unlocked", {
    ...SYNCED,
    frozen: true,
    alerts: [{ kind: "withheld_removal", index: 152, device: null, locker: "0b3d5f7a9c1e2a4b6c8d0e2f4a6b8c0d" }],
  });
  await p.waitForSelector("#bandeau-serveur:not([hidden])");
  await serverView(p);
  await section(p, "serveur", "casiers");
  await shot(p, "38-casier-gele", theme);
  await p.close();

  // Requests carried by the server (ADR 0070): one to examine, one of mine waiting; then the
  // display name in the identity (ADR 0069).
  p = await page(theme, "unlocked", { ...SYNCED, mail: true });
  await serverView(p);
  await section(p, "serveur", "accords");
  await p.waitForSelector("#recues-lignes li");
  await p.waitForSelector("#compte-serveur:not([hidden])");
  await quiet(p);
  await shot(p, "39-demandes-a-examiner", theme);
  await p.click("#recues-lignes li:first-child button.bouton-principal");
  await p.waitForSelector("#dialogue-confirmation[open]");
  await shot(p, "40-signer-une-demande", theme);
  await p.click("#confirmation-oui");
  await p.waitForFunction(() => document.querySelectorAll("#recues-lignes li").length === 0);
  await quiet(p);
  await section(p, "serveur", "identite");
  await shot(p, "41-nom-affiche", theme);
  await p.close();

  // Organisation policy (ADR 0086): what applies, the accounts and the form of an owner, a
  // policy to approve, then the settings it greys out.
  const { overview, management, rules } = organisation();
  p = await page(theme, "unlocked", { ...SYNCED, organisation: { overview, management }, policyRequest: rules });
  await p.waitForSelector("#compte-serveur:not([hidden])");
  await p.keyboard.press("Alt+KeyO");
  await p.waitForSelector("#organisation .org-regles");
  const show = (id) =>
    p.evaluate((i) => {
      const node = document.querySelector(i);
      node.closest(".vue").scrollTop += node.getBoundingClientRect().top - 90;
    }, id);
  await shot(p, "50-organisation", theme);
  await section(p, "organisation", "comptes");
  await p.waitForSelector("#organisation .org-comptes");
  await shot(p, "51-organisation-comptes", theme);
  await section(p, "organisation", "politique");
  await p.selectOption("#organisation .org-reglages select >> nth=1", "1");
  await p.waitForSelector("#organisation .org-modifie:not([hidden])");
  await shot(p, "52-organisation-politique", theme);
  await p.click("#compte-serveur");
  await p.waitForSelector("#serveur-accords:not([hidden]) #recues-lignes li");
  await shot(p, "53-politique-a-approuver", theme);
  await p.keyboard.press(keys.settings);
  await section(p, "reglages", "securite");
  await p.waitForSelector("#reglage-auto-impose:not([hidden])");
  if (!(await p.isDisabled("#reglage-auto"))) errors.push(`${theme}: réglage imposé modifiable`);
  await shot(p, "54-reglages-imposes", theme);
  await p.close();
}

// Several vaults on one workstation (ADR 0085): the menu of vaults, the common search
// of the main list, and a locked vault shown while another one stays open.
for (const theme of only && only !== "coffres" ? [] : themes) {
  const vaults = [
    { alias: "Personnel", state: "unlocked" },
    {
      alias: "Atelier Durand",
      state: "unlocked",
      entries: [
        { locker: "0b3d5f7a9c1e2a4b6c8d0e2f4a6b8c0d", id: "00000000000000000000000000000009", kind: "password",
          title: "Routeur de l'atelier", username: "admin", hosts: ["10.20.0.1"], tags: [], favorite: false, trash: false },
      ],
    },
    { alias: "Client Mairie", state: "locked" },
  ];
  const p = await page(theme, "unlocked", undefined, vaults);
  await p.waitForSelector("#liste-secrets [role=option]");
  await p.waitForFunction(() => document.querySelector("#coffre-nom").textContent === "Personnel");
  await p.click("#bouton-coffre");
  await p.waitForSelector("#panneau-coffre[open]");
  if ((await p.$$("#panneau-coffre-liste .action:has(.forme)")).length !== 3) errors.push(`${theme} : le menu ne montre pas les trois coffres`);
  if (!(await p.textContent("#panneau-coffre-liste [aria-current='true']")).includes("Personnel")) {
    errors.push(`${theme} : le coffre affiché n'est pas marqué dans le menu`);
  }
  await shot(p, "42-plusieurs-coffres", theme);
  await p.keyboard.press("Escape");

  // Common search: the other open vault answers under its name; the locked one is not asked.
  await p.keyboard.type("routeur");
  await p.waitForFunction(() => document.querySelectorAll("#liste-secrets .groupe").length === 2);
  const names = await p.$$eval("#liste-secrets .groupe", (els) => els.map((e) => e.textContent));
  if (names.join("|") !== "Secrets|Coffre « Atelier Durand »") errors.push(`${theme} : recherche commune : ${names.join("|")}`);
  await p.keyboard.press("ArrowDown");
  await shot(p, "43-recherche-commune", theme);
  // Choosing the secret of the other vault shows that vault, from the keyboard only.
  await p.keyboard.press("Enter");
  await p.waitForFunction(() => document.querySelector("#coffre-nom").textContent === "Atelier Durand");
  await p.waitForSelector("#ecran-coffre:not([hidden])");

  // A locked vault: its unlock screen, under the tabs of the vaults; the others stay open.
  await p.keyboard.press("Alt+Digit3");
  await p.waitForSelector("#ecran-deverrouillage:not([hidden])");
  await p.waitForSelector("#coffres [aria-current='true'][title='Coffre « Client Mairie » : verrouillé']");
  if (!(await p.$("#coffres [title='Coffre « Atelier Durand » : ouvert']"))) {
    errors.push(`${theme} : changer de coffre a verrouillé le précédent`);
  }
  await shot(p, "44-coffre-verrouille", theme);
  await p.close();
}

await browser.close();
server.close();
for (const s of shots) console.log(s);
if (errors.length) {
  console.error(errors.join("\n"));
  process.exit(1);
}
