---
title: Brand guidelines and vocabulary
description: "Hirzla's brand guidelines for the interface and documentation: hex colours, typefaces, logo, tone of voice and required vocabulary."
---

# Brand guidelines and vocabulary

This page brings together what you must follow when writing interface text, a documentation page
or a Hirzla screen: colours, typefaces, logo, tone and vocabulary. The reference is the
repository's [`brand/`](https://github.com/Phdhebde/Hirzla/tree/main/brand) folder
(`README.md`, `tokens.css`, `tokens.json`, in French).

## Colours { #couleurs }

| Name | Hexadecimal | Use |
| --- | --- | --- |
| Braise (*Ember*) | `#EF753C` | Single accent, less than 10% of a surface: logo, states, favourites. Never a button colour. |
| Braise foncée (*Dark ember*) | `#B8501C` | Links and orange text on a light background. |
| Fonte (*Cast iron*) | `#1B2023` | Dark background; text placed on Braise. |
| Ardoise (*Slate*) | `#30373C` | Dark surfaces; body text on a light background. |
| Acier (*Steel*) | `#5C6870` | Secondary text on a light background. |
| Brume (*Mist*) | `#A9B4BA` | Secondary text on a dark background. |
| Trait (*Line*) | `#DDE3E6` | Borders and separators. |
| Givre (*Frost*) | `#F5F7F8` | Light background; text on a dark background. |
| Glacier (*Glacier*) | `#8FB3C2` | Cryptographic markers, diagrams. |

State colours:

| State | Text | Background | Shape |
| --- | --- | --- | --- |
| Sealed | `#1F6245` | `#E3F1EA` | square |
| Unlocked | `#8A3A12` | `#FDEBDD` | circle |
| Alert | `#9B2520` | `#FBE4E2` | triangle |

Rules:

- text placed on Braise is always in Fonte, never in white;
- orange text on a light background is in Braise foncée, not in Braise;
- a state is recognised by its shape as much as by its colour;
- selection and hover are in neutral grey, never tinted.

## Typefaces { #typographies }

All three families are under the OFL licence and **embedded**: nothing is loaded from a CDN,
either in the application or on this site.

| Family | Use |
| --- | --- |
| Space Grotesk | The whole interface (headings, text, buttons), in weight 400 or 500. Weight 600 is reserved for the HIRZLA logotype, with +6% letter spacing. |
| JetBrains Mono | Any value that people copy: secrets, fingerprints, paths, commands. |
| Inter | Long text in documents and on the site. |

No section headings in spaced capitals: normal case.

## Logo { #logo }

The “layers” symbol: two hexagonal rings with offset openings around an ember-coloured core,
representing the two layers of encryption, classical and post-quantum, around the secret.

| File (`brand/logo/`) | Use |
| --- | --- |
| `hirzla-symbole-fond-sombre.svg` | Reference version, on Fonte |
| `hirzla-symbole-fond-clair.svg` | Documents, light interfaces |
| `hirzla-symbole-monochrome.svg` | Single ink, on Braise |
| `hirzla-symbole-petit-fond-clair.svg`, `hirzla-symbole-petit-fond-sombre.svg` | Below 24 px: a single ring, enlarged core (icon, favicon) |

Rules: clear space of a quarter of the symbol's height; do not rotate the rings or align their
openings; no gradient or shadow; ember only in the centre. In a sentence, write “Hirzla”, not
“HIRZLA”.

The name, logo and brand guidelines are not licensed under the software's licence: see
[Licence](../aide/licence.md#marque).

## Interface { #interface }

- Flat surfaces: space separates, with a thin line only between columns.
- Pill-shaped buttons; a single primary action per area.
- Corner radii: 12 px for cards, 20 px for dialogs.

## Tone { #ton }

Factual, sober, direct, using the formal **vous** in French (*you* in English).

| We write | We do not write |
| --- | --- |
| « Le coffre est verrouillé. » (*The vault is locked.*) | « Oups, votre coffre est fermé ! » (*Oops, your vault is closed!*) |
| « Accès refusé : votre rôle ne couvre pas ce casier. Demandez l'accès à son propriétaire. » (*Access denied: your role does not cover this locker. Ask its owner for access.*) | A vague message, or one that gives a detail useful to an attacker |
| « Conçu selon les recommandations de l'ANSSI. Ni certifié ni qualifié à ce jour. » (*Designed according to the recommendations of ANSSI, the French national cybersecurity agency. Neither certified nor qualified to date.*) | “ANSSI certified”, “qualified”, “compliant” with a standard |
| What the product actually does, with its limitations | “military-grade security”, “tamper-proof”, “unbreakable” |

An error message says what happened and what to do, without ever quoting secret data.

## Required vocabulary { #vocabulaire-impose }

These terms are set by [`docs/glossaire.md`](https://github.com/Phdhebde/Hirzla/blob/main/docs/glossaire.md)
(in French): French in the interface and the documentation, English in the code. Use exactly
these names. The terms for the English documentation are set by
[`docs/traduction.md`](https://github.com/Phdhebde/Hirzla/blob/main/docs/traduction.md) (in French).

| French | Code | English (documentation) | Avoid (in French) |
| --- | --- | --- | --- |
| coffre | `Vault` | vault | base, portefeuille (*database, wallet*) |
| casier | `Locker` | locker | collection, coffre partagé (*collection, shared vault*) |
| dossier | `Folder` | folder | répertoire, groupe (*directory, group*) |
| secret | `Secret` | secret | entrée, élément (*entry, item*) |
| scellé / descellé | `sealed` / `unsealed` | sealed / unsealed | chiffré / déchiffré (*encrypted / decrypted*, for the state of a secret) |
| verrouillé / ouvert | `locked` / `unlocked` | locked / unlocked | déverrouillé (*unlocked*, for the state of the vault) |
| bail | `Lease` | lease | accès temporaire, jeton (*temporary access, token*) |
| noyau | `Core` | core | moteur, démon, service (*engine, daemon, service*) |
| appareil | `Device` | device | terminal (*terminal*) |
| membre | `Member` | member | utilisateur (*user*, in a locker) |
| empreinte | `Fingerprint` | fingerprint | hash, condensat (*hash, digest*) |
| kit de recouvrement | `RecoveryKit` | recovery kit | clés de secours, codes de récupération (*backup keys, recovery codes*) |
| registre de transparence | `KeyLog` | transparency log | annuaire des clés (*key directory*) |
| sceau | `Seal` | seal | coffre du serveur (*server vault*) |
| clé d'éditeur | `PublisherKey` | publisher key | certificat (*certificate*) |

We say “mode Self” and “mode Serveur” in French, with a capital letter (“Self mode” and
“Server mode” in English). The server is written `hirzlad`, as code. The action verb is
“déverrouiller” or “ouvrir” (*unlock*, *open*), the state is “ouvert” (*unlocked*). The full list,
with the meaning of each term, is in the [glossary](../aide/glossaire.md).

## On this site { #sur-ce-site }

In addition to the above, the pages of this site follow a few formatting rules:

- a page covers one task or one question, and starts with a sentence that says what it lets you
  do;
- exact interface labels are in bold (**Nouveau secret**), menu paths are written
  “Réglages › Sécurité › Coffre”; in the translations of this site, the French label is followed
  at its first occurrence by its translation in italics: **Nouveau secret** (*New secret*);
- commands, paths and fingerprints are in `code`;
- no em dash as punctuation, no decorative emoji, no image or font loaded from another site;
- anything not in a published version is flagged by a “Next version”, “Not yet available” or
  “In development” box.
