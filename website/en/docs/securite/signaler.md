---
title: Reporting a vulnerability
description: "Report a security vulnerability in the Hirzla password manager: GitHub private reporting or contact@hirzla.fr, response time, supported versions."
---

# Reporting a vulnerability

This page explains how to report a security vulnerability in Hirzla. In short: do not publish
anything, use GitHub's private reporting or write to **contact@hirzla.fr** with “Sécurité” in
the subject line. The project acknowledges receipt within 3 working days. The reference policy is
[`SECURITY.md`](https://github.com/Phdhebde/Hirzla/blob/main/SECURITY.md).

## How to report { #comment-signaler }

1. **Do not open a public issue**, and do not publish the vulnerability before it is fixed.
2. Preferably use
   [GitHub private vulnerability reporting](https://github.com/Phdhebde/Hirzla/security/advisories/new)
   (the repository's **Security** › **Report a vulnerability** tab).
3. If you do not have a GitHub account, write to **contact@hirzla.fr**, with “Sécurité” in the
   subject line.
4. Include:
    - the Hirzla version (`hirzla --version`, or the name of the installed file);
    - the operating system and its version;
    - the steps to reproduce the problem;
    - the impact as you assess it.

The project acknowledges receipt within **3 working days**.

!!! warning "Limitation"
    It is not yet possible to send an encrypted message: the GPG key intended for this purpose
    has not been published (only its fingerprint appears in `SECURITY.md`). If your report is
    sensitive, prefer GitHub private reporting, and do not attach any real secret.

## What is in scope { #ce-qui-entre-dans-le-perimetre }

Anything that makes it possible to:

- read a secret without authorisation;
- usurp a role;
- tamper with the audit log;
- get an illegitimate public key accepted;
- extract a key from the core.

Limitations already declared (see [Threat model and limitations](modele-de-menace.md)), for
example a workstation compromised while the vault is unlocked, are not vulnerabilities in
themselves. A way to make them worse or to bypass them is.

## Supported versions { #versions-prises-en-charge }

Only the **latest published version** receives security fixes: 2.2.0 at present. Update before
reporting a problem, and check that it is still present (see
[Updating](../installer/mise-a-jour.md)).

The Android and iOS applications are not among the published files: they are not supported in
this respect.

## For a problem that is not a vulnerability { #pour-un-probleme-qui-nest-pas-une-faille }

For a question, a defect with no security impact or a suggestion, write to contact@hirzla.fr.
See also [The project](../aide/projet.md).
