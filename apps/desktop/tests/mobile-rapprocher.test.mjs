// The secrets the Android application puts first for a TOTP read by the camera (ADR 0106 § 3).
import assert from "node:assert/strict";
import test from "node:test";
import { rapprocher } from "../../mobile/ui/js/rapprocher.js";

const secret = (title, username = null, ...hosts) => ({ title, username, hosts });
const titres = (l) => l.map((e) => e.title);

test("the issuer is looked for in the title, then in the sites", () => {
  const e = [secret("Forge", null, "github.com"), secret("GitHub travail"), secret("Banque"), secret("GitHub")];
  assert.deepEqual(titres(rapprocher(e, { issuer: "GitHub", account: null })), ["GitHub", "GitHub travail", "Forge"]);
});

test("the account decides between two secrets of the same site", () => {
  const e = [secret("GitHub", "max"), secret("GitHub perso", "Ada@exemple.fr")];
  assert.deepEqual(titres(rapprocher(e, { issuer: "GitHub", account: "ada@exemple.fr" })), ["GitHub perso", "GitHub"]);
});

test("accents, case and spaces do not count", () => {
  assert.equal(rapprocher([secret("societe generale")], { issuer: "Société Générale", account: null }).length, 1);
});

test("the account alone never brings another site forward", () => {
  const e = [secret("Banque", "ada")];
  assert.deepEqual(rapprocher(e, { issuer: "GitHub", account: "ada" }), []);
  assert.equal(rapprocher(e, { issuer: null, account: "ada" }).length, 1);
});

test("an issuer that says nothing proposes nothing, and the list stays short", () => {
  const e = Array.from({ length: 9 }, () => secret("GitHub", "x", "github.com"));
  for (const issuer of ["", "g", "··", null]) assert.deepEqual(rapprocher(e, { issuer, account: null }), []);
  assert.equal(rapprocher(e, { issuer: "GitHub", account: null }).length, 5);
});
