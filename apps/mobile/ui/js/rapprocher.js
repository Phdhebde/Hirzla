// The secrets that look like the account of a TOTP read by the camera (ADR 0106 § 3). Only an
// order of the list: any application may have written the names, and the user chooses.

/** @param {string | null | undefined} texte */
const reduit = (texte) => (texte ?? "").normalize("NFD").replace(/\p{M}/gu, "").toLowerCase().replace(/[^\p{L}\p{N}]/gu, "");

/** Shorter names are found everywhere. */
const MINIMUM = 3;

/** The best first, at most `max`. A secret must look like the issuer; without an issuer, its user
 * name must be the account.
 * @template {{ title: string, username: string | null, hosts: string[] }} E
 * @param {E[]} entrees @param {{ issuer: string | null, account: string | null }} compte
 * @param {number} [max] @returns {E[]} */
export function rapprocher(entrees, compte, max = 5) {
  const emetteur = reduit(compte.issuer);
  const nom = reduit(compte.account);
  /** @param {E} e */
  const note = (e) => {
    const memeNom = nom !== "" && reduit(e.username) === nom;
    if (emetteur.length < MINIMUM) return emetteur === "" && memeNom ? 1 : 0;
    const titre = reduit(e.title);
    const proche = titre === emetteur ? 4
      : titre.includes(emetteur) || (titre.length >= MINIMUM && emetteur.includes(titre)) ? 3
        : e.hosts.some((h) => reduit(h).includes(emetteur)) ? 2 : 0;
    return proche && proche + (memeNom ? 4 : 0);
  };
  return entrees.map((e) => ({ e, n: note(e) })).filter((x) => x.n > 0)
    .sort((a, b) => b.n - a.n).slice(0, max).map((x) => x.e);
}
