---
title: Vérifier un téléchargement
description: "Vérifier un téléchargement de Hirzla : empreintes SHA256SUMS, attestation Sigstore, manifeste des clients signé en post-quantique, SBOM CycloneDX."
---

# Vérifier un téléchargement

Cette page explique comment vérifier qu'un fichier de Hirzla, téléchargé depuis la
[page des versions](https://github.com/Phdhebde/Hirzla/releases/latest), est intact et vient
bien de la chaîne de livraison de l'éditeur. Trois vérifications sont possibles aujourd'hui : les
empreintes `SHA256SUMS`, l'attestation de provenance Sigstore, et le manifeste des clients signé
par la clé d'éditeur hybride. Il n'y a pas, à ce jour, de signature GPG exploitable, ni de
signature Authenticode (Windows) ou Apple (macOS).

## Ce que chaque vérification prouve

| Vérification | Prouve | Ne prouve pas | Réseau |
| --- | --- | --- | --- |
| `SHA256SUMS` | Le fichier n'a pas été altéré pendant le téléchargement | Que la page des versions elle-même n'a pas été modifiée : le fichier d'empreintes est servi au même endroit | Non |
| Attestation Sigstore | Le fichier a été produit par le flux de livraison du dépôt `Phdhebde/Hirzla` sur GitHub | Que le code source est sain | Oui |
| Manifeste des clients | Les exécutables installés sont ceux que la clé d'éditeur (ECDSA P-384 + ML-DSA-87) a signés | Que le flux de livraison n'a pas été compromis : la clé signe dans la chaîne d'intégration (ADR 0073) | Non, une fois l'outil compilé |

Le noyau de Hirzla fait lui-même la troisième vérification à chaque démarrage : il refuse de
démarrer sans manifeste valide pour sa version, et refuse tout client qui n'y figure pas.

## 1. Vérifier les empreintes

1. Téléchargez, depuis la même version, le fichier voulu et `SHA256SUMS`.
2. Calculez l'empreinte et comparez-la à la ligne du fichier dans `SHA256SUMS` :

=== "Linux"

    ```sh
    sha256sum -c --ignore-missing SHA256SUMS
    ```

    La ligne du fichier doit se terminer par `OK`.

=== "macOS"

    ```sh
    shasum -a 256 Hirzla_2.2.0_aarch64.pkg
    grep Hirzla_2.2.0_aarch64.pkg SHA256SUMS
    ```

    Les deux empreintes doivent être identiques.

=== "Windows"

    ```powershell
    Get-FileHash .\Hirzla_2.2.0_x64_fr-FR.msi -Algorithm SHA256
    Select-String "Hirzla_2.2.0_x64_fr-FR.msi" .\SHA256SUMS
    ```

    Les deux empreintes doivent être identiques (PowerShell les affiche en majuscules).

`SHA256SUMS` couvre tous les autres fichiers de la version.

## 2. Vérifier l'attestation de provenance (Sigstore)

Chaque version porte une attestation de provenance de compilation, enregistrée par GitHub dans
Sigstore. Avec l'outil [GitHub CLI](https://cli.github.com/) :

```sh
gh attestation verify FICHIER --repo Phdhebde/Hirzla
```

Remplacez `FICHIER` par le chemin du fichier téléchargé. La commande interroge GitHub : elle ne
fonctionne pas en réseau isolé. Faites-la sur un poste connecté avant de transférer le fichier.

## 3. Vérifier le manifeste des clients

Chaque version publie un manifeste par plateforme :
`hirzla-clients-linux-x86_64.manifest`, `hirzla-clients-macos-aarch64.manifest`,
`hirzla-clients-windows-x86_64.manifest`. Il liste le nom, la taille et l'empreinte SHA-384 de
chaque exécutable, et il est signé en hybride par la clé d'éditeur.

### La clé d'éditeur

| | |
| --- | --- |
| Fichier | [`docs/cles/hirzla-editeur.hex`](https://github.com/Phdhebde/Hirzla/blob/main/docs/cles/hirzla-editeur.hex) |
| Algorithmes | ECDSA P-384 + ML-DSA-87 (clé publique hybride, en hexadécimal) |
| SHA-256 du fichier | `00ed17da78027c2ab4bf713ad4c7d8cc17384b7e84522e97f6393f2b8467fbe6` |

Vérifiez l'empreinte du fichier avant de l'utiliser (`sha256sum docs/cles/hirzla-editeur.hex`).
C'est la même valeur que celle compilée dans le noyau et les clients.

### La procédure

L'outil de vérification, `hirzla-signer`, n'est pas publié dans les fichiers des versions : il
faut le compiler depuis le code source, ce qui demande une chaîne Rust
(voir [Construire depuis les sources](../contribuer/compiler.md)).

1. Récupérez le code de la version à vérifier et compilez l'outil :

    ```sh
    git clone https://github.com/Phdhebde/Hirzla.git
    cd Hirzla
    git checkout v2.2.0
    cargo build --release --locked -p hirzla-release-signer
    ```

2. Vérifiez le manifeste téléchargé avec la clé d'éditeur :

    ```sh
    target/release/hirzla-signer verifier \
      --cles-hex "$(tr -d '\n' < docs/cles/hirzla-editeur.hex)" \
      --version 2.2.0 --plateforme linux-x86_64 \
      hirzla-clients-linux-x86_64.manifest
    ```

    Résultat attendu : `Manifeste des clients 2.2.0 pour linux-x86_64 : authentique.`

3. Facultatif : ajoutez `--executables DOSSIER` pour comparer le manifeste aux exécutables
   installés (par exemple `--executables /usr/bin` après installation du paquet deb). L'outil
   vérifie alors que chaque exécutable du manifeste est présent avec la même taille et la même
   empreinte, et qu'aucun exécutable attendu n'est présent hors du manifeste. Résultat attendu,
   en plus : `Les exécutables du dossier sont ceux du manifeste.`

Pour macOS et Windows, remplacez la plateforme par `macos-aarch64` ou `windows-x86_64` et le nom
du manifeste en conséquence.

!!! note "Option `--publique`"
    Les notes de version mentionnent `--publique editeur.pub`. Aucun fichier `editeur.pub` n'est
    publié : utilisez `--cles-hex` comme ci-dessus.

## Signature GPG : pas exploitable aujourd'hui

!!! warning "Limite"
    Seule la version 1.0.0 est accompagnée d'un fichier `SHA256SUMS.asc` (signature GPG). Les
    versions 1.1.0 à 2.2.0 n'en ont pas, même si leurs notes de version mentionnent encore
    `gpg --verify`. Surtout, la **clé publique GPG n'est publiée nulle part** à ce jour : seule son
    empreinte figure dans `SECURITY.md`
    (`A18F 444F 0C4F 325A 1C90  ECDA 9A51 3A8E 74D4 EDB3`). Une vérification GPG est donc
    impossible pour un utilisateur. Utilisez l'attestation Sigstore et le manifeste des clients.

## Compilation reproductible : portée réelle

Les exécutables Linux sont compilés avec des réglages qui visent la reproductibilité (date fixée
par `SOURCE_DATE_EPOCH`, chemins remappés). Ce qui est vérifié, et ce qui ne l'est pas :

- Un contrôle de la chaîne d'intégration compile deux fois le même commit, sur la même machine,
  et compare les exécutables `hirzla-core`, `hirzla` et `hirzlad`. Ce contrôle n'utilise ni la clé
  d'éditeur ni les options de livraison.
- L'application de poste (`hirzla-desktop`), l'hôte natif de l'extension et les paquets (deb,
  rpm, MSI, pkg) ne sont pas couverts. Windows et macOS non plus.
- Aucune reproduction indépendante d'un binaire publié n'est documentée, et la reproductibilité
  entre deux machines différentes n'est pas démontrée. `rust-toolchain.toml` désigne le canal
  `stable` sans numéro de version : il faut retrouver la version exacte du compilateur utilisée
  pour la livraison.

Pour tenter la reproduction, les paramètres sont dans
[`docs/livraison.md`](https://github.com/Phdhebde/Hirzla/blob/main/docs/livraison.md) ; comparez
le résultat aux empreintes SHA-384 du manifeste des clients.

## Nomenclature logicielle (SBOM)

Chaque version publie 16 nomenclatures au format **CycloneDX 1.5** (`*.cdx.json`) : une par
exécutable et par plateforme (noyau, CLI, hôte natif, application), une pour le serveur et l'outil
d'audit sous Linux, une pour les paquets npm de l'application et une pour ceux de l'extension. Elles listent
toutes les dépendances et leurs versions, et servent à vérifier l'exposition à un avis de sécurité.

## Pas de signature Authenticode ni Apple

!!! warning "Limite"
    À ce jour, les installeurs ne portent ni signature Authenticode (Windows) ni signature et
    notarisation Apple (macOS). Windows SmartScreen et macOS Gatekeeper affichent donc un
    avertissement à l'installation. La confiance repose sur les vérifications ci-dessus. Voir
    [Installer sous Windows](../installer/windows.md) et [Installer sous macOS](../installer/macos.md).

Le « programme signé » que le noyau exige est un exécutable inscrit au manifeste des clients, pas
une signature du système d'exploitation.
