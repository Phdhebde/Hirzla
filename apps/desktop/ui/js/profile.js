// @ts-check
// Profiles: the contact details of a person (ADR 0108), in the form and on the record. The
// application copies them one by one, or the postal address as a whole; it fills no web page.

import { byId, h } from "./dom.js";
import { locale, t } from "./i18n.js";

/** @typedef {import("./api.js").ProfileCard} ProfileCard */
/** @typedef {import("./api.js").ProfileText} ProfileText */

/** The countries of ISO 3166-1, those the core accepts (checked by a test of the application). */
const COUNTRIES = "AD AE AF AG AI AL AM AO AQ AR AS AT AU AW AX AZ BA BB BD BE BF BG BH BI BJ BL BM BN BO BQ BR BS BT BV BW BY BZ CA CC CD CF CG CH CI CK CL CM CN CO CR CU CV CW CX CY CZ DE DJ DK DM DO DZ EC EE EG EH ER ES ET FI FJ FK FM FO FR GA GB GD GE GF GG GH GI GL GM GN GP GQ GR GS GT GU GW GY HK HM HN HR HT HU ID IE IL IM IN IO IQ IR IS IT JE JM JO JP KE KG KH KI KM KN KP KR KW KY KZ LA LB LC LI LK LR LS LT LU LV LY MA MC MD ME MF MG MH MK ML MM MN MO MP MQ MR MS MT MU MV MW MX MY MZ NA NC NE NF NG NI NL NO NP NR NU NZ OM PA PE PF PG PH PK PL PM PN PR PS PT PW PY QA RE RO RS RU RW SA SB SC SD SE SG SH SI SJ SK SL SM SN SO SR SS ST SV SX SY SZ TC TD TF TG TH TJ TK TL TM TN TO TR TT TV TW TZ UA UG UM US UY UZ VA VC VE VG VI VN VU WF WS YE YT ZA ZM ZW";

/** The inputs of the form, by detail. @type {[ProfileText, string][]} */
const INPUTS = [
  ["honorific", "profil-civilite"],
  ["given_name", "profil-prenom"],
  ["additional_name", "profil-autres-prenoms"],
  ["family_name", "profil-nom"],
  ["birth_date", "profil-naissance"],
  ["organization", "profil-societe"],
  ["email", "profil-mail"],
  ["phone", "profil-telephone"],
  ["street_address", "profil-adresse"],
  ["postal_code", "profil-code-postal"],
  ["locality", "profil-ville"],
  ["region", "profil-region"],
  ["country", "profil-pays"],
];

/** @param {string} id */
const input = (id) => /** @type {HTMLInputElement} */ (byId(id));

/** Name of a country in the language of the window; its code when the system does not know it. @param {string} code */
function countryName(code) {
  try {
    return new Intl.DisplayNames([locale()], { type: "region" }).of(code) ?? code;
  } catch {
    return code;
  }
}

/** Fills the form with a profile, or empties it. @param {ProfileCard | null} card */
export function fillProfile(card) {
  const select = byId("profil-pays");
  const known = COUNTRIES.split(" ").map((code) => ({ code, name: countryName(code) }));
  // A code of a later list stays offered on the profile that has it.
  if (card?.country && !known.some((c) => c.code === card.country)) known.push({ code: card.country, name: card.country });
  known.sort((a, b) => a.name.localeCompare(b.name, locale()));
  select.replaceChildren(h("option", { value: "", text: t("profile.noCountry") }), ...known.map((c) => h("option", { value: c.code, text: c.name })));
  for (const [key, id] of INPUTS) input(id).value = card?.[key] ?? "";
}

/** Empties the inputs: no detail stays in the page once the form is closed. */
export function clearProfile() {
  for (const [, id] of INPUTS) input(id).value = "";
}

/** The street, without empty lines. @param {string} text */
const lines = (text) => text.split(/\r?\n/).map((l) => l.trim()).filter(Boolean).join("\n");

/**
 * What to set and what to clear.
 * @param {ProfileCard | null} card  The profile being changed.
 * @returns {{ texts: Partial<Record<ProfileText, string>>, clear: ProfileText[] } | { refused: string, field: HTMLElement }}
 */
export function profileChanges(card) {
  /** @type {Partial<Record<ProfileText, string>>} */
  const texts = {};
  /** @type {ProfileText[]} */
  const clear = [];
  if (!input("profil-naissance").validity.valid) return { refused: t("profile.badDate"), field: byId("profil-naissance") };
  if (lines(input("profil-adresse").value).split("\n").length > 4) return { refused: t("profile.addressLines"), field: byId("profil-adresse") };
  for (const [key, id] of INPUTS) {
    const raw = input(id).value;
    const value = key === "street_address" ? lines(raw) : raw.trim();
    if (value === (card?.[key] ?? "")) continue;
    if (value) texts[key] = value;
    else clear.push(key);
  }
  return { texts, clear };
}

/**
 * The rows of a record: a label, the value shown, and what « Copier » asks the core for.
 * @param {ProfileCard} card
 * @returns {{ part: ProfileText | "address", label: string, value: string }[]}
 */
export function profileRows(card) {
  /** @type {[ProfileText | "address", string, string | null][]} */
  const rows = [
    ["honorific", t("profile.honorific"), card.honorific],
    ["given_name", t("profile.givenName"), card.given_name],
    ["additional_name", t("profile.additionalName"), card.additional_name],
    ["family_name", t("profile.familyName"), card.family_name],
    ["birth_date", t("profile.birthDate"), card.birth_date_local],
    ["organization", t("profile.organization"), card.organization],
    ["email", t("profile.email"), card.email],
    ["phone", t("profile.phone"), card.phone],
    ["street_address", t("profile.street"), card.street_address],
    ["postal_code", t("profile.postalCode"), card.postal_code],
    ["locality", t("profile.locality"), card.locality],
    ["region", t("profile.region"), card.region],
  ];
  return rows.flatMap(([part, label, value]) => (value ? [{ part, label, value }] : []));
}

/** The country of a profile, by its name. @param {ProfileCard} card */
export const profileCountry = (card) => (card.country ? countryName(card.country) : null);
