---
title: Choose a master password
description: "Choose a strong master password for your password manager: random passphrase, generator, Argon2id and a recovery kit in case you forget it."
---

# Choose a master password

The master password is the key to your Hirzla vault. The best choice is a **passphrase of at
least six words drawn at random** by a generator, learnt by heart, used nowhere else, and
backed up by a **recovery kit** in case you forget it. This page explains why, and how to do
it with Hirzla.

## Why it matters so much { #pourquoi-il-compte-autant }

Your vault is an encrypted file on your workstation. Anyone who obtains a copy of it (theft of
the computer, a carelessly stored backup, malware) can try passwords on that copy as often as
they like, without going through Hirzla.

Hirzla slows down each attempt, but it cannot make up for a password that is easy to guess:

- **Argon2id.** The master password goes through Argon2id, a deliberately slow and
  memory-hungry function. When the vault is created, Hirzla calibrates it on your
  workstation so that one derivation takes about a second, with up to 1 GiB of memory
  (64 MiB minimum). An attacker pays this cost on every attempt.
- **Waiting after failures.** After three failures, the core imposes an increasing wait, up
  to 300 seconds. This protection only applies to attempts made through Hirzla, not to a
  stolen copy of the file.

!!! warning "Limitation"
    Without a [device-bound vault](../utiliser/deverrouillage.md), a copy of the vault file is
    protected only by Argon2id and by the strength of your master password. The device-bound
    vault, which combines the password with the computer's chip, currently exists only on
    macOS and from the command line (`hirzla methods bind`).

## Good habits { #les-bons-reflexes }

1. **Draw it at random.** A password you make up follows habits (first name, date,
   quotation, numbers in place of letters) that attack tools know about. The randomness of a
   generator has none.
2. **Prefer a passphrase.** Several common words, separated, are easier to remember and to
   type than a string of symbols of the same strength.
3. **Aim for length.** Each extra word multiplies the attacker's work. Hirzla requires at
   least 12 characters; a six-word passphrase goes well beyond that.
4. **Never reuse it.** The master password is for Hirzla only: not your session, not your
   email, not a former password manager.
5. **Do not store it on a computer.** Not in a file, not in another password manager, not in
   a note on your phone.
6. **Plan for forgetting it** with a recovery kit (see below), rather than with a note stuck
   under the keyboard.

## Generate a passphrase with Hirzla { #generer-une-phrase-de-passe-avec-hirzla }

The Hirzla generator has a **Phrase de passe** (*Passphrase*) mode that draws words from a
French list of 2,048 words built into the software. Each word drawn uniformly from 2,048
provides 11 bits of entropy; the generator's gauge shows the total, against a classical search
and against a quantum search.

### Before creating the vault: the command line { #avant-de-creer-le-coffre-la-ligne-de-commande }

The generator works without a vault. In a terminal:

```sh
hirzla gen --mode phrase 7 --stdout
```

- `7` is the number of words (6 by default, from 3 to 32);
- `--separateur C` changes the separator (hyphen by default);
- `--chiffres N` adds an N-digit number (0 to 4);
- `--majuscule` capitalises the first letter of each word.

The entropy is written to standard error. Without `--stdout`, the passphrase goes to the
clipboard, which is cleared after the configured delay.

### To change your master password: the application { #pour-changer-de-mot-de-passe-maitre-lapplication }

1. Unlock your vault, then open **Générateur** (*Generator*) in the left-hand bar
   (++ctrl+g++).
2. Choose the **Phrase de passe** mode.
3. Set the **Nombre de mots (3 à 32)** (*Number of words (3 to 32)*), the **Séparateur**
   (*Separator*), the **Chiffres ajoutés (0 à 4)** (*Added digits (0 to 4)*) and, if you
   like, **Majuscule au début de chaque mot** (*Capital letter at the start of each word*).
4. Click **Générer** (*Generate*) until you get a passphrase you think you can remember. Do
   not edit it by hand: you would take away some of its randomness.
5. Go to Réglages › Sécurité › Mot de passe maître (*Settings › Security › Master password*),
   enter the **Mot de passe actuel** (*Current password*), the new passphrase and its
   **Confirmation**, then click **Changer le mot de passe** (*Change
   password*).

![Hirzla generator in passphrase mode, with the entropy gauge](/assets/captures/generateur-phrase-de-passe-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Hirzla generator in passphrase mode, with the entropy gauge](/assets/captures/generateur-phrase-de-passe-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

Changing the master password does not re-encrypt your secrets: the core reseals the vault key
under the new password, and the old one no longer unlocks the vault.

## Remembering it { #le-retenir }

- Type it several times a day during the first week: lock the vault (++ctrl+l++) and unlock
  it again.
- Picture a scene that links the words in their order.
- Keep a temporary paper copy in a safe place, then destroy it once you know the passphrase
  and have created the recovery kit.

## Planning for forgetting it: the recovery kit { #prevoir-loubli-le-kit-de-recouvrement }

No one can reset your master password: it is not stored anywhere, and Self mode has no
server. The **recovery kit** is the only fallback.

The kit splits a backup key into several shares (`.hirzla-part` files); a minimum number of
them unlocks the vault and requires a new master password. When the vault is created, Hirzla
suggests 3 shares, any 2 of which are enough; under Réglages › Sécurité › Kit de recouvrement
(*Settings › Security › Recovery kit*), you can choose from 2 to 16 shares.

Give each share to a different person or place (USB stick, paper safe), then delete the files
from the folder where Hirzla wrote them. Details:
[Recovery kit and master password](../utiliser/recouvrement.md).

## What about Windows Hello, Touch ID or a FIDO2 key? { #et-windows-hello-touch-id-une-cle-fido2 }

These methods unlock the vault faster day to day, but they **do not replace** the master
password: it always remains valid, and it is what protects a copy of the file. Windows Hello
and Touch ID rely on classical algorithms and are disabled by default. See
[Lock and unlock](../utiliser/deverrouillage.md).

## See also { #voir-aussi }

- [Post-quantum cryptography](../securite/cryptographie.md), for details of Argon2id
- [Threat model and limitations](../securite/modele-de-menace.md)
