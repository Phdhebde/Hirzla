---
title: Accords et quorum
description: "Faire agréer par plusieurs propriétaires le retrait d'un propriétaire ou un changement de quorum dans un casier partagé Hirzla : préparer, signer, appliquer."
---

# Accords et quorum

Dans un casier partagé, les actions qui pourraient priver un propriétaire de son casier
exigent l'accord signé de plusieurs propriétaires : c'est le **quorum**. Un seul poste
compromis ne peut donc pas évincer les autres propriétaires. Les demandes et les accords
voyagent scellés par le serveur, qui ne peut ni les lire ni les signer ; chaque poste vérifie
chaque signature. Disponible depuis la version 1.0.0 (ADR 0044 et 0070).

## Les actions qui exigent un accord

| Action | Accord exigé |
| --- | --- |
| Retirer un propriétaire **plus ancien** que vous dans le casier | Oui |
| Changer le rôle d'un propriétaire plus ancien que vous | Oui |
| Changer le quorum du casier | Oui, au quorum en vigueur |
| Retirer un propriétaire plus récent, ou changer son rôle | Non : le plus ancien agit seul |
| Toute autre action (ajouter un membre, changer le rôle d'un non-propriétaire…) | Non |

## Le quorum

- Le quorum est le nombre de propriétaires qui doivent agréer l'action, **vous compris**. Il
  vaut **2** par défaut et se règle de 2 à 16, casier par casier.
- Un accord ne peut venir que d'un **autre propriétaire** du casier, qui n'est ni le demandeur
  ni le membre visé.
- Avec deux propriétaires seulement, le plus récent ne peut donc pas retirer le plus ancien :
  il faut un troisième propriétaire pour signer.
- Le panneau des membres rappelle le quorum en vigueur : « Quorum : N propriétaires doivent
  agréer le retrait d'un propriétaire plus ancien, un changement de son rôle ou du quorum. ».

## Préparer une demande

1. Ouvrez le casier, puis **Membres et rôles**.
2. Sur la ligne du propriétaire visé, cliquez sur **Demander l'accord pour le retirer…** ou
   **Demander l'accord pour changer son rôle…** (ils apparaissent quand l'action exige un
   accord ; **Retirer** est alors grisé, avec la raison). Pour le quorum, cliquez sur **Changer le quorum…** et saisissez
   le **Nouveau quorum (propriétaires qui doivent agréer)**.
3. Dans **Demander l'accord des propriétaires**, cliquez sur **Préparer la demande**.

![Panneau Membres : le retrait d'un propriétaire plus ancien demande un accord](../assets/captures/membres-accord-requis-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Panneau Membres : le retrait d'un propriétaire plus ancien demande un accord](../assets/captures/membres-accord-requis-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

L'application affiche « Demande préparée : 1 accord sur N (le vôtre). », puis comment elle part :

- « Elle est envoyée aux autres propriétaires par le serveur. » ;
- ou, serveur injoignable, « elle partira à la prochaine synchronisation » ;
- ou, en cas d'échec, une invitation à la transmettre par copie (bouton **Copier la demande**).

![Demande préparée et envoyée aux autres propriétaires par le serveur](../assets/captures/demande-preparee-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Demande préparée et envoyée aux autres propriétaires par le serveur](../assets/captures/demande-preparee-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

Le membre visé n'est pas prévenu par le serveur.

## Examiner et signer une demande reçue

Les demandes arrivent à la synchronisation, dans **Serveur › Accords entre propriétaires ›
Demandes à examiner**. Chacune indique le casier, l'action, « Demandée par … » avec
l'empreinte du demandeur, et le « Membre visé ».

![Demandes à examiner dans la vue Serveur](../assets/captures/demandes-a-examiner-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Demandes à examiner dans la vue Serveur](../assets/captures/demandes-a-examiner-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

1. **Vérifiez de vive voix** auprès du demandeur que la demande vient bien de lui : appelez-le
   ou voyez-le.
2. Cliquez sur **Examiner et signer**, relisez l'action, puis confirmez. L'application annonce
   « Accord signé et renvoyé à … par le serveur. ».
3. Pour refuser, cliquez sur **Refuser** : le demandeur est prévenu de votre refus par le
   serveur.

![Examen d'une demande avant signature](../assets/captures/examiner-une-demande-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Examen d'une demande avant signature](../assets/captures/examiner-une-demande-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

Votre accord est signé par la clé de votre poste et ne vaut que pour cette demande. Si vous
êtes le membre visé, ou si vous n'êtes plus propriétaire du casier, la demande s'affiche sans
bouton de signature.

## Suivre et appliquer votre demande

**Serveur › Accords entre propriétaires › Vos demandes** liste vos demandes en cours :

- « Il manque N accord(s) » tant que le quorum n'est pas atteint, puis « Quorum atteint » ;
- « Refusée par … » si un propriétaire a refusé ;
- l'état de l'envoi (« Envoyée … », « Pas encore envoyée par le serveur », « En attente
  d'envoi : le serveur n'est pas joignable ») ;
- les boutons **Copier la demande**, **Envoyer** ou **Renvoyer**, **Appliquer** et
  **Abandonner**.

Quand le quorum est atteint :

1. Cliquez sur **Appliquer**, puis confirmez. L'opération est signée par votre poste avec les
   accords recueillis et envoyée au serveur tout de suite.
2. L'application annonce « Demande appliquée avec les accords des propriétaires. ».

![Vos demandes : quorum atteint, la demande peut être appliquée](../assets/captures/accords-quorum-atteint-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Vos demandes : quorum atteint, la demande peut être appliquée](../assets/captures/accords-quorum-atteint-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

**Abandonner** oublie la demande et les accords déjà recueillis. Une demande n'expire pas ; le
serveur garde le courrier des accords 30 jours au plus.

## Échanger par copie, sans passer par le serveur

Les demandes et les accords sont aussi des textes que vous pouvez transmettre par un autre
moyen (messagerie, clé USB). Dépliez **Échanger par copie, sans passer par le serveur** :

| Étape | Qui | Où |
| --- | --- | --- |
| Copier la demande | Demandeur | **Copier la demande** : un texte qui commence par `hirzla-demande:` |
| Signer | Autre propriétaire | **Signer une demande reçue…** › coller la **Demande reçue** › **Examiner** (casier, action, demandeur, membre visé) › **Signer** › **Copier l'accord** |
| Rendre l'accord | Autre propriétaire | Un texte qui commence par `hirzla-accord:`, renvoyé au demandeur |
| Ajouter l'accord | Demandeur | Coller dans **Ajouter un accord reçu** › **Ajouter l'accord**, puis **Appliquer** |

![Dialogue Signer une demande d'accord, après examen](../assets/captures/signer-une-demande-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Dialogue Signer une demande d'accord, après examen](../assets/captures/signer-une-demande-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

![Accord signé, à rendre au demandeur](../assets/captures/accord-signe-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Accord signé, à rendre au demandeur](../assets/captures/accord-signe-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

Un accord altéré, signé par quelqu'un qui n'est pas propriétaire, déjà compté ou destiné à une
autre demande est refusé : « Accord refusé : … ».

## En ligne de commande

```sh
hirzla accord preparer Atelier retrait MEMBRE      # ou : role MEMBRE ROLE, quorum 3
hirzla accord envoyer ID
hirzla accord recues                               # demandes à examiner
hirzla accord repondre ID accepter                 # ou refuser
hirzla accord liste Atelier
hirzla accord appliquer ID
hirzla accord voir 'hirzla-demande:…'              # par copie
hirzla accord signer 'hirzla-demande:…'
hirzla accord ajouter 'hirzla-accord:…'
hirzla accord annuler ID
```

`accord signer` signe sans demander de confirmation : examinez d'abord avec `accord voir`.
Voir [Serveur, appareils, accords](../cli/serveur.md).

!!! info "Prochaine version"
    Disponible sur la branche de développement, pas encore dans une version publiée (2.2.0).

Sur la branche de développement, une politique d'organisation se fait aussi agréer par
accords de propriétaires. Voir [Types de compte et politique d'organisation](organisation.md).
