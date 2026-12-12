---
title: Signaler une vulnérabilité
description: "Signaler une faille de sécurité dans le gestionnaire de mots de passe Hirzla : signalement privé GitHub ou contact@hirzla.fr, délai, versions suivies."
---

# Signaler une vulnérabilité

Cette page explique comment signaler une faille de sécurité dans Hirzla. En bref : ne publiez
rien, utilisez le signalement privé de GitHub ou écrivez à **contact@hirzla.fr** avec
« Sécurité » dans l'objet. Le projet accuse réception sous 3 jours ouvrés. La politique de
référence est
[`SECURITY.md`](https://github.com/Phdhebde/Hirzla/blob/main/SECURITY.md).

## Comment signaler

1. **N'ouvrez pas de ticket public** et ne publiez pas la faille avant sa correction.
2. Utilisez de préférence le
   [signalement privé de GitHub](https://github.com/Phdhebde/Hirzla/security/advisories/new)
   (onglet **Security** › **Report a vulnerability** du dépôt).
3. Sans compte GitHub, écrivez à **contact@hirzla.fr**, avec « Sécurité » dans l'objet.
4. Indiquez :
    - la version de Hirzla (`hirzla --version`, ou le nom du fichier installé) ;
    - le système d'exploitation et sa version ;
    - les étapes pour reproduire le problème ;
    - l'impact que vous estimez.

Le projet accuse réception sous **3 jours ouvrés**.

!!! warning "Limite"
    Il n'est pas encore possible d'envoyer un message chiffré : la clé GPG prévue à cet effet
    n'est pas publiée (seule son empreinte figure dans `SECURITY.md`). Si votre signalement est
    sensible, préférez le signalement privé de GitHub, et ne joignez pas de secret réel.

## Ce qui entre dans le périmètre

Tout ce qui permet :

- de lire un secret sans y être autorisé ;
- d'usurper un rôle ;
- de falsifier le journal d'audit ;
- de faire accepter une clé publique non légitime ;
- de faire sortir une clé du noyau.

Les limites déjà déclarées (voir [Modèle de menace et limites](modele-de-menace.md)), par exemple
un poste compromis pendant que le coffre est ouvert, ne sont pas des vulnérabilités en soi. Un
moyen de les aggraver ou de les contourner l'est.

## Versions prises en charge

Seule la **dernière version publiée** reçoit des correctifs de sécurité : 2.2.0 à ce jour.
Mettez à jour avant de signaler un problème, et vérifiez qu'il est toujours présent (voir
[Mettre à jour](../installer/mise-a-jour.md)).

Les applications Android et iOS ne font pas partie des fichiers publiés : elles ne sont pas
prises en charge à ce titre.

## Pour un problème qui n'est pas une faille

Pour une question, un défaut sans impact de sécurité ou une suggestion, écrivez à
contact@hirzla.fr. Voir aussi [Le projet](../aide/projet.md).
