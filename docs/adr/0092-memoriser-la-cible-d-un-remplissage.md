# ADR 0092 — Mémoriser la cible d'un remplissage confirmé

- Statut : **accepté** (2026-12-02, par le mainteneur)
- Date : 2026-12-02
- Ticket : HIR-32
- Amende : ADR 0032 § 8 (§ 5 ci-dessous) ; ADR 0080 § 6.1 (« l'association n'est pas encore rangée dans le
  secret ») ; `format.md` § 5.3, § 8.3 et § 10 (format v5) ; `api-locale.md` § 10 (nouvelle
  version) et § 25.13
- Ne change pas : ADR 0026 (comparaison exacte des hôtes), `modele-de-menace.md` F10

## Contexte

Sur Android, le compte Instagram de l'utilisateur ne lui est pas proposé, pour deux raisons
différentes :

1. **Dans l'application Instagram**, aucun secret n'est jamais proposé. Le service de saisie
   automatique connaît le nom de paquet et l'empreinte du certificat de l'application, mais
   le secret ne peut pas les ranger : l'ADR 0080 § 6.1 a laissé cette association à un ADR
   futur, parce qu'elle change le format. L'utilisateur doit chercher le secret et confirmer
   l'avertissement de l'ADR 0072 § 3 **à chaque fois**.
2. **Sur `www.instagram.com`** dans un navigateur de la liste figée, un secret enregistré pour
   `instagram.com` n'est pas proposé. `Match` et `Fill` comparent les hôtes exactement
   (`api-locale.md` § 6, points 11 et 12), sans « www. » ni sous-domaine (ADR 0026,
   alternatives écartées). L'utilisateur choisit le secret dans la liste complète et confirme.

Dans les deux cas, l'utilisateur a **déjà** désigné le bon secret pour cette cible, en lisant
un avertissement qui nomme la cible. Hirzla oublie ce choix aussitôt.

Le mainteneur a d'abord proposé un enregistrement « joker » (`*.instagram.com`, valable aussi
pour `instagram.com`). Il l'a abandonné le 2026-12-02 au profit de la décision ci-dessous : le
joker revient sur l'origine exacte que promet le modèle de menace (F10), et l'ADR 0026 l'avait
déjà écarté.

## Décision

**Après un remplissage confirmé, l'utilisateur peut ranger la cible exacte dans le secret.
Le remplissage suivant de la même cible le propose alors directement. La comparaison reste
exacte : rien n'est déduit, tout est consenti cible par cible.**

### 1. Le geste

L'écran de confirmation de l'ADR 0072 § 3 (« Hirzla va remplir l'identifiant et le mot de
passe de *Titre* dans *Cible* ») gagne une case :

- site : « Enregistrer *www.instagram.com* pour ce secret » ;
- application : « Enregistrer l'application *Instagram* (*com.instagram.android*) pour ce
  secret ».

La case est **cochée par défaut** : l'utilisateur vient de lire la cible et de la confirmer.
Le texte de la case nomme l'hôte ou le nom de paquet **en entier**, jamais un nom réduit.

La case n'apparaît pas :

- quand le secret ne peut pas être modifié (casier partagé sans droit d'écriture) ;
- quand la cible ne peut pas être rangée : domaine qui ne donne pas d'origine `https`
  canonique (`api-locale.md` § 6.1), application dont le certificat n'a pas pu être lu ou qui
  a plusieurs signataires (`certificateOf` rend une empreinte vide) ;
- quand le secret a déjà atteint la limite de son ensemble (32 URL, 32 applications).

Le remplissage se fait **d'abord**. L'enregistrement vient ensuite. S'il échoue (conflit,
limite atteinte entre-temps, coffre verrouillé), le formulaire reste rempli et Hirzla dit
seulement « La cible n'a pas été enregistrée pour ce secret. »

### 2. Site : une URL de plus, sans changement de format

Pour un site, enregistrer ajoute l'origine `https://<hôte>` aux `urls` du secret, par un
`Update` existant (version 15, clé 4 « URL à ajouter », `api-locale.md` § 24). La règle des
`hosts` (`format.md` § 10) en tire l'hôte, et `Match` le trouve exactement la fois suivante.

- Pas de nouvelle opération, pas de nouveau champ, pas de nouvelle version du format.
- L'URL se synchronise comme toute modification : l'extension du poste propose aussi le
  secret sur cet hôte.
- L'utilisateur voit l'URL ajoutée dans la fiche du secret et peut la retirer.

#### 2.1 Précisions apportées au codage (2026-12-02, HIR-34)

- L'interface Android ne connaît ni le droit d'écriture sur un casier partagé ni le nombre
  d'URL du secret : la case s'affiche donc pour tout site. Un refus du noyau (lecture seule,
  32 URL) donne seulement « La cible n'a pas été enregistrée pour ce secret. », et le
  formulaire reste rempli.
- L'application lit d'abord les URL du secret (`ReadSets`) et n'envoie l'ajout que si
  l'origine n'y est pas déjà, en différence (`api-locale.md` § 24.1, point 4).
- Hirzla rend la main au formulaire dès le remplissage : le message d'échec s'affiche dans
  Hirzla et peut passer avant que l'utilisateur y revienne.

### 3. Application : un nouvel ensemble `apps` (format v5)

Pour une application, enregistrer range une **liaison d'application** dans le secret. Le
format en est le suivant, à reporter dans `format.md` à l'acceptation :

| Type | Clé | Où | Nom | Valeur | Fusion | Sensible | Limite |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 1, 3 | 5 | `sets` | `apps` | `AppLink` | S | Non | 32 éléments, v5 |

`AppLink` = `{1: plateforme uint, 2: identifiant tstr, 3: empreinte bstr}` :

- `1` plateforme : `1` Android. Une autre valeur est refusée (`TypeRule`) tant qu'un ADR ne
  l'a pas définie. iOS n'est pas concerné ici : le système donne au fournisseur des domaines
  associés vérifiés par Apple, pas une application à lier.
- `2` identifiant : le nom de paquet, 1 à 255 octets ASCII selon la règle des noms de paquet
  Android (`[A-Za-z0-9_.]`, au moins un point, sans point initial ni final). Pas de
  normalisation : comparé octet pour octet.
- `3` empreinte : SHA-256 du certificat de signature, 32 octets exactement.

Les deux, nom de paquet **et** empreinte, doivent correspondre. Une application homonyme
installée hors du Play Store, signée par une autre clé, ne reçoit rien (ADR 0080 § 6).

**Index.** `IndexEntry` gagne la clé 12 `apps` (optionnelle) : les `AppLink` du secret,
triés, sans doublon. La correspondance se fait sans desceller le secret, comme pour `hosts`.
La recherche textuelle n'y porte pas.

**Version.** Une version de secret qui porte `apps` est un objet v5. Le rédacteur monte le
fichier en v5 dans la transaction qui l'écrit, comme les montées précédentes (`format.md`
§ 5.3). Un lecteur v4 refuse un fichier v5. Dans un casier partagé, un noyau qui ne lit pas
le v5 rejette la version qui porte `apps` et garde la dernière version lisible du secret,
exactement comme pour les dossiers (ADR 0076 § 7). Les opérations rejetées restent stockées
et sont réexaminées après sa mise à jour. La note de version le dit.

**API locale (nouvelle version, profil complet seulement).** Les numéros sont fixés dans
`api-locale.md` à l'acceptation :

- `Update` gagne « application à ajouter » et « application à retirer » ;
- `MatchApp` `{plateforme, identifiant, empreinte}` : les secrets actifs de type mot de passe
  dont `apps` contient **exactement** cette liaison, même réponse réduite que `Match` ;
- `FillApp` : l'identifiant et le mot de passe d'**un** secret, si et seulement si sa liaison
  correspond exactement, sinon `NotFound` sans dire pourquoi, comme `Fill`.

Le profil navigateur ne reçoit aucune de ces opérations : l'extension ne remplit pas
d'application.

#### 3.1 Précisions apportées au codage (2026-12-22, HIR-32)

- **Numéros.** Version 21 de l'API locale (`api-locale.md` § 29) : `MatchApp` (20),
  `FillApp` (21), et dans `Update` les clés 8 « liaison à ajouter » et 9 « liaison à
  retirer ». Une troisième opération s'ajoute, `ReadApps` (22) : la fiche du secret doit
  montrer les applications enregistrées et permettre de les retirer (« Conséquences »), ce
  que ni `List` ni `ReadSets` ne rendent. `ReadSets` ne change pas.
- **Objet v5.** Une version de secret est un objet v5 dès que son `sets` porte la clé 5,
  même quand toutes les liaisons en ont été retirées : les points de retrait y restent.
- **Types.** `apps` est permis sur les types 1 et 3, comme `urls`. `MatchApp` et `FillApp`
  ne rendent que le type 1, comme `Match` et `Fill`.
- **Android.** Comme pour un site (§ 2.1), l'interface ne connaît ni le droit d'écriture ni
  le nombre de liaisons : la case s'affiche pour toute application dont le certificat a pu
  être lu, et un refus du noyau donne seulement « La cible n'a pas été enregistrée pour ce
  secret. ». Le service de saisie automatique transmettait déjà le nom de paquet et
  l'empreinte ; il dit en plus si le formulaire peut être une page web.
- **Formulaire qui peut être une page web.** Une application n'est jamais liée à un secret
  quand son formulaire peut être une page web, même s'il n'annonce aucun domaine. C'est le
  cas d'un navigateur de la liste fixe (ADR 0080 § 6), de toute application qui se propose
  pour ouvrir un lien web quelconque (un navigateur hors liste), et d'un formulaire dont un
  champ est du contenu web (nœud HTML, vue web, domaine annoncé). L'application Android ne
  cherche alors pas de liaison (`MatchApp` et `FillApp` ne sont pas envoyés) et n'affiche
  pas la case. Liée, une telle application vaudrait pour toutes les pages dont elle ne
  donne pas le domaine, ce que l'ADR 0080 écarte déjà pour les domaines. Ces formulaires
  gardent l'avertissement à chaque remplissage. La règle est tenue par l'application, pas
  par le noyau, qui ne voit ni la liste ni le formulaire. Limite : une application qui
  dessine elle-même des pages web sans les déclarer au système et sans se proposer pour
  ouvrir des liens reste vue comme une application ordinaire.
- **Réponse liée à la demande.** Chaque demande de saisie automatique porte un numéro, que
  l'écran rend avec le choix de l'utilisateur. Si une autre demande l'a remplacée entre-temps
  (Hirzla resté visible à côté d'une autre application), rien n'est rempli ni enregistré :
  le secret a été choisi, et l'avertissement lu, pour une autre application. Sans cela, la
  liaison rendrait durable une confusion d'un instant.
- **Formulaire mixte.** Le service refuse désormais tout formulaire dont un seul champ
  annonce un domaine web qu'il ne croit pas, et tout formulaire dont l'identifiant et le mot
  de passe n'ont pas le même schéma et le même domaine. Avant, seul le champ du mot de
  passe était regardé.
- **Autres clients.** La fiche Android montre les liaisons et permet de les retirer.
  L'application de poste et la ligne de commande aussi (HIR-72) ; elles n'en ajoutent pas,
  faute de lire le certificat de l'application. L'application iOS ne les affiche pas encore ;
  elle les conserve quand elle modifie le secret. Suivi : HIR-72.

**Remplissage d'une application sur Android.** `autofill_request` appelle `MatchApp` avec
le paquet et l'empreinte lus par `HirzlaAutofillService`. Un secret lié est proposé en tête
et rempli sur un seul geste, par `FillApp`, sans avertissement, comme un secret enregistré
pour le domaine exact d'un site. Les autres secrets restent dans la liste complète, avec
l'avertissement.

### 4. Ce qui ne change pas

- `Match` et `Fill` comparent toujours les hôtes **exactement**. Aucun joker, aucun domaine
  enregistrable, aucune équivalence « www. ».
- Un formulaire web dont le domaine ne peut pas être cru n'est toujours pas rempli
  (ADR 0080 § 6.1).
- Le serveur reste aveugle : `urls` et `apps` sont dans le chiffré du secret (règle 3).
- Aucun appel sortant : pas de Digital Asset Links (règle 7).

### 5. Casiers partagés dans `Match` et `Fill` (ajouté le 2026-12-02, HIR-35)

Constaté au premier essai de la partie site : le secret Instagram du mainteneur est dans un
casier partagé, et il contient déjà `https://www.instagram.com`. Il n'est pourtant jamais
proposé, parce que `Match` et `Fill` ne parcourent que les casiers personnels (ADR 0032 § 8,
« dans ce lot »). La mémorisation de la cible ne sert donc à rien pour un secret partagé.

**Décision (mainteneur, 2026-12-02) : `Match` et `Fill` parcourent aussi les casiers
partagés lisibles**, sur la copie du serveur, comme `List` et `Read` le font déjà :

- mêmes règles : hôte exact, origine `https` canonique, secret actif de type mot de passe ;
- `Fill` sur un secret partagé lit la version fusionnée de la copie locale, comme `Read` ;
- aucune clé, aucune opération, aucun code d'erreur nouveau : pas de nouvelle version de
  l'API ;
- le profil navigateur, donc l'extension, en profite : il obtient un secret partagé, et
  seulement pour l'origine exacte qu'il nomme, ce qu'il obtient déjà d'un secret personnel.

Ce que voit un membre retiré d'un casier ne change pas : il garde ce qu'il avait lu avant son
retrait, comme dans `List` et `Read`, et ne lit rien de ce qui est écrit après (rotation de
la clé de casier, F2).

### 6. Changer de coffre depuis l'écran « Remplir » (ajouté le 2026-12-02, HIR-36)

Le téléphone peut tenir plusieurs coffres (ADR 0085). Les correspondances couvrent tous les
coffres **ouverts**, et la recherche ne porte que sur le coffre affiché. Sur l'écran
« Remplir dans … », la puce du coffre affiché ouvre la liste des coffres : l'utilisateur en
choisit un autre, le déverrouille si besoin, et revient à la **même** demande pour y chercher
un secret. La règle de l'avertissement ne change pas : un secret qui n'est pas enregistré pour
la cible demande toujours la confirmation.

## Conséquences

- **Plus facile** : après une seule confirmation, Instagram (application ou site) est
  proposé directement. La décision reste celle de l'utilisateur, hôte par hôte et
  application par application. Côté site, la mémorisation profite aussi à l'extension du
  poste par la synchronisation.
- **Coût** : un changement de format (v5) et une version d'API pour la partie application.
  La partie site peut être livrée seule, avant, sans aucun des deux.
- **Case cochée par défaut** : un utilisateur pressé peut lier un secret à une cible
  trompeuse (une application homonyme d'un autre éditeur, un domaine d'hameçonnage
  ressemblant). L'avertissement nomme déjà la cible en entier, et la case répète l'hôte ou
  le paquet exact. Le risque reste celui du remplissage confirmé lui-même, que l'utilisateur
  vient d'accepter, mais il devient **durable** : les remplissages suivants se feront sans
  avertissement. La fiche du secret doit donc montrer les cibles enregistrées et permettre
  de les retirer.
- **Rotation de la clé de signature** d'une application (APK Signature Scheme v3) : la
  nouvelle empreinte ne correspond plus. L'utilisateur confirme une fois de plus et range la
  nouvelle liaison. L'ancienne reste dans le secret jusqu'à ce qu'il la retire.
- **À surveiller** : la limite de 32 URL, partagée avec les URL saisies à la main ; les
  casiers partagés où cohabitent des noyaux v4 et v5.

## Alternatives écartées

- **Joker sur l'hôte (`*.instagram.com`) ou équivalence « www. »** : proposé puis abandonné
  par le mainteneur. Un sous-domaine compromis ou hébergé par un tiers recevrait le mot de
  passe (ADR 0026). Sur un domaine d'hébergement (`*.github.io`, `*.blogspot.com`), il le
  donnerait à n'importe qui. Il faudrait aussi embarquer la liste des suffixes publics et la
  tenir à jour. Enfin, il contredit F10.
- **Case décochée par défaut** : plus prudente, mais l'utilisateur vient de lire et de
  confirmer la même cible ; la case serait presque toujours oubliée, et le défaut constaté
  resterait.
- **Mémoriser sans demander** : la cible serait liée au secret sans consentement explicite,
  y compris après une erreur de choix.
- **Opération de noyau « remplir et mémoriser » en une fois** : atomique, mais elle mêle une
  lecture et une écriture dans une opération que le profil navigateur pourrait vouloir un
  jour. Remplir puis appeler `Update` garde chaque opération simple, et le remplissage ne
  dépend pas de la réussite de l'écriture.
- **Ranger la liaison d'application dans `urls`** (par exemple `android://<empreinte>@<paquet>`,
  comme d'autres gestionnaires) : pas de changement de format, mais un pseudo-URL que la règle
  des `hosts` analyserait comme un hôte, qui se mêlerait aux sites dans `Match`, et que
  l'extension verrait.
- **Digital Asset Links** pour relier l'application au site : appel sortant (règle 7), déjà
  écarté par l'ADR 0080.
- **Ouvrir la mémorisation à l'extension** : il faudrait donner un droit d'écriture au profil
  navigateur, la pièce la plus exposée (ADR 0026). Écarté pour cette version. Sur le poste,
  l'utilisateur continue d'ajouter l'URL au secret à la main, et profite des hôtes mémorisés
  sur le téléphone par la synchronisation.
