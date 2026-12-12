---
title: Serveur aveugle et transparence des clés
description: "Ce que voit et ne voit pas le serveur hirzlad de Hirzla : chiffrement de bout en bout, rôles portés par des clés, registre de transparence des clés."
---

# Serveur aveugle et transparence des clés

Cette page explique ce que le serveur `hirzlad` voit, ce qu'il ne voit pas, et comment les postes
détectent un serveur qui tricherait. En résumé : `hirzlad` relaie des opérations chiffrées et
signées sur les postes ; il ne détient aucune clé de casier, ne peut ni lire un secret ni
s'attribuer un droit, et un registre de transparence permet aux postes de repérer une clé
substituée.

## Ce que voit `hirzlad`, et ce qu'il ne voit pas

| Le serveur voit | Le serveur ne voit pas |
| --- | --- |
| Les identifiants (aléatoires) des membres, des appareils et des casiers | Le contenu des secrets, leur historique |
| Les tailles des opérations, bourrées | Les titres, identifiants, adresses, notes |
| Les heures de connexion, la date de dernière authentification (à la journée) | Les noms des casiers |
| Le graphe des opérations (qui dépend de quoi), les accusés de compaction | Les clés de casier et les clés de donnée |
| Le nom affiché que chaque membre s'est choisi (facultatif) | Le mot de passe maître, le kit de recouvrement |
| Les clés **publiques** des membres et des appareils | Les clés privées |

Chaque enregistrement est en plus scellé une seconde fois par une clé de stockage du serveur,
elle-même protégée par le sceau (partage de Shamir entre dépositaires, voir
[Sceau et descellement](../administrer/sceau.md)). Un enregistrement déplacé, réordonné ou copié
d'un autre serveur ne s'ouvre pas. Ce second scellement n'est pas ce qui protège les secrets : ils
sont déjà chiffrés sur le poste. Le journal d'audit du serveur, lui, est en clair par construction
(vérifiable sans clé) et ne contient aucun secret.

Un test du dépôt simule un **compromis total** du serveur (accès à tout ce qu'il stocke et à ses
clés) et vérifie qu'il ne descelle aucun secret et ne forge aucune attribution. Un autre test
vérifie, sous `strace`, que `hirzlad` n'ouvre aucune connexion sortante.

## Des rôles portés par des clés

Un droit n'est pas une ligne dans une base de données du serveur : c'est une clé ou une signature.

- **Lire** un casier suppose de détenir une enveloppe de sa clé, chiffrée en hybride
  (ML-KEM-1024 + P-384) pour l'un de vos appareils.
- **Écrire** suppose une signature d'appareil que les autres postes admettent, au vu des
  attributions déjà reçues.
- Les **attributions** sont signées par un propriétaire du casier. Le serveur ne peut pas en
  fabriquer.
- Six rôles existent : `Owner` (propriétaire), `Manager` (gestionnaire), `Editor`, `Reader`,
  `BlindUser` (utilisateur sans divulgation, pour le bastion Hornn) et `Auditor`, attribués
  casier par casier. Les niveaux organisation et secret et les groupes sont spécifiés
  (ADR 0020) et compris par le moteur de droits, mais aucun client ne les attribue encore.

Le noyau vérifie les droits avant d'émettre une opération ; le serveur filtre en plus, mais sa
décision n'est pas celle qui protège. Voir [Casiers partagés et rôles](../equipe/casiers-partages.md).

!!! warning "Limite"
    La politique d'organisation (types de compte, règles) est signée, mais appliquée par le noyau
    du poste : un client modifié peut l'ignorer.

## Le registre de transparence des clés

Dans un système chiffré de bout en bout, le serveur distribue les clés publiques. S'il en
substituait une, il recevrait le prochain partage. Le registre rend cette substitution
détectable.

### Comment il fonctionne

- `hirzlad` tient un registre **en ajout seul** : clé de chaque membre, certificat de chaque
  appareil, chaque révocation d'appareil, chaque retrait d'un membre d'un casier, profil (nom
  affiché) de chaque membre.
- Les entrées forment un arbre de Merkle (RFC 9162) en SHA-384. Après chaque ajout, le serveur
  signe une **tête** (taille et racine) avec sa clé hybride, épinglée par les postes.
- Chaque poste du mode Serveur **réplique toutes les entrées**, recalcule lui-même la racine et
  garde la dernière tête. Il vérifie qu'un destinataire est inscrit, avec la bonne clé, avant de
  lui envelopper une clé de casier.

### Ce qu'il détecte

| Situation | Ce que fait le poste |
| --- | --- |
| Une clé de membre usurpée, ou un appareil, une révocation ou un nom affiché inscrits à votre nom sans que vous les connaissiez | Alerte ; l'application propose de révoquer l'appareil inconnu |
| Une racine recalculée différente, une taille qui diminue, une entrée modifiée, une règle du registre violée, une tête d'un pair incompatible | Registre marqué **suspect** : plus aucun nouveau partage ni nouvelle attribution, jusqu'à une décision de l'administrateur. La lecture et l'écriture continuent |
| Un retour en arrière du serveur (restauration d'une sauvegarde) après redémarrage | Registre suspect |
| Une clé reçue différente de celle inscrite | Enveloppe refusée, alerte |
| Une révocation annoncée mais retenue plus d'une heure | Le casier passe en lecture seule (gel) |
| Votre propre appareil non inscrit dans l'heure | Alerte « inscription retenue » |

Un registre suspect ne redevient jamais sain tout seul. Voir
[Quarantaine, gel, registre suspect](../equipe/alertes.md).

### Ce qu'il ne détecte pas

- **Avant la première tête reçue**, la vérification repose sur la confiance au premier contact :
  comparez hors bande l'empreinte du serveur au rattachement, et celle d'un membre avant le
  premier partage sensible.
- Un poste neuf ne détecte pas un serveur restauré d'une sauvegarde.
- Le registre ne dit pas que le titulaire d'une clé est la personne que vous croyez : seule
  l'empreinte comparée hors bande le prouve.
- Le registre est de la détection, pas de la prévention : un appareil de certification volé et
  déverrouillé peut inscrire un appareil pirate ; vous en êtes averti.

!!! warning "Limite"
    **Échange de têtes entre postes : partiel.** La spécification prévoit que chaque poste publie
    périodiquement sa tête du registre dans une opération `Checkpoint`, pour qu'une bifurcation
    (deux registres différents montrés à deux postes) devienne prouvable. En 2.2.0, le noyau
    **vérifie** les têtes `Checkpoint` qu'il reçoit, mais **n'en émet aucune**. Une vue divergente
    montrée durablement à deux postes qui ne se parlent pas n'est donc pas détectée par ce moyen.
    Aucun témoin externe ne cosigne les têtes.

Spécification complète :
[`docs/transparence.md`](https://github.com/Phdhebde/Hirzla/blob/main/docs/transparence.md).

## Quorum, quarantaine et gel

| Mécanisme | En résumé |
| --- | --- |
| **Quorum** | Un propriétaire ne peut retirer seul qu'un propriétaire plus récent. Retirer un propriétaire plus ancien exige l'accord d'autres propriétaires (2 par défaut, de 2 à 16). Les demandes d'accord passent par le serveur, scellées ; la personne visée reçoit un paquet leurre de même taille, pour que le serveur ne puisse pas savoir qui est visé |
| **Quarantaine** | Une écriture concurrente d'un retrait (écrite « en même temps ») est mise de côté. Un propriétaire peut l'accepter ; sinon elle est rejetée d'office après 7 jours |
| **Gel** | Si une révocation annoncée par le registre n'arrive pas dans l'heure, le poste suspend ses écritures dans le casier et n'enveloppe plus de clé pour le membre visé |

Détails : [Accords et quorum](../equipe/accords.md) et
[Quarantaine, gel, registre suspect](../equipe/alertes.md).

## Révocation

- **Révoquer un appareil** : la clé de membre signe la révocation, la clé de chaque casier
  concerné tourne, et la liste **Vos appareils** indique les secrets que l'appareil pouvait lire
  et qu'il faut changer. À sa prochaine connexion, l'appareil révoqué vérifie la révocation et
  efface ses casiers partagés et son rattachement. Cet effacement est coopératif : un appareil
  resté hors ligne ou modifié ne l'applique pas. Le serveur ne peut pas le déclencher sans
  révocation signée par la clé de membre.
- **Retirer un membre d'un casier** : la clé du casier tourne et les secrets sont rescellés au
  fil des écritures. Ce qu'il a déjà lu reste en sa possession.

Voir [Vos appareils : ajouter, révoquer, appareil perdu](../equipe/appareils.md).
