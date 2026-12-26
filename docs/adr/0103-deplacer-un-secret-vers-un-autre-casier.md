# ADR 0103 — Déplacer un secret vers un autre casier

- Statut : accepté (2026-12-25, décision du mainteneur) ; § 4 amendé le 2026-12-25 (§ 4.1, HIR-93)
- Date : 2026-12-25
- Ticket : HIR-87
- Prolonge : ADR 0076, § 4 (« déplacer un secret d'un casier à un autre […] reste hors de ce lot »)
- Ne change pas : la suite cryptographique, le format du coffre, le protocole de
  synchronisation, la table des rôles de `roles.md`

## Contexte

Un secret naît dans un casier et y reste. Pour le ranger ailleurs, il faut le recréer à la main
dans le casier voulu. Trois situations rendent ce manque gênant :

1. Un coffre rempli par un import (KeePass, CSV) arrive dans un seul casier. Le répartir ensuite
   par usage (personnel, employeur, client) demande de ressaisir chaque secret.
2. Le casier personnel ne se synchronise jamais (ADR 0081). Un secret créé là par défaut ne peut
   pas rejoindre un casier partagé.
3. La ligne de commande ne permet pas de contourner sans perte. `get` ne rend que le titre,
   l'identifiant, le mot de passe et les notes. Une copie par script perd sans le dire les
   adresses, la configuration TOTP, les étiquettes et les champs personnalisés. Elle fait aussi
   passer le mot de passe par un autre processus.

Chaque casier a sa clé, ses membres et son journal. Changer de casier n'est donc pas un
rangement : c'est **donner le secret à d'autres personnes**, et parfois en priver certaines.

## Décision

Le noyau sait **déplacer** un secret vers un autre casier du **même coffre**. Il crée dans le
casier d'arrivée un nouveau secret avec tous les champs courants, puis met l'original à la
corbeille. Aucun champ ne sort du noyau.

### 1. Ce que fait le noyau

Une demande porte un ou plusieurs secrets (§ 6). Pour chacun, dans cet ordre :

1. contrôler les droits (§ 2) et le contenu (§ 3) ; un refus n'écrit rien ;
2. écrire dans le casier d'arrivée une `SecretPut` : nouvel identifiant, nouvelle clé de donnée,
   nouveau `block_id`, signature de cet appareil. C'est l'écriture ordinaire d'une création ;
3. si le casier d'arrivée est partagé, attendre que le serveur ait **accepté** cette opération ;
4. mettre l'original à la corbeille par une `SecretPut` (`state = 1`).

Vers un casier partagé, le noyau écrit d'abord les copies de toute la demande, les envoie en une
seule synchronisation, puis met à la corbeille les seuls originaux dont la copie est acceptée.
Attendre le serveur secret par secret rendrait un grand tri trop lent.

L'ordre garantit qu'une panne ne perd jamais un secret : au pire, il existe aux deux endroits.
Si l'étape 3 échoue (hors ligne, rôle retiré entre-temps, quarantaine), l'original reste actif
et la réponse le dit. Le noyau ne reprend pas l'étape 4 plus tard de lui-même.

L'original n'est **jamais purgé** par un déplacement. Il se restaure comme tout secret de la
corbeille.

### 2. Droits

| Casier | Exigence |
| --- | --- |
| Départ | Pouvoir écrire le secret : la mise à la corbeille est une écriture (`Owner`, `Manager`, `Editor`, ou droit d'écriture par secret) |
| Arrivée | Pouvoir écrire dans le casier (`Owner`, `Manager`, `Editor`) |

Un `Reader` sans droit d'écriture par secret ne déplace donc rien. Le casier de politique
(ADR 0086) n'est ni un départ ni une arrivée. Le casier d'organisation ne devrait pas l'être non
plus, mais les postes n'épinglent pas encore son identifiant (`roles.md`, « Trois niveaux ») : le
noyau ne peut pas le reconnaître. Il suit les rôles ordinaires tant que cet épinglage n'est pas
décidé.

### 3. Ce qui suit le secret, ce qui ne le suit pas

| Repris | Non repris |
| --- | --- |
| Tous les champs courants, sensibles compris : mot de passe, notes, TOTP, clé SSH, clé d'accès, connexion | L'historique des versions : il reste avec l'original |
| Étiquettes, adresses, hôtes, liaisons d'application, champs personnalisés, favori | Le dossier : il appartient au casier de départ. L'appelant peut en désigner un à l'arrivée |
| Les liens **sortants** (`ssh_key`, `jump`), qui nomment déjà leur casier (`format.md` § 8.5) | Les droits d'écriture par secret (`SecretRole`) |

- **Clés d'accès.** La clé privée et l'identifiant de la clé sont recopiés à l'identique : le
  site ne voit aucune différence. Le compteur vaut toujours 0 (ADR 0079), il n'y a donc pas de
  faux signal de clonage. Une fois l'original à la corbeille, une seule clé est proposée.
- **Liens entrants.** Une connexion qui désigne le secret déplacé est réécrite vers sa nouvelle
  place si l'appareil peut l'écrire. Sinon le lien reste tel quel et la réponse le compte.
- **Fichiers joints.** Entre deux casiers du coffre, leurs morceaux sont rescellés. Si l'un des
  deux casiers est partagé, le déplacement est refusé : le transport des morceaux par le serveur
  n'est pas branché (ADR 0100). Un refus vaut mieux qu'une perte silencieuse.
- **Secret à la corbeille ou purgé** : refusé.

### 4. Ce que l'utilisateur doit savoir avant d'accepter

Un déplacement vers un casier partagé change qui peut lire. Avant d'écrire, l'interface montre :

- les membres du casier d'arrivée qui **gagnent** l'accès ;
- les membres du casier de départ qui n'ont pas le casier d'arrivée, avec ce rappel : « Ils ont
  pu lire ce secret, et le trouvent encore dans la corbeille. Pour leur en retirer l'usage,
  changez le mot de passe sur le site. »

Déplacer n'est pas révoquer (`roles.md`, « Limites à dire aux utilisateurs »). Aucun texte ne
laisse croire le contraire.

#### 4.1 L'accord porte sur ce qui a été montré (amendement du 2026-12-25, HIR-93)

L'aperçu se calcule sans réseau, sur ce que le poste sait. Le déplacement, lui, synchronise
d'abord. Un membre ajouté au casier d'arrivée entre les deux aurait donc lu le secret sans que
l'utilisateur l'ait vu.

- La demande porte la liste des membres montrés comme gagnant l'accès : identifiant et empreinte
  de clé.
- Après la synchronisation, avant toute copie, le noyau recalcule qui gagne l'accès. Si un membre
  n'est pas dans la liste, ou y est avec une autre empreinte, il refuse **toute** la demande
  (`ReadersChanged`) et n'écrit rien. Un membre en moins ne bloque pas.
- L'interface montre alors la nouvelle liste et redemande l'accord.

Le noyau contrôle, et non l'interface : une interface qui relirait l'aperçu juste avant
d'envoyer garderait le même intervalle.

**Ce qui reste.** Un membre ajouté après cette synchronisation, pendant l'envoi des copies ou
plus tard, lit le secret, comme tout ce que contient le casier qu'il rejoint. Aucun contrôle sur
ce poste ne peut l'empêcher.

### 5. Règle d'organisation

Sortir un secret d'un casier partagé vers un casier où le poste est seul maître ressemble à un
export d'un secret à la fois. Un poste soumis à une politique d'organisation applique donc :

- entre deux casiers partagés : permis, selon les rôles du § 2 ;
- d'un casier partagé vers un casier du coffre (personnel ou local) : refusé si la politique
  interdit l'export (`export = false`, clé 10, ADR 0086).

Sans politique d'organisation, les deux sont permis. `cross_vault_copy` (clé 9) ne s'applique
pas : elle vise un autre coffre, et un déplacement reste dans le même. Comme toute règle de
l'ADR 0086, c'est un contrôle d'un client honnête : qui lit un secret peut le recopier à la main.

### 6. API locale

Une opération nouvelle, `SecretTransfer`, dans une nouvelle version de l'API générale (23),
profil complet seulement : ni l'extension ni l'agent n'y ont accès.

- Demande : casier de départ, 1 à 100 secrets, casier d'arrivée, dossier d'arrivée optionnel,
  membres acceptés comme nouveaux lecteurs (§ 4.1).
- Réponse, par secret : déplacé (avec son nouvel identifiant), copié mais original gardé, ou
  refusé (avec le code). Plus le nombre de liens entrants laissés tels quels.
- Chaque secret a son propre résultat : un refus n'arrête pas les autres.

Le code et l'encodage sont fixés dans `docs/api-locale.md` avant le code (règle 8 de
`CLAUDE.md`).

### 7. Journal

Le journal de l'appareil note chaque déplacement : casier de départ, casier d'arrivée, membre,
appareil, sans titre ni identifiant de secret par défaut (ADR 0021). Un nouveau type d'événement
est ajouté à `docs/evenements.md` : `hirzla-audit-verify` est à mettre à jour avec les postes, et
les notes de version le disent.

Le serveur ne voit qu'une création dans un casier et une écriture dans un autre, comme
aujourd'hui. Leur proximité dans le temps peut suggérer un déplacement ; il n'apprend rien du
contenu.

### 8. Ligne de commande et interfaces

- `hirzla mv NOM [DOSSIER] --casier CASIER` déplace vers un casier ; `--id` désigne le secret.
  Sans `--casier`, `mv` garde son sens actuel.
- `hirzla ls --casier CASIER` ne montre qu'un casier. La réponse de `List` porte déjà le casier
  de chaque secret : l'API ne change pas pour cela.
- Poste et Android : « Déplacer… » propose aussi les autres casiers où l'utilisateur peut
  écrire. Le poste permet d'en choisir plusieurs à la fois.
- iOS suit dans un lot séparé.

## Conséquences

- Répartir un coffre en casiers devient possible sans ressaisie ni perte de champ.
- L'historique est coupé en deux : les anciennes versions se lisent sur l'original, dans la
  corbeille. L'interface le dit au moment de confirmer.
- Un secret d'un casier partagé ne se purge pas aujourd'hui : les originaux déplacés restent dans
  la corbeille du casier de départ. Un grand tri la fait grossir.
- Un déplacement concurrent depuis deux postes crée deux copies, dans le même casier ou dans
  deux. Rien n'est perdu ; l'utilisateur supprime la copie en trop.
- Tests attendus : chaque champ de chaque type se retrouve à l'arrivée, y compris un champ ajouté
  plus tard au format (le test échoue si un champ est oublié) ; une panne après chaque étape du
  § 1 ne perd rien ; chaque refus des § 2, 3 et 5 n'écrit rien.

## Points tranchés par le mainteneur (2026-12-25)

1. **Rôle au départ** : pouvoir écrire le secret (§ 2). La règle plus stricte (`Owner` ou
   `Manager` seulement au départ d'un casier partagé) est écartée. Conséquence acceptée : un
   `Editor` peut sortir jusqu'à 100 secrets par demande d'un casier partagé. Les originaux restent
   restaurables dans la corbeille, et `export = false` bloque la sortie vers un casier du coffre.
2. **Règle d'organisation** : suivre `export` (§ 5), sans clé nouvelle dans la politique.
3. **Historique** : il reste avec l'original (§ 3). Proposition gardée telle quelle :
   elle a été signalée au mainteneur, sans choix séparé de sa part.

## Alternatives écartées

- **Copier par la ligne de commande** (`get` puis `set`). Perd des champs sans prévenir et fait
  sortir les secrets du noyau. Étendre `get` à tous les champs réglerait la perte, pas la sortie.
- **Exporter puis importer** (ADR 0077). L'import crée toujours un nouveau casier local, jamais
  partagé, et l'export d'un casier partagé n'est pas permis.
- **Une opération de déplacement dans le journal**, qui garderait l'identifiant. Chaque casier a
  sa clé et son journal, et ses membres ne voient pas l'autre : l'opération ne serait vérifiable
  par personne en entier. Elle changerait le format et le protocole.
- **Reprendre l'historique.** Les versions passées contiennent d'anciens mots de passe, que les
  membres du casier d'arrivée n'ont pas à lire. Elles devraient aussi être signées à nouveau,
  sous une date et un auteur qui ne sont pas les leurs.
- **Purger l'original.** Irréversible, et impossible dans un casier partagé aujourd'hui.
- **Un lien vers le casier d'origine** dans la copie. Il révélerait aux membres du casier
  d'arrivée l'existence d'un autre casier.
