---
title: Serveur, appareils et accords en ligne de commande
description: "Relier un coffre à un serveur hirzlad avec hirzla : invitation, synchronisation, casiers partagés et rôles, accords entre propriétaires, quarantaine, appareils."
---

# Serveur, appareils, accords et organisation

Cette page décrit les commandes `hirzla` du mode Serveur : rattacher le coffre à un serveur
`hirzlad`, synchroniser, partager des casiers, recueillir l'accord d'autres propriétaires,
traiter la quarantaine et gérer vos appareils. Le serveur est aveugle : il transporte des
opérations chiffrées et ne voit aucun secret. Pour les notions, voir
[Rejoindre un serveur](../equipe/index.md) et
[Casiers partagés et rôles](../equipe/casiers-partages.md).

Ces commandes s'adressent au coffre choisi (`--coffre`, voir [Prise en main](index.md)), qui
doit être ouvert.

## Notations

| Notation | Sens |
| --- | --- |
| `CASIER` | Nom d'un casier partagé, ou début de son identifiant (4 chiffres hexadécimaux au moins). |
| `MEMBRE` | Identifiant d'un membre du serveur (32 chiffres hexadécimaux), affiché par `serveur identite` ou `serveur chercher`. |
| `ROLE` | `proprietaire`, `gestionnaire`, `editeur`, `lecteur`, `sans-divulgation`, `auditeur` (les formes accentuées `propriétaire` et `éditeur` sont acceptées). |
| `DEMANDE`, `ACCORD`, `LIEN` | Le texte lui-même (`hirzla-demande:…`, `hirzla-accord:…`, `hirzla-invitation:…`), ou `@FICHIER` pour le lire dans un fichier. |
| `ID` | Début de l'identifiant d'une demande d'accord (4 chiffres hexadécimaux au moins). |
| `OP` | Début de l'identifiant d'une opération en quarantaine (8 chiffres hexadécimaux au moins). |
| `APPAREIL` | Identifiant d'un appareil (32 chiffres hexadécimaux), affiché par `appareil liste`. |

## Rattacher le coffre à un serveur

### `serveur identite`

Affiche votre identifiant de membre, votre nom affiché, l'empreinte de votre clé de membre
(groupes de 5 caractères), le poste et son code de contrôle.

```text
hirzla serveur identite [--sortie FICHIER]
```

| Option | Valeur | Défaut | Effet |
| --- | --- | --- | --- |
| `--sortie` | fichier | aucun | Écrit votre clé publique de membre dans FICHIER, à remettre à l'administrateur du serveur. |

```sh
hirzla serveur identite --sortie ma-cle.pub
```

Transmettez aussi l'empreinte affichée à l'administrateur par un autre canal (de vive voix, par
exemple) : il la compare avant de créer votre compte.

### `serveur rejoindre`

Rattache le coffre au serveur. Forme habituelle, avec le lien d'invitation remis par
l'administrateur (adresse, autorité du site et empreinte du serveur en un seul texte) :

```text
hirzla serveur rejoindre LIEN
hirzla serveur rejoindre ADRESSE --ac PEM [--empreinte E]
```

| Option | Valeur | Défaut | Effet |
| --- | --- | --- | --- |
| `LIEN` | `hirzla-invitation:…` ou `@FICHIER` | aucun | Lien d'invitation. L'empreinte qu'il contient est comparée à la clé présentée par le serveur avant tout envoi. |
| `ADRESSE` | `hirzla://hôte[:port]` | aucune | Adresse du serveur, sans lien d'invitation. |
| `--ac` | fichier PEM | obligatoire avec ADRESSE | Certificat de l'autorité du site. |
| `--empreinte` | 20 caractères | aucune | Empreinte du serveur. Sans elle, le serveur est enregistré non vérifié et rien ne lui est envoyé avant `serveur confirmer`. |

```sh
hirzla serveur rejoindre @invitation.txt
```

Pour créer directement un nouveau coffre rattaché, ou ajouter cet appareil à votre compte, voir
[`coffres rejoindre` et `coffres enroler`](coffre.md#coffres-rejoindre).

### `serveur confirmer`

Confirme l'empreinte du serveur, vérifiée hors bande auprès de l'administrateur. Nécessaire
seulement après `serveur rejoindre ADRESSE` sans `--empreinte`.

```text
hirzla serveur confirmer EMPREINTE
```

EMPREINTE : 20 caractères (lettres A à Z et chiffres 2 à 7).

```sh
hirzla serveur confirmer ABCDEFGHIJKLMNOPQRST
```

Si l'empreinte affichée diffère de celle que l'administrateur vous a transmise, ne confirmez pas
et prévenez-le.

### `serveur invitation`

Depuis 2.1.0. Affiche le lien d'invitation du serveur rattaché. Dans un terminal, affiche aussi
son code QR, à scanner avec l'appareil à ajouter.

```text
hirzla serveur invitation
```

```sh
hirzla serveur invitation
```

## Synchroniser

### `serveur etat` et `serveur sync`

```text
hirzla serveur etat
hirzla serveur sync
```

| Commande | Effet |
| --- | --- |
| `serveur etat` | Adresse du serveur, empreinte (vérifiée ou non), état du journal des clés, et pour chaque casier partagé : identifiant, nom, votre rôle, modifications à envoyer, en attente, en quarantaine, accès retiré, écritures gelées. En mode Self : « Aucun serveur rattaché (mode Self). » |
| `serveur sync` | Synchronise les casiers partagés et affiche, par casier, les opérations reçues, envoyées, refusées, et un éventuel accès retiré. |

```sh
hirzla serveur sync
```

Seuls les casiers partagés vont sur le serveur ; le casier personnel n'est jamais synchronisé.
Voir [Quarantaine, gel, registre suspect](../equipe/alertes.md) pour les états signalés.

## Identifier les autres membres

### `serveur nom`

Donne à votre clé de membre le nom affiché aux autres membres (64 octets au plus), signé par
votre clé et inscrit au registre. Un membre n'apparaît à la recherche qu'après avoir inscrit
son nom.

```text
hirzla serveur nom NOM
```

`""` retire le nom.

```sh
hirzla serveur nom "Camille Martin"
```

### `serveur chercher`

Cherche des membres par leur nom affiché. Chaque ligne donne l'identifiant du membre, son
empreinte, si elle a été comparée, et son nom.

```text
hirzla serveur chercher TEXTE
```

```sh
hirzla serveur chercher camille
```

Un nom ne prouve rien : comparez l'empreinte avec la personne avant de partager.

### `serveur verifier`

Note que vous avez comparé hors bande l'empreinte d'un membre.

```text
hirzla serveur verifier MEMBRE EMPREINTE
```

```sh
hirzla serveur verifier 0f3c5a7e9b1d2c4f6a8e0b3d5f7a9c1e ABCDE-FGHIJ-KLMNO-PQRST
```

## Casiers partagés

### `casier creer`, `casier membres`, `casier ajouter`, `casier retirer`

```text
hirzla casier creer NOM
hirzla casier membres CASIER
hirzla casier ajouter CASIER MEMBRE ROLE [--empreinte E]
hirzla casier retirer CASIER MEMBRE
```

| Commande | Effet |
| --- | --- |
| `casier creer` | Crée un casier partagé. |
| `casier membres` | Liste les membres du casier, leur rôle et leurs postes. |
| `casier ajouter` | Donne un rôle à un membre, ou change son rôle. |
| `casier retirer` | Retire un membre du casier. |

| Option | Valeur | Défaut | Effet |
| --- | --- | --- | --- |
| `--empreinte` | empreinte | aucune | `casier ajouter` seulement : empreinte attendue de la clé du membre. |

```sh
hirzla casier creer "Exploitation"
hirzla casier ajouter Exploitation 0f3c5a7e9b1d2c4f6a8e0b3d5f7a9c1e editeur
```

Rôles et droits : [Casiers partagés et rôles](../equipe/casiers-partages.md). Un casier partagé
ne s'exporte pas : seuls le casier personnel et les casiers locaux (importés) s'exportent
([`casier exporter`](secrets.md#casier-exporter)).

### `quarantaine`

Liste les opérations en quarantaine d'un casier (écrites pendant le retrait de leur auteur, ou
branche divergente), ou les accepte ou les rejette. Réservé aux propriétaires.

```text
hirzla quarantaine CASIER
hirzla quarantaine CASIER accepter OP…
hirzla quarantaine CASIER rejeter OP…
```

```sh
hirzla quarantaine Exploitation rejeter 9a1b2c3d
```

## Accords entre propriétaires

Certaines actions sur un casier partagé exigent l'accord d'autres propriétaires (quorum) :
retirer un propriétaire plus ancien, changer son rôle, changer le quorum. Voir
[Accords et quorum](../equipe/accords.md).

### `accord preparer`

Prépare la demande et l'écrit sur la sortie standard (`hirzla-demande:…`).

```text
hirzla accord preparer CASIER retrait MEMBRE
hirzla accord preparer CASIER role MEMBRE ROLE
hirzla accord preparer CASIER quorum N
```

```sh
hirzla accord preparer Exploitation quorum 3 > demande.txt
```

### `accord envoyer`, `accord recues`, `accord repondre`

Échange des demandes par le serveur, qui les transporte scellées et ne peut ni les lire ni les
signer.

```text
hirzla accord envoyer ID
hirzla accord recues
hirzla accord repondre ID accepter|refuser
```

| Commande | Effet |
| --- | --- |
| `accord envoyer` | Envoie la demande aux autres propriétaires. |
| `accord recues` | Liste les demandes reçues, à examiner. |
| `accord repondre` | Signe (`accepter`, après avoir tapé `oui`) ou refuse une demande reçue, et renvoie la réponse. |

Les formes accentuées `reçues` et `répondre` sont acceptées.

```sh
hirzla accord recues
hirzla accord repondre 7c41 accepter
```

Avant d'accepter, vérifiez de vive voix que la demande vient bien de son auteur. Après
`accord envoyer`, la CLI 2.2.0 conseille « hirzla sync » : la commande exacte est `hirzla serveur sync`
(corrigé dans la prochaine version).

### `accord voir`, `accord signer`, `accord ajouter`

Échange par copie, sans passer par le serveur.

```text
hirzla accord voir DEMANDE
hirzla accord signer DEMANDE
hirzla accord ajouter ACCORD
```

| Commande | Effet |
| --- | --- |
| `accord voir` | Montre ce que la demande ferait (casier, action, demandeur) et si vous pouvez la signer, sans la signer. |
| `accord signer` | Signe la demande et écrit l'accord (`hirzla-accord:…`) à rendre au demandeur. Ne demande **aucune confirmation** : lancez `accord voir` d'abord. |
| `accord ajouter` | Joint un accord reçu à votre demande. |

```sh
hirzla accord voir @demande.txt
hirzla accord signer @demande.txt > accord.txt
```

### `accord liste`, `accord appliquer`, `accord annuler`

```text
hirzla accord liste [CASIER]
hirzla accord appliquer ID
hirzla accord annuler ID
```

| Commande | Effet |
| --- | --- |
| `accord liste` | Demandes en cours et accords recueillis, pour tous les casiers ou un seul. |
| `accord appliquer` | Publie l'action quand le quorum est atteint. |
| `accord annuler` | Abandonne une demande. |

```sh
hirzla accord appliquer 7c41
```

## Vos appareils

Voir [Vos appareils](../equipe/appareils.md).

### `appareil liste`

Depuis 2.1.0. Liste vos appareils : identifiant, état (révoqué ou non), code affiché en
rejoignant le compte, date d'inscription et nombre de casiers. Utile pour retrouver un
téléphone perdu ou volé.

```text
hirzla appareil liste
```

```sh
hirzla appareil liste
```

### `appareil ajouter`

Depuis 2.1.0. Certifie un nouvel appareil dans votre compte, depuis un appareil de
certification rattaché au serveur. Exige un terminal.

```text
hirzla appareil ajouter CODE
```

CODE : code de 20 caractères affiché par le nouvel appareil (`hirzla coffres enroler`). Comparez
l'empreinte de votre clé de membre affichée sur les deux appareils, tapez `oui`, puis la CLI
attend 10 minutes au plus que le nouvel appareil termine. Votre poste doit avoir au moins un
casier partagé ; le nouvel appareil reçoit les casiers partagés, pas votre casier personnel.

```sh
hirzla appareil ajouter ABCD2EFGH3IJKL4MNOP5
```

### `appareil revoquer`

Révoque un autre appareil inscrit à votre nom (perdu, volé ou inconnu), depuis un appareil de
certification. Les clés des casiers concernés sont renouvelées. La révocation est définitive.

```text
hirzla appareil revoquer APPAREIL [--oui]
```

| Option | Valeur | Défaut | Effet |
| --- | --- | --- | --- |
| `--oui` | aucune | absente | Sans demande de confirmation. Obligatoire hors terminal. |

```sh
hirzla appareil revoquer 5e0d1f2a3b4c5d6e7f8091a2b3c4d5e6
```

## Organisation

!!! info "Prochaine version"
    Disponible sur la branche de développement, pas encore dans une version publiée (2.2.0).

Les commandes `organisation` gèrent les types de compte (interne, prestataire, machine) et la
politique d'organisation d'un serveur. Elles ne sont dans aucune version publiée ; leur forme
peut encore changer. Voir
[Types de compte et politique d'organisation](../equipe/organisation.md).

```text
hirzla organisation politique
hirzla organisation creer-politique
hirzla organisation confirmer EMPREINTE
hirzla organisation comptes
hirzla organisation type MEMBRE interne|prestataire|machine [--echeance DATE]
hirzla organisation proposer FICHIER
```

| Commande | Effet prévu |
| --- | --- |
| `organisation politique` | Politique appliquée au coffre : type du compte, échéance, casier de politique, règles et réglages ramenés. |
| `organisation creer-politique` | Crée le casier de politique (une fois) et écrit son identifiant et son empreinte, à transmettre à l'administrateur du serveur. |
| `organisation confirmer` | Confirme l'empreinte du casier de politique, comparée hors bande. |
| `organisation comptes` | Comptes et types (propriétaires du casier de politique). |
| `organisation type` | Donne son type à un compte. `--echeance` : `AAAA-MM-JJ` (fin du jour, UTC) ou `AAAA-MM-JJTHH:MMZ`, pour `prestataire` ou `machine` seulement. |
| `organisation proposer` | Lit un fichier de règles (sections `[interne]`, `[prestataire]`, `[machine]`, lignes `clé = valeur`) et prépare une demande d'accord à faire signer par d'autres propriétaires. |
