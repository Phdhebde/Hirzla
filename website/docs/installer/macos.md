---
title: Installer Hirzla sous macOS
description: "Installer le gestionnaire de mots de passe Hirzla sur un Mac Apple Silicon (macOS 11 et plus) : paquet .pkg, avertissement Gatekeeper, Homebrew."
---

# Installer Hirzla sous macOS

Hirzla s'installe sur un Mac **Apple Silicon** (M1 et suivants) sous macOS 11 ou plus récent,
avec le paquet `Hirzla_2.3.0_aarch64.pkg` ou par Homebrew. Le paquet n'est pas signé par un
compte Apple Developer : Gatekeeper refuse donc de l'ouvrir au premier essai, et il faut
l'autoriser dans les Réglages Système.

!!! warning "Limite"
    Les Mac à processeur Intel ne sont pas pris en charge : aucun fichier publié ne les vise.
    Il n'existe pas non plus d'image disque (`.dmg`) : seul le paquet `.pkg` installe Hirzla
    correctement.

## Avec le paquet `.pkg`

1. Téléchargez `Hirzla_2.3.0_aarch64.pkg` et `SHA256SUMS`, puis vérifiez l'empreinte
   ([Télécharger](index.md#verifier-le-fichier-telecharge)).
2. Double-cliquez sur le paquet. macOS indique qu'il ne peut pas vérifier le développeur.
   Cliquez sur **OK**, et non sur **Placer dans la corbeille**.
3. Ouvrez **Réglages Système › Confidentialité et sécurité**. Dans la section **Sécurité**, en
   face du message qui nomme le paquet Hirzla, cliquez sur **Ouvrir quand même**, puis
   confirmez avec le mot de passe de votre session.
4. Relancez le paquet et suivez l'assistant. Le mot de passe d'administrateur est demandé.
5. Lancez **Hirzla** depuis le dossier Applications ou le Launchpad. Si macOS demande la même
   autorisation au premier lancement, refaites l'étape 3 pour l'application.

Sur les versions récentes de macOS, le clic droit › **Ouvrir** ne suffit plus à passer
l'avertissement : utilisez les Réglages Système comme ci-dessus.

Vous pouvez aussi installer le paquet depuis le Terminal, ce qui évite l'avertissement :

```sh
sudo installer -pkg Hirzla_2.3.0_aarch64.pkg -target /
```

!!! warning "Limite"
    Le paquet et l'application ne sont signés qu'« ad hoc », sans compte Apple Developer
    (ADR 0063). Hirzla vérifie lui-même ses exécutables : le noyau contrôle le manifeste signé
    par la clé d'éditeur, et chaque client contrôle le noyau.

## Avec Homebrew

Le même paquet `.pkg` est proposé par un cask, mis à jour à chaque version publiée depuis la
1.1.1 :

```sh
brew tap hirzla/hirzla
brew install --cask hirzla
```

Le mot de passe d'administrateur est demandé, car le cask lance le paquet `.pkg`. Si Homebrew
refuse d'utiliser ce tap tiers, approuvez-le comme il vous l'indique : la documentation du
projet cite pour cela `brew trust hirzla/hirzla`.

Le cask vérifie l'empreinte SHA-256 du paquet, reprise de `SHA256SUMS` à la publication. Il ne
vérifie ni la provenance Sigstore ni le manifeste signé : pour un poste sensible, faites
d'abord les vérifications de [Vérifier un téléchargement](../securite/verifier.md) sur le
paquet.

## Ce que le paquet installe

| Élément | Emplacement |
| --- | --- |
| Application | `/Applications/Hirzla.app` |
| Exécutables (`hirzla-desktop`, `hirzla-core`, `hirzla`, `hirzla-native-host`) | `/Applications/Hirzla.app/Contents/MacOS/` |
| Manifeste des exécutables | `/Library/Application Support/Hirzla/hirzla-clients.manifest` |
| Votre coffre, créé au premier lancement | `~/Library/Application Support/Hirzla/coffre.hirzla` |

Le manifeste est posé hors de l'application, dans un dossier réservé à l'administrateur
(ADR 0065). C'est pourquoi une copie de `Hirzla.app` glissée ailleurs ne démarre pas : réinstallez
par le paquet.

## Premier lancement

L'application démarre le noyau, puis affiche l'écran **Bienvenue dans Hirzla**. Cliquez sur
**Créer mon coffre** et choisissez votre mot de passe maître.

![Étape « Choisissez votre mot de passe maître » de la création du coffre, avec les critères « Au moins 12 caractères » et « Les deux saisies sont identiques »](../assets/captures/creation-du-coffre-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Étape « Choisissez votre mot de passe maître » de la création du coffre, avec les critères « Au moins 12 caractères » et « Les deux saisies sont identiques »](../assets/captures/creation-du-coffre-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

La suite est décrite dans [Premiers pas](../utiliser/index.md).

## Touch ID et Secure Enclave

Une fois le coffre créé, vous pouvez l'ouvrir par Touch ID ou par une clé de sécurité FIDO2
(**Réglages › Sécurité › Déverrouillage**). Touch ID repose sur une cryptographie classique :
il est désactivé par défaut et s'autorise après un avertissement. Le coffre lié à la Secure
Enclave du Mac existe en ligne de commande seulement (`hirzla methods bind`). Voir
[Verrouiller et déverrouiller](../utiliser/deverrouillage.md).

!!! warning "Limite"
    La saisie automatique dans une autre application n'est pas disponible sous macOS dans la
    version 2.5.0. Elle arrive avec la prochaine : voir
    [Saisie automatique](../utiliser/saisie-automatique.md).

## Ligne de commande

`hirzla` est dans `/Applications/Hirzla.app/Contents/MacOS/`, hors du `PATH`. Le cask Homebrew
crée un lien `hirzla` dans le dossier de Homebrew. Sans Homebrew, créez le lien vous-même :

```sh
sudo mkdir -p /usr/local/bin
sudo ln -s /Applications/Hirzla.app/Contents/MacOS/hirzla /usr/local/bin/hirzla
```

Un lien fonctionne : la commande cherche le noyau à côté de son exécutable réel. Voir
[Ligne de commande](../cli/index.md).

## Extension de navigateur

Le paquet ne déclare pas l'hôte natif de l'extension : cette étape est manuelle. Voir
[Extension de navigateur](extension.md).

## Désinstaller

Voir [Désinstaller Hirzla](desinstaller.md). Votre coffre n'est pas supprimé par la
désinstallation.
