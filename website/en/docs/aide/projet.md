---
title: The Hirzla project
description: "The Hirzla project, an open source post-quantum password manager: publisher, contact, links, evaluation status and an honest roadmap."
---

# The Hirzla project

Hirzla is a post-quantum password vault, free and open source (AGPL-3.0-or-later) and free of
charge, for Windows, macOS and Linux. It is developed by an independent publisher in France and
is part of the Hornn range, a privileged access management (PAM) bastion. This page explains who
runs the project, how to contact it, where its evaluation stands and what is under way.

Product overview: [hirzla.fr](https://hirzla.fr/en/).

## Who develops Hirzla { #qui-developpe-hirzla }

- **Publisher and rights holder**: Max, sole-trader publisher (see
  [`NOTICE`](https://github.com/Phdhebde/Hirzla/blob/main/NOTICE)).
- **Repository maintainer**: the GitHub account `Phdhebde`, which decides on architecture
  decisions and merges contributions.

## Contact { #contact }

| Subject | Where |
| --- | --- |
| General question, press, partnership, licence | contact@hirzla.fr |
| Bug, improvement idea | [GitHub issues](https://github.com/Phdhebde/Hirzla/issues/new/choose) |
| Security vulnerability | [GitHub private reporting](https://github.com/Phdhebde/Hirzla/security/advisories/new), or contact@hirzla.fr with “Sécurité” in the subject line. See [Report a vulnerability](../securite/signaler.md). |
| Behaviour contrary to the code of conduct | contact@hirzla.fr, privately |

## Links { #liens }

| Link | Content |
| --- | --- |
| [hirzla.fr](https://hirzla.fr/en/) | Product overview |
| [docs.hirzla.fr](https://docs.hirzla.fr/) | This documentation |
| [GitHub repository](https://github.com/Phdhebde/Hirzla) | Source code, specifications, architecture decisions |
| [Latest release](https://github.com/Phdhebde/Hirzla/releases/latest) | Installers and verification files |
| [Release notes](https://github.com/Phdhebde/Hirzla/blob/main/CHANGELOG.md) | Changes and known limitations of each version |
| [Specifications](../contribuer/specifications.md) | Format, protocol, cryptography, security target |

## Published versions { #versions-publiees }

| Version | Date | Highlights |
| --- | --- | --- |
| 1.0.0 | 2026-11-17 | First version: Self and Server modes, extension, CLI, `hirzlad`, SSH and RDP connections |
| 1.1.0 to 1.1.2 | 2026-11-18 and 19 | Windows Hello, Touch ID, FIDO2 keys, TOTP codes, folders, encrypted locker export |
| 1.2.0 | 2026-11-24 | Passkeys, editable addresses and tags |
| 2.1.0 | 2026-12-01 | Several vaults per device, four-step onboarding, your devices and erasure on revocation, device-bound vault (macOS) |
| 2.2.0 | 2026-12-03 | Vault deletion, `hirzlad` resource limits |
| 2.3.0 | 2026-12-13 | Interface in five languages, updating from the application, organisation policy locker |
| 2.5.0 | 2026-12-24 | “Organization” screen, TLS with P-384 + ML-KEM-1024, audit log rotation, master password of at least 12 characters |
| 2.6.0 | 2026-12-28 | New desktop layout, several logins per secret, profiles, moving between lockers, quick search |
| 2.6.1 | 2026-12-29 | Faster unlocking of vaults with shared lockers, keyboard shortcuts for the extension, offer to save a password you typed |

Version 2.4.0 was not published separately: 2.5.0 contains it.
Version 2.0.0 was never published: its new features arrived with 2.1.0. Details version by
version are in [Feature status](../decouvrir/fonctions.md).

## Evaluation and certification { #evaluation-et-certification }

Hirzla is designed according to the recommendations of ANSSI (the French national cybersecurity
agency). It is **neither certified nor qualified** to date, and **no audit by an independent
third party** has taken place. The project is aiming for a First Level Security Certification
(CSPN), then a qualification: the file is being prepared (draft security target, secure
installation guide, interface inventory, internal review), but the evaluation has been postponed
and its scope
([ADR 0050](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0050-perimetre-et-configuration-evaluee-cspn.md),
in French) has not yet been decided. See [Testing, review and evaluation](../securite/evaluation.md).

## Roadmap { #feuille-de-route }

This list states honestly what is progressing and what is not available. It contains no dates:
nothing is promised.

### In development { #en-developpement }

!!! note "In development"
    Outside the published files: the Android and iOS applications exist in the repository, but
    no release contains them. They can only be installed through a developer procedure, and the
    Android application does not yet have a release signing key (ADR 0083, proposed).

### Not yet available { #pas-encore-disponible }

!!! warning "Not yet available"
    Specified (ADR 0084, 0086, 0091…) but not yet implemented, or not yet merged.

- Approval by a second device before each unsealing (ADR 0084, accepted, not yet implemented).
- Leaving the server when a vault is deleted (ADR 0091, part B).
- Viewing and adding attached files in the application.
- Auto-type under Wayland; typing a TOTP code (ADR 0072).
- Unlocking with the TPM chip (prototype outside published versions, ADR 0052).
- Decoy credentials that signal a theft.
- On the server side: replication across three nodes (ADR 0029), seal by HSM or TPM, sending the
  log to a SIEM over TLS syslog (ADR 0022), clean shutdown on `SIGTERM` (ADR 0093).
- Signed installers: Authenticode for Windows (SignPath, not active), Apple signing for macOS
  (none), extension on the browser stores.

The known limitations of each version are listed in the
[release notes](https://github.com/Phdhebde/Hirzla/blob/main/CHANGELOG.md) and in
[Threat model and limitations](../securite/modele-de-menace.md).

## Contributing { #contribuer }

The code is open to contributions: see [Contributing](../contribuer/index.md) and
[Licence](licence.md).
