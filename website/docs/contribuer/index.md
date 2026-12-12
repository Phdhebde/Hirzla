---
title: Contribuer
description: "Contribuer à Hirzla, gestionnaire de mots de passe open source : signaler un bogue, proposer un changement, DCO, accord de contribution (CLA) et règles."
---

# Contribuer

Cette page explique comment signaler un problème, proposer une modification du code ou de la
documentation de Hirzla, et quelles règles une contribution doit respecter pour être acceptée.
Le code est sur [GitHub](https://github.com/Phdhebde/Hirzla), sous licence
[AGPL-3.0-or-later](../aide/licence.md).

## Signaler un bogue ou proposer une idée

Ouvrez un ticket sur [GitHub](https://github.com/Phdhebde/Hirzla/issues/new/choose) avec l'un
des deux modèles proposés :

- **Signaler un bogue** : un comportement inattendu de l'application, de la ligne de commande,
  de l'extension ou du serveur. Indiquez la version (`hirzla --version`, ou
  Réglages › Sécurité › Coffre, lignes « Version du noyau » et « Version de l'application »),
  le système et les étapes pour reproduire.
- **Proposer une amélioration** : ce que vous cherchez à faire, et pourquoi c'est difficile
  aujourd'hui.

Ne collez jamais de secret, de fichier `.hirzla`, de part de kit de recouvrement ni de journal
non relu dans un ticket.

!!! warning "Une faille de sécurité ne se signale pas dans un ticket public"
    Utilisez le [signalement privé de GitHub](https://github.com/Phdhebde/Hirzla/security/advisories/new)
    ou écrivez à contact@hirzla.fr avec « Sécurité » dans l'objet. Voir
    [Signaler une vulnérabilité](../securite/signaler.md).

Le mainteneur suit le travail dans un outil interne (tickets `HIR-NN`). Vous n'avez pas à vous
en occuper : il rattache lui-même votre ticket ou votre demande de fusion.

## Proposer une modification

1. Lisez [`CLAUDE.md`](https://github.com/Phdhebde/Hirzla/blob/main/CLAUDE.md) et
   [`CONTRIBUTING.md`](https://github.com/Phdhebde/Hirzla/blob/main/CONTRIBUTING.md). Les
   règles de `CLAUDE.md` valent pour tout contributeur, humain ou non.
2. Si votre changement touche à une décision de conception, ouvrez d'abord un ADR (voir plus
   bas). Le code vient après.
3. Créez une branche à partir de `dev`. Nommez-la avec le type du changement et une
   description courte, par exemple `fix/import-csv-separateur`. Le mainteneur ajoute
   l'identifiant de ticket si besoin.
4. Faites des commits au format [Conventional Commits](https://www.conventionalcommits.org/),
   **en anglais** : `feat(crypto): …`, `fix(vault): …`, `docs(adr): …`. Chaque commit porte une
   ligne `Signed-off-by` (voir plus bas).
5. Avant d'ouvrir la demande de fusion, faites passer les quatre vérifications (détail dans
   [Construire depuis les sources](compiler.md)) :

    ```sh
    cargo fmt --all -- --check
    cargo clippy --workspace --all-targets -- -D warnings
    cargo test --workspace
    cargo deny check
    ```

6. Ouvrez la demande de fusion **vers `dev`**, jamais vers `main`. Remplissez le modèle :
   objet (en citant l'ADR concerné), nouvelles dépendances justifiées une par une, cases de
   vérification et liste de relecture.

### Branches `dev` et `main`

| Branche | Rôle |
| --- | --- |
| `dev` | Branche de travail. Toute branche en part, toute demande de fusion y revient. |
| `main` | Versions publiées. Seule la demande de fusion de version va de `dev` à `main`. |

Ce qui est fusionné dans `dev` n'est pas encore dans une version publiée : la documentation le
signale par l'encadré « Prochaine version ».

### Langue

Le code, les identifiants, les commentaires et les messages de commit sont en anglais. La
documentation de `docs/` et les textes d'interface sont en français d'abord, avec le
vocabulaire fixé par le [glossaire](../aide/glossaire.md) et la [charte](charte.md).

### Relecture

Chaque demande de fusion est relue avec cette liste :

- aucun secret dans un journal, une erreur, un `Debug` ou un test ;
- tout secret est dans un type qui s'efface (`zeroize`) ;
- les comparaisons de secrets sont à temps constant ;
- chaque refus attendu a son test négatif ;
- aucune nouvelle dépendance non justifiée ;
- la documentation et l'ADR concernés sont à jour.

Toute modification de `crates/hirzla-crypto`, de `crates/hirzla-keystore` ou du format du coffre
demande en plus la relecture du référent cryptographie du projet.

## DCO : la ligne `Signed-off-by`

Chaque commit doit porter une ligne `Signed-off-by` conforme au
[Developer Certificate of Origin](https://developercertificate.org). Elle atteste, commit par
commit, que vous avez le droit de soumettre ce code.

1. Ajoutez-la à chaque commit avec `git commit -s`.
2. Elle doit porter votre vrai nom et l'adresse de votre compte GitHub.
3. Pour corriger des commits déjà faits : `git rebase --signoff origin/dev`, puis poussez de
   nouveau votre branche.

## Accord de contribution (CLA)

En plus du DCO, Hirzla demande la signature d'un accord de licence de contribution,
[`CLA.md`](https://github.com/Phdhebde/Hirzla/blob/main/CLA.md), version 1.1 du 2026-12-12
(elle remplace la version 1.0 du 2026-11-17).

**Ce que dit l'accord, en résumé** (le texte fait foi) :

- vous restez titulaire de vos droits d'auteur : vous accordez une licence, vous ne cédez rien ;
- vous accordez à l'auteur du projet une licence mondiale, gratuite, perpétuelle et
  irrévocable, avec droit de sous-licencier, y compris le droit de distribuer vos contributions
  sous d'autres licences que l'AGPL ;
- en contrepartie, l'auteur s'engage à toujours proposer chaque contribution sous au moins une
  licence approuvée par l'OSI ou reconnue libre par la FSF ;
- vous accordez aussi une licence sur les brevets qui couvriraient votre contribution ;
- si votre employeur détient des droits sur votre travail, vous devez avoir son autorisation ;
- l'accord relève du droit français.

Pourquoi un CLA alors que la licence est l'AGPL seule : il garde à l'auteur la possibilité de
changer de licence plus tard sans retrouver chaque contributeur
([ADR 0095](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0095-licence-agpl-seule.md)).

**Comment il se signe**, d'après `CONTRIBUTING.md` :

1. À votre première demande de fusion, l'application GitHub **CLA Assistant**
   (cla-assistant.io) publie un commentaire avec un lien vers l'accord.
2. Vous le lisez et le signez en vous connectant avec votre compte GitHub.
3. Tant qu'il n'est pas signé, la vérification `license/cla` reste en échec et la demande ne
   peut pas être fusionnée.

!!! warning "Limite"
    Le texte de `CLA.md` porte encore la mention « À FAIRE VALIDER PAR UN JURISTE » : c'est un
    projet qui ne doit pas être présenté à la signature avant relecture par un juriste. Si
    vous préparez une contribution, écrivez d'abord à
    contact@hirzla.fr ou ouvrez un ticket : le mainteneur vous dira où en est l'accord avant
    que vous y passiez du temps.

## Règles non négociables

Ces règles viennent de `CLAUDE.md`. Une contribution qui en affaiblit une est refusée, même
« temporairement ».

| Règle | Ce que cela veut dire pour vous |
| --- | --- |
| Aucune cryptographie maison | Vous assemblez des primitives de bibliothèques auditées (`docs/crypto.md`). Vous n'écrivez jamais un algorithme, un mode ou un encodage cryptographique à la main. |
| Tout asymétrique est hybride | Chaque échange de clé ou signature combine un algorithme classique et un algorithme post-quantique, et les deux doivent tenir. Jamais ML-KEM ou ML-DSA seul, jamais une courbe seule. |
| Le serveur est aveugle | `hirzlad` ne reçoit, ne stocke et ne journalise aucun secret en clair, ni aucune clé capable d'en déchiffrer un. |
| Les clés ne vivent que dans le noyau | L'interface, l'extension et la CLI parlent à `hirzla-core` par le canal local authentifié et ne voient que le secret demandé. |
| Tout secret en mémoire est typé | Un secret vit dans un type `secrecy` ou `zeroize`, jamais dans un `String`, un `Vec<u8>` nu, un journal, un message d'erreur, un `Debug` ou un instantané de test. |
| Pas de `unsafe` | Interdit hors de `hirzla-keystore` (accès au matériel), où chaque bloc porte un commentaire `// SAFETY:`. Seules exceptions : les points d'entrée JNI et C des applications Android et iOS (ADR 0080, 0090). Un test (`unsafe_policy.rs`) le vérifie. |
| Aucun appel réseau sortant non configuré | Pas de télémétrie, pas de CDN, pas de vérification en ligne. Le produit doit fonctionner en réseau isolé. |
| Spécifier avant de coder | Le format (`docs/format.md`) et le protocole (`docs/sync-protocol.md`) sont écrits avant le code. Un changement de format passe par un ADR et un numéro de version. |

Conventions qui en découlent :

- un type d'erreur par crate (`thiserror`), jamais de `unwrap` ni d'`expect` hors des tests ;
- un message d'erreur ne contient jamais de donnée secrète ni de détail utile à un attaquant ;
- vecteurs officiels (NIST ACVP ou KAT) pour toute primitive, tests par propriétés pour les
  formats et la fusion, un test négatif pour chaque refus attendu ;
- toute comparaison de secret passe par une fonction à temps constant auditée
  (`aws_lc_rs::constant_time::verify_slices_are_equal` ou `subtle`), jamais par `==` ;
- les versions des dépendances sont figées dans `Cargo.lock`, et toute nouvelle dépendance est
  justifiée dans la demande de fusion et passe `cargo deny`.

## Quand proposer un ADR

Un ADR (Architecture Decision Record) consigne une décision et ses raisons. Proposez-en un, et
n'écrivez pas encore le code, quand votre changement :

- touche à la suite cryptographique, au format du coffre, au protocole de synchronisation ou
  au modèle de rôles, sans qu'un ADR existant l'ait déjà tranché ;
- ajoute une dépendance qui manipule des secrets, fait du réseau ou contient du `unsafe` ;
- semble impossible sans affaiblir une des règles ci-dessus.

Pour cela :

1. Copiez [`docs/adr/0000-modele.md`](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0000-modele.md)
   sous le prochain numéro libre.
2. Remplissez les sections Contexte, Décision, Conséquences et Alternatives écartées, avec le
   statut « proposé » et la date.
3. Ouvrez une demande de fusion `docs(adr): …` qui ne contient que l'ADR. Le mainteneur le
   tranche.

La liste des décisions existantes est dans [Décisions d'architecture](adr.md).

## Code de conduite

Le projet applique le [Contributor Covenant 2.1](https://github.com/Phdhebde/Hirzla/blob/main/CODE_OF_CONDUCT.md).
Un comportement contraire se signale en privé à contact@hirzla.fr.

## Voir aussi

- [Construire depuis les sources](compiler.md)
- [Architecture du code](architecture.md)
- [Spécifications](specifications.md)
- [Licence](../aide/licence.md)
