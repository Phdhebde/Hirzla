// @ts-check
// Screens of the application and their transitions, driven by the core's state.
// The interface polls the core (`Status` does not keep the vault open): when the core locks
// the vault by itself, everything shown is wiped and the unlock screen comes back.

import { api } from "./api.js";
import { AutoType, loadAutoType } from "./autotype.js";
import { announce, asApiError, busy, byId, clearAnnouncements, h, icon, showError } from "./dom.js";
import { SecretForm } from "./form.js";
import { HistoryView } from "./history.js";
import { ImportView } from "./import.js";
import { buildCommands, commandLabel } from "./commands.js";
import { stepsLeft } from "./home.js";
import { parseLocale, setLocale, systemLocale, t, tp, translateDom } from "./i18n.js";
import { applyMotion, play, still, watchSource } from "./motion.js";
import { Panel } from "./panel.js";
import { Sections } from "./sections.js";
import { applyTheme, loadPrefs, savePrefs } from "./prefs.js";
import { QuickSetting } from "./quick-setting.js";
import { isSmall, onFormat, QuickSearch, setFormat } from "./quick.js";
import { ServerView } from "./server.js";
import { ROLE_NAMES, WRITING_ROLES } from "./server-common.js";
import { GeneratorView } from "./generator.js";
import { SettingsView } from "./settings.js";
import { comboOf, comboText, learnLayout, Shortcuts } from "./shortcuts.js";
import { ShortcutsView } from "./shortcuts-view.js";
import { UpdateView } from "./update.js";
import { Sidebar } from "./sidebar.js";
import { HOME, VaultView } from "./vault.js";
import { shapeOf, VaultBar } from "./vaults.js";

/** @typedef {import("./api.js").ApiError} ApiError */
/** @typedef {import("./api.js").Status} Status */
/** @typedef {import("./commands.js").Command} Command */
/** @typedef {import("./panel.js").PanelItem} PanelItem */

const POLL_MS = 3000;
const prefs = loadPrefs();
applyTheme(prefs.theme);
applyMotion(prefs.motion);
watchSource();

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

const SCREENS = ["attente", "creation", "deverrouillage", "recherche", "coffre"];

/** @param {string} name */
function showScreen(name) {
  for (const s of SCREENS) {
    byId(`ecran-${s}`).hidden = s !== name;
  }
  const heading = /** @type {HTMLElement | null} */ (byId(`ecran-${name}`).querySelector("[tabindex='-1']"));
  if (name === "creation") showStep("bienvenue");
  else if (name === "deverrouillage") byId("deverrouillage-mdp").focus();
  else if (name === "recherche") quick.focus();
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

const vaultBar = new VaultBar({
  onPick: (id) => void switchVault(id),
  onVaults: (vaults) => {
    shortcuts.keepVaults(vaults.map((v) => v.id));
    renderVaultButton();
  },
});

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
    const err = asApiError(e);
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

const autoType = new AutoType((e) => onGlobalError(e));
void loadAutoType();

/** @type {VaultView} */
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
  onNew: (title) => newSecret(undefined, title),
  onMembers: (locker, name) => void server.members.open(locker, name),
  onPlace: () => renderPath(),
  onSelection: () => vault.renderMain(),
  onMenu: (at) => recordMenu.show(at),
  severalVaults: () => vaultBar.multiple,
  onOpenIn: (id, entry) => {
    void switchVault(id).then((shown) => {
      if (!shown || currentScreen() !== "coffre") return;
      showView("secrets");
      vault.goToSecret(entry);
    });
  },
  steps: (live) => stepsLeft(live, { openKit: () => showView("kit"), openSettings: (section) => openSettings(section), openServer: () => showView("serveur") }),
  onSteps: () => sidebar.render(),
  onHideSteps: () => {
    prefs.start_hidden = true;
    savePrefs(prefs);
  },
  onImport: () => showView("import"),
  onNewLocker: () => server.newLocker(),
  serverReady: () => server.verified,
  onHistory: (entry) => void history.open(entry),
  autoType,
});

const form = new SecretForm({
  onError: onGlobalError,
  onSaved: async (ref) => {
    // A secret created while a folder is shown goes into it.
    const target = createIn;
    createIn = null;
    if (ref && target && ref.locker === target.locker) {
      await busy({ onError: onGlobalError, onRefusal: (err) => announce(err.message, 6000) }, async () => {
        await api.moveSecret(ref, target.folder);
      });
    }
    await vault.refresh();
    const saved = ref && vault.live.find((e) => e.id === ref.id);
    // Where it is listed already, it is chosen; elsewhere, its place is shown.
    if (saved && vault.rows.some((row) => row.type === "secret" && row.entry.id === saved.id)) vault.select(saved.id);
    else if (saved) {
      showView("secrets");
      vault.goToSecret(saved);
    }
  },
});

/** @type {ServerView} */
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
        reads: l.role === "reader",
        access: l.access,
        writes: l.access && !l.frozen && !!l.role && WRITING_ROLES.includes(l.role),
      });
    }
    vault.setShared(shared);
    sidebar.render();
  },
  onShow: (section) => showView("serveur", section),
  onNewLocker: (id) => goToPlace(`casier:${id}`),
});

/**
 * Opens the form for a new secret, in the place shown (or in `place`) if the member may write
 * there.
 * @param {{ locker: string, folder: string | null }} [place]
 * @param {string} [title]  What was searched for and not found.
 * @param {import("./form.js").FormKind} [kind]
 */
function newSecret(place, title = "", kind = "password") {
  form.setLockers(
    vault.lockers.filter((l) => {
      if (l.personal) return true;
      const s = server.locker(l.id);
      return !!s && s.access && !!s.role && WRITING_ROLES.includes(s.role);
    }),
  );
  createIn = place ? (place.folder ? { locker: place.locker, folder: place.folder } : null) : vault.folderFilter();
  void form.open(null, place?.locker ?? vault.lockerFilter(), { title, kind });
}

const history = new HistoryView({
  onError: (e) => {
    if (!onGlobalError(e)) announce(e.message, 6000);
  },
  revealSeconds: () => prefs.reveal_s,
  onOpen: () => showView("historique"),
  onRestored: async (ref) => {
    await vault.refresh();
    return [...vault.live, ...vault.entries].find((e) => e.id === ref.id && e.locker === ref.locker);
  },
});

const importer = new ImportView({
  onError: onGlobalError,
  onImported: () => void vault.refresh(),
  onSee: () => goToPlace("tous"),
});

const generator = new GeneratorView(onGlobalError, (value) => {
  createIn = vault.folderFilter();
  void form.open(null, vault.lockerFilter(), { password: value });
});

// --- Commands, shortcuts and panels ------------------------------------------------------

/** Shows a place of the vault. @param {string} filter */
function goToPlace(filter) {
  showView("secrets");
  vault.setFilter(filter);
}

const commands = buildCommands({
  vault,
  place: goToPlace,
  page: (view) => showView(view),
  search: () => {
    toSearch();
    vault.search.select();
  },
  vaults: () => vaultBar.vaults,
  showVault: (id) => void switchVault(id),
  lock: () => void lockNow(),
  newSecret: () => newSecret(),
  newLocker: () => server.newLocker(),
  serverReady: () => server.verified,
  sync: () => void server.sync(),
  actions: () => actions.show(),
  preview: () => {
    prefs.preview = !prefs.preview;
    savePrefs(prefs);
    renderPreviewState();
  },
  theme: () => {
    const dark = prefs.theme === "sombre" || (prefs.theme === "systeme" && matchMedia("(prefers-color-scheme: dark)").matches);
    prefs.theme = dark ? "clair" : "sombre";
    applyTheme(prefs.theme);
    savePrefs(prefs);
    settings.showTheme();
  },
});
/** @type {Sidebar} */
const sidebar = new Sidebar(vault, {
  place: (filter) => {
    goToPlace(filter);
    vault.search.focus();
  },
  page: (view) => showView(view),
  view: () => currentView(),
  startHidden: () => prefs.start_hidden,
});
const shortcuts = new Shortcuts(
  Object.fromEntries(commands.map((c) => [c.id, c.key])),
  Object.fromEntries(commands.flatMap((c) => (c.also ? [[c.id, c.also]] : []))),
);

/** Whether a command applies now, on the view shown. @param {Command} c */
function applies(c) {
  return (c.anywhere || currentView() === "secrets") && (c.when?.() ?? true);
}

/** @param {string} id @returns {Command} */
function command(id) {
  const c = commands.find((x) => x.id === id);
  if (!c) throw new Error(`unknown command: ${id}`);
  return c;
}

/**
 * The line of a command in a panel, or nothing when it does not apply.
 * @param {string} id
 * @param {string} group
 * @param {string} [keys]
 * @returns {PanelItem[]}
 */
function commandItem(id, group, keys) {
  const c = command(id);
  if (!applies(c)) return [];
  return [{ label: commandLabel(c, true), icon: c.icon, group, keys: keys ?? comboText(shortcuts.of(id)), danger: c.danger, run: c.run }];
}

/** Identifier of the vault shown; "" for a single vault, not registered. */
function activeVault() {
  return vaultBar.vaults.find((v) => v.active)?.id ?? "";
}

/** What has its own shortcut when the line chosen is a place or a secret. */
function shortcutTarget() {
  const e = vault.selected();
  if (e && !e.trash) return { vault: activeVault(), locker: e.locker, folder: null, secret: e.id };
  const f = vault.selectedFolder();
  return f ? { vault: activeVault(), locker: f.locker, folder: f.folder, secret: null } : null;
}

/**
 * Name of a place or of a secret of the vault shown.
 * @param {Omit<import("./shortcuts.js").Personal, "combo">} p
 * @returns {string | null}
 */
function nameOf(p) {
  if (p.vault !== activeVault() || !vault.lockers.some((l) => l.id === p.locker)) return null;
  if (p.secret) return vault.live.find((e) => e.id === p.secret)?.title ?? null;
  if (p.folder && !vault.trees.get(p.locker, p.folder)) return null;
  return vault.placePath(p.locker, p.folder);
}

/** The actions on the line chosen, under its name. @returns {PanelItem[]} */
function rowItems() {
  /** @type {PanelItem[]} */
  const items = [];
  const row = currentView() === "secrets" ? vault.row() : undefined;
  if (row && (row.type === "secret" || row.type === "folder")) {
    const enter = comboText("Enter");
    const entry = vault.selected();
    const folder = vault.selectedFolder();
    const group = entry?.title ?? (folder ? vault.placePath(folder.locker, folder.folder) : "");
    const primary = vault.primary();
    if (primary) items.push({ label: primary.label, icon: entry ? (entry.trash ? "retour" : "copier") : "fleche", group, keys: enter, run: primary.run });
    if (folder) {
      const locker = vault.lockers.find((l) => l.id === folder.locker);
      if (vault.writes(folder.locker)) {
        items.push(
          { label: t("actions.newSecretHere"), icon: "plus", group, run: () => newSecret(folder) },
          { label: t("actions.newFolderHere"), icon: "dossier-plus", group, run: () => vault.newFolder(folder) },
        );
      }
      if (locker && !locker.personal && !folder.folder) items.push({ label: t("list.members"), icon: "membres", group, run: () => vault.openMembers(folder.locker) });
    }
    for (const id of ["copyPassword", "copyUsername", "copyTotp", "reveal", "openSite", "edit", "move", "favorite", "history"]) {
      // The first line does it already.
      const same = primary && commandLabel(command(id), true) === primary.label;
      if (!same) items.push(...commandItem(id, group));
    }
    const type = vault.typeIt;
    if (entry && type) items.push({ label: t("autotype.button"), icon: "clavier", group, run: type });
    const target = shortcutTarget();
    if (target) {
      items.push({
        label: t("actions.assign"),
        icon: "clavier",
        group,
        keys: comboText(shortcuts.findPersonal(target)?.combo ?? ""),
        run: () => shortcutsView.ask({ personal: target }, group),
      });
    }
    items.push(...commandItem("remove", group));
  }
  return items;
}

/** The actions on the line chosen, then the general ones. @returns {PanelItem[]} */
function actionItems() {
  const items = rowItems();
  const general = t("actions.general");
  for (const id of ["newSecret", "newFolder", "newLocker", "undo", "pick", "lockers", "favorites", "all", "trash"]) items.push(...commandItem(id, general));
  for (const c of commands.filter((x) => x.id.startsWith("vault"))) items.push(...commandItem(c.id, general));
  for (const id of ["generator", "server", "organisation", "import", "sync", "settings", "shortcuts", "preview", "theme", "lock"]) items.push(...commandItem(id, general));
  return items;
}

/** « Plus », or a right click on a line: what is done to it, removing it last. @returns {PanelItem[]} */
function menuItems() {
  const entry = vault.selected();
  /** @param {string[]} ids */
  const some = (ids) => ids.flatMap((id) => commandItem(id, ""));
  /** @param {PanelItem[]} list  Set apart from what is above. */
  const apart = (list) => list.map((item, n) => ({ ...item, rule: n === 0 }));
  const all = { label: t("actions.all"), icon: "menu", group: "", keys: comboText(shortcuts.of("actions")), run: () => actions.show() };
  if (!entry) {
    const items = rowItems().map((item) => ({ ...item, group: "" }));
    // A step of « Bien démarrer », a secret of another vault: what a click does.
    const click = items.length === 0 ? vault.primary() : null;
    if (click) items.push({ label: click.label, icon: "fleche", group: "", run: click.run });
    return [...items.filter((item) => !item.danger), ...apart([all]), ...apart(items.filter((item) => item.danger))];
  }
  const why = !entry.trash && vault.readOnly(entry.locker) ? t("move.readOnlyHere") : "";
  const type = vault.typeIt;
  // What the record puts first comes first here too; its other copies follow.
  const primary = entry.trash ? null : vault.primary();
  const first = /** @type {Record<string, string | undefined>} */ ({ password: "copyPassword", username: "copyUsername", totp: "copyTotp" })[primary?.field ?? ""];
  const copies = some([...(first ? [first] : []), ...["restore", "copyPassword", "copyUsername", "copyTotp", "openSite"].filter((id) => id !== first)]);
  if (primary && !first) copies.unshift({ label: primary.label, icon: "copier", group: "", run: primary.run });
  /** @type {PanelItem[]} */
  const organise = some(["edit", "favorite", "move", "history"]);
  if (why) organise.push({ label: t("common.move"), icon: "dossier", group: "", note: why, off: true, run: () => {} });
  if (type) organise.push({ label: t("autotype.button"), icon: "clavier", group: "", run: type });
  return [...copies, ...apart(organise), ...apart([all]), ...apart(some(["remove"]))];
}

/** « Ajouter »: what can be put in the vault. @returns {PanelItem[]} */
function addItems() {
  return [
    { label: t("add.password"), icon: "secret", group: "", keys: comboText(shortcuts.of("newSecret")), run: () => newSecret() },
    { label: t("add.connection"), icon: "serveur", group: "", run: () => newSecret(undefined, "", "ssh") },
    { label: t("common.sshKey"), icon: "cle", group: "", run: () => newSecret(undefined, "", "ssh_key") },
    { label: t("kind.profile"), icon: "profil", group: "", run: () => newSecret(undefined, "", "profile") },
    ...(server.verified ? [{ label: t("add.locker"), icon: "membres", group: "", rule: true, run: () => void server.newLocker() }] : []),
    { label: t("add.import"), icon: "fichier", group: "", rule: !server.verified, keys: comboText(shortcuts.of("import")), run: () => showView("import") },
  ];
}

/** The registered vaults with their state. @returns {PanelItem[]} */
function vaultItems() {
  return vaultBar.vaults.map((v, i) => ({
    label: v.alias,
    icon: "casier",
    shape: shapeOf(v.state)[0],
    // i18n-keys: vaults.state.
    note: t(shapeOf(v.state)[1]),
    group: "",
    keys: i < 9 ? comboText(shortcuts.of(`vault${i + 1}`)) : "",
    current: v.active,
    run: () => {
      if (!v.active) void switchVault(v.id);
    },
  }));
}

/** After a panel, the search takes the keyboard again; a page keeps what had it. */
function backToSearch() {
  if (currentScreen() === "coffre" && currentView() === "secrets") vault.search.focus();
}
const actions = new Panel("panneau-actions", actionItems, backToSearch);
const vaultMenu = new Panel("panneau-coffre", vaultItems, backToSearch, () => byId("bouton-coffre"));
const addMenu = new Panel("panneau-ajouter", addItems, backToSearch, () => byId("bouton-nouveau"));
const recordMenu = new Panel("panneau-fiche", menuItems, backToSearch, () => (byId("fiche-contenu").hidden ? null : byId("fiche-menu")));
byId("bouton-coffre").addEventListener("click", () => vaultMenu.show());
byId("bouton-retour").addEventListener("click", () => leavePage());
byId("compte-serveur").addEventListener("click", () => showView("serveur", "accords"));
byId("import-ouvrir").addEventListener("click", () => showView("import"));
byId("compte-maj").addEventListener("click", () => openSettings("reglages-maj"));

const shortcutsView = new ShortcutsView(commands, shortcuts, {
  nameOf,
  onChanged: () => {
    renderKeys();
  },
});

/** A tooltip with the shortcut of a command: « Verrouiller (⌘L) ». @param {string} id @param {string} label */
function withKeys(id, label) {
  const keys = comboText(shortcuts.of(id));
  return keys ? t("header.withKeys", { label, keys }) : label;
}

/** The shortcuts written on the buttons of the bar. */
function renderKeys() {
  byId("recherche-touche").textContent = comboText(shortcuts.of("search"));
  byId("bouton-verrouiller").title = withKeys("lock", t("header.lock"));
  byId("bouton-synchroniser").title = withKeys("sync", t("header.sync"));
}
renderKeys();

/** Name of the vault shown; its menu opens only when there are others. */
function renderVaultButton() {
  byId("coffre-nom").textContent = vaultBar.activeAlias() || t("vaults.yours");
  /** @type {HTMLButtonElement} */ (byId("bouton-coffre")).disabled = !vaultBar.multiple;
}

/** The way back above the title of a folder, each step a button, and what the search looks through. */
function renderPath() {
  const locker = vault.lockerFilter();
  const ff = vault.folderFilter();
  /** @param {string} label @param {string} title @param {() => void} run */
  const step = (label, title, run) => {
    const b = h("button", { class: "fil-lieu", type: "button", title }, [h("span", { class: "fil-nom", text: label })]);
    b.addEventListener("click", () => {
      run();
      vault.search.focus();
    });
    return b;
  };
  /** @type {HTMLElement[]} */
  const out = [];
  if (locker && ff) {
    out.push(step(vault.lockerName(locker), vault.lockerName(locker), () => goToPlace(`casier:${locker}`)));
    // What holds the folder shown, whose name is the title: the last two only.
    const chain = vault.trees.chain(ff.locker, ff.folder).slice(0, -1);
    if (chain.length > 2) out.push(h("span", { class: "fil-coupe", "aria-hidden": "true", text: "…" }));
    for (const f of chain.slice(-2)) out.push(step(f.name, vault.trees.path(locker, f.id), () => goToPlace(`dossier:${locker}:${f.id}`)));
  }
  byId("fil").replaceChildren(...out);
  byId("fil").hidden = out.length === 0;
  const scope = vault.filter === "corbeille" ? t("header.searchIn", { place: vault.filterTitle() }) : t("header.searchAll");
  byId("recherche-libelle").textContent = scope;
  vault.search.placeholder = scope;
  sidebar.render();
}

function renderPreviewState() {
  byId("vue-secrets").classList.toggle("sans-apercu", !prefs.preview);
}
renderPreviewState();

const quickSetting = new QuickSetting({ ask: (target, label) => shortcutsView.ask({ system: target }, label) });

const settings = new SettingsView(
  prefs,
  onGlobalError,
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
  quickSetting,
);

// ADR 0094: the « Mise à jour » card, and the mark on « Réglages » when a version is known.
const update = new UpdateView(onGlobalError);
update.watch();

/** Forgets everything the vault showed. */
function wipe() {
  // First: an announcement can carry the title of a secret (« … copié »).
  clearAnnouncements();
  quick.wipe();
  vault.wipe();
  actions.close();
  vaultMenu.close();
  recordMenu.close();
  shortcutsView.wipe();
  sidebar.wipe();
  byId("fil").replaceChildren();
  generator.wipe();
  for (const d of document.querySelectorAll("dialog[open]")) {
    /** @type {HTMLDialogElement} */ (d).close();
  }
  form.clear();
  settings.wipe();
  server.wipe();
  history.wipe();
  importer.reset();
  wipeRecovery();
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
    // Creating a vault is not for the small window.
    if (s.state === "absent" && isSmall()) void api.quickWindow("expand").catch(() => {});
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
    } else if (s.state === "locked" && keyAwaited && !document.hidden) {
      // A security key plugged in after the screen was shown.
      void offerHardware(true);
    } else if (s.state === "unlocked" && currentScreen() !== (isSmall() ? "recherche" : "coffre") && !onboarding) {
      showError(byId("deverrouillage-erreur"), null);
      await openVault();
    }
    if (s.state === "unlocked") {
      settings.render(s);
      const delay = t("header.lockAfter", { delay: duration(s.auto_lock_s) });
      byId("bouton-coffre").title = t("header.unlockedTitle", { delay });
    }
  } catch (e) {
    const err = asApiError(e);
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
  showError(error, null);
  const labels = /** @type {[string, string]} */ ([t("onboarding.creating"), t("onboarding.create")]);
  await busy({ onError: onGlobalError, button, labels, errorBox: error }, async () => {
    await api.createVault(pw.value, confirm.value);
    pw.value = "";
    confirm.value = "";
    onboarding = true;
    justCreated = true;
    // The step says it (« Coffre créé. Il est ouvert. »), read with its heading.
    const then = afterCreation;
    afterCreation = null;
    if (then) await finishOnboarding(then);
    else showStep("reprendre");
  });
  pw.value = "";
  confirm.value = "";
  checkCriteria();
});

// --- Onboarding ------------------------------------------------------------------------

/** What follows the creation when the user already has a vault elsewhere. @type {(() => void) | null} */
let afterCreation = null;

/**
 * Shows one step of the onboarding.
 * @param {string} name
 */
function showStep(name) {
  const screen = byId("ecran-creation");
  for (const step of screen.querySelectorAll("[data-etape]")) {
    /** @type {HTMLElement} */ (step).hidden = step.getAttribute("data-etape") !== name;
  }
  if (name === "bienvenue") afterCreation = null;
  if (name === "mot-de-passe") byId("creation-mdp").focus();
  else /** @type {HTMLElement | null} */ (screen.querySelector(`[data-etape="${name}"] h1`))?.focus();
}

/** What is missing in the master password, as it is typed (nothing is sent). */
function checkCriteria() {
  const pw = /** @type {HTMLInputElement} */ (byId("creation-mdp")).value;
  const confirm = /** @type {HTMLInputElement} */ (byId("creation-confirmation")).value;
  const left = 12 - [...pw].length;
  const long = byId("creation-longueur");
  long.textContent = left > 0 ? tp("onboarding.missing", left) : t("onboarding.longEnough");
  long.classList.toggle("rempli", left <= 0);
  const same = byId("creation-identiques");
  same.textContent = confirm === "" ? "" : pw === confirm ? t("onboarding.same") : t("onboarding.different");
  same.classList.toggle("rempli", confirm !== "" && pw === confirm);
}
checkCriteria();
byId("creation-mdp").addEventListener("input", checkCriteria);
byId("creation-confirmation").addEventListener("input", checkCriteria);
byId("parcours-commencer").addEventListener("click", () => showStep("mot-de-passe"));
byId("parcours-existant").addEventListener("click", () => showStep("existant"));
byId("parcours-serveur").addEventListener("click", () => {
  afterCreation = () => showView("serveur");
  showStep("mot-de-passe");
});
byId("parcours-casier").addEventListener("click", () => {
  afterCreation = () => showView("import", "casier");
  showStep("mot-de-passe");
});
for (const back of document.querySelectorAll(".parcours-retour")) {
  back.addEventListener("click", () => showStep(back.getAttribute("data-vers") ?? "bienvenue"));
}

// The recovery kit page, with the defaults of the settings: 3 parts, 2 needed.
byId("kit-creer").addEventListener("click", async () => {
  const button = /** @type {HTMLButtonElement} */ (byId("kit-creer"));
  const error = byId("kit-erreur");
  const box = byId("kit-resultat");
  showError(error, null);
  await busy({ onError: onGlobalError, button, errorBox: error, quiet: "cancelled" }, async () => {
    const made = await api.createRecoveryKit(2, 3);
    box.replaceChildren(
      h("p", { text: t("kit.created", { kit: made.kit, threshold: made.threshold, count: made.count }) }),
      h("p", { text: t("kit.writtenTo", { folder: made.folder }) }),
      h("ul", { class: "liste-puces mono" }, made.files.map((f) => h("li", { text: f }))),
      h("p", { text: t("onboarding.kitHandOut") }),
    );
    showKit(true);
    byId("kit-fermer").focus();
    void vault.refresh(false);
  });
});
for (const id of ["kit-fermer", "kit-plus-tard"]) byId(id).addEventListener("click", () => showView("secrets"));
byId("kit-reglages").addEventListener("click", () => openSettings("reglages-recouvrement"));

/** The page before the kit is made, or what was made. @param {boolean} made */
function showKit(made) {
  byId("kit-avant").hidden = made;
  byId("kit-apres").hidden = !made;
  if (!made) byId("kit-resultat").replaceChildren();
  showError(byId("kit-erreur"), null);
}

/**
 * Ends the onboarding: the vault opens on its home view, then does what was chosen.
 * @param {() => void} [then]
 */
async function finishOnboarding(then) {
  onboarding = false;
  await openVault();
  then?.();
}
byId("parcours-ouvrir").addEventListener("click", () => void finishOnboarding());
for (const b of document.querySelectorAll("[data-parcours-source]")) {
  b.addEventListener("click", () => void finishOnboarding(() => showView("import", b.getAttribute("data-parcours-source") ?? undefined)));
}

/**
 * Shows the open vault on its home view, or its quick search when the window is small.
 * @param {string} [search]  What was being looked for in the small window.
 */
async function openVault(search = "") {
  byId("petit-aide").textContent = t("quick.escape");
  if (isSmall()) {
    showScreen("recherche");
    return;
  }
  const first = !vaultShown;
  vaultShown = true;
  showScreen("coffre");
  // Back from a reload asked by the settings (a new language): the settings again.
  if (backToSettings) {
    backToSettings = false;
    openSettings("reglages-affichage");
  }
  else if (search) {
    showView("secrets");
    vault.search.value = search;
    vault.runSearch(search);
  } else {
    showView("secrets");
    play(byId("ecran-coffre"), [{ opacity: 0, transform: "scale(0.985)" }, { opacity: 1, transform: "none" }], 240);
  }
  await vault.refresh();
  await server.refresh();
  // Not on the way out of the creation of a vault, nor over a page or a search.
  if (first && !search && !justCreated && currentScreen() === "coffre" && currentView() === "secrets") void quickSetting.offer();
  justCreated = false;
}

/** The open vault was shown in this page. */
let vaultShown = false;
/** The vault was created in this page: enough was asked already. */
let justCreated = false;

// --- Quick search (ADR 0105) -------------------------------------------------------------

const quick = new QuickSearch({
  handles: onGlobalError,
  vaults: () => vaultBar.vaults,
  selectVault: (id) => vaultBar.select(id),
  keys: (command) => shortcuts.of(command),
  fields: (ref) => vault.presentFields(ref),
  fills: () => autoType.available,
  fill: (ref, title, what) => autoType.fill(ref, title, what),
});

// The window took the other format: when it was closed, or by « Ouvrir Hirzla ».
onFormat(() => {
  const typed = quick.typed.trim();
  if (status?.state !== "unlocked" || onboarding) return;
  wipe();
  void openVault(typed);
});

byId("petit-ouvrir").addEventListener("click", () => void api.quickWindow("expand").catch((e) => announce(asApiError(e).message)));

document.addEventListener("keydown", (ev) => {
  if (!isSmall() || ev.key !== "Escape" || ev.isComposing || document.querySelector("dialog[open]")) return;
  ev.preventDefault();
  void api.quickWindow("hide").catch(() => {});
});

/** Fields the user changed. Leaving a page or closing a dialog hides them. @type {Set<HTMLInputElement | HTMLTextAreaElement>} */
const written = new Set();
document.addEventListener("input", (ev) => {
  const at = ev.target;
  if ((at instanceof HTMLInputElement && !["checkbox", "radio"].includes(at.type)) || at instanceof HTMLTextAreaElement) written.add(at);
});

/** Whether closing this window for the small one would lose something: a dialog, a vault being
 * created, a kit or an import under way, a text not sent. */
function inUse() {
  for (const at of written) if (!at.value || at.offsetParent === null) written.delete(at);
  written.delete(vault.search);
  if (currentScreen() === "deverrouillage") return false;
  return (
    onboarding || currentScreen() === "creation" || !!document.querySelector("dialog[open]") || written.size > 0
    || (currentScreen() === "coffre" && ["kit", "import"].includes(currentView()))
  );
}

// Received while the usual window is in use, or could not go: it came to the front, as it was. The search takes
// the keyboard, unless something is open or being written.
const watching = api
  .quickWatch((event) => {
    if (event === "asked") return void api.quickWindow(inUse() ? "busy" : "free").catch(() => {});
    if (event !== "pressed") return setFormat(event === "small");
    if (quickSetting.received() || currentScreen() !== "coffre" || document.querySelector("dialog[open]")) return;
    const at = document.activeElement;
    if (at !== vault.search && at?.closest("input, textarea, select")) return;
    vault.search.focus();
    vault.search.select();
  })
  .then(setFormat, () => {});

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
    const err = asApiError(e);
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

/** The system's own method usable here (Windows Hello or Touch ID). */
/** @type {import("./api.js").UnlockMethod | null} */
let systemMethod = null;
/** The enrolled security keys, when one can be used now: several are allowed (a spare one). */
/** @type {import("./api.js").UnlockMethod[]} */
let keyMethods = [];
/** A security key is enrolled but none is plugged in: looked for again until one is. */
let keyAwaited = false;
let gestureRunning = false;

/**
 * Offers every hardware method usable on this workstation above the master password.
 * The gesture is never started by itself: the user asks for it.
 * @param {boolean} [again]  A key is looked for again: what is typed and the focus are kept.
 */
async function offerHardware(again = false) {
  const pin = /** @type {HTMLInputElement} */ (byId("deverrouillage-pin"));
  if (!again) pin.value = "";
  /** @type {import("./api.js").UnlockMethod[]} */
  let methods = [];
  try {
    methods = (await api.unlockMethods()).methods.filter((m) => m.kind in HARDWARE_LABELS);
  } catch {
    // The master password stays.
  }
  if (gestureRunning) return;
  const keys = methods.filter((m) => m.kind === "fido2");
  systemMethod = methods.find((m) => m.usable && m.kind !== "fido2") ?? null;
  keyMethods = keys.filter((m) => m.usable);
  keyAwaited = keys.length > 0 && keyMethods.length === 0;

  const system = /** @type {HTMLButtonElement} */ (byId("deverrouillage-materiel-bouton"));
  const key = /** @type {HTMLButtonElement} */ (byId("deverrouillage-cle-bouton"));
  const withKey = keyMethods.length > 0;
  const withPin = keyMethods.some((m) => m.needs_pin);
  byId("deverrouillage-materiel").hidden = !systemMethod && !withKey;
  byId("deverrouillage-cle-absente").hidden = !keyAwaited;
  system.hidden = !systemMethod;
  key.hidden = !withKey;
  byId("deverrouillage-pin-champ").hidden = !withPin;
  if (systemMethod) hardwareLabel(system, systemMethod.kind);
  if (withKey) hardwareLabel(key, "fido2");
  // One main action: the system's method when there is one.
  key.classList.toggle("bouton-principal", !systemMethod);
  key.classList.toggle("bouton-secondaire", !!systemMethod);
  if (again) return;
  if (systemMethod) system.focus();
  else if (withKey) (withPin ? pin : key).focus();
}

/**
 * Opens the vault with one of `methods`, all of the same kind.
 * @param {HTMLButtonElement} button
 * @param {import("./api.js").UnlockMethod[]} methods
 */
async function unlockWithHardware(button, methods) {
  if (gestureRunning || methods.length === 0) return;
  const pin = /** @type {HTMLInputElement} */ (byId("deverrouillage-pin"));
  const error = byId("deverrouillage-erreur");
  const { kind } = methods[0];
  if (methods.some((m) => m.needs_pin) && !pin.value) {
    showError(error, t("unlock.enterPin"));
    pin.focus();
    return;
  }
  const buttons = ["deverrouillage-materiel-bouton", "deverrouillage-cle-bouton"].map(
    (id) => /** @type {HTMLButtonElement} */ (byId(id)),
  );
  gestureRunning = true;
  for (const b of buttons) b.disabled = true;
  button.textContent = t("method.followSystem");
  showError(error, null);
  /** @type {ApiError | null} */
  let refusal = null;
  try {
    for (const method of methods) {
      try {
        await api.unlockWithMethod(method.rank, method.needs_pin ? pin.value : null);
        refusal = null;
      } catch (e) {
        refusal = asApiError(e);
      }
      // The key plugged in may be another of the enrolled ones: only then, try the next.
      if (refusal?.code !== "method_invalidated") break;
    }
  } finally {
    pin.value = "";
    gestureRunning = false;
    for (const b of buttons) b.disabled = false;
    hardwareLabel(button, kind);
  }
  if (!refusal || refusal.code === "already_unlocked") {
    await poll();
  } else if (refusal.code === "pin_required") {
    byId("deverrouillage-pin-champ").hidden = false;
    showError(error, refusal.message);
    pin.focus();
  } else if (!onGlobalError(refusal)) {
    showError(error, t("unlock.hardwareFailed", { error: refusal.message }));
    // The key was unplugged since: say so, and wait for it.
    if (refusal.code === "method_unavailable") await offerHardware(true);
    if (refusal.code !== "method_cancelled") byId("deverrouillage-mdp").focus();
  }
}

byId("deverrouillage-materiel-bouton").addEventListener("click", (ev) => {
  void unlockWithHardware(/** @type {HTMLButtonElement} */ (ev.currentTarget), systemMethod ? [systemMethod] : []);
});
byId("deverrouillage-cle-bouton").addEventListener("click", (ev) => {
  void unlockWithHardware(/** @type {HTMLButtonElement} */ (ev.currentTarget), keyMethods);
});
// Enter in the PIN field uses the key; the form it is in submits the master password.
byId("deverrouillage-pin").addEventListener("keydown", (ev) => {
  if (ev.key !== "Enter" || ev.isComposing) return;
  ev.preventDefault();
  byId("deverrouillage-cle-bouton").click();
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
  if (still()) return;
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
  await busy({ onError: onGlobalError, errorBox: error, quiet: "cancelled" }, async () => {
    const names = await api.chooseRecoveryShares();
    byId("recouvrement-fichiers").replaceChildren(...names.map((n) => h("li", { text: n })));
    /** @type {HTMLButtonElement} */ (byId("recouvrement-ouvrir")).disabled = false;
    byId("recouvrement-mdp").focus();
  });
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
    const err = asApiError(e);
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

/** Pages beside the list, with the key of their name. */
const PAGES = /** @type {Record<string, string>} */ ({
  generateur: "common.generator",
  kit: "common.recoveryKit",
  serveur: "common.server",
  organisation: "command.organisation",
  import: "command.import",
  historique: "command.history",
  reglages: "common.settings",
});

/** The pages in sections. */
const SECTIONS = /** @type {Record<string, import("./sections.js").Sections>} */ ({
  serveur: server.sections,
  organisation: server.organisation.sections,
  import: importer.sections,
  historique: history.sections,
  reglages: new Sections(byId("vue-reglages")),
});

/** Pages one reaches from the settings, and comes back to them. */
const OF_SETTINGS = ["serveur", "organisation", "import"];
/** The page shown was opened from the settings. */
let fromSettings = false;

/** Page left for the search, which Escape goes back to while the place shown is the same. @type {{ view: string, section?: string, fromSettings: boolean, filter: string } | null} */
let searchedFrom = null;

/** Shows the list for a search, from wherever one is. */
function toSearch() {
  const view = currentView();
  // The history of a secret is wiped when it closes: nothing to go back to.
  const at = ["secrets", "historique"].includes(view) ? searchedFrom : { view, section: SECTIONS[view]?.current, fromSettings, filter: vault.filter };
  showView("secrets");
  searchedFrom = at;
}

/** Back to the page the search was made from. @returns {boolean} */
function leaveSearch() {
  const at = searchedFrom;
  if (!at || at.filter !== vault.filter) return false;
  vault.clearSearch();
  showView(at.view, at.section);
  setFromSettings(at.fromSettings);
  return true;
}

/** @param {boolean} on  The page shown goes back to the settings, and its arrow says so. */
function setFromSettings(on) {
  fromSettings = on;
  const back = on ? t("header.backSettings") : t("header.back");
  byId("bouton-retour").title = back;
  byId("bouton-retour").setAttribute("aria-label", back);
}

/** Leaves a page: to the settings when it was opened from them, else to the list. */
function leavePage() {
  if (fromSettings) showView("reglages", SECTIONS.reglages.current);
  else showView("secrets");
}

/** The view shown: `secrets` (the list) or a page. */
function currentView() {
  return Object.keys(PAGES).find((v) => !byId(`vue-${v}`).hidden) ?? "secrets";
}

/**
 * Shows the list or a page, and gives it the focus.
 * @param {string} view
 * @param {string} [section]  Of a page in sections.
 */
function showView(view, section) {
  if (view === "raccourcis") {
    showView("reglages", "raccourcis");
    shortcutsView.filter.focus();
    return;
  }
  const page = view in PAGES;
  const from = currentView();
  searchedFrom = null;
  if (from !== view) setFromSettings(OF_SETTINGS.includes(view) && (from === "reglages" || (fromSettings && OF_SETTINGS.includes(from))));
  for (const v of ["secrets", ...Object.keys(PAGES)]) byId(`vue-${v}`).hidden = v !== view;
  // The other pages carry their title in their own column.
  byId("barre-page").hidden = !(view in SECTIONS) || view === "reglages";
  if (page) byId("barre-titre").textContent = view === "historique" ? history.title() : t(PAGES[view]);
  if (view === "serveur" || view === "organisation") void server.refresh();
  if (view === "serveur") void server.loadIdentity();
  if (view === "import") importer.reset();
  if (from === "import" && view !== from) importer.reset();
  if (from === "historique" && view !== from) history.wipe();
  if (view !== "generateur") generator.wipe();
  if (view === "reglages" && status) settings.render(status);
  if (view === "reglages") {
    byId("reglages-nom-coffre").textContent = vaultBar.activeAlias() || t("vaults.yours");
    for (const id of ["reglages-vers-appareils", "reglages-vers-accords"]) byId(id).hidden = !server.verified;
    shortcutsView.open();
    void settings.load();
    void update.load();
  }
  if (view === "generateur") void generator.open();
  if (view === "kit" || from === "kit") showKit(false);
  renderPath();
  if (view in SECTIONS) SECTIONS[view].open(section);
  else if (page) byId(`vue-${view}`).querySelector("h1")?.focus();
  else vault.search.focus();
  if (view !== from && page) play(byId(`vue-${view}`), [{ opacity: 0, transform: "translateY(8px)" }, { opacity: 1, transform: "none" }], 200);
  // « Bien démarrer » depends on what the pages change (kit, methods, server).
  if (!page && from !== view && vault.lockers.length > 0) void vault.refresh(false);
}

/**
 * Shows a section of the settings, by the id of its heading.
 * @param {string} section
 */
function openSettings(section) {
  const heading = byId(section);
  const panel = heading.closest("[role=tabpanel]");
  showView("reglages", document.querySelector(`#vue-reglages [aria-controls="${panel?.id}"]`)?.getAttribute("data-rubrique") ?? "");
  heading.setAttribute("tabindex", "-1");
  heading.scrollIntoView({ block: "start" });
  heading.focus({ preventScroll: true });
}

for (const [id, view, section] of [
  ["serveur", "serveur"],
  ["appareils", "serveur", "appareils"],
  ["accords", "serveur", "accords"],
  ["organisation", "organisation"],
]) {
  byId(`reglages-vers-${id}`).addEventListener("click", () => showView(view, section));
}
// The search is above every view: what is typed there on a page shows the list.
vault.search.addEventListener("input", () => {
  if (currentView() !== "secrets") toSearch();
});
byId("bouton-nouveau").addEventListener("click", () => addMenu.show());

async function lockNow() {
  userLocked = true;
  wipe();
  let locked = false;
  try {
    await api.lock();
    locked = true;
  } catch (e) {
    onGlobalError(asApiError(e));
  }
  await poll();
  // After the poll: reaching the lock screen clears the announcements.
  if (locked) announce(t("header.locked"));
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

// --- Keyboard ----------------------------------------------------------------------------

/** Whether some text is selected: Ctrl+C then copies it, as everywhere. */
function textSelected() {
  const el = document.activeElement;
  if (el instanceof HTMLInputElement && el.selectionStart !== el.selectionEnd) return true;
  return String(getSelection() ?? "") !== "";
}

/**
 * Runs what a combination is for. Returns false when it is for nothing here.
 * @param {string} combo
 * @param {boolean} vaultsOnly  On the unlock screen: only the change of vault.
 */
function runCombo(combo, vaultsOnly) {
  if (combo === "Mod+C" && textSelected()) return false;
  const c = shortcuts.commandsFor(combo).map(command).find((x) => (vaultsOnly ? x.id.startsWith("vault") && (x.when?.() ?? true) : applies(x)));
  if (c) {
    c.run();
    return true;
  }
  const p = vaultsOnly ? undefined : shortcuts.personalFor(combo, activeVault());
  if (!p) return false;
  void goToPersonal(p);
  return true;
}

/** Shows the place or the secret of a personal shortcut, in its vault. @param {import("./shortcuts.js").Personal} p */
async function goToPersonal(p) {
  if (p.vault !== activeVault() && vaultBar.vaults.some((v) => v.id === p.vault)) {
    if (!(await switchVault(p.vault)) || currentScreen() !== "coffre") return;
  }
  if (nameOf(p) === null) {
    announce(t("shortcuts.gone"));
    return;
  }
  const entry = vault.live.find((e) => e.id === p.secret);
  showView("secrets");
  if (entry) vault.goToSecret(entry);
  else vault.setFilter(VaultView.placeOf(p.locker, p.folder));
}

/**
 * The plain keys of the list: arrows, Enter, Escape. They work from the search field, and from
 * anywhere on the view except in another field.
 * @param {KeyboardEvent} ev
 * @returns {boolean} True when the key did something.
 */
function listKey(ev) {
  const at = /** @type {HTMLElement} */ (ev.target);
  const typing = at === vault.search;
  if (!typing && at.closest("input, textarea, select")) return false;
  const button = !typing && !!at.closest("button");
  // In the sidebar, the arrows go from one place to the next.
  const nav = /** @type {HTMLElement | null} */ (at.closest(".laterale"));
  if (nav && (ev.key === "ArrowDown" || ev.key === "ArrowUp")) {
    const all = /** @type {HTMLElement[]} */ ([...nav.querySelectorAll("button")]).filter((b) => b.offsetParent !== null);
    all[all.indexOf(/** @type {HTMLElement} */ (at.closest("button"))) + (ev.key === "ArrowDown" ? 1 : -1)]?.focus();
    return true;
  }
  const empty = vault.search.value === "";
  if (ev.key === "ArrowDown" || ev.key === "ArrowUp") vault.move(ev.key === "ArrowDown" ? 1 : -1);
  else if (ev.key === "Enter" && !button) {
    // One press, one copy; while several are being chosen, it ticks the line.
    const one = vault.selected();
    if (!ev.repeat && vault.picked && one) vault.tick(one.id);
    else if (!ev.repeat) vault.primary()?.run();
  } else if (ev.key === "ArrowRight" && vault.selectedFolder() && (!typing || vault.search.selectionStart === vault.search.value.length)) vault.enter();
  else if ((ev.key === "ArrowLeft" || ev.key === "Backspace") && empty && vault.filter !== HOME) vault.up();
  else if (ev.key === "Escape") {
    // From the record, back to the list first; then the search is emptied; then one goes up.
    if (!typing) vault.search.focus();
    else if (vault.picked) vault.pickSeveral(false);
    else if (!leaveSearch() && !vault.clearSearch()) vault.up();
  } else if (!typing && ev.key.length === 1 && !(button && ev.key === " ")) {
    // Typing anywhere searches: the character goes into the field, which has the focus now.
    vault.search.focus();
    return false;
  } else return false;
  if (ev.key !== "Escape" && !typing && !button) vault.search.focus();
  return true;
}

document.addEventListener("keydown", (ev) => {
  learnLayout(ev);
  if (ev.isComposing || ev.defaultPrevented) return;
  // What acts on the line chosen waits for the list of what has just been typed.
  const list = actsOnLine(ev) ? vault.settled() : null;
  if (!list) onKey(ev);
  else {
    ev.preventDefault();
    void list.then(() => onKey(ev));
  }
});

/** Whether a key does something to the line chosen in the list. @param {KeyboardEvent} ev */
function actsOnLine(ev) {
  if (currentScreen() !== "coffre" || currentView() !== "secrets" || document.querySelector("dialog[open]")) return false;
  if (ev.target === vault.search && !ev.ctrlKey && !ev.metaKey && !ev.altKey) return ["Enter", "ArrowUp", "ArrowDown"].includes(ev.key);
  const combo = comboOf(ev);
  if (!combo || (combo === "Mod+C" && textSelected())) return false;
  return shortcuts.commandsFor(combo).some((id) => id === "actions" || (!command(id).anywhere && id !== "preview"));
}

/** @param {KeyboardEvent} ev */
function onKey(ev) {
  const screen = currentScreen();
  if (screen !== "coffre" && screen !== "deverrouillage") return;
  const combo = comboOf(ev);
  if (!combo) return;
  const open = document.querySelector("dialog[open]");
  const panel = [actions, vaultMenu, recordMenu, addMenu].find((p) => p.open);
  if (open && !panel) {
    // A folder is often missed while choosing where to move.
    if (open.id === "dialogue-deplacer" && shortcuts.commandsFor(combo).includes("newFolder")) {
      ev.preventDefault();
      vault.transferDialog.newFolder();
    }
    return;
  }
  const plain = !ev.ctrlKey && !ev.metaKey && !ev.altKey;
  if (panel) {
    // A shortcut works from the panel that shows it; the one that opened it closes it.
    if (plain) return;
    if (shortcuts.commandsFor(combo).includes("actions") && panel === actions) {
      ev.preventDefault();
      panel.close();
      return;
    }
    if (combo === "Mod+C" && textSelected()) return;
    if (shortcuts.commandsFor(combo).some((id) => applies(command(id)))) {
      ev.preventDefault();
      panel.close();
      runCombo(combo, false);
    }
    return;
  }
  // In a field of a page, Alt writes characters: it stays with the field.
  const field = /** @type {HTMLElement} */ (ev.target).closest("input, textarea, select");
  const writes = !!field && field !== vault.search && screen === "coffre" && !ev.ctrlKey && !ev.metaKey;
  if (!plain || /^F\d+$/.test(ev.key)) {
    if (!writes && runCombo(combo, screen !== "coffre")) ev.preventDefault();
    return;
  }
  if (screen !== "coffre" || ev.shiftKey && ev.key.length > 1) return;
  if (currentView() !== "secrets") {
    if (field !== vault.search && SECTIONS[currentView()]?.onKey(ev)) ev.preventDefault();
    else if (ev.key === "Escape") {
      ev.preventDefault();
      leavePage();
    }
    return;
  }
  if (listKey(ev)) ev.preventDefault();
}

// No context menu (it would offer "Inspect" in some web views, and "Copy" of a revealed
// secret outside the delayed clearing).
document.addEventListener("contextmenu", (ev) => {
  const t = /** @type {HTMLElement} */ (ev.target);
  if (!t.closest("input, textarea")) ev.preventDefault();
});

// The format first: the small window must never hold the list of the usual one.
void watching.then(poll);
