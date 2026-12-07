// Pure decisions of the extension, kept apart so that they can be tested without a browser.

const HEX32 = /^[0-9a-f]{32}$/;

/**
 * Checks what `scripting.executeScript` returned for an injection into the main frame: one
 * result, from frame 0, whose page reports being the top-level document of `expectedOrigin`.
 * Anything else is a refusal, never a partial success.
 * @param {unknown} results
 * @param {string} expectedOrigin
 * @returns {{ok: true, value: object} | {ok: false, reason: string}}
 */
export function checkInjection(results, expectedOrigin) {
  if (!Array.isArray(results) || results.length !== 1) return { ok: false, reason: 'frame' };
  const [r] = results;
  if (!r || typeof r !== 'object' || r.frameId !== 0) return { ok: false, reason: 'frame' };
  const v = r.result;
  if (!v || typeof v !== 'object') return { ok: false, reason: 'inject' };
  if (v.top !== true) return { ok: false, reason: 'frame' };
  if (v.origin !== expectedOrigin) return { ok: false, reason: 'origin' };
  if (v.ok !== true) return { ok: false, reason: typeof v.reason === 'string' ? v.reason : 'inject' };
  return { ok: true, value: v };
}

/** Longest vault alias, in UTF-16 units (64 bytes at most in the registry). */
const MAX_ALIAS = 64;

/**
 * The vault an element of the host comes from (several vaults, ADR 0085): its identifier and
 * its alias, or null when the element names none. A malformed vault makes the element
 * unusable: `undefined`.
 * @param {{vault?: unknown, alias?: unknown}} e
 * @returns {{vault: string, alias: string} | null | undefined}
 */
function vaultOf(e) {
  if (e.vault === undefined && e.alias === undefined) return null;
  if (typeof e.vault !== 'string' || !HEX32.test(e.vault)) return undefined;
  if (typeof e.alias !== 'string' || e.alias === '' || e.alias.length > MAX_ALIAS) return undefined;
  return { vault: e.vault, alias: e.alias };
}

/**
 * Keeps only well-formed entries from the host's answer to `match`. With several vaults each
 * entry also carries the identifier and the alias of its vault.
 * @param {unknown} entries
 * @returns {{locker: string, id: string, title: string, username: string | null, vault?: string, alias?: string}[]}
 */
export function sanitizeEntries(entries) {
  if (!Array.isArray(entries)) return [];
  const out = [];
  for (const e of entries) {
    if (!e || typeof e !== 'object') continue;
    if (typeof e.locker !== 'string' || !HEX32.test(e.locker)) continue;
    if (typeof e.id !== 'string' || !HEX32.test(e.id)) continue;
    if (typeof e.title !== 'string') continue;
    const where = vaultOf(e);
    if (where === undefined) continue;
    const username = typeof e.username === 'string' ? e.username : null;
    out.push({ locker: e.locker, id: e.id, title: e.title, username, ...(where ?? {}) });
  }
  return out;
}

const VAULT_STATES = ['absent', 'locked', 'unlocked', 'unavailable'];

/**
 * Keeps only well-formed vaults from the host's answer to `status` (several vaults,
 * ADR 0085). Without the vault registry the host names none: an empty list.
 * @param {unknown} vaults
 * @returns {{vault: string, alias: string, state: string, isDefault: boolean, target: boolean}[]}
 */
export function sanitizeVaults(vaults) {
  if (!Array.isArray(vaults)) return [];
  const out = [];
  for (const v of vaults) {
    if (!v || typeof v !== 'object') continue;
    const where = vaultOf(v);
    if (!where) continue;
    if (!VAULT_STATES.includes(v.state)) continue;
    out.push({ ...where, state: v.state, isDefault: v.default === true, target: v.target === true });
  }
  return out;
}

/** Longest locker or folder name shown, in UTF-16 units. */
const MAX_NAME = 512;
/** Deepest folder path shown (the core allows 32 levels). */
const MAX_DEPTH = 32;

/**
 * Keeps only well-formed lockers from the host's answer to `targets` (`api-locale.md` § 28):
 * where a login or a passkey may be saved, each with its folders.
 * @param {unknown} lockers
 * @returns {{locker: string, name: string, personal: boolean, folders: {folder: string, name: string, parent: string | null}[]}[]}
 */
export function sanitizeTargets(lockers) {
  if (!Array.isArray(lockers)) return [];
  const out = [];
  for (const l of lockers) {
    if (!l || typeof l !== 'object') continue;
    if (typeof l.locker !== 'string' || !HEX32.test(l.locker)) continue;
    if (typeof l.name !== 'string' || l.name === '' || l.name.length > MAX_NAME) continue;
    if (out.some((o) => o.locker === l.locker)) continue;
    const folders = [];
    for (const f of Array.isArray(l.folders) ? l.folders : []) {
      if (!f || typeof f !== 'object') continue;
      if (typeof f.folder !== 'string' || !HEX32.test(f.folder)) continue;
      if (typeof f.name !== 'string' || f.name === '' || f.name.length > MAX_NAME) continue;
      // No parent (absent, or null once sanitized): at the root of the locker.
      const root = f.parent === undefined || f.parent === null;
      if (!root && (typeof f.parent !== 'string' || !HEX32.test(f.parent))) continue;
      if (folders.some((o) => o.folder === f.folder)) continue;
      folders.push({ folder: f.folder, name: f.name, parent: f.parent ?? null });
    }
    out.push({ locker: l.locker, name: l.name, personal: l.personal === true, folders });
  }
  return out;
}

/**
 * The folders of a locker in the order of its tree (each folder followed by its
 * sub-folders, siblings in the core's order), with their path for display:
 * « Banques / Pro ». A folder whose parent is unknown is shown at the root.
 * @param {{folder: string, name: string, parent: string | null}[]} folders
 * @returns {{folder: string, label: string, depth: number}[]}
 */
export function folderPaths(folders) {
  const known = new Set(folders.map((f) => f.folder));
  const parentOf = (f) => (f.parent !== null && known.has(f.parent) && f.parent !== f.folder ? f.parent : null);
  const out = [];
  const seen = new Set();
  const walk = (parent, prefix, depth) => {
    if (depth >= MAX_DEPTH) return;
    for (const f of folders) {
      if (seen.has(f.folder) || parentOf(f) !== parent) continue;
      seen.add(f.folder);
      const label = prefix === '' ? f.name : `${prefix} / ${f.name}`;
      out.push({ folder: f.folder, label, depth });
      walk(f.folder, label, depth + 1);
    }
  };
  walk(null, '', 0);
  // Folders in a cycle, or too deep: still offered, at the root.
  for (const f of folders) {
    if (!seen.has(f.folder)) out.push({ folder: f.folder, label: f.name, depth: 0 });
  }
  return out;
}

/**
 * Whether a login with this user name already exists among `entries` (the extension does not
 * replace a saved password: that is done in the application).
 * @param {{username: string | null}[]} entries
 * @param {string | null} username
 */
export function alreadySaved(entries, username) {
  const u = username ?? null;
  return entries.some((e) => (e.username ?? null) === u);
}

const MESSAGES = {
  unsupported_page: 'Hirzla ne remplit que les pages servies en https.',
  host_unavailable:
    "L'hôte Hirzla n'est pas installé pour ce navigateur. Voir la notice d'installation de l'extension.",
  host_error: "Réponse non valide de l'hôte Hirzla.",
  core_not_running: "Le noyau Hirzla n'est pas démarré. Ouvrez le coffre avec l'application ou « hirzla unlock ».",
  untrusted_core: "Le processus à l'écoute n'est pas le noyau Hirzla attendu : connexion refusée.",
  core_error: 'La connexion au noyau Hirzla a échoué.',
  no_vault: "Aucun coffre. Créez-le avec l'application ou « hirzla init ».",
  locked: "Le coffre est verrouillé. Ouvrez-le avec l'application ou « hirzla unlock », puis rouvrez Hirzla.",
  no_app: 'Ouvrez Hirzla sur ce poste.',
  not_found: 'Aucun identifiant enregistré pour ce site exact.',
  unauthorized: "Opération refusée par le noyau pour l'extension.",
  invalid_origin: "L'adresse de la page n'est pas une origine https valide.",
  invalid_input: 'Valeur refusée : trop longue ou mal formée.',
  bad_request: "Message refusé par l'hôte Hirzla.",
  throttled: 'Trop d’essais. Réessayez plus tard.',
  busy: 'Le noyau est occupé. Réessayez.',
  navigated: 'La page a changé entre-temps. Rouvrez Hirzla sur la page voulue.',
  frame: 'Remplissage refusé : seul le document principal de la page est rempli.',
  origin: "Remplissage refusé : l'origine de la page ne correspond pas.",
  inject: 'Impossible d’agir sur cette page.',
  no_field: 'Aucun champ de mot de passe visible sur cette page.',
  hidden: 'Remplissage refusé : le champ de mot de passe est masqué ou recouvert.',
  no_password: 'Saisissez d’abord un mot de passe dans la page.',
  exists: 'Un identifiant avec ce nom existe déjà pour ce site. Modifiez-le dans l’application.',
  too_large: 'Réponse trop volumineuse.',
  unknown_vault: 'Ce coffre n’est plus inscrit sur ce poste. Rouvrez Hirzla.',
  unsupported_version: 'Le noyau Hirzla de ce poste est trop ancien pour cette opération. Mettez Hirzla à jour.',
};

/**
 * A message for the user, in French, for an error code of the host, the core or the
 * extension. Unknown codes get a generic message: the code itself is never shown raw.
 * @param {string} code
 */
export function messageFor(code) {
  return Object.prototype.hasOwnProperty.call(MESSAGES, code)
    ? MESSAGES[code]
    : 'Opération impossible.';
}
