# ADR 0107 — Plusieurs identifiants pour un même secret

- Statut : accepté (2026-12-26, par le mainteneur)
- Date : 2026-12-26
- Ticket : HIR-103
- Amende à l'acceptation : `format.md` § 5.3, § 8.3, § 10 et § 16.3 (format v7) ; `sync-protocol.md`
  § 8 ; `api-locale.md` (nouvelle version) ; ADR 0026 § 7 (doublon à l'enregistrement)
- Ne change pas : la comparaison exacte des hôtes (ADR 0026 § 4), la suite cryptographique, les rôles

## Contexte

Beaucoup de services ouvrent le même compte avec une adresse mail, un numéro de téléphone ou un
pseudo. Un secret Hirzla n'a qu'un champ `username`. L'utilisateur crée donc deux secrets pour un
seul compte. Leur mot de passe, leur code TOTP et leurs notes divergent au premier changement : le
secret oublié garde un mot de passe périmé.

Deux comptes **différents** qui ont le même mot de passe ne sont pas concernés. Ils restent deux
secrets, et la réutilisation du mot de passe est un problème à corriger, pas à ranger.

Contrainte : le format refuse toute clé inconnue. Un ajout est donc un objet d'une version plus
récente, comme les dossiers (v3), les liaisons d'application (v5) et les empreintes (v6).

## Décision

**Un secret de type mot de passe garde un identifiant principal et peut porter d'autres
identifiants, tous pour le même compte et le même mot de passe.**

### 1. Format (v7)

Le champ `username` (10) ne change pas : c'est l'identifiant principal. Un nouvel ensemble porte les
autres.

| Type | Clé | Où | Nom | Valeur | Fusion | Sensible | Limite |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 1 | 6 | `sets` | `logins` | `Login` | S | Non | 8 éléments visibles, v7 |

`Login` = `{1: value tstr, 2?: label tstr}` :

- `value` : 1 à 1 024 octets, la limite de `username` ;
- `label` : 1 à 128 octets, choisi par l'utilisateur (« téléphone », « numéro client »). Absent
  s'il n'y en a pas.

Deux éléments sont égaux si leurs deux valeurs le sont, octet pour octet. Le noyau refuse
d'**écrire** deux fois la même `value`, ou celle du principal. Une fusion peut en produire une : le
lecteur l'accepte et ne la montre qu'une fois.

*Précision (2026-12-26, à la mise en œuvre)* : la limite de 8 est celle de l'**écriture**. Deux
postes qui ajoutent chacun des identifiants peuvent la dépasser à la fusion. Un lecteur accepte donc
jusqu'à 64 éléments visibles : sans cela, le secret deviendrait illisible ou bloqué, mot de passe
compris. Au-delà de 8, on peut tout modifier ou retirer, mais plus rien ajouter.

La fusion de plusieurs versions lisibles peut aussi dépasser 64. On montre alors les 64 premiers dans
l'ordre canonique, dans l'index comme dans les réponses du noyau, et l'écriture suivante retire les
autres (`format.md` § 8.3). Sinon, un membre d'un casier partagé pourrait rendre la liste illisible
chez tous les autres.

**Changer de principal** échange les deux valeurs dans une seule version du secret. Deux changements
concurrents peuvent laisser une valeur en double ou en écarter une de l'état courant. Elle reste dans
l'historique.

**Index.** `IndexEntry` gagne la clé 13 `logins`, optionnelle : les éléments visibles, triés. La
recherche porte sur `value`, pas sur `label`. Comme `username`, ces valeurs ne sont pas sensibles au
sens du § 8.1 : l'index les contient, scellées avec lui.

**Version.** Une version de secret dont `sets` porte la clé 6, même vidée de ses éléments, est un
objet v7. Le rédacteur monte le fichier dans la transaction qui l'écrit. Un secret à un seul
identifiant n'écrit jamais cette clé.

### 2. Appareils qui ne sont pas à jour

Un noyau qui ne lit pas la v7 rejette (`TypeRule`) la version qui porte `logins` et garde la dernière
version lisible du secret (`sync-protocol.md` § 8.6). **Il ne voit donc plus les changements de mot
de passe de ce secret** tant qu'il n'est pas mis à jour. Les opérations restent stockées et sont
réexaminées après la mise à jour.

L'interface le dit au premier ajout d'un identifiant dans un casier synchronisé : « Les appareils qui
n'ont pas la version X de Hirzla ne recevront plus les changements de ce secret. » La note de version
le répète.

### 3. Fiche et formulaire

- La fiche montre le principal comme aujourd'hui, puis les autres, chacun avec son étiquette et son
  bouton « Copier ».
- Le formulaire ne montre qu'un champ. « Ajouter un identifiant » en ouvre un second. « Utiliser
  comme principal » et « Retirer » sont sur la ligne de chaque identifiant.
- La ligne de liste montre le principal. Si la recherche a trouvé un autre identifiant, elle montre
  celui-là.
- « Copier l'identifiant » copie le principal. La CLI rend le principal par défaut et les autres sur
  demande.

### 4. Remplissage

`Match` rend aussi les autres identifiants des secrets qu'il propose. `Fill` reçoit en option
l'identifiant voulu. Il le compare à ceux du secret et répond `NotFound` s'il n'y est pas. Sans cette
option, il rend le principal. La règle de l'origine exacte ne change pas : le navigateur n'apprend ces
identifiants que pour l'hôte enregistré dans le secret.

L'extension propose, sans jamais décider seule :

1. le champ demande un mail (`type="email"`, `autocomplete="email"`) : le premier identifiant qui
   contient `@` ;
2. le champ demande un téléphone (`type="tel"`, `autocomplete="tel"`) : le premier fait seulement de
   chiffres, d'espaces, de `+`, `.`, `-` et de parenthèses, avec au moins 6 chiffres ;
3. sinon : le principal.

La page n'est pas de confiance : elle peut seulement influer sur l'identifiant **proposé**, parmi ceux
du même compte. L'extension affiche celui qui sera rempli avant le clic, et l'utilisateur peut en
prendre un autre.

*Précision (2026-12-26, à la mise en œuvre)* : pour montrer cet identifiant avant le clic,
l'extension lit le type du champ dès l'ouverture de sa fenêtre, si un secret du site a plusieurs
identifiants. Elle n'y lit aucune valeur, n'écrit rien et ne fait pas défiler la page. Hors des
modes facultatifs, c'est la seule injection sans clic dans la fenêtre (ADR 0026 § 1) ; l'ouverture de la fenêtre reste un geste de
l'utilisateur. L'identifiant rempli est celui affiché, même si la page change son champ entre-temps.

Le type (mail, téléphone) est déduit de la valeur et **n'est pas stocké** : rien à tenir à jour, rien
de faux à corriger dans le coffre.

L'enregistrement depuis l'extension compare l'identifiant saisi à **tous** ceux du secret : se
connecter avec son téléphone ne propose plus de créer un doublon.

Android et iOS suivent les mêmes règles avec les indications de leur système. iOS enregistre une
entrée par identifiant dans ses suggestions.

### 5. Fusionner les doublons existants (seconde étape, ticket à part)

Une action « Fusionner ces secrets » réunit deux secrets de type mot de passe :

- du **même casier**, avec au moins un hôte commun et le même mot de passe. Le noyau compare les mots
  de passe à temps constant et ne rend que le résultat, au profil complet seulement ;
- l'utilisateur choisit le secret gardé et voit le résultat avant d'accepter ;
- les identifiants, adresses, étiquettes et liaisons d'application sont réunis ;
- si les deux ont un code TOTP, des notes ou un champ personnalisé différents, l'utilisateur choisit.
  Rien n'est écarté en silence ;
- l'autre secret va à la corbeille avec son historique, et l'action s'annule.

Hirzla peut **signaler** des doublons probables. Il ne fusionne jamais de lui-même.

### 6. Transfert, export, import

- Le déplacement entre casiers (ADR 0103) reprend `logins` comme les autres ensembles.
- L'export chiffré (ADR 0077) gagne la clé 6 dans `sets`. Il passe en version 2 seulement si un secret
  du casier en porte une. Une version antérieure de Hirzla refuse ce fichier.
- L'import CSV et KeePass ne devine rien : une colonne, un identifiant.

### 7. Tests

Aller-retour et vecteurs v7 ; fusion par propriétés ; refus attendus : neuf éléments écrits, valeur
vide ou trop longue, valeur en double à l'écriture, clé inconnue dans `Login`, `logins` sur un autre
type, `Fill` avec un identifiant étranger au secret ou hors origine, export v2 lu comme une v1.

## Conséquences

- Un seul mot de passe et un seul code TOTP par compte : le changer une fois suffit.
- Le navigateur reçoit jusqu'à huit identifiants de plus pour un site, dont parfois un mail et un
  téléphone. Une extension compromise les obtiendrait en nommant l'origine, comme le mot de passe
  aujourd'hui (limite connue de l'ADR 0026).
- Il faut mettre à jour tous les appareils avant de se servir de la fonction.
- Le type de secret de l'ADR 0108 (profils) entre dans la **même** version 7 : une
  seule montée de format et une seule mise à jour des appareils.

## Alternatives écartées

- **Champs personnalisés avec une étiquette convenue** : aucun changement de format, mais un sens
  caché dans un texte libre que l'utilisateur peut modifier, et des valeurs absentes de l'index.
- **Plusieurs valeurs dans `username`**, séparées par une virgule : casse le remplissage et la copie
  sur les appareils anciens, et un identifiant peut contenir le séparateur.
- **Remplacer `username` par l'ensemble** : tout secret deviendrait illisible pour un appareil
  ancien, même sans second identifiant.
- **Lier deux secrets qui partagent un mot de passe** : deux fiches à tenir et un lien qui peut se
  rompre, pour un seul compte.
- **Stocker le type de chaque identifiant** : une donnée de plus à maintenir, que la valeur donne
  déjà dans les cas utiles.
- **Plusieurs mots de passe par secret** : ce sont plusieurs comptes.

## Tranché par le mainteneur (2026-12-26)

1. Même version de format (v7) que l'ADR 0108 : une seule mise à jour des appareils.
2. Limite de 8 identifiants en plus du principal, type mot de passe seulement, fusion des doublons dans
   une seconde étape : retenus tels que proposés.
