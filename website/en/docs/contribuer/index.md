---
title: Contributing
description: "Contributing to Hirzla, the open source password manager: report a bug, propose a change, DCO, contributor licence agreement (CLA) and rules."
---

# Contributing

This page explains how to report a problem or propose a change to Hirzla's code or
documentation, and which rules a contribution must follow to be accepted. The code is on
[GitHub](https://github.com/Phdhebde/Hirzla), under the
[AGPL-3.0-or-later](../aide/licence.md) licence.

## Report a bug or suggest an idea { #signaler-un-bogue-ou-proposer-une-idee }

Open an issue on [GitHub](https://github.com/Phdhebde/Hirzla/issues/new/choose) using one of the
two templates provided:

- **Report a bug**: unexpected behaviour of the application, the command line, the extension or
  the server. Give the version (`hirzla --version`, or Réglages › Sécurité › Coffre (*Settings ›
  Security › Vault*), lines « Version du noyau » (*Core version*) and « Version de
  l'application » (*Application version*)), the system and the steps to reproduce.
- **Suggest an improvement**: what you are trying to do, and why it is difficult today.

Never paste a secret, a `.hirzla` file, a recovery kit share or an unreviewed log into an issue.

!!! warning "A security vulnerability must not be reported in a public issue"
    Use [GitHub's private reporting](https://github.com/Phdhebde/Hirzla/security/advisories/new)
    or write to contact@hirzla.fr with “Sécurité” in the subject line. See
    [Report a vulnerability](../securite/signaler.md).

The maintainer tracks work in an internal tool (`HIR-NN` tickets). You do not need to deal with
it: the maintainer links your issue or pull request.

## Propose a change { #proposer-une-modification }

1. Read [`CLAUDE.md`](https://github.com/Phdhebde/Hirzla/blob/main/CLAUDE.md) and
   [`CONTRIBUTING.md`](https://github.com/Phdhebde/Hirzla/blob/main/CONTRIBUTING.md) (in French).
   The rules in `CLAUDE.md` apply to every contributor, human or not.
2. If your change affects a design decision, open an ADR first (see below). The code comes
   afterwards.
3. Create a branch from `dev`. Name it with the type of change and a short description, for
   example `fix/import-csv-separateur`. The maintainer adds the ticket identifier if needed.
4. Make your commits in [Conventional Commits](https://www.conventionalcommits.org/) format,
   **in English**: `feat(crypto): …`, `fix(vault): …`, `docs(adr): …`. Each commit carries a
   `Signed-off-by` line (see below).
5. Before opening the pull request, make sure the four checks pass (details in
   [Build from source](compiler.md)):

    ```sh
    cargo fmt --all -- --check
    cargo clippy --workspace --all-targets -- -D warnings
    cargo test --workspace
    cargo deny check
    ```

6. Open the pull request **against `dev`**, never against `main`. Fill in the template: purpose
   (citing the ADR concerned), new dependencies justified one by one, check boxes and review
   list.

### `dev` and `main` branches { #branches-dev-et-main }

| Branch | Role |
| --- | --- |
| `dev` | Working branch. Every branch starts from it, every pull request goes back to it. |
| `main` | Published versions. Only the release pull request goes from `dev` to `main`. |

What is merged into `dev` is not yet in a published version: the documentation flags it with the
“Next version” box.

### Language { #langue }

Code, identifiers, comments and commit messages are in English. The documentation in `docs/` and
the interface text are in French first, with the vocabulary set by the
[glossary](../aide/glossaire.md) and the [brand guidelines](charte.md).

### Review { #relecture }

Each pull request is reviewed against this list:

- no secret in a log, an error, a `Debug` or a test;
- every secret is in a type that zeroes itself (`zeroize`);
- secret comparisons are constant-time;
- each expected refusal has its negative test;
- no unjustified new dependency;
- the documentation and the ADR concerned are up to date.

Any change to `crates/hirzla-crypto`, `crates/hirzla-keystore` or the vault format also requires
review by the project's cryptography lead.

## DCO: the `Signed-off-by` line { #dco-la-ligne-signed-off-by }

Each commit must carry a `Signed-off-by` line in accordance with the
[Developer Certificate of Origin](https://developercertificate.org). It certifies, commit by
commit, that you have the right to submit this code.

1. Add it to each commit with `git commit -s`.
2. It must carry your real name and the e-mail address of your GitHub account.
3. To fix commits already made: `git rebase --signoff origin/dev`, then push your branch
   again.

## Contributor licence agreement (CLA) { #accord-de-contribution-cla }

In addition to the DCO, Hirzla asks you to sign a contributor licence agreement,
[`CLA.md`](https://github.com/Phdhebde/Hirzla/blob/main/CLA.md) (in French), version 1.1 of
2026-12-12 (it replaces version 1.0 of 2026-11-17).

**What the agreement says, in summary** (the text is authoritative):

- you remain the owner of your copyright: you grant a licence, you assign nothing;
- you grant the project's author a worldwide, royalty-free, perpetual and irrevocable licence,
  with the right to sublicense, including the right to distribute your contributions under
  licences other than the AGPL;
- in return, the author undertakes always to offer each contribution under at least one licence
  approved by the OSI or recognised as free by the FSF;
- you also grant a licence to any patents that would cover your contribution;
- if your employer holds rights to your work, you must have their permission;
- the agreement is governed by French law.

Why a CLA when the licence is the AGPL alone: it leaves the author the option of changing the
licence later without having to track down every contributor
([ADR 0095](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0095-licence-agpl-seule.md),
in French).

**How it is signed**, according to `CONTRIBUTING.md`:

1. On your first pull request, the **CLA Assistant** GitHub app (cla-assistant.io) posts a
   comment with a link to the agreement.
2. You read it and sign it by logging in with your GitHub account.
3. Until it is signed, the `license/cla` check stays failed and the pull request cannot be
   merged.

## Non-negotiable rules { #regles-non-negociables }

These rules come from `CLAUDE.md`. A contribution that weakens one of them is refused, even
“temporarily”.

| Rule | What it means for you |
| --- | --- |
| No home-made cryptography | You assemble primitives from audited libraries (`docs/crypto.md`). You never write a cryptographic algorithm, mode or encoding by hand. |
| All asymmetric cryptography is hybrid | Each key exchange or signature combines a classical algorithm and a post-quantum algorithm, and both must hold. Never ML-KEM or ML-DSA alone, never a curve alone. |
| The server is blind | `hirzlad` receives, stores and logs no plaintext secret, nor any key capable of decrypting one. |
| Keys live only in the core | The interface, the extension and the CLI talk to `hirzla-core` through the authenticated local channel and only see the requested secret. |
| Every secret in memory is typed | A secret lives in a `secrecy` or `zeroize` type, never in a `String`, a bare `Vec<u8>`, a log, an error message, a `Debug` or a test snapshot. |
| No `unsafe` | Forbidden outside `hirzla-keystore` (hardware access), where each block carries a `// SAFETY:` comment. The only exceptions: the JNI and C entry points of the Android and iOS applications (ADR 0080, 0090). A test (`unsafe_policy.rs`) checks this. |
| No unconfigured outgoing network call | No telemetry, no CDN, no online verification. The product must work on an air-gapped network. |
| Specify before coding | The format (`docs/format.md`) and the protocol (`docs/sync-protocol.md`) are written before the code. A format change goes through an ADR and a version number. |

Conventions that follow from them:

- one error type per crate (`thiserror`), never `unwrap` or `expect` outside tests;
- an error message never contains secret data or any detail useful to an attacker;
- official vectors (NIST ACVP or KAT) for every primitive, property-based tests for formats and
  merging, a negative test for each expected refusal;
- every secret comparison goes through an audited constant-time function
  (`aws_lc_rs::constant_time::verify_slices_are_equal` or `subtle`), never through `==`;
- dependency versions are pinned in `Cargo.lock`, and every new dependency is justified in the
  pull request and passes `cargo deny`.

## When to propose an ADR { #quand-proposer-un-adr }

An ADR (Architecture Decision Record) records a decision and its reasons. Propose one, and do not
write the code yet, when your change:

- affects the cryptographic suite, the vault format, the synchronisation protocol or the role
  model, without an existing ADR having already decided it;
- adds a dependency that handles secrets, does networking or contains `unsafe`;
- seems impossible without weakening one of the rules above.

To do so:

1. Copy [`docs/adr/0000-modele.md`](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0000-modele.md)
   (in French) under the next free number.
2. Fill in the Context, Decision, Consequences and Rejected alternatives sections, with the
   status “proposed” and the date.
3. Open a `docs(adr): …` pull request that contains only the ADR. The maintainer decides on it.

The list of existing decisions is in [Architecture decision records](adr.md).

## Code of conduct { #code-de-conduite }

The project applies the [Contributor Covenant 2.1](https://github.com/Phdhebde/Hirzla/blob/main/CODE_OF_CONDUCT.md).
Behaviour that breaches it should be reported privately to contact@hirzla.fr.

## See also { #voir-aussi }

- [Build from source](compiler.md)
- [Code architecture](architecture.md)
- [Specifications](specifications.md)
- [Licence](../aide/licence.md)
