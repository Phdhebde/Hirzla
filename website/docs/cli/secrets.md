---
title: Secrets, TOTP et générateur en ligne de commande
description: "Gérer les mots de passe du coffre avec hirzla : lire, créer, générer, codes TOTP, connexions SSH et RDP, dossiers, import KeePass et export chiffré de casier."
---

# Secrets, TOTP, connexions, générateur, dossiers et import

Cette page décrit les commandes `hirzla` qui lisent et écrivent les secrets du coffre :
mots de passe, codes TOTP, connexions SSH et RDP, clés SSH, générateur, dossiers, import
KeePass et export chiffré d'un casier. Le coffre doit être ouvert (`hirzla unlock`), sauf pour
`gen` qui démarre le noyau seul. Pour le presse-papiers et l'usage en script, voir
[Prise en main](index.md).

## Désigner un secret

| Forme | Sens |
| --- | --- |
| `NOM` | Titre exact du secret, sans tenir compte de la casse, parmi les secrets actifs (hors corbeille). Si plusieurs secrets portent ce titre, la CLI les liste sur la sortie d'erreur et demande de préciser avec `--id`. |
| `--id ID` | Début de l'identifiant affiché par `ls` (4 chiffres hexadécimaux au moins). Corbeille comprise. |

Champs (`--champ`) : `titre`, `identifiant`, `mot-de-passe`, `notes` (aussi `title`,
`username`, `password`, `note`).

`CASIER` (option `--casier`) : nom d'un casier (`Personnel` pour votre casier personnel) ou
début de son identifiant, 4 chiffres hexadécimaux au moins.

## Lire et écrire des secrets

### `ls`

Liste les secrets, sans leur valeur.

```text
hirzla ls [RECHERCHE] [--corbeille] [--casier CASIER]
```

| Option | Valeur | Défaut | Effet |
| --- | --- | --- | --- |
| `RECHERCHE` | texte | aucune | Ne garde que les secrets qui correspondent. |
| `--corbeille` | aucune | absente | Inclut les secrets de la corbeille. |
| `--casier` | casier | tous | Ne liste que ce casier (nom ou début de l'identifiant). Depuis 2.6.0. |

Chaque ligne donne l'identifiant (8 chiffres hexadécimaux), le type, le titre et l'identifiant
de connexion. Si la recherche a trouvé un autre identifiant du secret, c'est lui qui est affiché
(depuis 2.6.0).

```sh
hirzla ls messagerie
```

### `get`

Délivre une valeur : sur la sortie standard si elle n'est pas un terminal, sinon dans le
presse-papiers, effacé après le délai réglé.

```text
hirzla get NOM | --id ID [--champ CHAMP] [--stdout]
```

| Option | Valeur | Défaut | Effet |
| --- | --- | --- | --- |
| `--champ` | champ | `mot-de-passe` (`notes` pour une note) | Champ à délivrer. |
| `--id` | identifiant | aucun | Désigne le secret par son identifiant au lieu du titre. |
| `--stdout` | aucune | absente | Écrit la valeur sur la sortie standard même dans un terminal. |

```sh
hirzla get Messagerie --champ identifiant
```

Champs : `titre`, `identifiant`, `mot-de-passe`, `notes`, et `identifiants` pour tous les
identifiants du compte, un par ligne, le principal en premier (depuis 2.6.0). `applications` donne
les applications Android liées au secret, une par ligne : nom de paquet, puis empreinte SHA-256 du
certificat.

### `set`

Crée le secret NOM, ou modifie le secret actif de même titre. La valeur est demandée deux fois
au terminal, ou lue sur la première ligne de l'entrée standard.

```text
hirzla set NOM [--identifiant U] [--url URL]… [--tag T]… [--note] [--generer [LONGUEUR]]
               [--casier CASIER] [--retirer-url URL]… [--retirer-tag T]…
               [--autre-identifiant U]… [--retirer-identifiant U]…
               [--retirer-application PAQUET]…
```

| Option | Valeur | Défaut | Effet |
| --- | --- | --- | --- |
| `--identifiant` | texte | aucun | Identifiant de connexion. |
| `--url` | adresse, répétable | aucune | Ajoute une adresse. |
| `--tag` | texte, répétable | aucune | Ajoute une étiquette. |
| `--note` | aucune | absente | Crée une note sécurisée. Hors terminal, toute l'entrée standard est lue (1 Mio au plus). |
| `--generer` | longueur facultative | 24 | Génère la valeur au lieu de la demander, avec toutes les familles de caractères. N'utilise pas les modes ni les profils de `gen`. |
| `--casier` | casier | casier personnel | Casier où créer le secret. Limite aussi à ce casier la recherche d'un secret existant. |
| `--retirer-url` | adresse, répétable | aucune | Secret existant : retire une adresse. Depuis 1.2.0. |
| `--retirer-tag` | texte, répétable | aucune | Secret existant : retire une étiquette. Depuis 1.2.0. |
| `--autre-identifiant` | texte, répétable | aucun | Secret existant : ajoute un identifiant du même compte (mail, téléphone…), 8 au plus. Depuis 2.6.0. |
| `--retirer-identifiant` | texte, répétable | aucun | Secret existant : retire un de ces identifiants. Depuis 2.6.0. |
| `--retirer-application` | nom de paquet, répétable | aucun | Secret existant : retire une application Android liée. Hirzla y redemandera une confirmation avant de remplir. |

Sur un secret existant, si vous ne donnez que des adresses, des étiquettes ou d'autres identifiants (sans
`--identifiant` ni `--generer`), la valeur n'est pas redemandée.

Réponse : « Secret créé. », « Secret modifié. » ou « Rien à modifier. »

```sh
hirzla set Messagerie --identifiant moi@exemple.fr --url https://mail.exemple.fr --generer 32
```

Pour une valeur tirée avec un mode ou un profil, passez par `gen` :

```sh
hirzla gen --mode phrase 7 | hirzla set "Wi-Fi bureau"
```

### `rm`

Met un secret à la corbeille, ou le supprime définitivement.

```text
hirzla rm NOM | --id ID [--purger]
```

| Option | Valeur | Défaut | Effet |
| --- | --- | --- | --- |
| `--purger` | aucune | absente | Suppression définitive, sans passage par la corbeille. |
| `--id` | identifiant | aucun | Désigne le secret par son identifiant. |

```sh
hirzla rm "Ancien compte"
```

### `restore`

Sort un secret de la corbeille, ou rétablit une version antérieure (qui devient une nouvelle
version).

```text
hirzla restore NOM | --id ID [--version N]
```

| Option | Valeur | Défaut | Effet |
| --- | --- | --- | --- |
| `--version` | numéro, à partir de 1 | aucune | Rétablit la version N affichée par `history`. |
| `--id` | identifiant | aucun | Désigne le secret par son identifiant (utile pour un secret de la corbeille). |

```sh
hirzla restore --id 3f9a
```

### `history`

Affiche les versions d'un secret, la plus récente en premier : numéro, date (UTC), titre, état
et champs modifiés. Avec `--version` et `--champ`, délivre un champ d'une version, comme `get`.

```text
hirzla history NOM | --id ID [--version N --champ CHAMP] [--stdout]
```

| Option | Valeur | Défaut | Effet |
| --- | --- | --- | --- |
| `--version` | numéro | aucune | Version à lire. Va avec `--champ`. |
| `--champ` | champ | aucun | Champ à délivrer. Va avec `--version`. |
| `--stdout` | aucune | absente | Écrit la valeur sur la sortie standard même dans un terminal. |

```sh
hirzla history Messagerie --version 2 --champ mot-de-passe --stdout
```

## Générateur

### `gen`

Génère un mot de passe et le délivre comme `get`. L'entropie est écrite sur la sortie d'erreur :
« Entropie : X bits (Y face à une recherche quantique). » `gen` démarre le noyau si besoin et
n'enregistre rien dans le coffre. Voir aussi [Générateur](../utiliser/generateur.md).

```text
hirzla gen [TAILLE] [--mode MODE] [options du mode] [--stdout]
hirzla gen --profil PROFIL [--stdout]
```

| Mode (`--mode`) | TAILLE (défaut ; bornes) | Options permises |
| --- | --- | --- |
| `caracteres` (défaut) | caractères (24 ; 8 à 256) | `--sans-minuscules`, `--sans-majuscules`, `--sans-chiffres`, `--sans-symboles`, `--min`, `--symboles`, `--exclure`, `--sans-ambigus`, `--memes-touches`, `--sans-repetition`, `--lettre-en-tete` |
| `phrase` | mots (6 ; 3 à 32) | `--separateur`, `--majuscule`, `--chiffres` |
| `prononcable` | syllabes (9 ; 4 à 128) | `--majuscule`, `--chiffres`, `--sans-ambigus` |
| `pin` | chiffres (6 ; 4 à 12) | `--sans-repetition`, `--sans-suite` |
| `modele` (implicite avec `--modele`) | sans TAILLE | `--modele`, `--symboles`, `--exclure`, `--sans-ambigus`, `--memes-touches`, `--sans-repetition` |

Une option qui ne s'applique pas au mode choisi est refusée.

| Option | Valeur | Défaut | Effet |
| --- | --- | --- | --- |
| `--sans-minuscules`, `--sans-majuscules`, `--sans-chiffres`, `--sans-symboles` | aucune | toutes les familles | Retire une famille de caractères. |
| `--min` | `MIN,MAJ,CHIFFRES,SYMBOLES` | 1 par famille choisie | Nombre minimal de chaque famille (9 au plus chacun). |
| `--symboles` | liste | `!#$%&()*+,-./:;<=>?@[]^_{\|}~` | Symboles permis. |
| `--exclure` | liste | aucun | Caractères à ne jamais tirer. |
| `--sans-ambigus` | aucune | absente | Écarte `0 O o 1 l I`. |
| `--memes-touches` | aucune | absente | Seulement les lettres tapées avec les mêmes touches en AZERTY et en QWERTY (chiffres et symboles écartés). |
| `--sans-repetition` | aucune | absente | Pas deux fois le même caractère de suite. |
| `--lettre-en-tete` | aucune | absente | Commence par une lettre. |
| `--sans-suite` | aucune | absente | Mode `pin` : pas trois chiffres qui se suivent en montant ou en descendant (`123`, `987`). |
| `--separateur` | un caractère ASCII, ni lettre ni chiffre | `-` | Mode `phrase` : séparateur des mots. |
| `--majuscule` | aucune | absente | Mode `phrase` : majuscule en tête de chaque mot. Mode `prononcable` : première lettre en majuscule. |
| `--chiffres` | 0 à 4 | 0 | Mode `phrase` : un nombre de N chiffres placé parmi les mots. Mode `prononcable` : un dernier bloc de N chiffres. |
| `--modele` | modèle | aucun | `a` minuscule, `A` majuscule, `9` chiffre, `#` symbole, `*` tout caractère ; `\x` pour un `x` littéral ; ponctuation et espace sont recopiés, toute autre lettre ou chiffre est refusé. 256 octets au plus. |
| `--profil` | profil | aucun | Réglages tout faits (voir ci-dessous). Exclut TAILLE, `--mode` et toute autre option sauf `--stdout`. |
| `--stdout` | aucune | absente | Écrit la valeur sur la sortie standard même dans un terminal. |

Profils, tous en mode caractères :

| Profil | Réglages | Entropie visée |
| --- | --- | --- |
| `defaut` | 24 caractères, 2 de chaque famille, symboles `!#$%&*+-=?@^_`, sans ambigus, sans répétition, lettre en tête | 128 bits |
| `longue-duree` | 40 caractères, 1 de chaque famille | 256 bits |
| `site-capricieux` | 16 caractères, 1 de chaque famille, symboles `-_!`, sans répétition, lettre en tête | 80 bits |
| `wifi` | 20 caractères, sans symboles, sans ambigus | 80 bits |
| `compte-de-service` | 32 caractères, 1 de chaque famille, symboles `-_.+=^~`, sans répétition | 128 bits |

```sh
hirzla gen --mode phrase 6 --separateur . --majuscule
hirzla gen --profil longue-duree --stdout
hirzla gen --modele 'Aaaa-9999-####'
```

Des réglages impossibles (hors bornes ou contradictoires) sont refusés : « réglages refusés :
hors bornes, contradictoires… ».

## Codes TOTP (double authentification)

### `totp`

Depuis 1.1.0. Délivre, ajoute, retire ou crée un code TOTP. Une seule action par commande.
Voir aussi [Codes TOTP](../utiliser/totp.md).

```text
hirzla totp NOM | --id ID [--suivant] [--stdout]
hirzla totp NOM | --id ID --definir
hirzla totp NOM | --id ID --retirer
hirzla totp NOM --creer [--identifiant U] [--casier CASIER] [--tag T]…
```

| Option | Valeur | Défaut | Effet |
| --- | --- | --- | --- |
| (aucune action) | | | Délivre le code actuel, comme `get`. La durée de validité restante s'affiche sur la sortie d'erreur. |
| `--suivant` | aucune | absente | Délivre le code de la période suivante. |
| `--stdout` | aucune | absente | Écrit le code sur la sortie standard même dans un terminal. |
| `--definir` | aucune | absente | Ajoute ou remplace le TOTP d'un mot de passe ou d'un code TOTP. L'URI `otpauth://` ou le secret base32 est demandé sans écho. |
| `--retirer` | aucune | absente | Retire le TOTP d'un secret. |
| `--creer` | aucune | absente | Crée un secret de type code TOTP nommé NOM (pas de `--id`). L'URI ou le secret est demandé sans écho. |
| `--identifiant`, `--casier`, `--tag` | voir `set` | | Avec `--creer` seulement. |

Sont refusés : les URI HOTP, les codes Steam, un secret trop court, et les codes hors de 6 à
8 chiffres ou d'une période hors de 15 à 300 secondes.

```sh
hirzla totp Messagerie --definir
hirzla totp Messagerie
```

## Connexions SSH et RDP

Une connexion range l'hôte, le port, l'identifiant, le mot de passe éventuel, la clé SSH, les
rebonds et l'empreinte attendue de l'hôte. La CLI ne lance pas la connexion : `connexion voir`
affiche la commande `ssh` à utiliser. Voir [SSH et RDP](../utiliser/connexions.md).

### `connexion ssh` et `connexion rdp`

```text
hirzla connexion ssh NOM --hote H [--port P] [--identifiant U] [--cle CLÉ] [--rebond REBOND]
                     [--empreinte E] [--mot-de-passe] [--casier CASIER] [--tag T]…
hirzla connexion rdp NOM --hote H [--port P] [--identifiant U] [--domaine D] [--rebond REBOND]
                     [--empreinte E] [--mot-de-passe] [--casier CASIER] [--tag T]…
```

| Option | Valeur | Défaut | Effet |
| --- | --- | --- | --- |
| `--hote` | nom ou adresse | obligatoire | Hôte de destination. |
| `--port` | 1 à 65535 | 22 (SSH), 3389 (RDP) | Port. |
| `--identifiant` | texte | aucun | Compte sur l'hôte. |
| `--cle` | titre | aucune | SSH seulement : titre d'une clé SSH du coffre (voir `cle-ssh ajouter`). |
| `--domaine` | texte | aucun | RDP seulement : domaine Windows. |
| `--rebond` | titre | aucun | Titre d'une connexion SSH du coffre servant de rebond. |
| `--empreinte` | texte | aucune | Empreinte attendue de la clé de l'hôte. |
| `--mot-de-passe` | aucune | absente | Demande le mot de passe deux fois et le range. |
| `--casier` | casier | casier personnel | Casier de la connexion. |
| `--tag` | texte, répétable | aucune | Étiquette. |

Réponse : « Connexion créée (id). »

```sh
hirzla connexion ssh "Bastion" --hote bastion.exemple.fr --identifiant admin --cle "Clé admin"
hirzla connexion ssh "Base interne" --hote 10.0.4.12 --rebond "Bastion" --identifiant postgres
```

### `connexion voir`

Affiche la fiche d'une connexion, sans mot de passe ni notes : type, titre, hôte et port,
domaine, identifiant, présence d'un mot de passe, clé SSH et sa clé publique, chaîne de rebonds
(8 au plus), empreinte, étiquettes, et pour SSH la ligne
`Commande : ssh [-p P] [-J …] identifiant@hôte`.

```text
hirzla connexion voir NOM | --id ID
```

```sh
hirzla connexion voir "Base interne"
```

### `connexion modifier`

```text
hirzla connexion modifier NOM | --id ID [options de création] [--titre T] [--effacer CHAMP]…
```

| Option | Valeur | Défaut | Effet |
| --- | --- | --- | --- |
| options de création | voir ci-dessus | | Toutes sauf `--casier` et `--tag`. |
| `--titre` | texte | aucun | Nouveau titre. |
| `--effacer` | champ, répétable | aucun | Vide un champ : `port`, `identifiant`, `domaine`, `mot-de-passe`, `cle`, `rebond`, `empreinte`, `notes`. |

Réponse : « Connexion modifiée. »

```sh
hirzla connexion modifier "Bastion" --port 2222 --effacer empreinte
```

### `cle-ssh ajouter`

Range une clé SSH privée existante, au format OpenSSH. Le fichier d'origine n'est pas modifié.

```text
hirzla cle-ssh ajouter NOM FICHIER [--publique FICHIER] [--identifiant U] [--phrase]
                       [--casier CASIER] [--tag T]…
```

| Option | Valeur | Défaut | Effet |
| --- | --- | --- | --- |
| `--publique` | fichier | `FICHIER.pub` s'il existe | Clé publique associée. |
| `--identifiant` | texte | aucun | Identifiant associé. |
| `--phrase` | aucune | absente | Demande la phrase de passe de la clé et la range. |
| `--casier` | casier | casier personnel | Casier de la clé. |
| `--tag` | texte, répétable | aucune | Étiquette. |

```sh
hirzla cle-ssh ajouter "Clé admin" ~/.ssh/id_ed25519 --phrase
```

## Profils { #profils }

Un profil garde les coordonnées d'une personne. Voir [Profils](../utiliser/secrets.md#profils).

```text
hirzla profil ajouter NOM [--civilite T] [--prenom T] [--autres-prenoms T] [--nom T]
                      [--naissance AAAA-MM-JJ] [--societe T] [--mail M] [--telephone N]
                      [--adresse LIGNE]… [--code-postal C] [--ville V] [--region R] [--pays CODE]
                      [--casier CASIER] [--tag T]…
hirzla profil voir NOM | --id ID
hirzla profil modifier NOM | --id ID [options d'ajout] [--titre T] [--effacer CHAMP]…
```

Une adresse sur plusieurs lignes répète `--adresse`. `--pays` attend un code de deux lettres. `modifier`
accepte les options d'ajout sauf `--casier` et `--tag` ; `--effacer` prend le nom d'une option sans ses
tirets, ou `notes`. `profil voir` n'affiche pas les notes. `get --champ` délivre une coordonnée sous ce
même nom.

```sh
hirzla profil ajouter "Personnel" --prenom Marie --nom Durand --mail marie@exemple.fr \
  --adresse "12 rue des Lilas" --adresse "Bâtiment B" --code-postal 01000 --ville Bourg-en-Bresse --pays FR
hirzla get "Personnel" --champ mail
hirzla profil modifier "Personnel" --ville Lyon --effacer telephone
```

## Casiers et dossiers

Un secret appartient à un casier (votre casier personnel `Personnel`, ou un casier partagé en
mode Serveur), et peut être rangé dans un dossier de ce casier. Pour créer un casier partagé et
y ajouter des membres, voir [Serveur, appareils, accords](serveur.md#casiers-partages). Voir
aussi [Casiers et dossiers](../utiliser/casiers-et-dossiers.md).

### `dossier`

Depuis 1.1.0. `CHEMIN` : noms séparés par `/` (`Banque/Comptes`), ou `#` suivi du début de
l'identifiant du dossier (4 chiffres hexadécimaux au moins).

```text
hirzla dossier liste [--casier CASIER]
hirzla dossier creer CHEMIN [--casier CASIER]
hirzla dossier renommer CHEMIN NOM [--casier CASIER]
hirzla dossier deplacer CHEMIN DESTINATION [--casier CASIER]
hirzla dossier supprimer CHEMIN [--oui] [--casier CASIER]
```

| Sous-commande | Effet |
| --- | --- |
| `liste` | Arbre des dossiers, avec le nombre de secrets et l'identifiant (`#…`) de chacun. |
| `creer` | Crée le dossier et ses parents manquants. Réponse : « Dossier créé (#id). » |
| `renommer` | Renomme le dossier. |
| `deplacer` | Déplace le dossier sous DESTINATION (`/` : la racine du casier). |
| `supprimer` | Supprime le dossier et ses sous-dossiers ; leurs secrets vont à la corbeille. Sans `--oui`, affiche un résumé et demande de taper `oui` (terminal requis). |

| Option | Valeur | Défaut | Effet |
| --- | --- | --- | --- |
| `--casier` | casier | casier personnel | Casier dont on gère les dossiers. |
| `--oui` | aucune | absente | `supprimer` seulement : sans question. Obligatoire hors terminal. |

```sh
hirzla dossier creer Banque/Comptes
hirzla dossier liste
```

### `mv`

Depuis 1.1.0. Range un secret dans un dossier de son casier.

```text
hirzla mv NOM DESTINATION
hirzla mv --id ID DESTINATION
```

DESTINATION : chemin de dossier, ou `/` pour la racine du casier. Réponse : « Secret rangé
dans « … ». »

```sh
hirzla mv Messagerie Perso/Courriel
```

Avec `--casier` (depuis 2.6.0), le secret passe dans un **autre casier** du même coffre :

```text
hirzla mv NOM [DOSSIER] --casier CASIER [--oui]
hirzla mv --id ID [DOSSIER] --casier CASIER [--oui]
```

| Option | Valeur | Défaut | Effet |
| --- | --- | --- | --- |
| `DOSSIER` | chemin | racine | Dossier du casier d'arrivée. |
| `--casier` | casier | aucun | Casier d'arrivée (nom ou début de l'identifiant). |
| `--oui` | aucune | absente | Confirme d'avance le partage ; nécessaire hors terminal. |

Vers un casier partagé, la commande nomme les membres qui pourront lire le secret et demande une
confirmation. L'original va à la corbeille de son casier, avec ses anciennes versions. Voir
[Déplacer un secret vers un autre casier](../utiliser/casiers-et-dossiers.md#deplacer-vers-un-autre-casier).

```sh
hirzla mv Messagerie Outils --casier "Équipe"
```

## Importer et exporter

### `import-kdbx`

Importe une base KeePass ou KeePassXC au format KDBX 3.1 ou 4 (AES-KDF, Argon2d ou Argon2id ;
AES-256 ou ChaCha20). Le mot de passe de la base est demandé. Voir
[Passer de KeePass à Hirzla](../guides/quitter-keepass.md).

```text
hirzla import-kdbx FICHIER [--fichier-cle FICHIER]
```

| Option | Valeur | Défaut | Effet |
| --- | --- | --- | --- |
| `--fichier-cle` | fichier | aucun | Fichier clé de la base. Un mot de passe vide est alors permis. Depuis 1.1.0. |

Le compte rendu donne le nombre de secrets importés et, s'il y en a, les entrées ignorées : vides
(titre seul), de la corbeille KeePass, refusées par le coffre, pièces jointes trop grandes,
versions antérieures (l'historique KeePass n'est pas importé), TOTP non convertibles (gardés en
champ masqué), champs personnalisés au-delà des limites.

```sh
hirzla import-kdbx ~/Documents/perso.kdbx --fichier-cle ~/Documents/perso.keyx
```

### `casier exporter`

Depuis 1.1.0. Écrit une copie chiffrée d'un casier du coffre, sans serveur, pour la transmettre
ou la garder. Il n'existe pas d'export en clair. Voir
[Exporter un casier](../utiliser/exporter-un-casier.md).

```text
hirzla casier exporter CASIER FICHIER [--mot-de-passe]
```

| Option | Valeur | Défaut | Effet |
| --- | --- | --- | --- |
| `CASIER` | casier | aucun | Casier à exporter, par exemple `Personnel`. |
| `--mot-de-passe` | aucune | phrase de passe tirée | Choisir le mot de passe de l'export (16 caractères au moins, demandé deux fois). Sans cette option, une phrase de passe est tirée et affichée **une seule fois**, sur la sortie d'erreur. |

Réponse : « Export écrit : chemin (N secret(s), M pièce(s) jointe(s)). » Les secrets de la
corbeille ne sont pas exportés ; les liens vers un autre casier sont retirés.

```sh
hirzla casier exporter Personnel ~/sauvegarde/personnel.hirzla-export
```

!!! warning "Limite"
    Transmettez le mot de passe par un autre canal que le fichier. Quiconque possède les deux
    lit tout le casier, et un export ne se révoque pas.

### `casier importer`

Depuis 1.1.0. Importe un export dans un **nouveau** casier du coffre. Le mot de passe de
l'export est demandé.

```text
hirzla casier importer FICHIER [--nom NOM]
```

| Option | Valeur | Défaut | Effet |
| --- | --- | --- | --- |
| `--nom` | texte | nom d'origine | Nom du nouveau casier. |

Réponse : « Casier importé (id) : N secret(s), M pièce(s) jointe(s). », puis le nombre de
dossiers recréés et d'éléments non repris.

```sh
hirzla casier importer personnel.hirzla-export --nom "Archive 2025"
```

## Ce que la CLI ne fait pas

| Fonction | Où la trouver |
| --- | --- |
| Import CSV (Bitwarden, navigateurs, 1Password, tableurs) | Dans l'application seulement : [Importer](../utiliser/importer.md), [Importer par CSV](../guides/migrer-csv.md). |
| Fichiers joints | Ni la CLI ni l'application ne les affichent. Ils ne sont créés que par l'import KeePass et l'import d'un export de casier. |
| Clés d'accès (passkeys) | Application et extension : [Clés d'accès](../utiliser/cles-d-acces.md). |
| Lancer une connexion SSH ou RDP | `connexion voir` affiche la commande `ssh` ; lancez-la vous-même. |
| Méthode TPM | Pas encore livrée. |
