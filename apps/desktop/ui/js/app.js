// @ts-check
// Screens of the application and their transitions, driven by the core's state.
// The interface polls the core (`Status` does not keep the vault open): when the core locks
// the vault by itself, everything shown is wiped and the unlock screen comes back.

import { api } from "./api.js";
import { AutoType, loadAutoType } from "./autotype.js";
import { announce, byId, h, icon, showError } from "./dom.js";
import { SecretForm } from "./form.js";
import { HomeView } from "./home.js";
import { parseLocale, setLocale, systemLocale, t, translateDom } from "./i18n.js";
import { Palette } from "./palette.js";
import { applyTheme, loadPrefs } from "./prefs.js";
import { ROLE_NAMES, ServerView, WRITING_ROLES } from "./server.js";
import { GeneratorView, SettingsView } from "./tools.js";
import { UpdateView } from "./update.js";
import { VaultView } from "./vault.js";
import { VaultBar } from "./vaults.js";

/** @typedef {import("./api.js").ApiError} ApiError */
/** @typedef {import("./api.js").Status} Status */

const POLL_MS = 3000;
const prefs = loadPrefs();
applyTheme(prefs.theme);

// The language comes before anything is drawn (ADR 0096): the one chosen in the settings, or
// the system's. The Rust side is told, for its own messages; a failure leaves it as it was.
{
  /** @type {import("./i18n.js").Locale | null} */
  let chosen = null;
  try {
    chosen = parseLocale((await api.getPreferences()).language);
  } catch {
    chosen = null;
  }
  const effective = chosen ?? systemLocale();
  setLocale(effective);
  translateDom();
  void api.setLanguage(chosen, effective).catch(() => {});
}

/** Session key set before a reload asked from the settings (language), to come back to them. */
const BACK_TO_SETTINGS = "hirzla.retour-reglages";
/** This window was reloaded from the settings: the open vault shows them first, once. */
let backToSettings = false;
try {
  backToSettings = sessionStorage.getItem(BACK_TO_SETTINGS) !== null;
  sessionStorage.removeItem(BACK_TO_SETTINGS);
} catch {
  backToSettings = false;
}

/** @type {Status | null} */
let status = null;
let userLocked = false;
let pollTimer = 0;
/** The vault was just created and the onboarding goes on: the open vault waits for it. */
let onboarding = false;

const SCREENS = ["attente", "creation", "deverrouillage", "coffre"];

/** @param {string} name */
function showScreen(name) {
  for (const s of SCREENS) {
    byId(`ecran-${s}`).hidden = s !== name;
  }
  const heading = /** @type {HTMLElement | null} */ (byId(`ecran-${name}`).querySelector("[tabindex='-1']"));
  if (name === "creation") showStep("bienvenue");
  else if (name === "deverrouillage") byId("deverrouillage-mdp").focus();
  else if (name === "coffre") byId("recherche").focus();
  else heading?.focus();
}

function currentScreen() {
  return SCREENS.find((s) => !byId(`ecran-${s}`).hidden) ?? "attente";
}

/**
 * Handles refusals that change the screen. Returns true when handled.
 * @param {ApiError} e
 * @returns {boolean}
 */
function onGlobalError(e) {
  if (e.code === "locked" || e.code === "no_vault") {
    void poll();
    return true;
  }
  if (
    ["core_lost", "core_not_running", "untrusted_core", "unauthorized", "connection", "vault_missing", "wrong_vault", "registry"].includes(
      e.code,
    )
  ) {
    showWaiting(e);
    return true;
  }
  return false;
}

// --- Several vaults (ADR 0085) -----------------------------------------------------------

const vaultBar = new VaultBar({ onPick: (id) => void switchVault(id) });

/**
 * Shows another vault: everything shown of the previous one is wiped, then the screen of
 * the new one comes from its state. Nothing is locked or unlocked by that.
 * @param {string} id
 * @returns {Promise<boolean>} Whether that vault is now the one shown.
 */
async function switchVault(id) {
  try {
    await vaultBar.select(id);
  } catch (e) {
    const err = /** @type {ApiError} */ (e);
    announce(err.message, 6000);
    void vaultBar.refresh();
    return false;
  }
  userLocked = false;
  resetWaiting();
  showWaiting(null);
  await poll();
  return true;
}

/** @type {{ locker: string, folder: string } | null} Folder where the secret being created goes (ADR 0076). */
let createIn = null;

const vault = new VaultView({
  onError: (e) => {
    if (!onGlobalError(e)) announce(e.message, 6000);
  },
  handles: (e) => onGlobalError(e),
  revealSeconds: () => prefs.reveal_s,
  onEdit: (entry) => {
    createIn = null;
    void form.open(entry);
  },
  onMembers: (locker, name) => void server.members.open(locker, name),
  onFilter: (filter) => markNav("secrets", filter),
  autoType: new AutoType((e) => onGlobalError(e)),
});
void loadAutoType();

const form = new SecretForm({
  onError: onGlobalError,
  onSaved: async (ref) => {
    // A secret created while a folder is shown goes into it.
    const target = createIn;
    createIn = null;
    if (ref && target && ref.locker === target.locker) {
      try {
        await api.moveSecret(ref, target.folder);
      } catch (e) {
        const err = /** @type {ApiError} */ (e);
        if (!onGlobalError(err)) announce(err.message, 6000);
      }
    }
    await vault.refresh();
    if (ref) vault.select(ref.id, false);
  },
});

const server = new ServerView({
  prefs,
  onError: onGlobalError,
  onChanged: () => vault.refresh(),
  onStatus: (s) => {
    /** @type {Map<string, import("./vault.js").SharedInfo>} */
    const shared = new Map();
    for (const l of s?.lockers ?? []) {
      shared.set(l.id, {
        role: l.role ? ROLE_NAMES[l.role] : null,
        access: l.access,
        writes: l.access && !l.frozen && !!l.role && WRITING_ROLES.includes(l.role),
      });
    }
    vault.setShared(shared);
  },
  onShow: () => {
    showView("serveur");
    markNav("serveur", null);
    byId("vue-serveur").querySelector("h1")?.focus();
  },
});

/** Opens the form for a new secret, in the locker shown if the member may write there. */
function newSecret() {
  form.setLockers(
    vault.lockers.filter((l) => {
      if (l.personal) return true;
      const s = server.locker(l.id);
      return !!s && s.access && !!s.role && WRITING_ROLES.includes(s.role);
    }),
  );
  createIn = vault.folderFilter();
  void form.open(null, vault.lockerFilter());
}

const generator = new GeneratorView(onGlobalError, (value) => {
  createIn = vault.folderFilter();
  void form.open(null, vault.lockerFilter()).then(() => {
    form.password.value = value;
  });
});

/** Shows a view of the open vault and marks it in the navigation. @param {string} view */
function goTo(view) {
  showView(view);
  markNav(view, view === "secrets" ? "tous" : null);
  byId(`vue-${view}`).querySelector("h1")?.focus();
}

const palette = new Palette({
  onError: onGlobalError,
  iconOf: (kind) => VaultView.iconOf(kind),
  onOpen: (entry) => {
    showView("secrets");
    markNav("secrets", "tous");
    void vault.reveal(entry);
  },
  vaultName: () => vaultBar.activeAlias(),
  onOpenIn: (id, entry) => {
    void switchVault(id).then((shown) => {
      if (!shown || currentScreen() !== "coffre") return;
      showView("secrets");
      markNav("secrets", "tous");
      void vault.reveal(entry);
    });
  },
  actions: () => [
    { label: t("common.newSecret"), icon: "plus", keys: t("keys.ctrlN"), run: () => newSecret() },
    { label: t("nav.home"), icon: "accueil", run: () => goTo("accueil") },
    { label: t("palette.importSecrets"), icon: "fichier", run: () => openSettings("reglages-import") },
    { label: t("palette.passwordGenerator"), icon: "generateur", keys: t("keys.ctrlG"), run: () => goTo("generateur") },
    { label: t("common.server"), icon: "serveur", run: () => goTo("serveur") },
    { label: t("common.settings"), icon: "reglages", run: () => goTo("reglages") },
    { label: t("palette.lockVault"), icon: "verrou", keys: t("keys.ctrlL"), run: () => void lockNow() },
  ],
});
byId("bouton-palette").addEventListener("click", () => palette.open());
const settings = new SettingsView(
  prefs,
  onGlobalError,
  () => void vault.refresh(),
  // The active vault was erased (ADR 0091): the default vault is shown, or the creation.
  () => {
    userLocked = true;
    resetWaiting();
    showWaiting(null);
    void vaultBar.refresh();
    void poll();
  },
  // A new language: the window is drawn again from the start; the vault keeps its state in
  // the core, and the settings come back.
  () => {
    try {
      sessionStorage.setItem(BACK_TO_SETTINGS, "1");
    } catch {
      // Without storage, the window comes back on its home view.
    }
    location.reload();
  },
);

// ADR 0094: the « Mise à jour » card, and the mark on « Réglages » when a version is known.
const update = new UpdateView(onGlobalError);
update.watch();

const home = new HomeView(prefs, {
  openSecret: (entry) => {
    showView("secrets");
    markNav("secrets", "tous");
    void vault.reveal(entry);
  },
  openList: (filter) => {
    showView("secrets");
    markNav("secrets", filter);
    vault.setFilter(filter);
    byId("liste-titre").focus();
  },
  openSettings: (section) => openSettings(section),
  openServer: () => goTo("serveur"),
  newSecret: () => newSecret(),
  onError: onGlobalError,
});

/** Forgets everything the vault showed. */
function wipe() {
  vault.wipe();
  home.wipe();
  palette.close();
  generator.wipe();
  for (const d of document.querySelectorAll("dialog[open]")) {
    /** @type {HTMLDialogElement} */ (d).close();
  }
  form.clear();
  settings.wipe();
  server.wipe();
  wipeRecovery();
  byId("import-resultat").hidden = true;
}

/** @param {ApiError | null} e */
function showWaiting(e) {
  wipe();
  status = null;
  if (e) {
    byId("attente-titre").textContent = t("waiting.noCore");
    byId("attente-texte").hidden = true;
    showError(byId("attente-erreur"), e.message);
    byId("attente-reessayer").hidden = e.code === "core_lost";
  }
  if (currentScreen() !== "attente") showScreen("attente");
}

async function poll() {
  clearTimeout(pollTimer);
  void vaultBar.refresh();
  try {
    const s = await api.status();
    const before = status?.state;
    // The second confirmation of an erasure locks the vault (ADR 0091): a refused proof
    // keeps the dialog open to try again; the lock screen comes once it is closed.
    if (/** @type {HTMLDialogElement} */ (byId("dialogue-suppression")).open) {
      pollTimer = window.setTimeout(() => void poll(), POLL_MS);
      return;
    }
    status = s;
    if (s.state === "absent" && currentScreen() !== "creation") {
      wipe();
      showScreen("creation");
    } else if (s.state === "locked" && currentScreen() !== "deverrouillage") {
      onboarding = false;
      wipe();
      if (before === "unlocked" && !userLocked) {
        showError(
          byId("deverrouillage-erreur"),
          t("unlock.lockedByCore"),
        );
      }
      userLocked = false;
      showScreen("deverrouillage");
      void offerRecovery();
      void offerHardware();
    } else if (s.state === "unlocked" && currentScreen() !== "coffre" && !onboarding) {
      showError(byId("deverrouillage-erreur"), null);
      await openVault();
    }
    if (s.state === "unlocked") {
      settings.render(s);
      // The delay goes away in a narrow window (CSS); the title keeps the whole state.
      const delay = t("header.lockAfter", { delay: duration(s.auto_lock_s) });
      byId("etat-coffre-texte").textContent = t("header.unlockedShort");
      byId("etat-coffre-delai").textContent = ` · ${delay}`;
      byId("etat-coffre").title = t("header.unlockedTitle", { delay });
    }
  } catch (e) {
    const err = /** @type {ApiError} */ (e);
    showWaiting(err);
    if (err.code === "core_lost") return;
  }
  pollTimer = window.setTimeout(() => void poll(), POLL_MS);
}

/**
 * A delay in plain words: « 30 s », « 5 min », « 1 h 30 ».
 * @param {number} seconds
 * @returns {string}
 */
function duration(seconds) {
  if (seconds < 60) return t("duration.seconds", { n: seconds });
  const minutes = Math.round(seconds / 60);
  if (minutes < 60) return t("duration.minutes", { n: minutes });
  const rest = minutes % 60;
  return rest ? t("duration.hoursMinutes", { h: Math.floor(minutes / 60), m: rest }) : t("duration.hours", { n: minutes / 60 });
}

// --- Creation of the vault -------------------------------------------------------------

byId("form-creation").addEventListener("submit", async (ev) => {
  ev.preventDefault();
  const pw = /** @type {HTMLInputElement} */ (byId("creation-mdp"));
  const confirm = /** @type {HTMLInputElement} */ (byId("creation-confirmation"));
  const error = byId("creation-erreur");
  const button = /** @type {HTMLButtonElement} */ (byId("form-creation").querySelector("button[type=submit]"));
  if ([...pw.value].length < 12) {
    showError(error, t("password.tooShort"));
    pw.focus();
    return;
  }
  if (pw.value !== confirm.value) {
    showError(error, t("password.mismatch"));
    confirm.focus();
    return;
  }
  button.disabled = true;
  button.textContent = t("onboarding.creating");
  showError(error, null);
  try {
    await api.createVault(pw.value, confirm.value);
    pw.value = "";
    confirm.value = "";
    onboarding = true;
    // The step says it (« Coffre créé. Il est ouvert. »), read with its heading.
    showStep("recouvrement");
  } catch (e) {
    const err = /** @type {ApiError} */ (e);
    if (!onGlobalError(err)) showError(error, err.message);
  } finally {
    pw.value = "";
    confirm.value = "";
    button.disabled = false;
    button.textContent = t("onboarding.create");
    checkCriteria();
  }
});

// --- Onboarding ------------------------------------------------------------------------

const STEPS = ["bienvenue", "mot-de-passe", "recouvrement", "pret"];

/**
 * Shows one step of the onboarding, marks it and the ones before in the progress line.
 * @param {string} name
 */
function showStep(name) {
  const screen = byId("ecran-creation");
  for (const step of screen.querySelectorAll("[data-etape]")) {
    /** @type {HTMLElement} */ (step).hidden = step.getAttribute("data-etape") !== name;
  }
  const at = STEPS.indexOf(name);
  for (const li of screen.querySelectorAll(".parcours-etapes li")) {
    const i = STEPS.indexOf(li.getAttribute("data-pour") ?? "");
    li.classList.toggle("faite", i < at);
    if (i === at) li.setAttribute("aria-current", "step");
    else li.removeAttribute("aria-current");
  }
  if (name === "mot-de-passe") byId("creation-mdp").focus();
  else /** @type {HTMLElement | null} */ (screen.querySelector(`[data-etape="${name}"] h1`))?.focus();
}

/** The criteria of the master password, ticked as they are met (nothing is sent). */
function checkCriteria() {
  const pw = /** @type {HTMLInputElement} */ (byId("creation-mdp")).value;
  const confirm = /** @type {HTMLInputElement} */ (byId("creation-confirmation")).value;
  const met = { longueur: [...pw].length >= 12, identiques: pw.length > 0 && pw === confirm };
  for (const li of byId("creation-criteres").querySelectorAll("[data-critere]")) {
    li.classList.toggle("rempli", met[/** @type {"longueur" | "identiques"} */ (li.getAttribute("data-critere"))]);
  }
}
byId("creation-mdp").addEventListener("input", checkCriteria);
byId("creation-confirmation").addEventListener("input", checkCriteria);
byId("parcours-commencer").addEventListener("click", () => showStep("mot-de-passe"));
for (const back of document.querySelectorAll(".parcours-retour")) {
  back.addEventListener("click", () => showStep(back.getAttribute("data-vers") ?? "bienvenue"));
}

// The recovery kit, with the defaults of the settings: 3 parts, 2 needed.
byId("parcours-kit").addEventListener("click", async () => {
  const button = /** @type {HTMLButtonElement} */ (byId("parcours-kit"));
  const error = byId("parcours-kit-erreur");
  const box = byId("parcours-kit-resultat");
  showError(error, null);
  button.disabled = true;
  try {
    const made = await api.createRecoveryKit(2, 3);
    box.replaceChildren(
      h("p", { text: t("kit.created", { kit: made.kit, threshold: made.threshold, count: made.count }) }),
      h("p", { text: t("kit.writtenTo", { folder: made.folder }) }),
      h("ul", { class: "liste-puces mono" }, made.files.map((f) => h("li", { text: f }))),
      h("p", { text: t("onboarding.kitHandOut") }),
    );
    box.hidden = false;
    button.hidden = true;
    byId("parcours-kit-passer").hidden = true;
    byId("parcours-kit-suite").hidden = false;
    byId("parcours-kit-suite").focus();
  } catch (e) {
    const err = /** @type {ApiError} */ (e);
    if (err.code !== "cancelled" && !onGlobalError(err)) showError(error, err.message);
  } finally {
    button.disabled = false;
  }
});
byId("parcours-kit-suite").addEventListener("click", () => showStep("pret"));
byId("parcours-kit-passer").addEventListener("click", () => showStep("pret"));

/**
 * Ends the onboarding: the vault opens on its home view, then does what was chosen.
 * @param {() => void} [then]
 */
async function finishOnboarding(then) {
  onboarding = false;
  for (const id of ["parcours-kit-resultat", "parcours-kit-suite"]) byId(id).hidden = true;
  byId("parcours-kit-resultat").replaceChildren();
  for (const id of ["parcours-kit", "parcours-kit-passer"]) byId(id).hidden = false;
  await openVault();
  then?.();
}
byId("parcours-ouvrir").addEventListener("click", () => void finishOnboarding());
byId("parcours-ajouter").addEventListener("click", () => void finishOnboarding(() => newSecret()));
byId("parcours-importer").addEventListener("click", () => void finishOnboarding(() => openSettings("reglages-import")));

/** Shows the open vault on its home view. */
async function openVault() {
  showScreen("coffre");
  // Back from a reload asked by the settings (a new language): the settings again.
  if (backToSettings) {
    backToSettings = false;
    openSettings("reglages-affichage");
  }
  else {
    showView("accueil");
    markNav("accueil", null);
  }
  await vault.refresh();
  await server.refresh();
}

// --- Unlock ----------------------------------------------------------------------------

byId("form-deverrouillage").addEventListener("submit", async (ev) => {
  ev.preventDefault();
  const pw = /** @type {HTMLInputElement} */ (byId("deverrouillage-mdp"));
  const error = byId("deverrouillage-erreur");
  const button = /** @type {HTMLButtonElement} */ (byId("form-deverrouillage").querySelector("button[type=submit]"));
  if (!pw.value) {
    showError(error, t("password.enterMaster"));
    pw.focus();
    return;
  }
  button.disabled = true;
  button.textContent = t("unlock.opening");
  showError(error, null);
  let wait = 0;
  try {
    await api.unlock(pw.value);
    pw.value = "";
    await poll();
  } catch (e) {
    const err = /** @type {ApiError} */ (e);
    if (err.code === "already_unlocked") {
      await poll();
    } else if (!onGlobalError(err)) {
      showError(error, err.message);
      refused(pw);
      wait = err.retry_after_s ?? 0;
    }
  } finally {
    pw.value = "";
    button.textContent = t("unlock.submit");
    if (wait > 0) {
      const tick = () => {
        if (wait <= 0) {
          button.disabled = false;
          showError(error, null);
          pw.focus();
          return;
        }
        button.textContent = t("unlock.wait", { n: wait });
        wait -= 1;
        setTimeout(tick, 1000);
      };
      tick();
    } else {
      button.disabled = false;
      pw.focus();
    }
  }
});

// Show or hide the master password while typing, and warn about Caps Lock.
{
  const pw = /** @type {HTMLInputElement} */ (byId("deverrouillage-mdp"));
  const see = byId("deverrouillage-voir");
  const mask = () => {
    pw.type = "password";
    see.setAttribute("aria-pressed", "false");
    see.setAttribute("aria-label", t("unlock.showPassword"));
  };
  see.addEventListener("click", () => {
    if (pw.type === "password") {
      pw.type = "text";
      see.setAttribute("aria-pressed", "true");
      see.setAttribute("aria-label", t("unlock.hidePassword"));
    } else mask();
    pw.focus();
  });
  byId("form-deverrouillage").addEventListener("submit", mask);
  /** @param {KeyboardEvent} ev */
  const caps = (ev) => {
    if (typeof ev.getModifierState === "function") {
      byId("deverrouillage-majuscules").hidden = !ev.getModifierState("CapsLock");
    }
  };
  pw.addEventListener("keydown", caps);
  pw.addEventListener("keyup", caps);
  pw.addEventListener("blur", () => {
    byId("deverrouillage-majuscules").hidden = true;
  });
}

// --- Hardware unlock methods (ADR 0075) -------------------------------------------------

/** What each hardware method is called on the unlock button (read at use: the language is set by then). */
/** @type {Record<string, () => string>} */
const HARDWARE_LABELS = {
  hello: () => t("unlock.withHello"),
  touchid: () => t("unlock.withTouchId"),
  fido2: () => t("unlock.withKey"),
};

/** @type {import("./api.js").UnlockMethod | null} */
let hardwareMethod = null;

/**
 * Offers the first hardware method usable on this workstation above the master password.
 * The gesture is never started by itself: the user asks for it.
 */
async function offerHardware() {
  const box = byId("deverrouillage-materiel");
  /** @type {HTMLInputElement} */ (byId("deverrouillage-pin")).value = "";
  try {
    const { methods } = await api.unlockMethods();
    hardwareMethod = methods.find((m) => m.usable && m.kind in HARDWARE_LABELS) ?? null;
  } catch {
    hardwareMethod = null;
  }
  box.hidden = !hardwareMethod;
  if (!hardwareMethod) return;
  hardwareLabel(/** @type {HTMLButtonElement} */ (byId("deverrouillage-materiel-bouton")), hardwareMethod.kind);
  byId("deverrouillage-pin-champ").hidden = !hardwareMethod.needs_pin;
  (hardwareMethod.needs_pin ? byId("deverrouillage-pin") : byId("deverrouillage-materiel-bouton")).focus();
}

byId("deverrouillage-materiel-bouton").addEventListener("click", async () => {
  if (!hardwareMethod) return;
  const method = hardwareMethod;
  const pin = /** @type {HTMLInputElement} */ (byId("deverrouillage-pin"));
  const error = byId("deverrouillage-erreur");
  const button = /** @type {HTMLButtonElement} */ (byId("deverrouillage-materiel-bouton"));
  if (method.needs_pin && !pin.value) {
    showError(error, t("unlock.enterPin"));
    pin.focus();
    return;
  }
  button.disabled = true;
  button.textContent = t("method.followSystem");
  showError(error, null);
  try {
    await api.unlockWithMethod(method.rank, method.needs_pin ? pin.value : null);
    await poll();
  } catch (e) {
    const err = /** @type {ApiError} */ (e);
    if (err.code === "already_unlocked") {
      await poll();
    } else if (err.code === "pin_required") {
      byId("deverrouillage-pin-champ").hidden = false;
      showError(error, err.message);
      pin.focus();
    } else if (!onGlobalError(err)) {
      showError(error, t("unlock.hardwareFailed", { error: err.message }));
      if (err.code !== "method_cancelled") byId("deverrouillage-mdp").focus();
    }
  } finally {
    pin.value = "";
    button.disabled = false;
    hardwareLabel(button, method.kind);
  }
});

/**
 * The hardware button: the method's icon and its name.
 * @param {HTMLButtonElement} button
 * @param {string} kind
 */
function hardwareLabel(button, kind) {
  button.replaceChildren(icon(kind === "fido2" ? "cle" : "empreinte"), HARDWARE_LABELS[kind]?.() ?? "");
}

/**
 * A refused master password: the field shakes once (rare, and it says « no » where the eye
 * is) and keeps the alert colour until typed in again. No movement when motion is reduced.
 * @param {HTMLInputElement} field
 */
function refused(field) {
  field.classList.add("refusee");
  field.addEventListener("input", () => field.classList.remove("refusee"), { once: true });
  if (matchMedia("(prefers-reduced-motion: reduce)").matches) return;
  (field.closest(".saisie-groupe") ?? field).animate(
    [
      { transform: "translateX(0)" },
      { transform: "translateX(-7px)" },
      { transform: "translateX(6px)" },
      { transform: "translateX(-4px)" },
      { transform: "translateX(2px)" },
      { transform: "translateX(0)" },
    ],
    { duration: 360, easing: "cubic-bezier(0.23, 1, 0.32, 1)" },
  );
}

// --- Recovery kit (ADR 0034) -----------------------------------------------------------

/** Shows the recovery link on the unlock screen when the vault has a kit. */
async function offerRecovery() {
  const link = byId("lien-recouvrement");
  try {
    const kit = await api.recoveryStatus();
    link.hidden = !kit;
    if (kit) {
      byId("recouvrement-ouvrir-texte").textContent = t("recovery.gather", {
        threshold: kit.threshold,
        count: kit.count,
        kit: kit.kit,
      });
    }
  } catch {
    link.hidden = true;
  }
}

function wipeRecovery() {
  for (const id of ["recouvrement-mdp", "recouvrement-confirmation"]) {
    /** @type {HTMLInputElement} */ (byId(id)).value = "";
  }
  byId("recouvrement-fichiers").replaceChildren();
  /** @type {HTMLButtonElement} */ (byId("recouvrement-ouvrir")).disabled = true;
}

byId("lien-recouvrement").addEventListener("click", () => {
  wipeRecovery();
  showError(byId("recouvrement-ouvrir-erreur"), null);
  /** @type {HTMLDialogElement} */ (byId("dialogue-recouvrement")).showModal();
  byId("recouvrement-choisir").focus();
});
byId("dialogue-recouvrement").addEventListener("close", wipeRecovery);

byId("recouvrement-choisir").addEventListener("click", async () => {
  const error = byId("recouvrement-ouvrir-erreur");
  showError(error, null);
  try {
    const names = await api.chooseRecoveryShares();
    byId("recouvrement-fichiers").replaceChildren(...names.map((n) => h("li", { text: n })));
    /** @type {HTMLButtonElement} */ (byId("recouvrement-ouvrir")).disabled = false;
    byId("recouvrement-mdp").focus();
  } catch (e) {
    const err = /** @type {ApiError} */ (e);
    if (err.code !== "cancelled" && !onGlobalError(err)) showError(error, err.message);
  }
});

byId("form-recouvrement-ouvrir").addEventListener("submit", async (ev) => {
  ev.preventDefault();
  const pw = /** @type {HTMLInputElement} */ (byId("recouvrement-mdp"));
  const confirm = /** @type {HTMLInputElement} */ (byId("recouvrement-confirmation"));
  const error = byId("recouvrement-ouvrir-erreur");
  const button = /** @type {HTMLButtonElement} */ (byId("recouvrement-ouvrir"));
  if ([...pw.value].length < 12) {
    showError(error, t("password.tooShort"));
    pw.focus();
    return;
  }
  if (pw.value !== confirm.value) {
    showError(error, t("password.mismatch"));
    confirm.focus();
    return;
  }
  button.disabled = true;
  button.textContent = t("unlock.opening");
  showError(error, null);
  try {
    await api.recoveryUnlock(pw.value, confirm.value);
    /** @type {HTMLDialogElement} */ (byId("dialogue-recouvrement")).close();
    announce(t("recovery.done"), 8000);
    await poll();
  } catch (e) {
    const err = /** @type {ApiError} */ (e);
    if (!onGlobalError(err)) showError(error, err.message);
  } finally {
    pw.value = "";
    confirm.value = "";
    button.textContent = t("common.unlockVault");
    button.disabled = byId("recouvrement-fichiers").childElementCount === 0;
  }
});

// Buttons that close their dialog without submitting it.
document.addEventListener("click", (ev) => {
  const b = /** @type {HTMLElement} */ (ev.target).closest("[data-fermer]");
  const dialog = b?.closest("dialog");
  if (dialog && dialog.open) dialog.close();
});

// --- Open vault ------------------------------------------------------------------------

/** @param {string} view */
function showView(view) {
  for (const v of ["accueil", "secrets", "generateur", "serveur", "reglages"]) {
    byId(`vue-${v}`).hidden = v !== view;
  }
  if (view === "serveur") {
    void server.refresh();
    void server.loadIdentity();
  }
  if (view !== "generateur") generator.wipe();
  if (view === "reglages" && status) settings.render(status);
  if (view === "reglages") {
    void settings.load();
    void update.load();
  }
  if (view === "generateur") void generator.open();
  if (view === "accueil") void home.refresh();
}

/**
 * Shows a section of the settings, by the id of its heading.
 * @param {string} section
 */
function openSettings(section) {
  showView("reglages");
  markNav("reglages", null);
  const heading = byId(section);
  const group = heading.closest(".groupe-reglages");
  if (group) showSettingsGroup(group.id.slice("reglages-".length));
  heading.setAttribute("tabindex", "-1");
  heading.scrollIntoView({ block: "start" });
  heading.focus({ preventScroll: true });
}

/**
 * Shows one category of the settings (tabs: Général, Sécurité, Données).
 * @param {string} name
 */
function showSettingsGroup(name) {
  for (const tab of document.querySelectorAll(".onglets-reglages [role=tab]")) {
    const on = tab.getAttribute("data-groupe") === name;
    tab.setAttribute("aria-selected", String(on));
    tab.setAttribute("tabindex", on ? "0" : "-1");
    byId(`reglages-${tab.getAttribute("data-groupe")}`).hidden = !on;
  }
}
{
  const tabs = /** @type {HTMLElement[]} */ ([...document.querySelectorAll(".onglets-reglages [role=tab]")]);
  for (const tab of tabs) {
    tab.addEventListener("click", () => showSettingsGroup(tab.getAttribute("data-groupe") ?? "general"));
    // Arrows move between the tabs, as a tab list does.
    tab.addEventListener("keydown", (ev) => {
      const step = ev.key === "ArrowRight" ? 1 : ev.key === "ArrowLeft" ? -1 : 0;
      if (!step) return;
      ev.preventDefault();
      const next = tabs[(tabs.indexOf(tab) + step + tabs.length) % tabs.length];
      showSettingsGroup(next.getAttribute("data-groupe") ?? "general");
      next.focus();
    });
  }
}

// Typing in the search, or going down from it, from another view shows the list it filters.
// Capture phase: before the list's own handlers, which need the list shown.
for (const type of ["input", "keydown"]) {
  byId("recherche").addEventListener(
    type,
    (ev) => {
      if (type === "keydown" && /** @type {KeyboardEvent} */ (ev).key !== "ArrowDown") return;
      if (!byId("vue-secrets").hidden) return;
      showView("secrets");
      markNav("secrets", vault.filter);
    },
    true,
  );
}

/** @param {string} view @param {string | null} filter */
function markNav(view, filter) {
  for (const b of document.querySelectorAll(".navigation [data-vue]")) {
    const same = b.getAttribute("data-vue") === view && (view !== "secrets" || b.getAttribute("data-filtre") === filter);
    if (same) b.setAttribute("aria-current", "page");
    else b.removeAttribute("aria-current");
  }
}

byId("ecran-coffre").querySelector(".navigation")?.addEventListener("click", (ev) => {
  const target = /** @type {HTMLElement} */ (ev.target).closest("[data-vue]");
  if (!target) return;
  const view = target.getAttribute("data-vue") ?? "secrets";
  const filter = target.getAttribute("data-filtre");
  showView(view);
  markNav(view, filter);
  if (view === "secrets" && filter) vault.setFilter(filter);
  const heading = /** @type {HTMLElement | null} */ (byId(`vue-${view}`).querySelector("h1"));
  heading?.focus();
});

byId("bouton-nouveau").addEventListener("click", () => newSecret());

async function lockNow() {
  userLocked = true;
  wipe();
  try {
    await api.lock();
    announce(t("header.locked"));
  } catch (e) {
    onGlobalError(/** @type {ApiError} */ (e));
  }
  await poll();
}
byId("bouton-verrouiller").addEventListener("click", () => void lockNow());

/** Puts the waiting screen back to « Connexion au noyau… ». */
function resetWaiting() {
  byId("attente-titre").textContent = t("waiting.title");
  byId("attente-texte").hidden = false;
  showError(byId("attente-erreur"), null);
  byId("attente-reessayer").hidden = true;
}

byId("attente-reessayer").addEventListener("click", () => {
  resetWaiting();
  void poll();
});

// Keyboard shortcuts of the open vault (Ctrl, or Cmd on macOS).
document.addEventListener("keydown", (ev) => {
  if (currentScreen() !== "coffre" || document.querySelector("dialog[open]")) return;
  if (!(ev.ctrlKey || ev.metaKey) || ev.altKey) return;
  const key = ev.key.toLowerCase();
  if (key === "k") {
    ev.preventDefault();
    palette.open();
  } else if (key === "f") {
    ev.preventDefault();
    showView("secrets");
    byId("recherche").focus();
  } else if (key === "n") {
    ev.preventDefault();
    newSecret();
  } else if (key === "l") {
    ev.preventDefault();
    void lockNow();
  } else if (key === "g") {
    ev.preventDefault();
    showView("generateur");
    markNav("generateur", null);
    byId("vue-generateur").querySelector("h1")?.focus();
  }
});

// No context menu (it would offer "Inspect" in some web views, and "Copy" of a revealed
// secret outside the delayed clearing).
document.addEventListener("contextmenu", (ev) => {
  const t = /** @type {HTMLElement} */ (ev.target);
  if (!t.closest("input, textarea")) ev.preventDefault();
});

void poll();
