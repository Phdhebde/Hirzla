---
title: Alertes du mode Serveur
description: "Comprendre les alertes de Hirzla en mode Serveur : quarantaine, écritures gelées, registre des clés suspect, accès perdu, serveur injoignable, et que faire."
---

# Alertes du mode Serveur

En mode Serveur, chaque poste vérifie ce que le serveur lui transmet : signatures, droits,
registre de transparence des clés. Quand quelque chose ne concorde pas, Hirzla ne l'applique
pas en silence : il met une modification en quarantaine, gèle les écritures d'un casier ou
suspend le partage, et vous le dit. Cette page explique chaque alerte et ce qu'il faut faire.
Ces protections existent depuis la version 1.0.0 (ADR 0045, 0059).

Les alertes s'affichent dans un bandeau en haut de l'application (bouton **Voir le détail**),
dans la pastille d'état de la barre du haut, et dans la vue **Serveur**.

## Vue d'ensemble

| Alerte | Ce qui se passe | Ce que vous faites |
| --- | --- | --- |
| Modification en quarantaine | Une modification suspecte attend la décision d'un propriétaire | Propriétaire : l'accepter ou la rejeter (sinon rejet automatique après 7 jours) |
| « Écritures gelées » | Un retrait annoncé n'a pas été reçu depuis plus d'une heure | Synchroniser ; si le gel dure, prévenir l'administrateur de sécurité |
| « Registre suspect : partage suspendu » | Le registre des clés est incohérent | Prévenir l'administrateur de sécurité |
| « Accès perdu » | Le serveur ne vous sert plus un casier | Demander l'accès à son propriétaire |
| « Serveur injoignable » | Pas de connexion sécurisée au serveur | Vérifier le réseau ; travailler hors ligne en attendant |
| « Empreinte à confirmer » | L'empreinte du serveur n'est pas encore confirmée | La comparer avec l'administrateur ([Rejoindre un serveur](index.md)) |
| Alertes du registre (clé usurpée, appareil inconnu, nom affiché inconnu…) | Une inscription à votre nom ne vient pas de vous | Voir plus bas |

## Quarantaine

Une modification va en quarantaine quand elle a été écrite **pendant le retrait de son auteur**
(par exemple par un appareil qui n'avait pas encore reçu son retrait), ou quand elle appartient
à une **branche divergente** de l'histoire du casier. Elle n'est ni appliquée ni montrée aux
membres qui ne sont pas propriétaires.

1. Dans **Serveur › Casiers partagés**, cliquez sur **Quarantaine** à la ligne du casier.
2. La boîte **Quarantaine de « … »** liste chaque modification : **Modification**, **Auteur**,
   **Cause** (« Écrite pendant le retrait de son auteur » ou « Branche divergente ») et date de
   **Rejet automatique**.
3. Cochez les modifications, puis cliquez sur **Accepter** ou **Rejeter**. La décision est
   signée par votre poste et envoyée au serveur.
4. Si l'auteur ne devrait plus écrire, cliquez sur **Retirer ce membre du casier** : tous ses
   appareils sont retirés du casier, dont la clé tourne. Pour ne retirer que l'appareil en
   cause, demandez-lui de le révoquer (voir [Vos appareils](appareils.md)).

![Boîte Quarantaine d'un casier : modification, auteur, cause et date de rejet automatique](../assets/captures/quarantaine-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Boîte Quarantaine d'un casier : modification, auteur, cause et date de rejet automatique](../assets/captures/quarantaine-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

- Seul un **propriétaire** du casier accepte ou rejette ; les autres voient « Seul un
  propriétaire du casier peut accepter ou rejeter ces modifications. ».
- Seules les modifications de données s'acceptent. Une opération de contrôle (rôle, membre) mise
  en quarantaine ne s'accepte pas : elle se refait.
- Sans décision, la modification est **rejetée automatiquement après 7 jours**, par le premier
  poste propriétaire qui synchronise après l'échéance. Ce délai n'est réglable dans aucun client.

En ligne de commande : `hirzla quarantaine CASIER`, puis `hirzla quarantaine CASIER accepter OP…`
ou `rejeter OP…`.

## Écritures gelées

Le registre des clés annonce le retrait d'un membre dans un casier, mais le serveur ne vous a
pas transmis l'opération correspondante depuis **plus d'une heure**. Pour ne pas écrire de
secrets qu'un membre retiré pourrait encore lire, le poste **gèle les écritures** de ce
casier : l'état du casier devient « Écritures gelées » et le bandeau affiche « Écritures
gelées dans un casier partagé. ».

- La lecture et la synchronisation continuent ; les écritures et l'administration du casier
  sont refusées.
- Le gel se lève tout seul dès que l'opération arrive.
- Cliquez sur **Synchroniser**. Si le gel persiste, prévenez votre administrateur de
  sécurité : le serveur retient peut-être l'opération.

![Casier partagé aux écritures gelées, avec le bandeau d'alerte](../assets/captures/casier-gele-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Casier partagé aux écritures gelées, avec le bandeau d'alerte](../assets/captures/casier-gele-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

## Registre suspect

La carte **Registre de transparence des clés** affiche « Registre suspect : partage suspendu »
quand le serveur présente un registre incohérent : racine recalculée différente de celle
signée, registre plus court qu'un registre déjà vérifié (ancienne sauvegarde ou histoire
réécrite), entrée qui enfreint les règles, tête différente de celle vue par un autre poste, ou
preuve contradictoire.

- Vos casiers restent lisibles et modifiables.
- Le noyau refuse toute nouvelle attribution de rôle et tout nouveau casier partagé.
- L'état ne redevient pas sain tout seul. Prévenez votre administrateur de sécurité.

## Alertes du registre des clés

La carte **Registre de transparence des clés** liste aussi ces alertes :

| Alerte | Sens | Que faire |
| --- | --- | --- |
| « Clé de membre usurpée » | Une clé qui n'est pas la vôtre est inscrite à votre nom | Prévenir l'administrateur de sécurité |
| « Appareil inconnu inscrit à votre nom » | Un appareil que vous n'avez pas enrôlé est inscrit à votre nom | Bouton **Révoquer cet appareil** si vous ne le reconnaissez pas, puis prévenir l'administrateur de sécurité |
| « Révocation inconnue » | Une révocation que vous n'avez pas faite est inscrite à votre nom | Vérifier vos appareils, prévenir l'administrateur de sécurité |
| « Nom affiché inconnu inscrit à votre nom » | Un nom affiché que vous n'avez pas choisi est inscrit à votre nom | Vérifier votre nom dans **Serveur › Votre identité**, prévenir l'administrateur de sécurité |
| « Retrait annoncé, non reçu » | Voir « Écritures gelées » plus haut | Synchroniser |
| « Retrait non inscrit au registre » | Un retrait que vous avez publié n'est pas inscrit au registre depuis plus d'une heure | Synchroniser ; si cela dure, prévenir l'administrateur |
| « Poste non inscrit au registre » | Le certificat de ce poste n'est pas inscrit au registre depuis plus d'une heure | Synchroniser ; si cela dure, prévenir l'administrateur |
| « Opérations retenues » | Des opérations attendent depuis plus d'une heure une dépendance que le serveur ne transmet pas | Synchroniser ; si cela dure, prévenir l'administrateur |

Pour révoquer un appareil inconnu, voyez aussi [Vos appareils](appareils.md).

## Accès perdu

« Accès perdu : le serveur ne vous sert plus ce casier. Demandez l'accès à son propriétaire. »
Vous avez été retiré du casier, ou le serveur ne vous le transmet plus. Demandez à un
propriétaire du casier de vous ajouter de nouveau.

## Serveur injoignable

« Serveur injoignable, ou connexion sécurisée impossible. Vérifiez l'adresse et le réseau, puis réessayez. Vos secrets restent disponibles sur cet appareil. »

Rien n'est perdu : vos casiers restent lisibles et modifiables, et les modifications partent à
la synchronisation suivante. Si la connexion échoue sur un réseau qui fonctionne, prévenez
l'administrateur du serveur.

## Le serveur refuse ce poste

« Le serveur refuse cet appareil. Si votre compte n'existe pas encore, transmettez votre identité à son administrateur, puis synchronisez. Si cet appareil a été révoqué depuis un autre de vos appareils, c'est définitif : il ne recevra plus rien. »

Le serveur ne dit volontairement pas laquelle des deux causes s'applique. Si votre compte vient
d'être demandé, attendez sa création ; si l'appareil a été révoqué, ajoutez-le de nouveau à
votre compte (voir [Vos appareils](appareils.md)).

## Autres états de la synchronisation

La pastille de la barre du haut peut aussi afficher « Refusé par le serveur » ou
« Synchronisation impossible » ; le détail s'affiche dans la carte **Connexion** de la vue
Serveur. Un quota dépassé y apparaît comme « Quota du serveur dépassé. Prévenez son
administrateur. ».
