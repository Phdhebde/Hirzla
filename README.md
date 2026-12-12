<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="brand/logo/hirzla-symbole-fond-sombre.svg">
    <img src="brand/logo/hirzla-symbole-fond-clair.svg" alt="" width="88" height="88">
  </picture>
</p>

<h1 align="center">Hirzla</h1>

<p align="center">
  <strong>Coffre-fort de mots de passe post-quantique, libre et gratuit, pour Windows, macOS et Linux.</strong><br>
  Seul sur un poste, ou relié à un serveur qui ne peut rien lire.
</p>

<p align="center">
  <a href="https://docs.hirzla.fr/">Site et documentation</a> ·
  <a href="https://github.com/Phdhebde/Hirzla/releases/latest">Télécharger</a> ·
  <a href="https://docs.hirzla.fr/installer/">Installer</a> ·
  <a href="https://docs.hirzla.fr/aide/faq/">Questions fréquentes</a> ·
  <a href="CHANGELOG.md">Notes de version</a>
</p>

<p align="center">
  <a href="https://github.com/Phdhebde/Hirzla/releases/latest"><img src="https://img.shields.io/github/v/release/Phdhebde/Hirzla?label=version&color=EF753C" alt="Dernière version"></a>
  <a href="https://github.com/Phdhebde/Hirzla/actions/workflows/ci.yml"><img src="https://github.com/Phdhebde/Hirzla/actions/workflows/ci.yml/badge.svg" alt="CI"></a>
  <a href="LICENSING.md"><img src="https://img.shields.io/badge/licence-AGPL--3.0-1B2023" alt="Licence AGPL-3.0"></a>
  <img src="https://img.shields.io/badge/Windows%20%C2%B7%20macOS%20%C2%B7%20Linux-30373C" alt="Windows, macOS, Linux">
  <img src="https://img.shields.io/badge/Rust-30373C?logo=rust&logoColor=white" alt="Écrit en Rust">
</p>

<p align="center"><strong>Français</strong> · <a href="README.en.md">English</a></p>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="website/docs/assets/captures/liste-et-fiche-sombre.webp">
  <img src="website/docs/assets/captures/liste-et-fiche-clair.webp" alt="Fenêtre principale de Hirzla : la liste des secrets et la fiche d'un mot de passe scellé">
</picture>

Hirzla garde vos mots de passe, identifiants et notes dans un coffre chiffré sur votre poste.
Il n'y a ni compte, ni abonnement, ni télémétrie : le logiciel fonctionne sans réseau. Une
équipe peut y ajouter un serveur auto-hébergé pour partager des casiers, sans que ce serveur
puisse lire un seul secret.

## En bref

- **Deux modes.** *Self* : un coffre local, sans serveur. *Serveur* : synchronisation,
  casiers partagés, droits par rôle, journal d'audit.
- **Chiffrement de bout en bout.** Tout est chiffré sur le poste. Le serveur range et
  distribue des blocs opaques.
- **Hybride post-quantique.** Chaque échange de clé et chaque signature combine un
  algorithme classique et un algorithme post-quantique normalisé : ECDH P-384 + ML-KEM-1024,
  ECDSA P-384 + ML-DSA-87. Les deux doivent tenir.
- **Rôles portés par des clés.** Avoir un droit, c'est détenir une clé. Le serveur ne peut
  pas s'en accorder.
- **Hors ligne d'abord.** Chaque poste travaille sans réseau et fusionne sans conflit. Aucun
  appel réseau non configuré, mises à jour hors ligne signées.
- **Noyau isolé.** Les clés vivent dans un seul processus. L'application, l'extension et la
  ligne de commande ne reçoivent que le secret demandé.
- **Vérifiable.** Empreintes `SHA256SUMS`, provenance de compilation Sigstore, manifeste des
  clients signé par la clé d'éditeur, nomenclatures logicielles, exécutables Linux reproductibles.
- **Écrit en Rust**, interface Tauri, sans cryptographie maison.

## Ce que fait Hirzla

| | |
| --- | --- |
| Application de poste | Windows, macOS, Linux, en français : casiers et dossiers, recherche, favoris, historique, corbeille, générateur |
| Secrets | Mots de passe, notes, codes TOTP, clés d'accès (passkeys), connexions SSH et RDP |
| Déverrouillage | Mot de passe maître, Windows Hello, Touch ID, clé de sécurité FIDO2 |
| Plusieurs coffres | Jusqu'à 16 coffres par appareil, un noyau isolé par coffre |
| Ligne de commande | `hirzla`, mêmes fonctions que l'application |
| Extension | Firefox et navigateurs Chromium, remplissage à la demande sur le site exact |
| Import et export | KeePass (KDBX 4) et CSV ; export chiffré d'un casier |
| Recouvrement | Kit à parts : un nombre choisi de parts rouvre le coffre |
| Serveur | `hirzlad` : synchronisation, casiers partagés, rôles, accords à plusieurs, registre de transparence des clés, journal d'audit |

Les fichiers publiés, les nouveautés et les limites de chaque version sont dans les
[notes de version](CHANGELOG.md). Des applications Android et iOS sont en développement, hors des fichiers publiés.

## Installer

1. Téléchargez l'installeur de votre système sur la page
   [Releases](https://github.com/Phdhebde/Hirzla/releases).
2. Vérifiez-le : empreintes `SHA256SUMS` et provenance de compilation
   ([marche à suivre](https://docs.hirzla.fr/securite/verifier/)).
3. Installez, puis créez votre coffre.

| Système | Fichier | Guide |
| --- | --- | --- |
| Windows 10 et 11 | `Hirzla_<version>_x64_fr-FR.msi` | [Windows](https://docs.hirzla.fr/installer/windows/) |
| macOS 11 et suivants | paquet `.pkg` | [macOS](https://docs.hirzla.fr/installer/macos/) |
| Debian, Ubuntu | `Hirzla_<version>_amd64.deb` | [Linux](https://docs.hirzla.fr/installer/linux/) |
| Fedora, RHEL, openSUSE | `Hirzla-<version>-1.x86_64.rpm` | [Linux](https://docs.hirzla.fr/installer/linux/) |

Le détail, hors ligne compris, est dans le [guide d'installation](docs/installation.md).

## Documentation

Pour les utilisateurs et les administrateurs, le [site](https://docs.hirzla.fr/) :
[présentation](https://docs.hirzla.fr/decouvrir/),
[installation](https://docs.hirzla.fr/installer/),
[utilisation](https://docs.hirzla.fr/utiliser/),
[administration du serveur](https://docs.hirzla.fr/administrer/).
Ses sources sont dans [`website/`](website/).

Pour les développeurs et les évaluateurs, les spécifications :

| Document | Contenu |
| --- | --- |
| [Installation](docs/installation.md) | Installer et vérifier Hirzla sur Windows, macOS et Linux, extension, mode Serveur |
| [Architecture](docs/architecture.md) | Composants, flux, frontières de confiance |
| [Modèle de menace](docs/modele-de-menace.md) | Actifs, adversaires, hypothèses |
| [Cryptographie](docs/crypto.md) | Suites, hiérarchie de clés, agilité |
| [Rôles](docs/roles.md) | Droits et leur application cryptographique |
| [Format du coffre](docs/format.md) | Spécification du fichier `.hirzla` |
| [Protocole de synchronisation](docs/sync-protocol.md) | Opérations, fusion, échanges |
| [Cible de sécurité](docs/cible-de-securite.md) | Périmètre d'évaluation CSPN |
| [Guide d'administration](docs/evaluation/guide-agd.md) | Configuration évaluée, serveur, exploitation |
| [Feuille de route](docs/feuille-de-route.md) | Phases et critères de sortie |
| [Plan de tests V1](docs/evaluation/plan-de-tests-v1.md) | Essais manuels avant la version 1 |
| [Décisions](docs/adr/) | ADR, une décision par fichier |
| [Notes de version](CHANGELOG.md) | Évolutions de chaque version |
| [Livraison](docs/livraison.md) | Installeurs, signature, flux de publication |
| [Glossaire](docs/glossaire.md) | Vocabulaire fixé |

## Construire depuis les sources

```sh
cargo build --workspace
cargo test --workspace
```

Rust stable, version fixée dans `rust-toolchain.toml` ; CMake (pour AWS-LC), et NASM sous
Windows. Les installeurs se construisent avec la CLI Tauri : voir
[docs/livraison.md](docs/livraison.md) § 2. Une compilation de développement n'exige pas la
signature des clients ; une version de livraison, si (`livraison.md` § 7).

Le site se construit à part : voir [`website/README.md`](website/README.md). Le site vitrine [hirzla.fr](https://hirzla.fr) se construit aussi à part : voir [`vitrine/README.md`](vitrine/README.md).

## Contribuer

Les règles sont dans [CONTRIBUTING.md](CONTRIBUTING.md). Un changement du format, du protocole
ou de la suite cryptographique passe d'abord par un ADR.

## Sécurité

Pour signaler une vulnérabilité, voir [SECURITY.md](SECURITY.md). N'ouvrez pas de ticket public.

## Contact

Pour tout le reste (presse, partenariats, questions sur la licence) : contact@hirzla.fr.

Hirzla est conçu selon les recommandations de l'ANSSI. Il n'est ni certifié ni qualifié à ce jour.

## Licence

Hirzla est un logiciel libre sous **GNU AGPL 3.0 ou ultérieure** (`AGPL-3.0-or-later`), la
même licence pour tous : voir [LICENSE](LICENSE) et [NOTICE](NOTICE).

Explications : [LICENSING.md](LICENSING.md). Les contributions demandent la signature de
l'accord de contribution ([CLA.md](CLA.md), voir [CONTRIBUTING.md](CONTRIBUTING.md)).
Choix et raisons : ADR 0095, qui remplace l'ADR 0074. Les commits publiés avant le 2026-11-17
restent disponibles sous Apache 2.0.
