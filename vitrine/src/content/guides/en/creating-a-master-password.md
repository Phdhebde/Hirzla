---
title: "How to create a strong master password"
h1: "How do you create a strong master password?"
description: "Length, random passphrase, entropy, Argon2id, recovery kit: how to choose the master password for your password manager, with figures."
answer: "A good master password is long, randomly drawn, used nowhere else and memorable: a passphrase of 6 to 7 words drawn from a 2,048-word list gives 66 to 77 bits of entropy. Back it up with a recovery kit, because nobody will be able to reset it."
datePublished: 2026-12-12
dateModified: 2026-12-12
order: 3
translationOf: creer-un-mot-de-passe-maitre
productLinks:
  - href: "/en/password-generator/"
    label: "Password and passphrase generator"
  - href: "/en/security/"
    label: "Argon2id and the encryption of the Hirzla vault"
  - href: "/en/open-source-password-manager/"
    label: "Hirzla, an open source password manager"
related:
  - en/passphrase-or-password
  - en/where-to-store-passwords
  - en/choosing-a-password-manager
sources:
  - label: "CNIL, Passwords: recommendations for keeping your security under control (2022, in French)"
    href: "https://www.cnil.fr/fr/mots-de-passe-une-nouvelle-recommandation-pour-maitriser-sa-securite"
  - label: "ANSSI, Recommendations on multi-factor authentication and passwords (2021, in French)"
    href: "https://messervices.cyber.gouv.fr/guides/recommandations-relatives-lauthentification-multifacteur-et-aux-mots-de-passe"
  - label: "NIST SP 800-63B, Digital Identity Guidelines: Authentication"
    href: "https://pages.nist.gov/800-63-4/sp800-63b.html"
  - label: "RFC 9106, Argon2 Memory-Hard Function for Password Hashing"
    href: "https://www.rfc-editor.org/rfc/rfc9106"
  - label: "EFF, Dice-Generated Passphrases (7,776-word list)"
    href: "https://www.eff.org/dice"
---

## Why the master password is different

The master password is the one secret your password manager cannot keep for you: it protects all the others. It has three particular features that change how you should choose it.

- **It protects a copy that can be stolen.** If someone copies your vault file, they can try passwords on their own machine, with no limit on attempts and no account lockout. So the master password must withstand an offline attack, not just a few attempts on a login page.
- **You have to remember it.** It cannot be stored in the password manager it unlocks.
- **It cannot be reset.** In an end-to-end encrypted password manager, nobody holds what it would take to recover it. Forgetting it without a means of recovery means losing all your secrets.

The CNIL (the French data protection authority) sets the minimum level for a password used on its own, with no limit on attempts, at around 80 bits of entropy. That is a good benchmark for a master password.

## Length and randomness count, not apparent complexity

What makes a password hard to guess is the number of possibilities it was drawn from, not how it looks. `P@ssw0rd!` looks complicated, but substitutions of this kind are the first ones attack tools try.

This number of possibilities is measured in bits of [entropy](/en/glossary/#entropie): a password of *n* bits was drawn from 2*ⁿ* possibilities, and each extra bit doubles the attacker’s work. This calculation only holds for a **random** draw (dice, generator). A password you make up yourself follows predictable human habits and is worth much less than its length suggests.

NIST, in SP 800-63B, reached the same conclusion for websites: it requires them to accept long passwords (at least 64 characters) and to stop imposing composition rules (“at least one capital letter, one digit…”).

## The passphrase: the best compromise

For a secret you have to remember, a [passphrase](/en/glossary/#phrase-de-passe) made of randomly drawn words is the most practical solution. Each word adds a fixed number of bits, which depends on the size of the list:

| List | Bits per word | 5 words | 6 words | 7 words | 8 words |
| --- | --- | --- | --- | --- | --- |
| 2,048 words (French BIP-39 list) | 11 | 55 bits | 66 bits | 77 bits | 88 bits |
| 7,776 words (EFF list, in English) | 12.9 | 64.6 bits | 77.5 bits | 90.5 bits | 103.4 bits |

A phrase such as `marbre ruche tunnel girafe ozone cumuler` (an example drawn from the French list, not to be reused) can be memorised in a few days and typed without hesitation. With a 2,048-word list, 7 words give 77 bits, close to the CNIL’s 80-bit benchmark; the CNIL in fact cites a passphrase of at least 7 words as an option. 8 words exceed it.

Two conditions are essential:

1. **The words must be drawn at random**, by a generator or with dice. A phrase you compose yourself (“my grandmother’s cat is asleep”) is a quotation, not a draw, and its entropy is far lower.
2. **Do not touch up the draw** to make it look nicer. Discarding the words you do not like shrinks the list, and therefore the entropy.

The [password generator](/en/password-generator/) draws passphrases from the French list of 2,048 words, without accents. For a detailed comparison of passphrases and random passwords, see [passphrase or password: which should you choose?](/en/guides/passphrase-or-password/).

## What about a random password made of characters?

A password made of randomly drawn characters is just as strong, but harder to remember. With the 94 printable ASCII characters, each character adds 6.55 bits: 12 characters give 78.7 bits, 16 characters 104.9 bits. It is a good choice for the passwords your password manager remembers for you, less so for the one you have to type from memory every day, sometimes on a different keyboard.

## What Argon2id adds

Argon2id does not make a weak password strong; it makes each attempt more expensive. It is a key derivation function, described in RFC 9106, which turns the master password into an encryption key while deliberately consuming a lot of memory and time. An attacker who tests billions of passwords per second against a simple hash can test only a small fraction of that against a well-tuned Argon2id, and the memory requirement reduces the advantage of graphics cards and specialised chips.

The order of magnitude is still set by entropy. The following table gives the average time needed to find a passphrase (half of the possibilities) under two attack-speed assumptions, chosen for illustration and not measured:

| Phrase (2,048-word list) | Entropy | At 10,000 attempts per second | At 1 million attempts per second |
| --- | --- | --- | --- |
| 4 words | 44 bits | about 28 years | about 3 months |
| 5 words | 55 bits | about 57,000 years | about 570 years |
| 6 words | 66 bits | about 117 million years | about 1.2 million years |
| 7 words | 77 bits | about 240 billion years | about 2.4 billion years |

Each extra word multiplies the time by 2,048. Argon2id acts on the speed of attempts; length acts on the number of attempts. The two combine, but only length is up to you.

## Never reuse it

Your master password must not be used anywhere else, not even in a variant. If it has already been used on a website, it may appear in a breach, and lists of leaked passwords are the first ones an attacker tries. Do not send it to anyone, do not type it on a computer that is not yours, and do not write it down in a file.

There is no need to change it regularly: the CNIL and NIST have abandoned periodic renewal for ordinary accounts. Change it if you think it has been seen or typed on a dubious computer.

## Plan for forgetting it: the recovery kit

A strong master password that cannot be reset calls for an emergency exit, prepared before you need it. Two solutions:

- **A [recovery kit](/en/glossary/#kit-de-recouvrement) split into shares**, if your password manager offers one: an emergency key cut into shares entrusted to trusted people, a chosen number of whom are enough to reopen the vault.
- **A paper copy** of the master password, kept in a safe place, away from your devices.

During the first few weeks, type your new passphrase every day rather than using a shortcut: that is how it sticks.

## Windows Hello, Touch ID, FIDO2 key: a convenience, not a replacement

Unlocking with a fingerprint, your face or a security key saves you from retyping the master password, but it does not replace it. In most password managers, the master password remains valid and it is what protects a stolen copy of the file. So it must remain just as strong, even if you type it less often. The risk of frequent fingerprint unlocking is precisely that you forget the master password: this is where the recovery kit really comes into its own.

## What Hirzla does

Hirzla applies these principles, with a few choices worth knowing about.

- **Minimum length.** The application requires a master password of at least 12 characters. That is a floor, not a target: aim for a passphrase of 7 words or more.
- **Argon2id.** The master password is derived with Argon2id using at least 64 MiB of memory and 3 passes; the parameters are calibrated on your workstation when the vault is created, which takes a few seconds.
- **Generator.** The built-in generator, which draws in the core, offers a passphrase mode based on the French list of 2,048 words (11 bits per word) and shows the resulting entropy.
- **Recovery.** The recovery kit splits an emergency key into 2 to 16 shares, with the threshold of your choice. Without the master password and without the kit, the vault is permanently unreadable.
- **Hardware unlocking.** A FIDO2 key with the `hmac-secret` extension, Windows Hello or Touch ID can unlock the vault; the master password always remains valid. Windows Hello and Touch ID are disabled by default, because they rely on classical cryptography that a future quantum computer could attack; turning them on comes with a warning.

The documentation describes [creating the recovery kit](https://docs.hirzla.fr/en/utiliser/recouvrement/) and [unlocking with Windows Hello, Touch ID or a FIDO2 key](https://docs.hirzla.fr/en/utiliser/deverrouillage/). The [Hirzla security](/en/security/) page details the derivation and encryption of the vault.

## In short

- Draw a passphrase at random: 7 words or more from a 2,048-word list, 6 or more from a 7,776-word list.
- Do not compose it yourself, do not touch up the draw, do not reuse it anywhere.
- Argon2id slows down attempts; length remains your real protection.
- Prepare a recovery kit or a paper copy kept separately.
- Unlocking with a fingerprint or a key is a convenience; keep the master password in your memory.
