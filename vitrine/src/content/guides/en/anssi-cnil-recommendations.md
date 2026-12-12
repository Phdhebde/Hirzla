---
title: ANSSI and CNIL password recommendations
h1: What do ANSSI and the CNIL recommend for passwords?
description: A summary of the French password guidance from ANSSI (2021 authentication guide, IT hygiene guide) and the CNIL (deliberation 2022-100).
answer: Since 2022, the CNIL has set a minimum level equivalent to 80 bits of entropy for a password used on its own, for example 12 characters of four types or a phrase of 7 words, and no longer requires periodic renewal for ordinary accounts. ANSSI recommends multi-factor authentication, a different password for each service and the use of a password vault.
datePublished: 2026-12-12
dateModified: 2026-12-12
order: 10
translationOf: recommandations-anssi-cnil
productLinks:
  - href: /en/security/
    label: How Hirzla protects your secrets
  - href: /en/password-generator/
    label: Password and passphrase generator
  - href: /en/business/
    label: Deploying Hirzla in an organisation
related:
  - en/creating-a-master-password
  - en/passphrase-or-password
  - en/after-a-password-breach
sources:
  - label: CNIL, Deliberation no. 2022-100 of 21 July 2022 adopting a recommendation on passwords and other shared secrets (PDF, in French)
    href: https://www.cnil.fr/sites/default/files/atoms/files/deliberation-2022-100-du-21-juillet-2022_recommandation-aux-mots-de-passe.pdf
  - label: CNIL, Passwords, recommendations for keeping your security under control (in French)
    href: https://www.cnil.fr/fr/mots-de-passe-recommandations-pour-maitriser-sa-securite
  - label: ANSSI, Recommendations on multi-factor authentication and passwords (ANSSI-PG-078, version 2.0 of 8 October 2021, in French)
    href: https://messervices.cyber.gouv.fr/documents-guides/anssi-guide-authentification_multifacteur_et_mots_de_passe.pdf
  - label: ANSSI, IT hygiene guide, strengthening the security of your information system in 42 measures (version 2.0, September 2017, in French)
    href: https://messervices.cyber.gouv.fr/documents-guides/guide_hygiene_informatique_anssi.pdf
  - label: ANSSI, Views on the migration to post-quantum cryptography (2023 follow-up, in French)
    href: https://messervices.cyber.gouv.fr/documents-guides/Avis%20de%20l%27ANSSI%20sur%20la%20migration%20vers%20la%20cryptographie.pdf
---

In France, two institutions publish the reference recommendations on passwords: **ANSSI**, the French national cybersecurity agency (Agence nationale de la sécurité des systèmes d’information), and the **CNIL**, the French data protection authority. Their texts are long and are aimed primarily at organisations. This guide summarises the essentials, with precise references to the official texts, which are in French. The references and links were checked on 12 December 2026.

This summary does not replace the texts: in case of doubt, the official version prevails.

## What are the reference texts?

Three documents cover most of the subject. They are not binding in themselves, but they describe the state of the art on which the authorities rely.

| Text | Author | Version | Audience |
| --- | --- | --- | --- |
| [Recommendations on multi-factor authentication and passwords](https://messervices.cyber.gouv.fr/documents-guides/anssi-guide-authentification_multifacteur_et_mots_de_passe.pdf) (ANSSI-PG-078) | ANSSI, with contributions from the CNIL | 2.0, 8 October 2021 | Developers, administrators, CISOs, IT departments, users |
| [Deliberation no. 2022-100 of 21 July 2022](https://www.cnil.fr/sites/default/files/atoms/files/deliberation-2022-100-du-21-juillet-2022_recommandation-aux-mots-de-passe.pdf), recommendation on passwords and other shared secrets | CNIL | Repeals deliberation 2017-012 | Organisations that process personal data |
| [IT hygiene guide](https://messervices.cyber.gouv.fr/documents-guides/guide_hygiene_informatique_anssi.pdf), 42 measures | ANSSI | 2.0, September 2017 | Entities with an IT department or a security officer |

The CNIL also presents its recommendation in a more accessible form in its article [Passwords, recommendations for keeping your security under control](https://www.cnil.fr/fr/mots-de-passe-recommandations-pour-maitriser-sa-securite) (in French).

## What does the CNIL recommendation say?

The CNIL reasons in terms of **entropy**, that is, the amount of randomness, rather than a fixed length. It defines three cases, depending on the protections surrounding the password. The levels given are minimums: depending on the risks, a higher level may be necessary.

| Case | Minimum entropy | Examples given by the CNIL |
| --- | --- | --- |
| 1. Password alone | 80 bits | 12 characters with uppercase, lowercase, digits and special characters (from at least 37); or 14 characters with uppercase, lowercase and digits; or a passphrase of at least 7 French words |
| 2. Password and restricted access to the account | 50 bits | 8 characters from 3 of the 4 categories; or 5 French words; or 16 digits, with a time delay, a limit on attempts, a captcha or lockout after at most 10 failures |
| 3. Unlock code for a device held by the person | 13 bits | At least 4 digits, lockout after at most 3 failures |

The other important points of the deliberation:

- **No periodic renewal imposed** on all users; it remains necessary for privileged accounts (administration accounts), at intervals defined according to the risks.
- **Do not prohibit copy and paste** in password fields, “in order to encourage the use of password managers and improve digital accessibility”.
- **Never store passwords in plain text**: a password kept for verification must be transformed by a specialised, non-reversible and secure cryptographic function.
- **No sending in plain text** by email; only temporary or one-time passwords should be communicated.
- **A reasonable maximum length**: at least 50 characters for cases 1 and 2, for example a few hundred.
- **In the event of a compromise**, inform the people concerned without delay and let them change their password immediately, recommending that they also change it on any other services where they may have reused it.
- **Awareness**: training can usefully encourage the use of password managers, with a strong master password, more complex than the recommendation’s minimums, and regular backups of the database.

The deliberation also states that certain processing operations, including the provision of a password manager or an email service, call for stricter measures than these minimums, for example multi-factor authentication.

## What does the ANSSI guide on authentication say?

The ANSSI-PG-078 guide covers authentication as a whole, not just passwords. Its first recommendation (R1) is to **favour multi-factor authentication**. For passwords themselves, it proposes minimum lengths according to sensitivity, for a set of around 90 characters:

| Sensitivity | Minimum length | Equivalent in bits |
| --- | --- | --- |
| Low to medium | 9 to 11 characters | 65 |
| Medium to high | 12 to 14 characters | 85 |
| High to very high | 15 characters or more | 100 |

For passwords that do not need to be memorised, the guide recommends a “very long length (more than 20 characters, for example)”. In high to very high sensitivity contexts, it recommends multi-factor authentication.

The most useful recommendations day to day:

- **R8**: do not use text messages (SMS) to receive an authentication factor.
- **R22**: do not impose a maximum length, so as to allow passphrases.
- **R24 and R25**: no expiry by default for non-sensitive accounts if the passwords are strong; an expiry for privileged accounts, for example between 1 and 3 years.
- **R26**: if a compromise is suspected or confirmed, renew all the passwords concerned immediately, “within the day”.
- **R29**: store passwords with a “memory-hard” derivation function such as scrypt or Argon2 (failing that, PBKDF2).
- **R31**: those responsible for the information system should provide users with a password vault and train them in its use.
- **R32 to R37**, aimed at users: strong passwords, a different password for each service, use of a password vault, no password written under the keyboard or sent by email, enhanced protection of the email account, no personal information in the password.

The guide also points out the limits of a password vault: it does not prevent phishing and remains vulnerable to malware on the workstation. And it warns against password-protected office documents, which are “to be avoided” as a substitute.

## What does the IT hygiene guide say?

ANSSI’s IT hygiene guide devotes four of its 42 measures to authentication:

- **Measure 10**: define and check rules for choosing and sizing passwords, in particular raising awareness of reuse between personal and work email accounts.
- **Measure 11**: protect stored passwords, “first and foremost” through the use of a digital vault and encryption; the vault password must be strong and memorised.
- **Measure 12**: change the default authentication credentials of equipment and services.
- **Measure 13**: favour, where possible, strong two-factor authentication.

This guide dates from 2017. On lengths and expiry, the 2021 authentication guide and the CNIL’s 2022 recommendation are more recent and more detailed.

## What should you take away?

The two institutions agree on five points that anyone can apply:

1. **A different password for each service.**
2. **Long, random passwords**, or passphrases of several randomly drawn words (see [passphrase or password](/en/guides/passphrase-or-password/)).
3. **A password manager** to remember them, protected by a strong master password (see [creating a master password](/en/guides/creating-a-master-password/)).
4. **Two-factor authentication** on important accounts, starting with your email, and preferably without text messages.
5. **An immediate change in the event of a compromise**, rather than systematic periodic changes.

## How does Hirzla measure up to these recommendations?

Hirzla is designed according to the recommendations of ANSSI. Neither certified nor qualified to date. A CSPN evaluation file is in preparation; no evaluation has been obtained.

The CNIL recommendation is aimed at organisations that **verify** passwords to authenticate their users. A password manager does not “comply” with it as such: it helps its users, and the organisations that deploy it, follow the good practices it describes. Here is how, in practice:

| Recommendation | What Hirzla does |
| --- | --- |
| A different password for each service (ANSSI R33, R34) | Built-in generator: characters, passphrases made of French words, PIN, templates; entropy gauge against a classical search and against a quantum search |
| Password vault (ANSSI R31, R34; hygiene, measure 11) | Encrypted vault, secrets sealed until requested, clipboard cleared after a copy, automatic locking |
| Memory-hard function to derive the password (ANSSI R29) | Argon2id, 64 MiB minimum, calibrated per workstation, for the master password |
| Strong master password (CNIL, awareness) | At least 12 characters required at creation; this is a floor, not a guarantee of 80 bits: a random passphrase does better |
| Backing up the database (CNIL) | Recovery kit split into shares and encrypted export of a locker; backing up the vault file remains up to you in Self mode |
| Do not write down or send your passwords (ANSSI R35) | End-to-end encrypted sharing by locker, with a self-hosted server; no sending in plain text |
| Renewal in the event of a compromise (ANSSI R26, CNIL) | Version history; in a team, key rotation when a member or a device is removed, and an audit log with no secret values |
| Multi-factor authentication on accounts (ANSSI R1) | Websites’ TOTP codes computed in the core; passkeys in the browser, a setting disabled by default |

The limits, for completeness:

- Hirzla cannot prevent phone phishing or malware installed on the workstation, as ANSSI points out for any password vault. The extension limits the risk by filling only on the exact address saved.
- Unlocking the vault in the application is not multi-factor: a FIDO2 security key, Windows Hello or Touch ID are alternative unlocking methods, and the master password always remains valid on its own. Its strength is therefore decisive.
- Keeping TOTP codes in the same vault as passwords is a debated trade-off (see [TOTP codes and passkeys](/en/guides/totp-and-passkeys/)).

The technical details are published in [Hirzla’s cryptography file](https://github.com/Phdhebde/Hirzla/blob/main/docs/crypto.md) (in French), and the [Security](/en/security/) page presents the architecture. On the post-quantum transition, ANSSI has published a separate opinion, summarised in our guide on [quantum computers and passwords](/en/guides/quantum-computers-and-passwords/).
