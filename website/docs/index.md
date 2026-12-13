---
title: Coffre-fort de mots de passe post-quantique, libre et hors ligne
title_seo: Hirzla · Coffre-fort de mots de passe post-quantique, libre et hors ligne
description: "Hirzla, gestionnaire de mots de passe open source (AGPL-3.0) pour Windows, macOS et Linux : chiffré en post-quantique hybride, hors ligne ou auto-hébergé."
hide:
  - navigation
  - toc
  - path
---

<div class="hz-accueil" markdown>

# Hirzla, le coffre-fort de mots de passe post-quantique

<p class="hz-chapeau">Hirzla est un gestionnaire de mots de passe libre (AGPL-3.0) pour
Windows, macOS et Linux. Il garde vos mots de passe, codes TOTP, clés SSH et clés d'accès dans
un coffre chiffré sur votre poste, avec une cryptographie hybride classique et post-quantique
(ML-KEM, ML-DSA). Il fonctionne seul, sans compte ni réseau, ou relié à un serveur `hirzlad`
que votre organisation héberge et qui ne peut rien lire.</p>

[Télécharger Hirzla 2.3.0](installer/index.md){ .md-button .md-button--primary }
[Découvrir Hirzla](decouvrir/index.md){ .md-button }

</div>

![Fenêtre principale de Hirzla : la liste des secrets à gauche et la fiche d'un mot de passe scellé à droite](assets/captures/liste-et-fiche-clair.webp){ .capture .clair width="1600" height="1031" }
![Fenêtre principale de Hirzla : la liste des secrets à gauche et la fiche d'un mot de passe scellé à droite](assets/captures/liste-et-fiche-sombre.webp){ .capture .sombre width="1600" height="1031" }

## Hirzla en bref

La version actuelle est la **2.3.0**, publiée le 13 décembre 2026. Hirzla est écrit en Rust,
son code et ses spécifications sont publics, et il n'envoie rien sur le réseau tant que vous
ne l'avez pas relié à un serveur.

<div class="hz-cartes" markdown>

<div class="hz-carte" markdown>
### Chiffré sur votre poste
Le noyau `hirzla-core` chiffre et déchiffre sur votre ordinateur. Il est le seul processus
qui détient les clés.
</div>

<div class="hz-carte" markdown>
### Post-quantique hybride
Chaque échange de clé combine ECDH P-384 et ML-KEM-1024, chaque signature ECDSA P-384 et
ML-DSA-87. Les deux doivent tenir.
</div>

<div class="hz-carte" markdown>
### Mode Self ou mode Serveur
Un coffre local, sans serveur ni compte. Ou des casiers partagés, des rôles et un journal
d'audit pour une équipe.
</div>

<div class="hz-carte" markdown>
### Un serveur aveugle
Le serveur `hirzlad` s'héberge chez vous. Il range et distribue des blocs chiffrés, sans
jamais détenir une clé capable de les ouvrir.
</div>

<div class="hz-carte" markdown>
### Hors ligne d'abord
Ni télémétrie ni CDN ; la recherche des nouvelles versions est désactivée par défaut.
Hirzla s'installe et s'utilise en réseau isolé.
</div>

<div class="hz-carte" markdown>
### Libre et vérifiable
Licence AGPL-3.0, empreintes `SHA256SUMS`, provenance de compilation Sigstore et manifeste
des exécutables signé par l'éditeur.
</div>

</div>

## Par où commencer

| Vous êtes | Commencez par | Ensuite |
| --- | --- | --- |
| **Utilisateur** : vous voulez un coffre pour vous | [Télécharger et installer](installer/index.md) | [Premiers pas](utiliser/index.md), [Importer depuis KeePass ou un CSV](utiliser/importer.md), [Extension de navigateur](installer/extension.md) |
| **Équipe** : vous partagez des identifiants | [Mode Self et mode Serveur](decouvrir/modes.md) | [Rejoindre un serveur](equipe/index.md), [Casiers partagés et rôles](equipe/casiers-partages.md) |
| **Administrateur** : vous hébergez le serveur | [Vue d'ensemble et prérequis](administrer/index.md) | [Installer et initialiser `hirzlad`](administrer/installer.md), [Sauvegarde et restauration](administrer/sauvegarde.md) |
| **Sécurité** : vous évaluez le produit | [Comment Hirzla protège vos secrets](securite/index.md) | [Cryptographie](securite/cryptographie.md), [Modèle de menace et limites](securite/modele-de-menace.md), [Vérifier un téléchargement](securite/verifier.md) |
| **Contributeur** : vous voulez lire ou modifier le code | [Contribuer](contribuer/index.md) | [Construire depuis les sources](contribuer/compiler.md), [Décisions d'architecture](contribuer/adr.md) |

Pour savoir précisément ce que contient chaque version, et ce qui n'est pas encore
disponible, voyez [État des fonctions](decouvrir/fonctions.md).

## Transparence

Hirzla est conçu selon les recommandations de l'ANSSI. Il n'est ni certifié ni qualifié à
ce jour, et aucun audit par un tiers n'a encore eu lieu. Les applications Android et iOS sont
en développement et ne font pas partie des fichiers publiés.

Présentation du produit : [hirzla.fr](https://hirzla.fr). Code, spécifications et décisions
d'architecture : [dépôt GitHub](https://github.com/Phdhebde/Hirzla). Contact :
`contact@hirzla.fr`.
