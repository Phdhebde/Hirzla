---
title: Password generator
description: Generate a strong password, a passphrase or a PIN with the Hirzla password generator, and read its entropy against a quantum search.
---

# Password generator

The Hirzla generator draws passwords, passphrases, pronounceable values, PINs or values that follow
a pattern. Each value is drawn uniformly by the core, from the system's randomness, and the gauge
shows its entropy, including against a quantum computer. By default, it produces 24 characters,
which is more than 128 bits of entropy.

Open it from **Générateur** (*Generator*), in the left-hand pane, or with ++ctrl+g++ (++cmd+g++
on macOS).

![Generator in Characters mode, Default profile: value, strength of 147 bits and settings](/assets/captures/generateur-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Generator in Characters mode, Default profile: value, strength of 147 bits and settings](/assets/captures/generateur-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

## Generating and using a value { #generer-et-utiliser-une-valeur }

1. Choose a mode at the top: **Caractères** (*Characters*), **Phrase de passe** (*Passphrase*),
   **Prononçable** (*Pronounceable*), **Code PIN** (*PIN*) or **Modèle** (*Pattern*).
2. Choose a profile, or adjust the settings: a new value is drawn on every change.
3. Use the value:
    - **Générer** (*Generate*) draws another one;
    - **Copier** (*Copy*) copies it, with the clipboard cleared after the set delay (30 seconds by
      default);
    - **Créer un secret avec** (*Create a secret with it*) opens “Nouveau secret” (*New secret*),
      with the password already filled in;
    - **Générer un lot de 10** (*Generate a batch of 10*) shows ten values, each with its own copy
      button.

In the displayed value, digits and symbols are distinguished from letters by their colour. Drawn
values are forgotten when you leave the view or the vault locks.

### From a secret's form { #depuis-le-formulaire-dun-secret }

In “Nouveau secret” or “Modifier le secret” (*Edit secret*), the **Générer** button of the
password field opens a quick generator (since version 2.1.0): choose a profile, then **Autre
valeur** (*Another value*) or **Utiliser** (*Use*). The value's entropy is shown below it.

## The five modes { #les-cinq-modes }

| Mode | Settings | Default |
| --- | --- | --- |
| Characters | “Longueur” (*Length*) from 8 to 256; **Minuscules** (*Lowercase*), **Majuscules** (*Uppercase*), **Chiffres** (*Digits*), **Symboles** (*Symbols*) families, each with a minimum count (“Au moins”, *At least*); “Symboles autorisés” (*Allowed symbols*); “Caractères exclus” (*Excluded characters*); rules | 24 characters, four families |
| Passphrase | “Nombre de mots (3 à 32)” (*Number of words (3 to 32)*); “Séparateur” (*Separator*): Tiret (*Hyphen*), Point (*Full stop*), Tiret bas (*Underscore*), Virgule (*Comma*), Espace (*Space*); “Chiffres ajoutés (0 à 4)” (*Added digits (0 to 4)*); “Majuscule au début de chaque mot” (*Capitalise each word*) | 6 words, hyphen, 1 digit |
| Pronounceable | “Nombre de syllabes (4 à 128)” (*Number of syllables (4 to 128)*); “Chiffres ajoutés (0 à 4)”; “Majuscule au début” (*Capitalise the first letter*); “Écarter les caractères qui se confondent” (*Avoid easily confused characters*) | 12 syllables, 2 digits |
| PIN | “Nombre de chiffres (4 à 12)” (*Number of digits (4 to 12)*); “Aucun chiffre répété à la suite” (*No repeated consecutive digits*); “Aucune suite montante ou descendante” (*No ascending or descending sequences*) (123, 987) | 6 digits |
| Pattern | A sequence of characters; “Symboles autorisés”; “Caractères exclus”; rules | `Aa-9999-aaa-AA` |

The rules of Characters mode:

- “Écarter les caractères qui se confondent” (`0 O o`, `1 l I`);
- “Mêmes touches en AZERTY et en QWERTY” (*Same keys on AZERTY and QWERTY*) (letters only),
  useful when typing on an unfamiliar workstation;
- “Commencer par une lettre” (*Start with a letter*);
- “Aucun caractère répété à la suite” (*No repeated consecutive characters*).

### Passphrase { #phrase-de-passe }

The words come from a French list of 2,048 words built into the core (the French BIP-39 list):
each word contributes 11 bits of entropy. The six words of the default setting contribute 66; 12
are needed to exceed 128 bits. The gauge takes added digits and options into account.

![Generator in Passphrase mode, with a batch of ten passphrases](/assets/captures/generateur-phrase-de-passe-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Generator in Passphrase mode, with a batch of ten passphrases](/assets/captures/generateur-phrase-de-passe-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

### Pattern { #modele }

Each character of the pattern sets the nature of one position:

| Character | Drawn from |
| --- | --- |
| `a` | a lowercase letter |
| `A` | an uppercase letter |
| `9` | a digit |
| `#` | a symbol |
| `*` | any of the four families |
| `\x` | the character `x` itself |

Punctuation and spaces stay as they are. The pattern `Aa-9999-aaa-AA` gives, for example,
`Kp-4071-mzr-QD`.

## Profiles { #les-profils }

A profile fills in the Characters mode settings; you can then adjust them (the profile is then
deselected). The generator opens on “Par défaut” (*Default*).

| Profile | Settings | Target |
| --- | --- | --- |
| Par défaut (*Default*) | 24 characters, at least 2 from each family, symbols `!#$%&*+-=?@^_`, no easily confused characters, no repetition, starts with a letter | 128 bits |
| Longue durée, 256 bits (*Long term, 256 bits*) | 40 characters, at least 1 from each family | 256 bits |
| Site capricieux (*Fussy website*) | 16 characters, symbols `-_!`, no repetition, starts with a letter | 80 bits |
| Wi-Fi, sans ambiguïté (*Wi-Fi, unambiguous*) | 20 characters, no symbols, no easily confused characters | 80 bits |
| Compte de service (*Service account*) | 32 characters, symbols `-_.+=^~`, no repetition | 128 bits |

## Reading the entropy { #lire-lentropie }

The **Robustesse** (*Strength*) card gives the entropy of the drawn value, in bits, once the rules
are applied:

| Line | Meaning |
| --- | --- |
| Tirages possibles (*Possible draws*) | The size of the starting set: for example “70 caractères, 24 positions” (*70 characters, 24 positions*) |
| Face à une recherche classique (*Against a classical search*) | The full entropy |
| Face à une recherche quantique (Grover) (*Against a quantum search (Grover)*) | About half |

The gauge runs from 0 to 256 bits. Its marker shows the profile's target (“Objectif du profil :
128 bits”, *Profile target: 128 bits*) or, without a profile, “Repère : 128 bits” (*Benchmark: 128
bits*); the gauge changes colour below this marker.

A quantum computer halves the useful entropy of a randomly drawn secret (Grover's algorithm). This
is why the “Longue durée” profile targets 256 bits: it keeps 128 in that case. For choosing a
master password, which you have to remember, see
[Choosing a master password](../guides/mot-de-passe-maitre.md).

## In the browser extension { #dans-lextension-de-navigateur }

The extension window has its own, simpler generator: “Longueur” from 8 to 128 (20 by default), a
“Symboles” box, a **Générer** button, and **Utiliser sur cette page** (*Use on this page*) to fill
in the new password field. It has neither modes nor profiles. See
[Filling in and saving in the browser](navigateur.md).

## From the command line { #en-ligne-de-commande }

```sh
hirzla gen                                   # 24 characters, copied
hirzla gen 32 --sans-symboles
hirzla gen 8 --mode phrase --separateur . --majuscule
hirzla gen 8 --mode pin --sans-suite
hirzla gen --modele "Aa-9999-aaa-AA"
hirzla gen --profil longue-duree
```

The entropy is shown on standard error. See
[Secrets, TOTP, connections, generator](../cli/secrets.md) and
[ADR 0068](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0068-generateur-de-mots-de-passe.md)
(in French).
