---
title: AGPL-3.0-or-later licence
description: "Hirzla's licence: AGPL-3.0-or-later only, what it allows, deploying hirzlad in a company without formalities, Apache-2.0 history and CLA."
---

# AGPL-3.0-or-later licence

!!! note "Translation for information only"
    This translation is provided for information only. The
    [French version](https://docs.hirzla.fr/aide/licence/) is the authoritative text.

Hirzla is free and open source software distributed under the **GNU Affero General Public
License, version 3 or later** (`AGPL-3.0-or-later`). It has been its only licence since
12 December 2026
([ADR 0095](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0095-licence-agpl-seule.md),
in French), the same for everyone, free of charge. You may use, study, modify and redistribute it,
for personal or professional purposes.

!!! note "Not legal advice"
    This page summarises the licence to help you. It does not replace the text of the
    [licence](https://github.com/Phdhebde/Hirzla/blob/main/LICENSE) or
    [`LICENSING.md`](https://github.com/Phdhebde/Hirzla/blob/main/LICENSING.md). If in doubt,
    consult your legal department.

## What the AGPL allows and requires { #ce-que-lagpl-permet-et-demande }

| What you do | What the licence requires |
| --- | --- |
| Use Hirzla, on your own or in a company, without modifying it | Nothing. |
| Study the code, compile it | Nothing. |
| **Distribute** Hirzla, modified or not (installer, image, appliance) | Provide the corresponding source code under the same licence, with the notices from `LICENSE` and `NOTICE`. |
| **Modify** Hirzla and let users interact with it **over a network** | Offer them the source code of your modified version (section 13 of the AGPL). This is what distinguishes the AGPL from the GPL. |

## Deploying `hirzlad` in your organisation { #deployer-hirzlad-dans-votre-organisation }

This is the most common case: you install the `hirzlad` server and the Hirzla workstations for
your teams, on your own infrastructure.

- **Unmodified version** (published files, or compiled from the repository without changes):
  no formalities. Section 13 only covers modified versions, and the source code remains
  available in the public repository.
- **Configuration** (`hirzlad` options, roles, organisation policy): this is not a modification
  of the program.
- **Modified version used only by your employees**: your users interact with `hirzlad` over the
  network; offer them the source code of your version (an internal repository is enough).
- **Modified version offered to third parties** (customers, separate subsidiaries, the public):
  publish the source code of your version under the AGPL.

## Price { #prix }

Hirzla is free of charge, with no subscription or paid edition. The commercial licence that was
previously available as an option has been withdrawn; no other licence is offered. The publisher
may offer services (hosting, support, integration), which change nothing about the software's
licence.

## Trade mark { #marque }

The licence grants no rights to the name “Hirzla”, its logo or the brand guidelines in the
`brand/` folder (the AGPL allows this, section 7 e). A derived version distributed by a third
party bears a different name, unless the publisher agrees otherwise.

## History { #historique }

| Period | Licence | What remains of it |
| --- | --- | --- |
| Until 2026-11-15 | no licence published | Not applicable. |
| From 2026-11-15 to 2026-11-17 | Apache-2.0 ([ADR 0062](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0062-licence-apache-2.md), in French) | Commits published before 2026-11-17 remain available under Apache-2.0 to anyone who obtained them. |
| From 2026-11-17 to 2026-12-12 | AGPL, with an optional commercial licence from the author ([ADR 0074](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0074-double-licence-agpl-et-commerciale.md), in French) | Versions 1.0.0 to 2.2.0 remain under the AGPL. The commercial option has been withdrawn. |
| Since 2026-12-12 | AGPL-3.0-or-later only ([ADR 0095](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0095-licence-agpl-seule.md), in French) | Current licence. |

The reason for moving to the AGPL alone: to obtain free Authenticode signing of the Windows
installers from the SignPath Foundation, which requires a project without a commercial dual
licence.

!!! warning "Limitation"
    The release notes for versions 2.1.0 and 2.2.0 published on GitHub still mention the AGPL and
    commercial dual licence. They predate ADR 0095: the licence in force is AGPL-3.0-or-later
    alone. Authenticode signing is not yet active.

## Third-party components { #composants-tiers }

The software includes components under other compatible licences, listed in
[`NOTICE`](https://github.com/Phdhebde/Hirzla/blob/main/NOTICE), for example the French word list
used by the passphrase generator (MIT licence). The licences of Rust dependencies are checked by
`cargo deny` on every change.

## Contributions and contributor agreement { #contributions-et-accord-de-contribution }

Contributions are accepted on two conditions: a `Signed-off-by` line in every commit (DCO) and
signature of the contributor licence agreement
([`CLA.md`](https://github.com/Phdhebde/Hirzla/blob/main/CLA.md), version 1.1, in French). You
keep your copyright and grant the author a licence that leaves them free to choose the project's
licence in the future, with a commitment always to offer each contribution under a free and open
source licence. Details, and the current status of the agreement:
[Contributing](../contribuer/index.md#accord-de-contribution-cla).

!!! warning "Limitation"
    The choice of licence for the Go SDK (`sdk/go`) remains open: under the AGPL, it constrains
    third-party programs that integrate it. A linking exception or a permissive licence must be
    decided by an ADR.

## Contact { #contact }

Questions about the licence: contact@hirzla.fr. Rights holder: Max, sole-trader publisher
(see `NOTICE`).
