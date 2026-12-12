---
title: Coffres, déverrouillage et recouvrement en ligne de commande
description: "Créer, ouvrir et verrouiller un coffre de mots de passe avec hirzla : plusieurs coffres, Windows Hello, Touch ID, FIDO2, kit de recouvrement."
---

# Coffres, déverrouillage et recouvrement

Cette page décrit les commandes `hirzla` qui créent, ouvrent et verrouillent un coffre, gèrent
plusieurs coffres sur un poste, ajoutent des méthodes de déverrouillage matérielles, créent un
kit de recouvrement, changent le mot de passe maître et suppriment un coffre. Pour l'emplacement
de la CLI et le choix du coffre (`--coffre`), voir [Prise en main](index.md).

## Créer et ouvrir un coffre

### `init`

Crée le coffre et l'ouvre. Le nouveau mot de passe maître est demandé deux fois.

```text
hirzla init [--kdf-memory KIO --kdf-passes N [--kdf-lanes P]]
```

| Option | Valeur | Défaut | Effet |
| --- | --- | --- | --- |
| `--kdf-memory` | Kio | calibré par le noyau | Mémoire d'Argon2id (65 536 à 4 194 304 Kio). Va avec `--kdf-passes`. |
| `--kdf-passes` | nombre | calibré par le noyau | Passes d'Argon2id (3 à 64). Va avec `--kdf-memory`. |
| `--kdf-lanes` | nombre | 1 | Parallélisme d'Argon2id (1 à 16). Absent de l'aide de la CLI. |

`init` crée le coffre à l'emplacement par défaut, ou celui désigné par `--vault`. Si le coffre
visé est déjà inscrit dans la liste des coffres, `init` renvoie vers `hirzla coffres creer`.

```sh
hirzla init
```

`init` n'impose pas de longueur minimale au mot de passe maître : choisissez-le avec soin
([Choisir un mot de passe maître](../guides/mot-de-passe-maitre.md)).

### `unlock`

Ouvre le coffre avec le mot de passe maître. Démarre le noyau si besoin.

```text
hirzla unlock
hirzla unlock --materiel [RANG]
```

| Option | Valeur | Défaut | Effet |
| --- | --- | --- | --- |
| `--materiel` | `RANG` facultatif | première méthode utilisable | Ouvre avec Windows Hello, Touch ID ou une clé de sécurité FIDO2 au lieu du mot de passe. Depuis 1.1.0. |

Avec `--materiel`, le code PIN de la clé FIDO2 est demandé si elle en exige un, puis la CLI
affiche la consigne du geste (« Touchez votre clé… »). En cas d'échec, le mot de passe maître
ouvre toujours le coffre.

Réponse : « Coffre ouvert. Verrouillage automatique après N s d'inactivité. »

```sh
hirzla unlock --materiel
```

Un coffre lié à un autre poste (voir [`methods bind`](#methods-bind-et-methods-unbind)) ne
s'ouvre pas ici avec le mot de passe seul : la CLI renvoie vers `hirzla recovery unlock`.

### `lock`, `stop`, `status`

```text
hirzla lock
hirzla stop
hirzla status
```

| Commande | Effet |
| --- | --- |
| `lock` | Verrouille le coffre. Réponse : « Coffre verrouillé. » |
| `stop` | Verrouille le coffre et arrête le noyau. |
| `status` | Affiche le coffre visé (alias et chemin s'il est inscrit), la version du noyau, l'état, le verrouillage automatique, l'effacement du presse-papiers, et les protections de la mémoire (verrouillée, vidages interdits, traçage interdit). |

Ces trois commandes ne prennent aucune option et répondent sans erreur si le noyau est arrêté.

Sous Linux, `status` avertit si la mémoire du noyau n'a pas pu être verrouillée (limite
`LimitMEMLOCK` du système).

### `settings`

Affiche les réglages du coffre ; avec une option, les change puis les affiche.

```text
hirzla settings [--verrouillage S] [--presse-papiers S] [--veille oui|non] [--session oui|non]
```

| Option | Valeur | Défaut | Effet |
| --- | --- | --- | --- |
| `--verrouillage` | secondes, 30 à 86 400 | 300 | Délai du verrouillage automatique après inactivité. `0` rétablit le délai par défaut. |
| `--presse-papiers` | secondes, 5 à 600 | 30 | Délai avant l'effacement du presse-papiers. |
| `--veille` | `oui` ou `non` | `oui` | Verrouille à la mise en veille du système. |
| `--session` | `oui` ou `non` | `oui` | Verrouille au verrouillage de la session. |

`yes`, `no`, `1` et `0` sont aussi acceptés.

```sh
hirzla settings --verrouillage 600 --presse-papiers 15
```

## Mot de passe maître

### `passwd`

Change le mot de passe maître. Le mot de passe actuel est demandé, puis le nouveau deux fois
(12 caractères au moins quand il est saisi au terminal).

```text
hirzla passwd
```

Aucune option. Réponse : « Mot de passe maître changé. »

```sh
hirzla passwd
```

Voir aussi [Kit de recouvrement et mot de passe maître](../utiliser/recouvrement.md).

## Méthodes de déverrouillage

Depuis la version 1.1.0, un coffre peut s'ouvrir aussi avec Windows Hello, Touch ID ou une clé
de sécurité FIDO2 (qui doit gérer l'extension `hmac-secret`). Le mot de passe maître reste
toujours valable. Un coffre accepte 8 méthodes au plus. Voir
[Verrouiller et déverrouiller](../utiliser/deverrouillage.md).

### `methods`

Liste les méthodes du coffre, avec leur rang, et celles que l'on peut ajouter sur ce poste.

```text
hirzla methods
```

```sh
hirzla methods
```

### `methods add`

Ajoute une méthode matérielle. Le coffre doit être ouvert ; le mot de passe maître est
redemandé, puis le geste (et le code PIN d'une clé FIDO2 si elle en demande un).

```text
hirzla methods add hello|touchid|fido2 [--accepter-risque-classique]
```

| Option | Valeur | Défaut | Effet |
| --- | --- | --- | --- |
| `--accepter-risque-classique` | aucune | absente | Obligatoire pour `hello` et `touchid`. Sans elle, la CLI affiche l'avertissement et refuse. |

Windows Hello et Touch ID reposent sur une cryptographie classique : quelqu'un qui aurait lu la
clé publique de la méthode dans votre session et disposerait plus tard d'un ordinateur
quantique pourrait retrouver le secret de cette méthode et ouvrir une copie du coffre prise ce
jour-là sans le mot de passe maître. Les clés FIDO2 n'ont pas ce risque.

Réponse : « X ajouté au rang N. Le mot de passe maître reste valable. »

```sh
hirzla methods add fido2
```

La CLI n'ajoute pas de méthode TPM : elle n'est pas livrée.

### `methods remove`

Retire une méthode matérielle. Seule la dernière méthode ajoutée peut être retirée.

```text
hirzla methods remove RANG
```

```sh
hirzla methods remove 2
```

### `methods bind` et `methods unbind`

Depuis 2.1.0. Lie le coffre à ce poste : le mot de passe maître seul ne l'ouvre plus sur un
autre appareil. Sur ce poste, rien ne change à l'ouverture. Sur un ordinateur, seul le Mac
(Secure Enclave) le permet. Ces commandes n'existent qu'en ligne de commande.

```text
hirzla methods bind [--sans-kit]
hirzla methods unbind
```

| Option | Valeur | Défaut | Effet |
| --- | --- | --- | --- |
| `--sans-kit` | aucune | absente | Accepte de lier un coffre qui n'a pas de kit de recouvrement. Sans kit, le coffre est perdu avec le poste (Mac effacé, carte mère changée). |

Le mot de passe maître est demandé dans les deux cas. `unbind` rend au mot de passe maître le
pouvoir d'ouvrir le coffre sur tout poste.

```sh
hirzla recovery create 2 3 /Volumes/USB
hirzla methods bind
```

## Kit de recouvrement

Un kit découpe la possibilité d'ouvrir le coffre en N parts, dont T suffisent (partage de
secret à seuil). Il sert si vous oubliez le mot de passe maître ou perdez le poste d'un coffre
lié. Voir [Kit de recouvrement et mot de passe maître](../utiliser/recouvrement.md).

```text
hirzla recovery status
hirzla recovery create T N DOSSIER
hirzla recovery unlock PART…
hirzla recovery remove
```

| Commande | Effet |
| --- | --- |
| `recovery status` | « Kit id : T parts sur N rouvrent le coffre. », ou l'absence de kit. |
| `recovery create T N DOSSIER` | Crée un kit de N parts (16 au plus) dont T suffisent (2 au moins). Écrit les fichiers `hirzla-part-<kit>-<i>.hirzla-part` dans DOSSIER, lisibles par vous seul, sans jamais écraser un fichier. Un ancien kit cesse de fonctionner. |
| `recovery unlock PART…` | Ouvre le coffre avec T parts, puis demande deux fois un nouveau mot de passe maître (12 caractères au moins au terminal). Démarre le noyau si besoin. |
| `recovery remove` | Retire le kit : ses parts n'ouvrent plus le coffre. |

```sh
hirzla recovery create 2 3 ./kit
hirzla recovery unlock /media/cle1/hirzla-part-1a2b-1.hirzla-part /media/cle2/hirzla-part-1a2b-2.hirzla-part
```

Remettez chaque part à une personne ou un lieu différent, jamais toutes au même endroit.

## Plusieurs coffres

Depuis la version 2.1.0, un poste peut porter jusqu'à 16 coffres. Chacun a son propre noyau,
son mot de passe maître et ses méthodes, et se déverrouille seul. Les commandes `coffres`
ignorent `--coffre` et n'ouvrent aucun coffre (sauf `coffres supprimer`). Voir
[Plusieurs coffres](../utiliser/plusieurs-coffres.md).

L'alias d'un coffre (1 à 64 octets) est lisible sans déverrouiller le coffre : n'y mettez rien
de confidentiel.

### `coffres`

Liste les coffres inscrits et leur état. Interroge chaque noyau en marche, n'en démarre aucun.

```text
hirzla coffres
```

Chaque ligne donne `*` pour le coffre par défaut, l'alias, l'identifiant, l'état (ouvert,
verrouillé, noyau arrêté, fichier absent, autre coffre à l'écoute, noyau injoignable), le mode
(Self ou Serveur avec son adresse) et le chemin du fichier.

```sh
hirzla coffres
```

### `coffres ajouter`

Inscrit un coffre existant sous un alias.

```text
hirzla coffres ajouter ALIAS FICHIER [--defaut]
```

| Option | Valeur | Défaut | Effet |
| --- | --- | --- | --- |
| `--defaut` | aucune | absente | En fait le coffre par défaut. |

```sh
hirzla coffres ajouter perso ~/coffres/perso.hirzla --defaut
```

### `coffres creer`

Crée un coffre de plus et l'inscrit. Le nouveau mot de passe maître est demandé deux fois. Le
coffre reste verrouillé : ouvrez-le avec `hirzla --coffre ALIAS unlock`.

```text
hirzla coffres creer ALIAS [FICHIER] [--defaut] [--kdf-memory KIO --kdf-passes N [--kdf-lanes P]]
```

| Option | Valeur | Défaut | Effet |
| --- | --- | --- | --- |
| `FICHIER` | chemin | à côté du coffre par défaut | Emplacement du nouveau coffre. |
| `--defaut` | aucune | absente | En fait le coffre par défaut. |
| `--kdf-memory`, `--kdf-passes`, `--kdf-lanes` | voir [`init`](#init) | calibré par le noyau | Coût d'Argon2id. |

```sh
hirzla coffres creer travail
hirzla --coffre travail unlock
```

### `coffres rejoindre`

Crée un coffre et le rattache au serveur `hirzlad` d'un lien d'invitation, avec un nouveau
compte. Si le rattachement échoue, le coffre est gardé et inscrit.

```text
hirzla coffres rejoindre ALIAS LIEN [FICHIER] [--defaut]
```

| Option | Valeur | Défaut | Effet |
| --- | --- | --- | --- |
| `LIEN` | texte `hirzla-invitation:…` ou `@FICHIER` | aucun | Lien remis par l'administrateur du serveur. |
| `FICHIER` | chemin | à côté du coffre par défaut | Emplacement du nouveau coffre. |
| `--defaut` | aucune | absente | En fait le coffre par défaut. |

```sh
hirzla coffres rejoindre equipe @invitation.txt
```

Voir [Rejoindre un serveur](../equipe/index.md).

### `coffres enroler`

Ajoute cet appareil à **votre compte existant** sur le serveur du lien. Exige un terminal.

```text
hirzla coffres enroler ALIAS LIEN [FICHIER] [--defaut]
```

Options : comme `coffres rejoindre`.

Déroulé :

1. La CLI affiche un code de contrôle.
2. Depuis un appareil déjà inscrit, certifiez cet appareil avec
   `hirzla appareil ajouter CODE` (voir [Serveur et appareils](serveur.md#appareil-ajouter)).
   La CLI attend 10 minutes au plus.
3. Comparez l'empreinte affichée, tapez `oui`, puis choisissez deux fois le mot de passe maître
   de ce coffre.

```sh
hirzla coffres enroler portable "hirzla-invitation:…"
```

### `coffres renommer`, `coffres defaut`, `coffres retirer`

```text
hirzla coffres renommer ALIAS NOUVEL_ALIAS
hirzla coffres defaut ALIAS
hirzla coffres retirer ALIAS
```

| Commande | Effet |
| --- | --- |
| `coffres renommer` | Change l'alias d'un coffre inscrit. |
| `coffres defaut` | Choisit le coffre des commandes lancées sans `--coffre`. |
| `coffres retirer` | Arrête le noyau du coffre et le retire de la liste. Le fichier n'est pas effacé ; son chemin est rappelé. |

```sh
hirzla coffres defaut travail
```

## Supprimer un coffre

### `coffres supprimer`

Depuis 2.2.0. Efface le coffre de cet appareil : son fichier, son annexe du mode Serveur et
les clés de ses méthodes matérielles. Exige un terminal (entrée et sortie d'erreur).

```text
hirzla coffres supprimer ALIAS
```

Aucune option. Déroulé :

1. La CLI affiche un avertissement et impose d'attendre 5 secondes.
2. Retapez l'alias du coffre.
3. Le coffre est verrouillé, puis le mot de passe maître est demandé.

Réponse : « Coffre « ALIAS » supprimé de cet appareil. »

```sh
hirzla coffres supprimer ancien
```

!!! warning "Limite"
    La suppression ne garantit pas l'effacement physique des données (disques SSD, systèmes de
    fichiers journalisés, sauvegardes). En mode Serveur, l'appareil reste inscrit au serveur :
    révoquez-le depuis un autre appareil (`hirzla appareil revoquer`). Voir
    [Supprimer un coffre](../utiliser/supprimer-un-coffre.md).
