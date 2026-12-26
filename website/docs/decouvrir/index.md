---
title: Présentation de Hirzla
description: "Hirzla, gestionnaire de mots de passe open source et coffre-fort post-quantique : ce qu'il fait, à qui il s'adresse, ce qui le distingue et ce qu'il n'est pas."
---

# Présentation de Hirzla

Hirzla est un **coffre-fort de mots de passe** libre et gratuit (licence AGPL-3.0) pour
Windows, macOS et Linux. Il garde vos secrets dans un fichier chiffré sur votre poste, avec
une cryptographie hybride classique et post-quantique, et fonctionne sans compte ni réseau.
Relié à un serveur `hirzlad` hébergé par votre organisation, il synchronise et partage des
casiers sans que le serveur puisse lire un seul secret.

Version actuelle : **2.4.0** (23 décembre 2026). Présentation commerciale et contact :
[hirzla.fr](https://hirzla.fr).

![Accueil de Hirzla, coffre ouvert : nombre de secrets, cartes « Bien démarrer » et navigation par casiers et dossiers](../assets/captures/accueil-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Accueil de Hirzla, coffre ouvert : nombre de secrets, cartes « Bien démarrer » et navigation par casiers et dossiers](../assets/captures/accueil-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

## Ce que Hirzla range

| Type de secret | Exemples |
| --- | --- |
| Mot de passe | Identifiant, mot de passe, adresses web, code TOTP rattaché, étiquettes, notes |
| Code TOTP | Double authentification (RFC 6238), saisi par `otpauth://` ou clé base32 |
| Note | Texte scellé |
| Connexion SSH, connexion RDP | Hôte, port, identifiant, domaine, rebond, empreinte de l'hôte |
| Clé SSH | Clé privée OpenSSH, jamais rendue par le noyau ; clé publique copiable |
| Clé d'accès (passkey) | Créée et utilisée par l'extension de navigateur ; la clé privée ne quitte pas le noyau |

Les secrets se rangent dans des **casiers** (unité de chiffrement et de partage) et, à
l'intérieur, dans des **dossiers**. Favoris, recherche, historique des versions et corbeille
sont disponibles depuis la 1.0.

## Ce que Hirzla fait pour vous

- Il **génère** des mots de passe, phrases de passe, codes PIN et valeurs suivant un modèle,
  avec l'entropie de chaque valeur.
- Il **remplit** vos identifiants dans Firefox et les navigateurs Chromium, à la demande,
  seulement sur le site `https` exact enregistré.
- Il **saisit** un identifiant ou un mot de passe dans une autre application (Windows,
  Linux X11).
- Il **importe** depuis KeePass (KDBX 3.1 et 4) et depuis un fichier CSV (KeePass, KeePassXC,
  Bitwarden, Firefox, Chrome, tableurs).
- Il **s'ouvre** par le mot de passe maître, Windows Hello, Touch ID ou une clé de sécurité
  FIDO2, et se rouvre par un **kit de recouvrement** si le mot de passe maître est perdu.
- Il **partage** des casiers en équipe, avec six rôles, des accords à plusieurs et un
  journal d'audit, en mode Serveur.

Le détail, version par version, est dans [État des fonctions](fonctions.md).

## Ce qui le distingue

| Choix | Ce que cela change pour vous |
| --- | --- |
| Chiffrement sur le poste | Vos secrets sont scellés sur votre ordinateur avant tout stockage ou envoi |
| Post-quantique hybride | ECDH P-384 + ML-KEM-1024 et ECDSA P-384 + ML-DSA-87 : un attaquant doit casser l'algorithme classique **et** l'algorithme post-quantique |
| Serveur aveugle | Le serveur ne reçoit ni ne stocke aucun secret en clair ni aucune clé capable d'en desceller un |
| Rôles portés par des clés | Avoir un droit, c'est détenir une clé. L'administrateur du serveur ne peut pas s'accorder un accès |
| Noyau isolé | Les clés vivent dans le seul processus `hirzla-core`. L'application, la ligne de commande et l'extension ne reçoivent que le secret demandé |
| Hors ligne d'abord | Ni télémétrie, ni recherche des nouvelles versions sans votre accord (désactivée par défaut). Une panne du serveur n'empêche personne de lire son coffre |
| Logiciel libre | Code, format du coffre, protocole et modèle de menace sont publics |

Pour le détail : [Comment Hirzla protège vos secrets](../securite/index.md) et
[Cryptographie post-quantique](../securite/cryptographie.md).

## Ce que Hirzla n'est pas

- **Pas un service en ligne.** Il n'existe ni compte Hirzla ni nuage Hirzla. En mode Serveur,
  le serveur est le vôtre.
- **Pas une application mobile publiée.** Les applications Android et iOS sont en
  développement et absentes des fichiers publiés (voir
  [Hirzla sur un téléphone](../installer/telephones.md)).
- **Pas un produit certifié.** Hirzla est conçu selon les recommandations de l'ANSSI. Il n'est
  ni certifié ni qualifié à ce jour, et aucun audit par un tiers n'a eu lieu.
- **Pas une protection contre un poste compromis.** Un logiciel malveillant qui contrôle
  votre session pendant que le coffre est ouvert peut lire ce que vous lisez. Voir
  [Modèle de menace et limites](../securite/modele-de-menace.md).

## Aller plus loin

- [Mode Self et mode Serveur](modes.md)
- [Systèmes pris en charge](plateformes.md)
- [Télécharger Hirzla](../installer/index.md)
