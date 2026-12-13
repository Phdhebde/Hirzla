---
title: Post-quantum password vault, open source and offline
title_seo: Hirzla · Post-quantum password vault, open source and offline
description: "Hirzla, an open source password manager (AGPL-3.0) for Windows, macOS and Linux: hybrid post-quantum encryption, offline or self-hosted."
hide:
  - navigation
  - toc
  - path
---

<div class="hz-accueil" markdown>

# Hirzla, the post-quantum password vault

<p class="hz-chapeau">Hirzla is a free and open source password manager (AGPL-3.0) for
Windows, macOS and Linux. It keeps your passwords, TOTP codes, SSH keys and passkeys in an
encrypted vault on your workstation, using hybrid classical and post-quantum cryptography
(ML-KEM, ML-DSA). It works on its own, with no account and no network, or connected to a
`hirzlad` server that your organisation hosts and that cannot read anything.</p>

[Download Hirzla 2.3.0](installer/index.md){ .md-button .md-button--primary }
[Discover Hirzla](decouvrir/index.md){ .md-button }

</div>

![Hirzla main window: the list of secrets on the left and a sealed password entry on the right](/assets/captures/liste-et-fiche-clair.webp){ .capture .clair width="1600" height="1031" }
![Hirzla main window: the list of secrets on the left and a sealed password entry on the right](/assets/captures/liste-et-fiche-sombre.webp){ .capture .sombre width="1600" height="1031" }

## Hirzla at a glance { #hirzla-en-bref }

The current version is **2.3.0**, released on 13 December 2026. Hirzla is written in Rust,
its code and specifications are public, and it sends nothing over the network until you
connect it to a server.

<div class="hz-cartes" markdown>

<div class="hz-carte" markdown>
### Encrypted on your workstation { #chiffre-sur-votre-poste }
The `hirzla-core` core encrypts and decrypts on your computer. It is the only process that
holds the keys.
</div>

<div class="hz-carte" markdown>
### Hybrid post-quantum { #post-quantique-hybride }
Every key exchange combines ECDH P-384 and ML-KEM-1024, every signature ECDSA P-384 and
ML-DSA-87. Both must hold.
</div>

<div class="hz-carte" markdown>
### Self mode or Server mode { #mode-self-ou-mode-serveur }
A local vault, with no server and no account. Or shared lockers, roles and an audit log for
a team.
</div>

<div class="hz-carte" markdown>
### A blind server { #un-serveur-aveugle }
You host the `hirzlad` server yourself. It stores and distributes encrypted blocks, without
ever holding a key that could open them.
</div>

<div class="hz-carte" markdown>
### Offline first { #hors-ligne-dabord }
No telemetry, no CDN; the check for new versions is turned off by default. Hirzla installs
and runs on an air-gapped network.
</div>

<div class="hz-carte" markdown>
### Open and verifiable { #libre-et-verifiable }
AGPL-3.0 licence, `SHA256SUMS` checksums, Sigstore build provenance and an executables
manifest signed by the publisher.
</div>

</div>

## Where to start { #par-ou-commencer }

| You are | Start with | Then |
| --- | --- | --- |
| **A user**: you want a vault for yourself | [Download and install](installer/index.md) | [Getting started](utiliser/index.md), [Import from KeePass or a CSV file](utiliser/importer.md), [Browser extension](installer/extension.md) |
| **A team**: you share credentials | [Self mode and Server mode](decouvrir/modes.md) | [Join a server](equipe/index.md), [Shared lockers and roles](equipe/casiers-partages.md) |
| **An administrator**: you host the server | [Overview and prerequisites](administrer/index.md) | [Install and initialise `hirzlad`](administrer/installer.md), [Backup and restore](administrer/sauvegarde.md) |
| **Security**: you are evaluating the product | [How Hirzla protects your secrets](securite/index.md) | [Cryptography](securite/cryptographie.md), [Threat model and limitations](securite/modele-de-menace.md), [Verify a download](securite/verifier.md) |
| **A contributor**: you want to read or change the code | [Contribute](contribuer/index.md) | [Build from source](contribuer/compiler.md), [Architecture decisions](contribuer/adr.md) |

To find out exactly what each version contains, and what is not yet available, see
[Feature status](decouvrir/fonctions.md).

## Transparency { #transparence }

Hirzla is designed according to the recommendations of ANSSI (the French national
cybersecurity agency). It has not been certified or qualified to date, and no third-party
audit has taken place yet. The Android and iOS apps are in development and are not part of
the published files.

Product overview: [hirzla.fr](https://hirzla.fr/en/). Code, specifications and architecture
decisions: [GitHub repository](https://github.com/Phdhebde/Hirzla). Contact:
`contact@hirzla.fr`.
