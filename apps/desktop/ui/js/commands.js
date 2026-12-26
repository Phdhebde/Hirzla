// @ts-check
// Everything the open vault can do, in one list: the keyboard shortcuts, the actions panel and
// the page of shortcuts are drawn from it. A command says when it applies; it never holds a
// secret value.

import { t } from "./i18n.js";

/**
 * @typedef {object} Command
 * @property {string} id  Also the key of its label in the catalog (`command.<id>`).
 * @property {string} group  `move`, `go`, `vaults`, `secret`, `organise`, `create` or `app`.
 * @property {string} icon
 * @property {string} key  Default combination, "" for none.
 * @property {string[]} [also]  Other combinations that do the same, until the user changes the first.
 * @property {string} [fixed]  Plain key that does the same in the list, always there.
 * @property {boolean} [anywhere]  Also applies on the pages (settings, server…), not only on the list.
 * @property {boolean} [danger]
 * @property {() => boolean} [when]  Whether it applies now; always when absent.
 * @property {() => string} [label]  When it depends on what is chosen.
 * @property {() => void} run
 */

/** Order of the groups on the page of shortcuts. */
export const GROUPS = ["move", "go", "vaults", "secret", "organise", "create", "app"];

/** How many vaults have a shortcut of their own. */
const VAULTS = 9;

/**
 * What the commands act on (app.js).
 * @typedef {object} CommandContext
 * @property {import("./vault.js").VaultView} vault
 * @property {(filter: string) => void} place  Shows a place of the vault.
 * @property {(view: string) => void} page
 * @property {() => void} search
 * @property {() => import("./api.js").VaultInfo[]} vaults
 * @property {(id: string) => void} showVault
 * @property {() => void} lock
 * @property {() => void} newSecret
 * @property {() => void} newLocker
 * @property {() => boolean} serverReady
 * @property {() => void} sync
 * @property {() => void} actions
 * @property {() => void} preview
 * @property {() => void} theme
 */

/**
 * @param {CommandContext} c
 * @returns {Command[]}
 */
export function buildCommands(c) {
  const v = c.vault;
  // While something is typed in the search field, the keys that edit a text keep doing it.
  const idle = () => v.search.value === "";
  const shown = () => v.selected();
  const live = () => {
    const e = shown();
    return !!e && !e.trash;
  };
  const isPassword = () => live() && v.recordHas("password");
  const removable = () => (v.picked ? v.picked.size > 0 : shown() ? !v.readOnly(shown()?.locker ?? "") : v.canChangeFolder());
  // Several secrets are being chosen: what acts on one line alone waits.
  const single = () => v.picked === null;
  return [
    { id: "next", group: "move", icon: "bas", key: "", fixed: "ArrowDown", run: () => v.move(1) },
    { id: "previous", group: "move", icon: "haut", key: "", fixed: "ArrowUp", run: () => v.move(-1) },
    { id: "enter", group: "move", icon: "dossier", key: "", fixed: "ArrowRight", when: () => !!v.selectedFolder(), run: () => v.enter() },
    { id: "up", group: "move", icon: "retour", key: "", fixed: "ArrowLeft", when: () => v.filter !== "tous", run: () => v.up() },
    { id: "first", group: "move", icon: "haut", key: "Mod+ArrowUp", run: () => v.choose(0) },
    { id: "last", group: "move", icon: "bas", key: "Mod+ArrowDown", run: () => v.choose(Infinity) },
    { id: "back", group: "move", icon: "retour", key: "Alt+ArrowLeft", when: () => idle() && v.canTravel(-1), run: () => v.travel(-1) },
    { id: "forward", group: "move", icon: "fleche", key: "Alt+ArrowRight", when: () => idle() && v.canTravel(1), run: () => v.travel(1) },

    { id: "search", group: "go", icon: "recherche", key: "Mod+F", anywhere: true, run: () => c.search() },
    { id: "lockers", group: "go", icon: "casier", key: "Alt+C", anywhere: true, run: () => c.place("accueil") },
    { id: "favorites", group: "go", icon: "favori", key: "Alt+F", anywhere: true, run: () => c.place("favoris") },
    { id: "all", group: "go", icon: "tous", key: "Alt+T", anywhere: true, run: () => c.place("tous") },
    { id: "trash", group: "go", icon: "corbeille", key: "Alt+B", anywhere: true, run: () => c.place("corbeille") },
    { id: "generator", group: "go", icon: "generateur", key: "Mod+G", anywhere: true, run: () => c.page("generateur") },
    { id: "server", group: "go", icon: "serveur", key: "Alt+S", anywhere: true, run: () => c.page("serveur") },
    { id: "organisation", group: "go", icon: "organisation", key: "Alt+O", anywhere: true, run: () => c.page("organisation") },
    { id: "import", group: "go", icon: "fichier", key: "Alt+I", anywhere: true, run: () => c.page("import") },
    { id: "settings", group: "go", icon: "reglages", key: "Mod+,", anywhere: true, run: () => c.page("reglages") },
    { id: "shortcuts", group: "go", icon: "clavier", key: "Mod+Shift+K", anywhere: true, run: () => c.page("raccourcis") },

    ...Array.from({ length: VAULTS }, (_, i) => ({
      id: `vault${i + 1}`,
      group: "vaults",
      icon: "casier",
      key: `Alt+${i + 1}`,
      anywhere: true,
      when: () => c.vaults().length > 1 && i < c.vaults().length,
      label: () => t("command.vault", { alias: c.vaults()[i]?.alias ?? String(i + 1) }),
      run: () => {
        const target = c.vaults()[i];
        if (target && !target.active) c.showVault(target.id);
      },
    })),
    { id: "lock", group: "vaults", icon: "verrou", key: "Mod+L", anywhere: true, run: () => c.lock() },

    { id: "copyPassword", group: "secret", icon: "copier", key: "Mod+C", when: () => live() && (shown()?.kind === "password" || isPassword()), run: () => v.copySelected("password") },
    { id: "copyUsername", group: "secret", icon: "copier", key: "Mod+I", when: () => live() && !!shown()?.username, run: () => v.copySelected("username") },
    { id: "copyTotp", group: "secret", icon: "totp", key: "Mod+Shift+O", when: () => live() && (shown()?.kind === "totp" || v.recordHas("totp")), run: () => v.copySelected("totp") },
    { id: "reveal", group: "secret", icon: "oeil", key: "Mod+Shift+V", when: () => v.canReveal(), run: () => v.toggleReveal() },
    {
      id: "openSite",
      group: "secret",
      icon: "identifiant",
      key: "Mod+O",
      when: () => live() && ["password", "totp"].includes(shown()?.kind ?? "") && (shown()?.hosts.length ?? 0) > 0,
      run: () => {
        const e = shown();
        if (e) void v.openSite(e);
      },
    },
    { id: "history", group: "secret", icon: "historique", key: "Mod+Shift+H", when: () => single() && !!shown(), run: () => v.openHistory() },

    {
      id: "edit",
      group: "organise",
      icon: "modifier",
      key: "Mod+E",
      when: () => single() && (v.canEdit() || v.canChangeFolder()),
      label: () => (shown() ? t("common.edit") : t("command.renameFolder")),
      run: () => (shown() ? v.editSelected() : v.renameFolder()),
    },
    {
      id: "move",
      group: "organise",
      icon: "dossier",
      key: "Mod+Shift+M",
      when: () => v.canMove() || v.canChangeFolder(),
      run: () => (v.picked || shown() ? v.moveSelected() : v.moveFolder()),
    },
    {
      id: "favorite",
      group: "organise",
      icon: "favori",
      key: "Mod+D",
      when: () => single() && live() && !v.readOnly(shown()?.locker ?? ""),
      label: () => (shown()?.favorite ? t("record.unfavorite") : t("record.favorite")),
      run: () => void v.toggleFavorite(),
    },
    { id: "pick", group: "organise", icon: "coche", key: "Mod+Shift+A", when: () => v.canPick(), label: () => (v.picked ? t("list.pickDone") : t("list.pick")), run: () => v.pickSeveral(v.picked === null) },
    { id: "undo", group: "organise", icon: "retour", key: "Mod+Z", when: () => idle() && v.lastTrashed.length > 0, run: () => void v.undoTrash() },
    { id: "restore", group: "organise", icon: "retour", key: "", when: () => !!shown()?.trash && !v.readOnly(shown()?.locker ?? ""), run: () => void v.restoreSelected() },
    {
      id: "remove",
      group: "organise",
      icon: "corbeille",
      key: "Mod+Backspace",
      also: ["Mod+Delete"],
      danger: true,
      // During a search, they erase the text until a result is pointed at.
      when: () => (idle() || v.pointed) && removable(),
      label: () => (!shown() ? t("command.deleteFolder") : shown()?.trash ? t("record.purge") : t("record.toTrash")),
      run: () => void (v.picked || shown() ? v.deleteSelected() : v.deleteFolder()),
    },

    { id: "newSecret", group: "create", icon: "plus", key: "Mod+N", anywhere: true, run: () => c.newSecret() },
    { id: "newFolder", group: "create", icon: "dossier", key: "Mod+Shift+N", also: ["Alt+D"], when: () => v.newFolderPlace() !== null, run: () => v.newFolder() },
    { id: "newLocker", group: "create", icon: "membres", key: "", anywhere: true, when: c.serverReady, run: () => c.newLocker() },

    { id: "actions", group: "app", icon: "menu", key: "Mod+K", anywhere: true, run: () => c.actions() },
    { id: "preview", group: "app", icon: "volet", key: "Alt+V", when: () => !v.inTable(), run: () => c.preview() },
    { id: "sync", group: "app", icon: "synchro", key: "Mod+Shift+S", anywhere: true, when: c.serverReady, run: () => c.sync() },
    { id: "theme", group: "app", icon: "theme", key: "", anywhere: true, run: () => c.theme() },
  ];
}

/**
 * The name of a command: for what is chosen now (`now`), or in general.
 * @param {Command} c
 * @param {boolean} now
 */
export function commandLabel(c, now) {
  // i18n-keys: command.
  if (c.label && (now || c.group === "vaults")) return c.label();
  return t(`command.${c.id}`);
}
