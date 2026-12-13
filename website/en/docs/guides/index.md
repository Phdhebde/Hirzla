---
title: Guides
description: "Hirzla practical guides: choose a master password, move from KeePass, import a CSV file, understand post-quantum encryption, deploy air-gapped."
---

# Guides

These guides answer practical questions that go beyond a single Hirzla screen: choosing a good
master password, moving from another password manager to Hirzla, understanding why
post-quantum encryption matters today, and deploying Hirzla on a network with no Internet
access. They describe the published version 2.2.0.

| Guide | For whom | What you will find |
| --- | --- | --- |
| [Choose a master password](mot-de-passe-maitre.md) | All users | Randomly drawn passphrase, length, the Hirzla generator, the role of Argon2id, recovery kit. |
| [Move from KeePass to Hirzla](quitter-keepass.md) | KeePass or KeePassXC users | Direct import of a KDBX database: what is carried over and what is not. |
| [Import via CSV from a browser or another password manager](migrer-csv.md) | Chrome, Firefox, Bitwarden, 1Password users… | Export a CSV file, import it, recognised columns, then delete the plain-text file. |
| [Why post-quantum now](post-quantique.md) | The curious, decision-makers | “Harvest now, decrypt later”, ML-KEM-1024 and ML-DSA-87, hybrid encryption, what remains classical. |
| [Deploy on an air-gapped network](reseau-isole.md) | Administrators | Offline installation, WebView2, file verification, updates, internal `hirzlad` server. |

For screen-by-screen use, see [Getting started](../utiliser/index.md). For a quick question,
see the [frequently asked questions](../aide/faq.md).
