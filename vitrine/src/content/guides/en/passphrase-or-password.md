---
title: "Passphrase vs password: which should you use?"
h1: "Passphrase or password: which should you choose?"
description: "Passphrase or random password: entropy explained simply, typing on a different keyboard layout, and which format to choose for each use."
answer: "At equal entropy, a passphrase and a random password are equally resistant; the difference lies in how they are used. Choose a passphrase for what you have to remember or type yourself, and a random password made of characters for what your password manager remembers and fills in for you."
datePublished: 2026-12-12
dateModified: 2026-12-12
order: 4
translationOf: phrase-de-passe-ou-mot-de-passe
productLinks:
  - href: "/en/password-generator/"
    label: "Password and passphrase generator"
  - href: "/en/open-source-password-manager/"
    label: "Hirzla, an open source password manager"
  - href: "/en/post-quantum/"
    label: "Hirzla and the quantum threat"
related:
  - en/creating-a-master-password
  - en/choosing-a-password-manager
  - en/quantum-computers-and-passwords
sources:
  - label: "CNIL, Passwords: recommendations for keeping your security under control (2022, in French)"
    href: "https://www.cnil.fr/fr/mots-de-passe-une-nouvelle-recommandation-pour-maitriser-sa-securite"
  - label: "NIST SP 800-63B, Digital Identity Guidelines: Authentication"
    href: "https://pages.nist.gov/800-63-4/sp800-63b.html"
  - label: "French BIP-39 word list (2,048 words)"
    href: "https://github.com/bitcoin/bips/blob/master/bip-0039/french.txt"
  - label: "EFF, Dice-Generated Passphrases (7,776-word list)"
    href: "https://www.eff.org/dice"
  - label: "Hirzla, ADR 0068: password generator, modes, rules, entropy, profiles (in French)"
    href: "https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0068-generateur-de-mots-de-passe.md"
---

## The difference in one sentence

A password is a sequence of characters; a passphrase is a sequence of words. Both can be drawn at random, and it is the randomness of the draw, measured in bits of entropy, that makes them strong, not their form.

| | Random password | Random passphrase |
| --- | --- | --- |
| Example | `q7#Vt2!mRz9kLp4w` | `marbre ruche tunnel girafe ozone cumuler` |
| Unit drawn | One character | One word |
| Bits per unit | 6.55 (94 printable ASCII characters) | 11 (2,048-word list) |
| Length for about 80 bits | 13 characters | 8 words (88 bits); 7 words give 77 bits |
| Easy to remember | Hardly | Easily |
| Typing, reading out | Slowly, with mistakes | Quickly, without ambiguity |
| Accepted by every website | Most of the time | Not always (maximum length, spaces) |

The examples above have been published: do not use them. The passphrase example uses words from the French list.

## Entropy, simply

Entropy measures the number of possibilities a secret was drawn from. A secret of *n* bits is one draw among 2*ⁿ* possibilities; each extra bit doubles the number of attempts needed to find it.

The calculation is a multiplication: for a uniform draw, the entropy is the length multiplied by the base-2 logarithm of the size of the set each unit is drawn from.

- One character out of 94: log₂(94) ≈ 6.55 bits. 16 characters: 104.9 bits.
- One character out of 62 (letters and digits): 5.95 bits. 14 characters: 83.4 bits.
- One word out of 2,048: log₂(2,048) = exactly 11 bits. 6 words: 66 bits.
- One word out of 7,776: log₂(7,776) ≈ 12.9 bits. 6 words: 77.5 bits.
- One digit: log₂(10) ≈ 3.32 bits. A 6-digit PIN: 19.9 bits.

This calculation assumes that **each unit is drawn at random**. It does not apply to a password or phrase that you make up: an attacker does not test every combination, they first test dictionary words, dates, classic substitutions and passwords that have already leaked. The CNIL (the French data protection authority), which also reasons in terms of entropy, takes around 80 bits as the minimum level for a password used on its own.

## When to prefer a passphrase

A passphrase is the right choice for any secret a human has to remember, type or read out.

- **The master password** of your password manager, which you type from memory every day. See [creating a strong master password](/en/guides/creating-a-master-password/).
- **Your computer session**, which the password manager cannot fill in.
- **A secret passed on by word of mouth**, such as the password of an encrypted file handed to a colleague: words can be read out without “is that a zero or an O?”.
- **A console without copy and paste**: BIOS, virtual machine console, emergency remote access.

## When to prefer a password made of characters

A random password made of characters is the right choice for everything your password manager remembers and fills in for you. You never read it; it does not matter that it is hard to remember, and it fits within the length limits of most websites. For an ordinary online account, 20 to 24 random characters are more than enough.

Some services still impose rules (maximum length, forbidden or mandatory symbols). NIST requires websites to stop imposing composition rules and to accept at least 64 characters, but not all of them comply: a good generator must be able to adapt without silently weakening the result.

## Typing a secret on a different keyboard

The keyboard layout is a real trap: a secret that is easy to type on an AZERTY keyboard (the French layout) can become impossible to enter on QWERTY, or the other way round. The problem appears when the active layout does not match the keys printed on the keyboard: boot or BIOS console, virtual machine, remote control, a computer abroad.

- **Accented letters** (é, è, ç) do not exist on every keyboard and are rejected by some websites. A passphrase without accents avoids the problem, with no loss of entropy if the list is built that way.
- **The letters a, q, z, w and m** move between AZERTY and QWERTY. The other 21 letters of each case are in the same place.
- **Digits** require the Shift key on AZERTY, not on QWERTY.
- **Symbols** are not in the same place from one system to another.

A passphrase without accents solves the first point, not the others: it almost always contains an *a* or an *m*. For a secret that must be typed correctly whatever the layout, you need a password limited to the letters that do not move, and longer to compensate.

## The Hirzla generator: five modes

The Hirzla generator offers five modes, so you can choose the form suited to each use. Values are drawn by the core, from the system’s randomness, uniformly: a candidate that breaks a rule is discarded and drawn again in full, never “corrected”.

| Mode | Units drawn | Limits | Bits per unit |
| --- | --- | --- | --- |
| Characters | Characters from the chosen families (lowercase, uppercase, digits, symbols) | 8 to 256 characters | Depends on the families |
| Passphrase | Words from the French BIP-39 list, without accents | 3 to 32 words | 11 |
| Pronounceable | Consonant-vowel syllables, in blocks of three separated by `-` | 4 to 128 syllables | 6.4 (85 syllables) |
| PIN | Digits | 4 to 12 digits | 3.32 |
| Template | One position per character of the template (`a`, `A`, `9`, `#`, `*`) | 256 bytes at most | Depends on the position |

A few useful details:

- **Passphrase.** The list has 2,048 words of 5 to 8 letters, distinct from their first four letters once accents are removed. The separator, the initial capital letter and a number of 1 to 4 digits placed at random can be adjusted.
- **Rules.** “Sans ambigus” (*no ambiguous characters*) removes `0 O o 1 l I`. “Mêmes touches en AZERTY et en QWERTY” (*same keys on AZERTY and QWERTY*) keeps only the 21 letters of each case that do not move and excludes all digits and symbols. “Sans répétition” (*no repetition*), “commence par une lettre” (*starts with a letter*) and, for the PIN, “sans suite” (*no sequence*) complete the list. The application interface is in French; these are its labels.
- **Exact entropy.** The entropy displayed is calculated on what the rules actually let through, not estimated. It is given against a classical search, and halved against a quantum search (Grover’s algorithm).
- **No silent adjustment.** A contradictory setting is refused rather than corrected, so that the result is never weaker than what the screen shows.

## The built-in profiles

Five profiles fill in the settings in one click. Their entropy is that of the actual draw, rules included:

| Profile | Settings | Entropy | Target |
| --- | --- | --- | --- |
| Par défaut (*Default*) | 24 characters, four families (at least 2 of each), symbols `!#$%&*+-=?@^_`, no ambiguous characters, no repetition, starts with a letter | 145.1 bits | 128 bits |
| Longue durée (*Long term*) | 40 characters, four families, default symbols, no rules | 259.6 bits | 256 bits |
| Site capricieux (*Fussy website*) | 16 characters, four families, symbols `-_!`, no repetition, starts with a letter | 94.6 bits | 80 bits |
| Wi-Fi | 20 letters and digits, no ambiguous characters | 116.0 bits | 80 bits |
| Compte de service (*Service account*) | 32 characters, four families, symbols `-_.+=^~`, no repetition | 194.7 bits | 128 bits |

The “Longue durée” (*long term*) profile targets 256 bits so that 128 remain against a quantum search. As a passphrase, the same target takes 24 words (264 bits): this is where the character password keeps the advantage of compactness. For the quantum question in general, see [quantum computers and passwords](/en/guides/quantum-computers-and-passwords/).

The [website’s password generator](/en/password-generator/) lets you try these formats. In the application, the generator is described in [the documentation on secrets](https://docs.hirzla.fr/en/utiliser/secrets/), and the details of the rules and of the entropy calculation in ADR 0068, cited in the sources.

## Why not a longer word list?

A longer list gives more bits per word: 12.9 bits for the EFF’s 7,776-word list, against 11 for the 2,048-word list. You then need one word fewer for the same entropy. Hirzla uses the French BIP-39 list because no French list of 7,776 words has, to date, a licence and construction rules as clear. With 2,048 words, simply add a word: 7 words give 77 bits, 8 words 88 bits.

## In short

- The form does not matter; the entropy of a random draw does.
- A passphrase for what you remember, type or read out; random characters for what the password manager fills in.
- Aim for about 80 bits for a secret that must hold up on its own: 7 to 8 words from a 2,048-word list, 13 ASCII characters or more.
- For an unfamiliar keyboard, avoid accents, and for complete safety limit yourself to the letters that do not move between AZERTY and QWERTY.
