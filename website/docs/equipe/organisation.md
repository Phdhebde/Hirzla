---
title: Types de compte et politique d'organisation
description: "Types de compte (interne, prestataire, machine) et politique d'organisation signée de Hirzla en mode Serveur, depuis la version 2.3.0 : règles, casier de politique, écrans et commandes."
---

# Types de compte et politique d'organisation

Les types de compte et la politique d'organisation permettent aux propriétaires d'une
organisation d'imposer des règles aux coffres reliés à leur serveur : délai de verrouillage
maximal, méthodes de déverrouillage permises, export interdit, échéance d'un prestataire,
source de mise à jour. Ces fonctions (ADR 0086, lot A) existent depuis la version 2.3.0 en ligne de commande, et depuis la version 2.4.0 dans l'application.

L'application de poste a un écran **Organisation**, dans la page Serveur. Il montre le type du
compte, son échéance, les règles appliquées et l'empreinte du casier de politique, avec sa
confirmation. Un réglage que l'organisation impose est grisé, avec « Imposé par
l'organisation » ; votre propre réglage est gardé et reprend effet si la règle tombe. Un
propriétaire du casier de politique y fixe aussi le type et l'échéance des comptes, retire un
compte échu des casiers partagés et propose une politique depuis un formulaire. La création du
casier de politique reste en ligne de commande.

## Types de compte

| Type | Pour qui | Particularités |
| --- | --- | --- |
| Interne | Membre de l'organisation qui tient le serveur | Pas d'échéance |
| Prestataire | Personne extérieure, mission bornée | Échéance possible |
| Machine | Agent automatique (bastion Hornn, rotation) | Échéance possible ; un poste refuse de lui donner le rôle Propriétaire ou Gestionnaire |

- Un compte sans type est traité comme un **prestataire sans échéance**, le type le plus strict.
- Le type est fixé par un **propriétaire de l'organisation**, pas par l'administrateur du
  serveur : celui-ci crée les comptes (`hirzlad admin creer-compte`) mais ne choisit ni type
  ni règle.
- **Échéance** : passé la date, le serveur refuse les sessions du compte, et le coffre de ses
  appareils se verrouille et refuse de s'ouvrir. Seul le retrait du membre de ses casiers (la
  clé tourne) lui retire réellement l'accès : l'échéance n'efface pas ce qu'il a déjà lu.

## Casier de politique

Les types et la politique vivent dans un **casier de politique** : un casier partagé sans
secret, dont les propriétaires sont ceux de l'organisation, et où chaque compte est Lecteur.

1. Un propriétaire le crée avec `hirzla organisation creer-politique`. La commande affiche son
   identifiant et son **empreinte**.
2. L'administrateur du serveur l'enregistre une seule fois :
   `hirzlad admin casier-de-politique --casier ID --empreinte EMPREINTE`.
3. Chaque poste le reçoit et l'**épingle** au premier contact ; un autre casier de politique
   reçu ensuite est refusé.
4. Chaque utilisateur compare l'empreinte avec un propriétaire ou l'administrateur, par un
   autre canal, puis la confirme : `hirzla organisation confirmer EMPREINTE`.

## Règles de la politique

Une politique fixe des règles par type de compte. Elle est proposée par un propriétaire et doit
réunir le quorum des propriétaires du casier de politique, comme les autres
[accords](accords.md).

| Clé du fichier | Règle | Valeurs |
| --- | --- | --- |
| `verrouillage_max` | Délai maximal de verrouillage automatique | Secondes, 30 à 86 400 |
| `verrouillage_veille` | Verrouillage à la mise en veille imposé | `oui` ou `non` |
| `verrouillage_session` | Verrouillage avec la session imposé | `oui` ou `non` |
| `methodes` | Méthodes de déverrouillage permises | Liste parmi `mot-de-passe`, `tpm`, `touchid`, `fido2`, `hello`, `kit`, `empreinte-android`, `poste` |
| `presse_papiers_max` | Délai maximal d'effacement du presse-papiers | Secondes, 5 à 600 |
| `copie_entre_coffres` | Copie de secrets vers un autre coffre | `oui` ou `non` |
| `export` | Export chiffré d'un casier | `oui` ou `non` |
| `source_maj` | Source de la recherche des mises à jour (règle 11) | `aucune` (recherche interdite) ou une adresse `https://` (source imposée) |

- Pour chaque réglage, le noyau applique le plus strict entre la règle et le réglage local du
  coffre. Le réglage local n'est pas réécrit : il reprend effet si la règle tombe.
- Le mot de passe maître et le kit de recouvrement restent toujours permis, pour qu'une
  politique ne rende jamais un coffre inouvrable.
- Sans politique, la copie entre coffres est interdite ; elle n'existe de toute façon pas
  encore dans Hirzla.
- Une politique que le poste ne sait pas lire garde le coffre fermé : « La politique de
  l'organisation n'est pas lisible par cette version de Hirzla : le coffre reste fermé.
  Mettez Hirzla à jour. ».
- Une action refusée par la politique affiche « Refusé par la politique de l'organisation. » ;
  un compte arrivé à échéance, « Votre compte a atteint son échéance : le coffre reste fermé.
  Demandez une prolongation à un propriétaire de l'organisation. ».
- Un poste 2.2.0 ou antérieur ne sait pas lire la règle `source_maj` et refuse d'ouvrir le
  coffre : mettez à jour tous les postes avant de la poser. Voir
  [Mettre à jour](../installer/mise-a-jour.md#pour-un-administrateur).
- La politique ne s'applique qu'en mode Serveur. En mode Self, seuls les réglages locaux
  existent.

Exemple de fichier pour `hirzla organisation proposer` :

```ini
# Règles par type de compte
[interne]
verrouillage_max = 900
presse_papiers_max = 30

[prestataire]
verrouillage_max = 300
verrouillage_veille = oui
verrouillage_session = oui
methodes = mot-de-passe, fido2, kit
export = non
```

## Commandes

| Commande | Effet |
| --- | --- |
| `hirzla organisation politique` | Affiche la politique appliquée à ce coffre : type du compte, échéance, casier de politique, règles, réglages ramenés. |
| `hirzla organisation creer-politique` | Crée le casier de politique (une fois) et affiche identifiant et empreinte. |
| `hirzla organisation confirmer EMPREINTE` | Confirme l'empreinte du casier de politique, comparée hors bande. |
| `hirzla organisation comptes` | Liste les comptes et leurs types (propriétaires). |
| `hirzla organisation type MEMBRE interne\|prestataire\|machine [--echeance DATE]` | Donne son type à un compte. `DATE` : `AAAA-MM-JJ` (fin du jour, UTC) ou `AAAA-MM-JJTHH:MMZ`. |
| `hirzla organisation proposer FICHIER` | Prépare une politique et écrit la demande `hirzla-demande:…` à faire signer par d'autres propriétaires. |

Voir [Serveur, appareils, accords](../cli/serveur.md).

## Compatibilité

Une fois le casier de politique enregistré, `hirzlad` produit des liens d'invitation version 2,
que Hirzla 2.2.0 ou antérieur refuse. L'administrateur peut encore produire un lien de l'ancienne version
avec `hirzlad invitation --v1`.

## Limites

!!! warning "Limite"
    La politique est signée et vérifiée, mais c'est le noyau de chaque poste qui l'applique :
    c'est une règle de client honnête, pas une frontière de sécurité. Un client modifié
    l'ignore.

!!! warning "Pas encore disponible"
    Spécifié (ADR 0084 et ADR 0086, lot B) mais pas encore codé : les appareils
    d'approbation et l'accord d'un autre appareil avant chaque descellement. Les clés
    `approbation`, `approbateur_distinct` et `grace_max` du fichier sont acceptées mais pas
    appliquées.
