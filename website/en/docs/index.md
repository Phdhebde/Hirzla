---
title: Free post-quantum password manager, open source and offline
title_seo: Hirzla · Free post-quantum password manager, open source and offline
description: "Hirzla, open source password manager for Windows, macOS and Linux: hybrid post-quantum encryption (ML-KEM), offline or self-hosted, no account."
hide:
  - navigation
  - toc
  - path
---

<div class="hz-accueil" markdown>

# Hirzla, the post-quantum password manager

<p class="hz-chapeau">Hirzla is a free and open source password manager (AGPL-3.0) for
Windows, macOS and Linux. It keeps your passwords, TOTP codes, SSH keys and passkeys in an
encrypted vault on your computer, with hybrid classical and post-quantum cryptography
(ML-KEM, ML-DSA). It works on its own, with no account and no network, or connected to a
`hirzlad` server that your organisation hosts and that cannot read anything.</p>

[Download Hirzla 2.2.0](install.md){ .md-button .md-button--primary }
[Overview](overview.md){ .md-button }

</div>

!!! note "English summary"
    This site is a short English summary. The full documentation, the application interface
    and the release notes are in French: [docs.hirzla.fr](https://docs.hirzla.fr/).

<p><img src="/assets/captures/liste-et-fiche-clair.webp" alt="Hirzla main window: the list of secrets on the left and a sealed password on the right" class="capture clair" width="1600" height="1031"></p>
<p><img src="/assets/captures/liste-et-fiche-sombre.webp" alt="Hirzla main window: the list of secrets on the left and a sealed password on the right" class="capture sombre" width="1600" height="1031"></p>

## Hirzla at a glance

The current version is **2.2.0**, released on 3 December 2026. Hirzla is written in Rust, its
code and specifications are public, and it sends nothing over the network until you connect
it to a server.

<div class="hz-cartes" markdown>

<div class="hz-carte" markdown>
### Encrypted on your computer
The `hirzla-core` process encrypts and decrypts on your computer. It is the only process
that holds the keys.
</div>

<div class="hz-carte" markdown>
### Hybrid post-quantum
Every key exchange combines ECDH P-384 and ML-KEM-1024, every signature ECDSA P-384 and
ML-DSA-87. Both must hold.
</div>

<div class="hz-carte" markdown>
### Self mode or Server mode
A local vault, with no server and no account. Or shared lockers, roles and an audit log
for a team.
</div>

<div class="hz-carte" markdown>
### A blind server
The `hirzlad` server is self-hosted. It stores and relays encrypted blocks, and never holds
a key able to open them.
</div>

<div class="hz-carte" markdown>
### Offline first
No telemetry, no online update check, no CDN. Hirzla installs and runs on an isolated
network.
</div>

<div class="hz-carte" markdown>
### Free and verifiable
AGPL-3.0 licence, `SHA256SUMS` checksums, Sigstore build provenance and a client manifest
signed by the publisher.
</div>

</div>

## Where to start

| You are | Start with | Then |
| --- | --- | --- |
| **A user** who wants a vault | [Install](install.md) | [Overview](overview.md), [French guide: first steps](https://docs.hirzla.fr/utiliser/) |
| **A team** sharing credentials | [Self mode and Server mode](overview.md#self-mode-and-server-mode) | [Self-hosted server](server.md) |
| **An administrator** hosting the server | [Self-hosted server](server.md) | [French admin guide](https://docs.hirzla.fr/administrer/) |
| **A security reviewer** | [How Hirzla protects your secrets](security.md) | [Cryptography](cryptography.md), [Verify a download](verify.md) |
| **Anyone** with a quick question | [FAQ](faq.md) | |

## Transparency

Designed following ANSSI recommendations. Neither certified nor qualified to date. No
independent audit has taken place. The Android and iOS apps are in development and are not
part of the published releases.

Product presentation: [hirzla.fr](https://hirzla.fr). Code, specifications and architecture
decisions: [GitHub repository](https://github.com/Phdhebde/Hirzla). Contact:
`contact@hirzla.fr`.
