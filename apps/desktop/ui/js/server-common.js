// @ts-check
// Shared by the pages of the server mode: role names, how members and requests are named,
// fingerprints and moments as shown, and the hooks every part receives.

import { h } from "./dom.js";
import { formatDate, locale, lower, t } from "./i18n.js";

/** @typedef {import("./api.js").ApiError} ApiError */
/** @typedef {import("./api.js").ServerStatus} ServerStatus */
/** @typedef {import("./api.js").RoleName} RoleName */
/** @typedef {import("./api.js").QuorumActionName} QuorumActionName */
/** @typedef {import("./prefs.js").Prefs} Prefs */

/** The roles, in the order of `roles.md`. */
export const ROLES = /** @type {RoleName[]} */ (["owner", "manager", "editor", "reader", "blind_user", "auditor"]);

/**
 * A table of texts by role, read from the catalog each time it is read, so that it follows the
 * current language.
 * @param {(role: RoleName) => string} text
 * @returns {Readonly<Record<RoleName, string>>}
 */
function byRole(text) {
  const table = {};
  for (const r of ROLES) Object.defineProperty(table, r, { get: () => text(r), enumerable: true });
  return /** @type {Readonly<Record<RoleName, string>>} */ (Object.freeze(table));
}

/** Role names, in the order of `roles.md`. */
// i18n-keys: server.role.
export const ROLE_NAMES = byRole((r) => t(`server.role.${r}`));

/** What each role may do in a locker, in one line (docs/roles.md), shown under the choice. */
// i18n-keys: server.roleHint.
export const ROLE_HINTS = byRole((r) => t(`server.roleHint.${r}`));

/**
 * A role name inside a sentence: lower case, except in German, where nouns keep their capital.
 * @param {RoleName} role
 */
export function roleInline(role) {
  return locale() === "de" ? ROLE_NAMES[role] : lower(ROLE_NAMES[role]);
}

/** Roles that may write secrets in a shared locker. */
export const WRITING_ROLES = /** @type {RoleName[]} */ (["owner", "manager", "editor"]);

/**
 * A name between the quotation marks of the language.
 * @param {string} name
 */
export function quoted(name) {
  return t("server.quoted", { name });
}

/**
 * How a member is called: its display name when the core verified one, else the start of its
 * identifier. The fingerprint, shown next to it, stays the proof.
 * @param {string | null | undefined} name @param {string | null | undefined} member
 */
export function memberLabel(name, member) {
  return name || (member ? `${member.slice(0, 8)}…` : t("server.member.unknown"));
}

/**
 * @param {QuorumActionName} action @param {string} who  The member targeted, as {@link memberLabel} calls it.
 * @param {RoleName | null} role @param {number | null} quorum
 */
export function actionText(action, who, role, quorum) {
  if (action === "owner_removal") return t("server.action.ownerRemoval", { who });
  if (action === "owner_role_change") return t("server.action.ownerRoleChange", { who, role: role ? roleInline(role) : "?" });
  if (action === "org_policy") return t("server.action.orgPolicy");
  return t("server.action.policy", { quorum: quorum ?? "?" });
}

/**
 * A fingerprint for a sentence: grouped, or « unknown here » when this device has none.
 * @param {string | null | undefined} fp
 */
export function fingerprintOrUnknown(fp) {
  return fp ? grouped(fp) : t("server.fingerprint.unknownHere");
}

/**
 * The state of a member key: compared out of band by the user, or not yet.
 * @param {boolean} verified
 */
export function keyState(verified) {
  return verified
    ? h("span", { class: "etat etat-scelle" }, [h("span", { class: "forme forme-carre", "aria-hidden": "true" }), t("server.key.verified")])
    : h("span", { class: "etat etat-alerte" }, [h("span", { class: "forme forme-triangle", "aria-hidden": "true" }), t("server.key.toVerify")]);
}

/**
 * A fingerprint in groups of five characters, easier to compare aloud.
 * @param {string | null | undefined} fp
 */
export function grouped(fp) {
  return (fp ?? "").replace(/(.{5})(?=.)/g, "$1 ");
}

/** The hour and minute of a moment, for the current language. @param {number} ms */
export function timeOf(ms) {
  return formatDate(ms, { hour: "2-digit", minute: "2-digit" });
}

/** A moment: « today at » and the time, or the date and time. @param {number} ms */
export function when(ms) {
  const today = new Date().toDateString() === new Date(ms).toDateString();
  return today ? t("server.todayAt", { time: timeOf(ms) }) : formatDate(ms);
}

/**
 * @typedef {object} ServerHooks
 * @property {Prefs} prefs  Display preferences, including the background synchronisation.
 * @property {(e: ApiError) => boolean} onError  True when handled globally (locked vault, lost core).
 * @property {() => Promise<void>} onChanged  The lockers may have changed: refresh the list.
 * @property {(status: ServerStatus | null) => void} onStatus  New state of the server mode.
 * @property {(section?: string) => void} onShow  Show the server view, on one of its sections.
 * @property {(id: string) => void} onNewLocker  A shared locker was created: show it.
 */
