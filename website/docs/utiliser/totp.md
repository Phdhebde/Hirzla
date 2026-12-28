---
title: Codes TOTP de double authentification
description: "Remplacer votre application d'authentification par Hirzla : ajouter un code TOTP de double authentification, l'afficher et le copier."
---

# Codes TOTP (double authentification)

Hirzla calcule les codes à usage unique de 6 à 8 chiffres que demandent les sites protégés par une
double authentification TOTP, à la place d'une application d'authentification. La clé du TOTP reste
scellée dans le coffre : seul le code s'affiche. Disponible depuis la version 1.1.0.

## Ajouter un TOTP à un mot de passe

1. Sur le site, activez la double authentification. Sous le QR code, choisissez la saisie
   manuelle : le site donne une clé secrète (en base32), ou une adresse qui commence par
   `otpauth://totp/`.
2. Dans Hirzla, ouvrez le mot de passe du site et cliquez sur **Modifier**.
3. Collez la clé ou l'adresse dans **Double authentification (TOTP)**, puis cliquez sur
   **Enregistrer**.
4. Donnez au site le code affiché sur la fiche pour terminer l'activation.

Sur un ordinateur, Hirzla ne lit pas les QR codes : utilisez la saisie manuelle.

## Lire le QR code avec un téléphone Android { #lire-le-qr-code-avec-android }

Cette fonction arrive avec la version qui suit la 2.5.0.

1. Ouvrez l'appareil photo du téléphone et visez le QR code affiché sur l'ordinateur.
2. Touchez le lien proposé, puis choisissez **Hirzla**. Si une autre application
   d'authentification est installée, Android demande laquelle ouvrir.
3. Ouvrez votre coffre, puis choisissez l'identifiant qui reçoit le code, ou **Créer un nouveau
   secret**.
4. Donnez au site le code affiché pour terminer l'activation.

Hirzla oublie le QR code après deux minutes s'il n'a pas servi. Si l'identifiant a déjà un code,
Hirzla demande avant de le remplacer. Les approbations par notification de Microsoft Authenticator
ne sont pas des codes TOTP : Hirzla ne les reprend pas.

## Reprendre les codes de Google Authenticator { #reprendre-google-authenticator }

Sur Android, avec la version qui suit la 2.5.0.

1. Dans Google Authenticator, exportez vos comptes : l'application affiche un ou plusieurs QR codes.
2. Lisez chaque QR code avec l'appareil photo du téléphone où se trouve Hirzla, puis choisissez
   **Hirzla**. Un téléphone ne peut pas viser son propre écran : affichez le QR code sur un autre.
3. Touchez chaque compte pour choisir son secret, ou **Tout créer** pour un nouveau secret par compte restant.

!!! warning "Un QR d'export contient toutes vos clés"
    Si vous en faites une capture, ne l'envoyez ni par messagerie ni vers une photothèque en ligne,
    et effacez-la ensuite, corbeille comprise. Gardez Google Authenticator jusqu'à ce que chaque
    code de Hirzla ait été accepté une fois.

## Créer un code TOTP seul

Pour un compte dont le mot de passe n'est pas dans Hirzla, créez un secret de type **Code TOTP** :
**Nouveau secret**, type **Code TOTP**, puis « Titre », « Identifiant », **Double authentification
(TOTP)**, et si vous le voulez des adresses web, des étiquettes et des notes.

## Lire et copier le code

La fiche affiche le code par groupes de chiffres, un anneau qui se vide jusqu'au changement, les
secondes restantes, puis l'émetteur, le nombre de chiffres et la période (« 6 chiffres · toutes les
30 s »), et l'algorithme s'il n'est pas SHA-1. Le code change seul à chaque période.

**Copier le code TOTP** le copie : « Code TOTP copié. Le presse-papiers sera effacé dans 30 s. ».
Sur un mot de passe, ce bouton suit **Copier le mot de passe** et **Copier l'identifiant** ; sur un
secret de type Code TOTP, c'est l'action principale.

![Fiche d'un mot de passe avec son code TOTP, l'anneau et les secondes restantes](../assets/captures/code-totp-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Fiche d'un mot de passe avec son code TOTP, l'anneau et les secondes restantes](../assets/captures/code-totp-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

![Fiche d'un secret de type Code TOTP : code à 8 chiffres en SHA-256](../assets/captures/secret-totp-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Fiche d'un secret de type Code TOTP : code à 8 chiffres en SHA-256](../assets/captures/secret-totp-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

Afficher un code ne retarde pas le verrouillage automatique du coffre.

## Remplacer ou retirer un TOTP

Ouvrez le secret, puis **Modifier**. Le champ **Double authentification (TOTP)** est vide : la clé
actuelle n'est jamais réaffichée.

- Laissez-le vide pour garder le TOTP actuel.
- Collez une nouvelle clé ou adresse pour le remplacer.
- Cochez **Retirer le TOTP actuel** pour le supprimer.

## Ce qui est accepté

| Élément | Accepté |
| --- | --- |
| Saisie | Adresse `otpauth://totp/…`, ou clé base32 d'au moins 16 caractères (espaces et tirets ignorés) |
| Chiffres | 6 à 8 |
| Période | 15 à 300 secondes |
| Algorithme | HMAC-SHA-1, SHA-256, SHA-512 |
| Refusés | Codes HOTP (à compteur), codes Steam |

Une saisie qui n'a pas la bonne forme est refusée avant l'enregistrement : « Collez l'adresse
« otpauth://totp/… » ou la clé secrète en base32 (au moins 16 caractères) donnée par le site. ».

![Formulaire de modification avec le message de refus d'une clé TOTP mal formée](../assets/captures/totp-refuse-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Formulaire de modification avec le message de refus d'une clé TOTP mal formée](../assets/captures/totp-refuse-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

Les TOTP importés d'une base KeePass deviennent utilisables tels quels ; ceux que Hirzla ne sait pas
convertir sont signalés dans le compte rendu d'import. Voir [Importer](importer.md).

## À savoir

- Le code est calculé par le noyau selon la RFC 6238. La clé ne quitte jamais le noyau ; un code
  n'est jamais journalisé.
- Garder le mot de passe et le TOTP dans le même coffre est pratique, mais réunit les deux facteurs
  au même endroit : quelqu'un qui ouvre le coffre a les deux. Pour vos comptes les plus sensibles,
  vous pouvez garder le TOTP ailleurs, ou utiliser une clé de sécurité matérielle.

!!! warning "Limite"
    L'extension de navigateur ne remplit pas les codes TOTP, et la saisie automatique dans les
    applications ne les tape pas : copiez le code, puis collez-le.

## En ligne de commande

```sh
hirzla totp "Messagerie Proton"            # copie le code actuel
hirzla totp "Messagerie Proton" --suivant  # le code de la période suivante
hirzla totp "Messagerie Proton" --definir  # ajoute ou remplace (clé saisie sans écho)
hirzla totp "Messagerie Proton" --retirer
hirzla totp "Forge logicielle" --creer --identifiant marie
```

Voir [Secrets, TOTP, connexions, générateur](../cli/secrets.md) et
l'[ADR 0078](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0078-codes-totp.md).
