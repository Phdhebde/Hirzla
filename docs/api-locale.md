# API locale du noyau — spécification v9

Le noyau `hirzla-core` est le seul processus qui détient des clés et des secrets en clair
(ADR 0007). La ligne de commande `hirzla`, puis l'application de poste et l'hôte de messagerie
native de l'extension, lui parlent par un **canal local authentifié**. Ce document fixe ce
canal : transport, authentification des deux bouts, trames, messages, erreurs, versions,
journal, durcissement du processus. Les choix de dépendances et l'emplacement du code `unsafe`
sont tranchés par l'ADR 0015 ; le presse-papiers de la ligne de commande par l'ADR 0016
(proposé) ; le profil « navigateur » et les opérations liées à une origine (version 2) par
l'ADR 0026 (accepté) ; le profil agent (version 3) par l'ADR 0031 ; le mode Serveur (version 4) par
l'ADR 0032 (accepté), étendue par l'ADR 0041 ; le mode Self (version 5) par les ADR 0025, 0033 et 0034 ;
les connexions SSH et RDP (version 6) par l'ADR 0067 ; le générateur complet (version 7,
§ 6.2) par l'ADR 0068 ; l'appel de la fenêtre (version 8) par les ADR 0071 et 0072 ; l'export
chiffré d'un casier (version 10, § 19) par l'ADR 0077 ; les méthodes de déverrouillage
matérielles (version 12, § 21) par l'ADR 0075 ; les codes TOTP (version 13, § 22) par
l'ADR 0078 ; les clés d'accès (version 14, § 23) par l'ADR 0079 ; la lecture et la
modification des adresses et des étiquettes (version 15, § 24) par l'ADR 0082 ; plusieurs
coffres par appareil (version 16, § 25) par l'ADR 0085 (accepté) ; les liaisons d'application
d'un secret (version 21, § 29) par l'ADR 0092 § 3 (accepté) ; le déplacement d'un secret vers un
autre casier (version 23, § 30) par l'ADR 0103 (accepté) ; les autres identifiants d'un secret
(version 24, § 31) par l'ADR 0107 (accepté) ; les profils (version 25, § 32) par l'ADR 0108
(accepté).

Code : `crates/hirzla-core` (`proto`, `transport`, `auth`, `service`, `daemon`, `client`,
`registry`),
`crates/hirzla-keystore` (`platform`), `apps/cli`, `apps/native-host`.

## 1. Principes

1. Le client ne reçoit **que ce qu'il demande** : une liste issue de l'index (jamais un mot de
   passe ni une note), ou **un** champ d'**un** secret.
2. Aucune clé ne traverse le canal, dans aucun sens. Le mot de passe maître le traverse une
   fois, du client vers le noyau, pour `Init` ou `Unlock`.
3. L'identité du client vient du **noyau du système** (identifiants du pair de la socket, du
   tube nommé), jamais d'un message.
4. Tout message est validé strictement : clé inconnue, type inattendu, valeur hors bornes ou
   encodage non canonique sont refusés.
5. Aucun appel réseau : le canal est local par construction (socket Unix, tube nommé qui
   refuse les clients distants).

## 2. Transport

| Système | Transport | Point de connexion par défaut |
| --- | --- | --- |
| Linux | Socket de domaine Unix, mode flux | `$XDG_RUNTIME_DIR/hirzla/core.sock`, sinon `/tmp/hirzla-<uid>/core.sock` |
| macOS | Socket de domaine Unix, mode flux | `$TMPDIR/hirzla/core.sock` (`$TMPDIR` est propre à l'utilisateur), sinon `/tmp/hirzla-<uid>/core.sock` |
| Windows | Tube nommé, mode octets | `\\.\pipe\hirzla-core-<SID de l'utilisateur>` |

Le point de connexion peut être imposé par `--socket` (ou `HIRZLA_SOCKET`) : un chemin absolu
sous Unix, un nom commençant par `\\.\pipe\` sous Windows.

Depuis la version 16, un appareil peut tenir plusieurs coffres, chacun servi par son propre
noyau à un point de connexion qui porte l'identifiant du coffre (§ 25.2). Le point de
connexion par défaut ci-dessus reste celui du coffre rangé à l'emplacement par défaut
(§ 25.5).

### 2.1 Unix

- Le **répertoire** de la socket est créé en mode `0700`. Le noyau **et** le client le
  refusent s'il n'est pas un vrai répertoire (lien symbolique refusé), possédé par l'utilisateur
  effectif, sans aucun droit pour le groupe ni les autres.
- La socket reçoit le mode `0600`.
- Au démarrage, si une socket existe : si un noyau y répond, le nouveau noyau s'arrête
  (« déjà à l'écoute ») ; sinon le fichier périmé est supprimé. Un fichier qui n'est pas une
  socket est refusé.
- À l'arrêt demandé (`Shutdown`), le noyau supprime sa socket.

### 2.2 Windows

- Chaque instance du tube est créée avec un **DACL protégé qui n'accorde l'accès qu'au SID de
  l'utilisateur** (`D:P(A;;GA;;;<SID>)`), et `PIPE_REJECT_REMOTE_CLIENTS` : un client d'un
  autre poste est refusé par le système.
- La première instance porte `FILE_FLAG_FIRST_PIPE_INSTANCE` : si le nom est déjà pris (autre
  noyau, ou squatteur qui l'aurait créé avant), le noyau refuse de démarrer.
- Le client ouvre le tube avec `SECURITY_SQOS_PRESENT | SECURITY_IDENTIFICATION` : le serveur
  peut l'identifier, **jamais emprunter son identité**.
- Entre deux instances, le nom peut être brièvement absent ou occupé : le client réessaie
  pendant au plus deux secondes.

## 3. Authentification

### 3.1 Le noyau authentifie le client

À chaque connexion, avant de lire la moindre requête, le noyau obtient du système :

| Système | Utilisateur du pair | Processus du pair | Exécutable |
| --- | --- | --- | --- |
| Linux | `SO_PEERCRED` (uid) | `SO_PEERCRED` (pid) | `/proc/<pid>/exe` |
| macOS | `getpeereid` (uid) | `LOCAL_PEERPID` | `proc_pidpath` |
| Windows | SID du jeton du processus client | `GetNamedPipeClientProcessId` | `QueryFullProcessImageNameW` |

Le client est accepté si et seulement si :

1. il tourne sous **le même compte** que le noyau (uid effectif égal, ou SID égal) ;
2. son **exécutable** figure dans la **liste d'autorisation**, comparée sur les chemins
   canoniques (un lien vers un exécutable autorisé est accepté, une copie ne l'est pas ; un
   binaire supprimé ou remplacé est refusé).

Liste par défaut : `hirzla`, `hirzla-desktop`, `hirzla-native-host` (suffixe `.exe` sous
Windows) **dans le répertoire du noyau**. `--allow-exe CHEMIN` (répétable) la remplace. Les
clients légitimes s'installent donc à côté de `hirzla-core`.

**Profil du client** (version 2, ADR 0026). Un client accepté reçoit un profil, décidé par le
noyau d'après son exécutable, jamais d'après un message :

| Profil | Exécutables | Opérations permises |
| --- | --- | --- |
| complet | la liste d'autorisation ci-dessus, sauf les exécutables du profil navigateur | toutes |
| navigateur | `hirzla-native-host` à côté du noyau ; `--allow-browser-exe CHEMIN` (répétable) remplace cette liste ; quand `--allow-exe` est donné sans `--allow-browser-exe`, la liste est vide | `Status`, `Lock`, `Generate`, `GenerateWith`, `ShowApp`, `VaultInfo` (réponse réduite à `vault_id`, § 25.4), `Match`, `Fill`, `Create` d'un secret de type mot de passe portant au moins une URL, dans le casier personnel, et en v19 `SaveTargets` et `CreateIn` d'un tel secret, dans un casier où le poste écrit (§ 28) |

**Signature du client** (ADR 0042, 0063). En plus du chemin, le noyau peut exiger que
l'exécutable du client soit signé. Ce qui est vérifié est **fixé à la compilation**, jamais
deviné à l'exécution (ADR 0063 § 1) :

| Mode | Compilation | Contrôle |
| --- | --- | --- |
| `manifeste` | défaut de toute version, dont la livraison | empreinte SHA-384 (taille comprise, comparée à temps constant) de l'exécutable du client égale à celle du **manifeste des clients** signé par la clé d'éditeur hybride (`hirzla-clients.manifest` à côté du noyau ; en livraison macOS, `/Library/Application Support/Hirzla/hirzla-clients.manifest`, ADR 0065 ; `docs/livraison.md` § 7), sur les trois systèmes |
| `systeme` | fonctionnalité Cargo `signature-systeme` (noyau et clients), seulement pour un éditeur titulaire d'un certificat | **même éditeur que le noyau** au sens du système : Authenticode (`WinVerifyTrust`, sans réseau ni révocation en ligne, même émetteur et même sujet de certificat) sous Windows ; signature de code Apple (`SecCodeCheckValidity` dynamique, exigence `anchor apple generic`, même identifiant d'équipe) sous macOS ; refusé sous Linux |

Un noyau compilé en mode `manifeste` ignore la signature de système, présente ou non. Le
fichier haché en mode `manifeste` :

| Système | Fichier haché |
| --- | --- |
| Linux | `/proc/<pid>/exe`, l'image réellement lancée (un chemin remplacé depuis ne change rien) |
| Windows | le fichier au chemin rendu par `QueryFullProcessImageNameW` (celui de la liste d'autorisation) |
| macOS | le fichier au chemin rendu par `proc_pidpath` (idem) |

Sous Windows et macOS, un fichier remplacé entre le lancement et la vérification n'est pas
détecté : risque résiduel déclaré (`docs/cible-de-securite.md` § 8.1, M7), qui suppose
d'écrire dans le répertoire d'installation. Le manifeste doit porter la plateforme du noyau
(`linux-x86_64`, `windows-x86_64`, `macos-aarch64`…) et nommer le client sous son nom de
fichier exact (`hirzla.exe` sous Windows) ; sinon le client est refusé, ou le noyau ne démarre
pas.

Option `--client-signatures required|off` : `off` par défaut en développement ; `required`
imposé et non désactivable dans une version de livraison. En développement,
`--publisher-key FICHIER` et `--client-manifest FICHIER` désignent la clé publique d'éditeur et
le manifeste ; une version de livraison n'admet que ses clés compilées et refuse
`--client-manifest` **sur les trois systèmes** : elle lit le manifeste à son emplacement par
défaut seulement, celui que les clients lisent aussi, pour que celui qui lance le noyau ne
puisse pas en choisir un autre (un manifeste authentique plus ancien, par exemple). Cet
emplacement est `hirzla-clients.manifest` à côté du noyau sous Windows et Linux ; sous macOS,
`/Library/Application Support/Hirzla/hirzla-clients.manifest`, hors de `Hirzla.app` dont le
sceau ne peut pas le couvrir, lu seulement si ce fichier et chaque répertoire au-dessus
appartiennent à root sans être inscriptibles par un groupe ni par les autres, vérifié sur le
fichier ouvert (ADR 0065 ; les clients appliquent le même contrôle). Le manifeste doit porter
**la version du noyau** (`Version::current`, version de l'espace de travail) : un manifeste
authentique d'une version plus ancienne ou plus récente est refusé par le noyau comme par les
clients (`SetupError::ManifestVersion`), dans toute version. En mode `required`, un noyau qui
ne peut vérifier le manifeste (mode `manifeste` : absent, altéré, d'une autre plateforme ou
d'une autre version, sans clé, non protégé par root en livraison macOS) ou établir sa propre
signature (mode `systeme`) **refuse de démarrer**.
Le journal du noyau porte le mode au démarrage (`event=client_signatures required=1
kind=manifeste`). Un client refusé pour sa signature reçoit `Unauthorized` comme les autres,
motif journalisé `signature_not_accepted`.

Un exécutable présent dans les deux listes a le profil navigateur. Une opération hors profil
reçoit `Unauthorized` avec l'identifiant de la requête ; la connexion reste ouverte et le refus
est journalisé (`event=request result=unauthorized`). Le profil navigateur ne peut donc ni
lister le coffre, ni lire un champ hors d'une origine vérifiée, ni modifier, supprimer,
créer le coffre, l'ouvrir ou arrêter le noyau : le mot de passe maître ne passe jamais par le
navigateur.

Un client refusé reçoit, après sa première trame (non décodée) ou au bout de deux secondes, une
réponse `Unauthorized` d'identifiant 0, puis la connexion est fermée. Le refus est journalisé
avec son motif (`other_user`, `unknown_peer`, `executable_not_allowed`,
`signature_not_accepted`).

### 3.2 Le client authentifie le noyau

Symétriquement, le client vérifie que le processus à l'écoute tourne sous son compte et que
son exécutable est le noyau attendu (`hirzla-core` à côté du client, ou `--core CHEMIN`). Sous
Unix, il vérifie aussi le répertoire de la socket (§ 2.1). Dans une version de livraison, il
vérifie enfin la **signature du noyau** (ADR 0055), dans le mode compilé (§ 3.1) : en mode
`manifeste`, empreinte de `hirzla-core` (`hirzla-core.exe` sous Windows) dans le manifeste
des clients signé installé à côté du noyau attendu, sur les trois systèmes ; le fichier haché
est sous Windows et macOS l'exécutable que le système nomme pour le processus du noyau, sous
Linux le noyau installé (le système cache au client l'exécutable du noyau durci, voir § 3.3).
En mode `systeme`, même éditeur que lui. En cas d'échec il ne parle pas : il n'envoie pas le
mot de passe maître à un faux noyau.

### 3.3 Limites, dites franchement

- **Un logiciel malveillant qui tourne sous le compte de l'utilisateur** peut lancer `hirzla`
  lui-même, ou en lire la mémoire si le système le permet (sous Linux, `ptrace` d'un processus
  du même utilisateur est souvent restreint par Yama ; sous Windows, il ne l'est pas). La liste
  d'autorisation relève la barre, elle ne la ferme pas. La parade est le verrouillage
  automatique, et plus tard la confirmation de présence (FIDO2) pour les secrets sensibles.
- **Réutilisation de PID** : l'exécutable est lu d'après le PID au moment de la connexion. Un
  processus qui se connecte puis meurt en laissant la connexion à un enfant, et dont le PID
  serait repris par un `hirzla` légitime, passerait le contrôle. La fenêtre est étroite et
  l'attaquant doit déjà tourner sous le compte de l'utilisateur (voir le point précédent).
- **Noyau non vidable sous Linux** : le noyau durci passe `PR_SET_DUMPABLE` à 0, ce qui
  rend `/proc/<pid>/exe` illisible pour un processus sans `CAP_SYS_PTRACE`. Le client ne
  peut donc pas lire l'exécutable du noyau : quand le noyau le lui refuse (`EACCES`), il se
  contente du même utilisateur et du répertoire privé de la socket. Le blocage du traçage du
  noyau vaut plus que ce contrôle, qu'un logiciel du même compte contournerait de toute façon.
- **Administrateur ou root** : hors périmètre (modèle de menace, « Hypothèses »).

## 4. Trames

Une trame = longueur sur **4 octets gros-boutistes** + un élément **CBOR déterministe**, au
profil de `format.md` § 2.1 (entiers au plus court, clés de map triées et uniques, ni
flottant, ni étiquette, ni longueur indéfinie, profondeur ≤ 16), vérifié par réencodage.

- Longueur : 1 à 8 388 608 octets (8 Mio). Hors bornes : réponse `Malformed` d'identifiant 0,
  puis fermeture.
- Une trame qui ne se décode pas reçoit `Malformed` ; la connexion reste ouverte (les trames
  restent délimitées).
- Un client envoie une requête et attend sa réponse avant la suivante.
- Sous Unix, une connexion inactive pendant 15 minutes est fermée.
- Le noyau sert au plus 16 connexions à la fois ; au-delà, `Busy`.

Les tampons de trame et les textes décodés sont effacés à leur libération des deux côtés.

## 5. Messages

### 5.1 Requête

| Clé | Nom | Type | Règle |
| --- | --- | --- | --- |
| 1 | `v` | `uint` | Version du protocole : 1 ou 2 (§ 10) |
| 2 | `id` | `uint` | Choisi par le client, renvoyé dans la réponse |
| 3 | `op` | `uint` | Code d'opération (§ 6) |
| 4 | `args` | `map` | Selon l'opération ; absent si l'opération n'en prend pas |

### 5.2 Réponse

| Clé | Nom | Type | Règle |
| --- | --- | --- | --- |
| 1 | `v` | `uint` | Celle de la requête ; 1 si la requête n'a pas pu être lue ou si sa version n'est pas prise en charge |
| 2 | `id` | `uint` | Celui de la requête ; 0 si la requête n'a pas pu être lue, ou pour un refus de connexion |
| 3 | `status` | `uint` | 0 = succès, sinon code d'erreur (§ 7) |
| 4 | `body` | `map` | Succès : selon l'opération, absent pour les opérations sans résultat. Erreur : détails (§ 7), absent sinon |

### 5.3 Types communs

| Nom | Encodage |
| --- | --- |
| Identifiant de casier ou de secret | `bstr(16)` |
| Champ | `uint`, numérotation de `format.md` § 8 : 1 titre, 2 notes, 3 favori, 10 identifiant, 11 mot de passe, 21 clé publique SSH, 22 phrase de passe SSH. Les autres champs (octets, TOTP, clés d'accès) passent par des opérations dédiées (ADR 0010) : `Unsupported`. Le TOTP (12) n'est jamais lu : son code s'obtient par `TotpCode` (§ 22) |
| Valeur de champ | `tstr` (≤ 1 Mio ; le coffre applique ses propres limites par champ), `bool` pour le favori |
| Sélecteur | `{1: casier, 2: secret}` **ou** `{3: titre}` (exactement l'un des deux) |
| Liaison d'application (v21) | `{1: plateforme uint, 2: identifiant tstr, 3: empreinte bstr(32)}` : l'`AppLink` de `format.md` § 8.3, voir § 29 |
| Autre identifiant (v24) | `{1: valeur tstr (1 à 1 024 octets), 2?: étiquette tstr (1 à 128 octets)}` : le `Login` de `format.md` § 8.3, voir § 31 |
| Type de secret | `uint` de `format.md` § 8.1 ; création possible en v1 : 1 mot de passe, 5 note. Les connexions (7, 8) et les clés SSH (2) se créent par la version 6 (§ 17) |
| Origine (v2) | `tstr` (1 à 2 048 octets) : origine web sérialisée `https://hôte[:port]`, voir § 6.1 |

Un sélecteur par titre désigne le secret **actif** dont le titre est égal, sans tenir compte
de la casse ; s'il y en a plusieurs : `Ambiguous`. Un sélecteur par identifiants désigne tout
secret non purgé (corbeille comprise).

## 6. Opérations

| Code | Nom | Coffre requis | Arguments | Résultat |
| --- | --- | --- | --- | --- |
| 1 | `Status` | non | — | `{1: état, 2: auto_lock_s, 3: clipboard_clear_s, 4: durcissement, 5: version du noyau, 6: [versions]}` |
| 2 | `Init` | absent | `{1: mot de passe maître, 2?: {1: m_kib, 2: t, 3: p}}` | — (le coffre est créé **et ouvert**) |
| 3 | `Unlock` | verrouillé | `{1: mot de passe maître}` | — |
| 4 | `Lock` | non | — | — |
| 5 | `List` | ouvert | `{1?: recherche, 2?: inclure la corbeille}` ; en v24 aussi `3?: rendre les autres identifiants` (§ 31) | `{1: [entrée], 2: [casier]}` |
| 6 | `Read` | ouvert | `{1: sélecteur, 2: champ}` | `{1: valeur}` |
| 7 | `Create` | ouvert | `{1?: casier, 2: type, 3: {champ: valeur}, 4?: [url], 5?: [étiquette]}` | `{1: casier, 2: secret}` |
| 8 | `Update` | ouvert | `{1: sélecteur, 2?: {champ: valeur}, 3?: [champ à effacer]}` ; en v15 aussi `4?: [url à ajouter], 5?: [url à retirer], 6?: [étiquette à ajouter], 7?: [étiquette à retirer]` (§ 24) ; en v21 aussi `8?: [liaison à ajouter], 9?: [liaison à retirer]` (§ 29) ; en v24 aussi `10?` et `11?` (§ 31) | — |
| 9 | `Delete` | ouvert | `{1: sélecteur, 2?: purger}` | — |
| 10 | `Generate` | non | `{1: longueur 8..128, 2: classes}` | `{1: mot de passe}` |
| 11 | `Shutdown` | non | — | — (le noyau verrouille, répond, puis s'arrête) |
| 12 | `Match` (v2) | ouvert | `{1: origine}` ; en v24 aussi `2?` (§ 31) | `{1: [entrée]}` |
| 13 | `Fill` (v2) | ouvert | `{1: casier, 2: secret, 3: origine}` ; en v24 aussi `4?` (§ 31) | `{1?: identifiant, 2: mot de passe}` |
| 14 | `GenerateWith` (v7) | non | réglages du générateur (§ 6.2) | `{1: valeur, 2: entropie en millibits, 3?: taille de l'ensemble}` |
| 15 | `ReadSets` (v15) | ouvert | `{1: sélecteur}` | `{1: [url], 2: [étiquette]}` (§ 24) |
| 16 | `VaultInfo` (v16) | présent | — | `{1: vault_id, 2?: mode, 3?: serveur}` (§ 25.4) |
| 17 | `VaultErase` (v17) | ouvert depuis moins de 60 s | `{1: vault_id bstr(16)}` | — (le noyau efface le coffre, répond, puis s'arrête ; § 26) |
| 18 | `SaveTargets` (v19) | ouvert | — | casiers où créer, avec leurs dossiers (§ 28) |
| 19 | `CreateIn` (v19) | ouvert | casier, dossier, type, champs, URL, étiquettes (§ 28) | `{1: casier, 2: secret}` |
| 20 | `MatchApp` (v21) | ouvert | `{1: liaison}` | `{1: [entrée]}` (§ 29) |
| 21 | `FillApp` (v21) | ouvert | `{1: casier, 2: secret, 3: liaison}` | `{1?: identifiant, 2: mot de passe}` (§ 29) |
| 22 | `ReadApps` (v21) | ouvert | `{1: sélecteur}` | `{1: [liaison]}` (§ 29) |
| 23 | `ReadLogins` (v24) | ouvert | `{1: sélecteur}` | `{1?: [autre identifiant]}` (§ 31) |

Détails :

1. **`Status`** — état : 0 aucun coffre, 1 verrouillé, 2 ouvert. Durcissement :
   `{1: mémoire verrouillée, 2: vidages interdits, 3: traçage interdit}`, chaque valeur
   0 appliqué, 1 partiel, 2 impossible sur ce système, 3 échec (§ 9).
2. **`Init`** — refusé (`VaultExists`) si un fichier existe au chemin du coffre. Sans paramètres
   explicites, Argon2id est **calibré sur le poste** (durée visée 1 s, au plus 1 Gio,
   parallélisme ≤ 4) ; des paramètres explicites restent soumis au plancher de `crypto.md`
   (`InvalidInput` en dessous). Le répertoire du coffre est créé en `0700` sous Unix. Le casier
   personnel s'appelle « Personnel ».
3. **`Unlock`** — mot de passe de 1 à 4 096 octets (`InvalidInput` s'il est vide). `AlreadyUnlocked`
   si le coffre est ouvert, `NoVault` s'il n'existe pas, `UnlockFailed` si le mot de passe est
   faux **ou** le coffre altéré (la cause n'est pas donnée). **Frein** : après 3 échecs
   consécutifs, chaque nouvel essai attend 1 s, puis 2, 4… jusqu'à 300 s ; pendant l'attente,
   `Throttled` avec `retry_after_s`. Un succès remet le compteur à zéro. Le frein s'ajoute à
   Argon2id ; il est perdu si le noyau redémarre.
4. **Verrouillage automatique** — le noyau verrouille le coffre après `auto_lock_s` secondes sans
   opération sur le coffre (`List`, `Read`, `Create`, `Update`, `Delete`, `Unlock`, `Init`).
   `Status`, `Generate` et `GenerateWith` ne prolongent pas l'ouverture : une interface qui sonde l'état ne
   garde pas le coffre ouvert. Le délai vient des réglages du coffre (`format.md` § 5.6) ; une
   valeur 0 est remplacée par le défaut (300 s). `--auto-lock S` le remplace (1 à 86 400 s).
   Vérification toutes les 250 ms.
5. **`List`** — données de l'index seulement : `{1: casier, 2: secret, 3: type, 4: titre,
   5?: identifiant, 6: [hôtes], 7: [étiquettes], 8: favori, 9: état}` (état 0 actif,
   1 corbeille), triées par titre sans casse. Recherche ≤ 1 024 octets, sur le titre,
   l'identifiant, les hôtes et les étiquettes. Casier : `{1: id, 2: nom, 3: personnel}`.
6. **`Read`** — un seul champ. Champ absent : `NotFound`. Champ d'un type non textuel :
   `Unsupported`.
7. **`Create`** — au plus 32 champs, 64 URL, 64 étiquettes. Casier personnel par défaut. Le
   coffre refuse un champ non permis pour le type ou un titre manquant (`InvalidInput`).
8. **`Update`** — au moins un champ à poser ou à effacer, ou (v15, v21) un élément à ajouter
   ou à retirer ; un même champ ne peut pas être posé et effacé, ni un même élément ajouté et
   retiré (`InvalidInput`).
9. **`Delete`** — corbeille par défaut ; `purger` est définitif (`format.md` § 9.2).
10. **`Generate`** — classes en masque : 1 minuscules, 2 majuscules, 4 chiffres, 8 symboles
    (`!#$%&()*+,-./:;<=>?@[]^_{|}~`, sans espace, guillemets, barre oblique inverse ni accent
    grave). Chaque caractère est tiré uniformément par rejet sur l'aléa du système (AWS-LC) ;
    un tirage qui manque une classe demandée est refait en entier. Cas particulier de
    `GenerateWith` (§ 6.2) : minimum de 1 par famille demandée, aucune règle.

11. **`Match`** (v2) — les secrets **actifs** de type mot de passe dont les `hosts` de l'index
    (`format.md` § 10, règle des `hosts`) contiennent **exactement** l'hôte de l'origine. Même
    ordre que `List` ; mêmes entrées, réduites à ce dont le navigateur a besoin : `hôtes` ne
    contient que l'hôte demandé (pas les autres hôtes du secret) et `étiquettes` est vide.
    Liste vide si rien ne correspond. Aucun rapprochement :
    ni sous-domaine, ni domaine parent, ni « www. », ni domaine enregistrable, ni casse ou
    Unicode autre que la forme ASCII de l'index. Les casiers partagés lisibles en font partie
    (§ 15.4, ADR 0092 § 5).
12. **`Fill`** (v2) — l'identifiant (s'il existe) et le mot de passe d'**un** secret, **si et
    seulement si** il est actif, de type mot de passe, et que l'hôte de l'origine figure
    exactement dans ses `hosts`. Sinon `NotFound`, sans dire lequel de ces points manque (un
    client ne peut pas apprendre par `Fill` qu'un secret existe hors de son origine). Pas de
    mot de passe : `NotFound`. Un secret d'un casier partagé est lu dans la copie du serveur,
    comme `Read` (§ 15.4).

### 6.2 Générateur complet (v7)

Décisions : ADR 0068. `GenerateWith` (14) ne lit ni ne modifie le coffre, et ne prolonge pas
son ouverture. Les réglages ne sont pas secrets ; la valeur renvoyée l'est.

**Arguments.** La clé 1 donne le mode ; les autres clés dépendent du mode. Une clé qui
n'appartient pas au mode est refusée (`Malformed`), une valeur hors bornes aussi
(`InvalidInput`). Une clé facultative absente vaut son défaut ; un client n'écrit pas une
valeur par défaut.

| Clé | Nom | Type | Modes | Valeur |
| --- | --- | --- | --- | --- |
| 1 | mode | `uint` | tous | 1 caractères, 2 phrase de passe, 3 prononçable, 4 code PIN, 5 modèle |
| 2 | taille | `uint` | 1, 2, 3, 4 | caractères 8..256, mots 3..32, syllabes 4..128, chiffres 4..12 |
| 3 | familles | `uint` | 1 | masque de `Generate` : 1 minuscules, 2 majuscules, 4 chiffres, 8 symboles |
| 4 | minimums | `[uint; 4]` | 1 | minimum de minuscules, majuscules, chiffres, symboles, chacun 0..9 ; 0 pour une famille non demandée |
| 5? | symboles | `text` | 1, 5 | symboles autorisés à la place de la liste par défaut : ponctuation ASCII, chacun une fois, au moins un. En mode 1, seulement si la famille des symboles est demandée |
| 6? | exclusions | `text` | 1, 5 | caractères ASCII imprimables retirés de toutes les familles, chacun une fois |
| 7? | règles | `uint` | 1, 3, 4, 5 | masque ci-dessous ; défaut 0 |
| 8 | séparateur | `text` | 2 | un caractère ASCII qui n'est ni une lettre ni un chiffre (espace admise) |
| 9? | majuscule | `bool` | 2, 3 | majuscule initiale de chaque mot (2) ou de la valeur (3) |
| 10? | chiffres | `uint` | 2, 3 | 0..4 : nombre placé au hasard parmi les mots (2), bloc final (3) |
| 11 | modèle | `text` | 5 | 256 octets au plus : `a` minuscule, `A` majuscule, `9` chiffre, `#` symbole, `*` l'une des quatre familles ; ponctuation et espace recopiées ; `\x` recopie `x` ; toute autre lettre ou chiffre est refusé ; au moins une position tirée |

**Règles** (clé 7), en masque :

| Bit | Règle | Modes | Effet |
| --- | --- | --- | --- |
| 1 | sans ambigus | 1, 3, 5 | retire `0 O o 1 l I` |
| 2 | mêmes touches AZERTY et QWERTY | 1, 5 | ne garde que les lettres autres que `a q z w m` ; tous les chiffres et symboles sont retirés |
| 4 | sans répétition | 1, 4, 5 | aucun caractère deux fois de suite |
| 8 | lettre en tête | 1 | le premier caractère est une lettre |
| 16 | sans suite | 4 | pas trois chiffres consécutifs croissants ou décroissants |

Une règle hors de son mode : `InvalidInput`.

**Tirage.** Chaque unité est tirée uniformément par rejet sur l'aléa du système. Les règles 1
et 2 et les exclusions réduisent les ensembles avant le tirage ; les minimums et les règles 4,
8 et 16 filtrent : un candidat qui les enfreint est jeté et retiré en entier. Le résultat est
uniforme sur les candidats conformes.

**Refus** (`InvalidInput`) : famille demandée vidée par les exclusions ou les règles (par
exemple des chiffres avec « mêmes touches ») ; minimum pour une famille non demandée ; somme
des minimums supérieure à la longueur ; « lettre en tête » sans famille de lettres ; modèle
sans position tirée ; réglages dont les règles laisseraient passer moins d'un candidat sur
1 024. Le noyau n'ajuste jamais un réglage de lui-même.

**Résultat.**

- 1 : la valeur. Phrase de passe : mots de la liste française embarquée (2 048 mots, sans
  accents), séparés par le séparateur. Prononçable : syllabes consonne-voyelle par blocs de
  trois séparés par `-`, puis `-` et les chiffres. PIN : les chiffres seuls, sans espace.
- 2 : l'entropie de la valeur **après filtrage**, en millièmes de bit, arrondie par défaut :
  log₂ du nombre de candidats conformes. L'interface affiche cette valeur face à une recherche
  classique et sa moitié face à une recherche quantique.
- 3 : la taille de l'ensemble où chaque unité est tirée, après filtrage : caractères du mode
  1, 2 048 mots, syllabes possibles, 10 chiffres. Absente pour un modèle, dont les positions
  diffèrent.

**Profils.** Les profils intégrés (`defaut`, `longue-duree`, `site-capricieux`, `wifi`,
`compte-de-service`, ADR 0068 § 5) sont une table de réglages de `hirzla-core`
(`generator::Profile`), pas un message : le client y lit des réglages complets et les envoie.

### 6.1 Origine (v2)

Une origine est acceptée si et seulement si, analysée selon le *URL Standard* du WHATWG :

1. son schéma est `https` (ni `http`, ni `file`, ni schéma d'extension) ;
2. elle a un hôte, ni nom d'utilisateur ni mot de passe, un chemin `/` vide, ni requête ni
   fragment ;
3. sa sérialisation d'origine ASCII est **égale octet pour octet** au texte reçu (forme
   canonique : minuscules, A-label IDNA, port par défaut omis, pas de `/` final).

Sinon `InvalidInput`. Le port, s'il est donné, est accepté mais n'entre pas dans la
comparaison : l'index ne garde que l'hôte (`format.md`). L'hôte comparé est celui que la règle
des `hosts` tire de l'origine, ce qui garantit la même normalisation des deux côtés.

Le noyau ne voit pas la page : il **ne peut pas** vérifier que l'origine annoncée est celle de
l'onglet. Il garantit que le client navigateur n'obtient un mot de passe que pour l'origine
qu'il nomme, et que cette origine est en `https` et exactement enregistrée. La vérification
que l'origine est celle de la page, du cadre principal, et le geste de l'utilisateur, sont
faits par l'extension, avec les informations du navigateur (`apps/extension/README.md`,
ADR 0026).

## 7. Erreurs

| Code | Nom | Sens | Détails (`body`) |
| --- | --- | --- | --- |
| 1 | `Malformed` | Trame ou message mal formé | — |
| 2 | `UnsupportedVersion` | Version non prise en charge | `{2: [versions acceptées]}` |
| 3 | `UnknownOperation` | Code d'opération inconnu | — |
| 4 | `Unauthorized` | Processus appelant non autorisé (§ 3.1), ou opération hors de son profil (v2) | — |
| 5 | `NoVault` | Pas de coffre au chemin configuré | — |
| 6 | `VaultExists` | Un coffre existe déjà | — |
| 7 | `Locked` | Coffre verrouillé | — |
| 8 | `AlreadyUnlocked` | Coffre déjà ouvert | — |
| 9 | `UnlockFailed` | Déverrouillage refusé | — |
| 10 | `Throttled` | Trop d'échecs, attendre | `{1: secondes}` |
| 11 | `NotFound` | Secret ou champ introuvable | — |
| 12 | `Ambiguous` | Plusieurs secrets portent ce titre | — |
| 13 | `InvalidInput` | Valeur refusée | — |
| 14 | `Unsupported` | Non pris en charge par cette version | — |
| 15 | `Busy` | Trop de connexions | — |
| 16 | `Corrupt` | Coffre corrompu ou altéré | — |
| 17 | `Internal` | Défaillance interne | — |
| 18 | `PasswordTooShort` (v20) | Nouveau mot de passe maître de moins de 12 caractères (§ 7.1) | — |

Une erreur ne contient jamais de donnée secrète ni de détail utile à un attaquant (pas de
chemin, pas de cause cryptographique). Un code n'est jamais réutilisé.

Le texte montré à l'utilisateur pour chaque refus, dans les cinq langues, est le même pour tous
les clients : `hirzla_core::messages` (ADR 0096 § 1). Un client peut y ajouter un geste qui lui
est propre (une commande à taper), jamais une autre formulation.

### 7.1 Longueur du mot de passe maître

Un nouveau mot de passe maître compte au moins **12 caractères** (`MIN_MASTER_CHARS`, ADR 0097
point 4), c'est-à-dire 12 points de code Unicode après la normalisation NFC que le coffre lui
applique (`format.md`) : un même mot de passe compte pareil quel que soit le clavier. Le noyau
refuse un mot de passe plus court par `PasswordTooShort` à `Init`, `DeviceEnrolFinish`,
`ChangePassword` et `RecoveryUnlock`, avant tout effet : rien n'est créé, le coffre reste
verrouillé, l'inscription en cours est gardée, aucun essai n'est compté. `Unlock` n'est jamais
concerné : un coffre créé avant cette règle s'ouvre avec son mot de passe.

## 8. Journal du noyau

Le noyau écrit une ligne par événement, sur la sortie d'erreur ou dans le fichier `--log`
(créé en `0600` sous Unix) : `ts=<ms depuis l'époque Unix> event=<nom> clé=valeur…`.

Le catalogue est **fermé** et chaque valeur est un nombre, `-` ou un mot fixe : aucun champ ne
peut contenir un texte venu d'un client ou du coffre (ni secret, ni mot de passe, ni titre, ni
identifiant de secret, ni chemin).

| Événement | Champs |
| --- | --- |
| `started` | `pid`, `memory_locked`, `dumps_disabled`, `tracing_blocked` |
| `memory_not_locked` | `limit_kib` (`RLIMIT_MEMLOCK` en vigueur, `-` si inconnue) ; une fois au démarrage, quand la mémoire n'a pas pu être verrouillée (ADR 0054) |
| `listening` | — |
| `connection_accepted` | `pid` |
| `connection_refused` | `pid`, `reason` (`other_user`, `unknown_peer`, `executable_not_allowed`, `busy`, `signature_not_accepted`) |
| `client_signatures` | `required` (`1` ou `0`, ADR 0042), `kind` (`manifeste` ou `systeme`, ADR 0063) |
| `request` | `op`, `result` (`ok` ou nom de l'erreur) |
| `bad_message` | — |
| `vault_created`, `unlocked`, `stopped` | — |
| `unlock_failed` | `failures` |
| `locked` | `reason` (`request`, `inactivity`, `shutdown` ; `policy` : échéance du compte passée ou politique illisible, § 27.4) |
| `auto_type` | `what` (`username`, `password`, `username_and_password`, `other`), `target` (`terminal`, `application`) ; § 18.1 |
| `agent_request` | `op` (nom de l'opération agent), `result` (`ok`, nom de l'erreur ou motif de refus d'une autorisation, § 13) |
| `server_request` | `op` (nom de l'opération du mode Serveur), `result` (`ok` ou nom de l'erreur, § 15) |
| `totp_request` | `op` (`totp_code`, `totp_set`, `totp_clear`, `totp_create`), `result` (`ok` ou nom de l'erreur, § 22) ; jamais un code |
| `vault_refused` | `reason` (`absent`, `unreadable`, `id_mismatch`) : le fichier du coffre n'est pas celui que le noyau a été lancé pour servir (§ 25.3) ; `reason=exists` : un noyau provisoire a trouvé un fichier là où il devait créer un coffre (§ 25.9) ; jamais un identifiant ni un chemin |
| `org_request` | `op` (nom de l'opération 200 à 206), `result` (`ok` ou nom de l'erreur, § 27) |
| `org_policy_applied` | `keys` : ensemble des clés de `Rules` appliquées, en bits (bit `k` pour la clé `k`) ; écrit quand cet ensemble change, jamais une valeur (§ 27.4) |
| `org_alert` | `kind` (code de l'alerte, § 27.1) ; écrit quand l'alerte apparaît |
| `account_expired`, `policy_unreadable`, `policy_locker_pinned`, `policy_locker_confirmed` | — ; jamais d'identifiant de casier ni d'empreinte (§ 27.4) |

Tests : un test parcourt tous les événements et vérifie la forme des valeurs ; les tests de bout
en bout cherchent dans le journal réel le mot de passe maître, les secrets et les titres
utilisés (et toute tranche de 8 caractères de ceux-ci) et échouent s'ils y figurent. Ce journal
technique n'est pas le journal d'audit signé (`hirzla-audit`, étape 12).

## 9. Durcissement du processus

Le noyau se durcit **avant** de lire ses arguments ; la ligne de commande et son processus
d'aide au presse-papiers font de même (au mieux). Chaque mesure est tentée seule, et rapportée
par `Status` et l'événement `started` ; aucune n'arrête le noyau.

| Mesure | Linux | macOS | Windows |
| --- | --- | --- | --- |
| Mémoire verrouillée (hors fichier d'échange) | Limite souple `RLIMIT_MEMLOCK` relevée à la limite dure, puis `mlockall(MCL_CURRENT \| MCL_FUTURE)` **seulement** si la limite est illimitée ou si le processus est root ou détient `CAP_IPC_LOCK` ; sinon « échec », événement `memory_not_locked` et avertissement de `hirzla status` (ADR 0054) | **Impossible** : pas de `mlockall` pour un processus non privilégié. Le fichier d'échange de macOS est chiffré par le système | **Impossible** pour tout le processus : `VirtualLock` ne vaut que par région, et les secrets sont dans le tas commun |
| Vidages mémoire interdits | `prctl(PR_SET_DUMPABLE, 0)` et `RLIMIT_CORE = 0` | `RLIMIT_CORE = 0` | **Partiel** : le DACL du processus retire `PROCESS_VM_READ` aux autres processus de l'utilisateur, ce qui empêche `MiniDumpWriteDump` ; les vidages après plantage configurés par l'administrateur (WER `LocalDumps`) restent possibles |
| Traçage interdit | `PR_SET_DUMPABLE = 0` : `ptrace` et `/proc/<pid>/mem` fermés aux processus du même utilisateur sans `CAP_SYS_PTRACE` | `ptrace(PT_DENY_ATTACH)` | **Partiel** : DACL protégé qui ne laisse à l'utilisateur que `SYNCHRONIZE`, `PROCESS_QUERY_LIMITED_INFORMATION` et `PROCESS_TERMINATE`. Le propriétaire d'un objet peut toujours réécrire son DACL : un processus malveillant de l'utilisateur peut défaire la mesure |

Ce qui reste à la charge du poste, à documenter pour l'exploitant :

- **Linux** : `RLIMIT_MEMLOCK` vaut souvent 8 Mio. Pour obtenir la mémoire verrouillée, lancer le
  noyau avec une limite illimitée (unité systemd utilisateur `LimitMEMLOCK=infinity`, ou limite
  dure seule : le noyau relève lui-même sa limite souple). Sans cela, un fichier d'échange
  chiffré. Verrouiller avec une limite finie ferait échouer les allocations d'Argon2id (64 Mio
  et plus) et arrêterait le noyau : c'est pourquoi la mesure n'est pas tentée. Un verrouillage
  ciblé des seuls tampons du noyau laisserait la plupart des secrets (clés de `hirzla-crypto`,
  tas d'AWS-LC) hors verrou : écarté par l'ADR 0054.
- **macOS** : la protection contre le débogage dépend aussi de la signature : un binaire signé
  avec le *hardened runtime* et sans le droit `get-task-allow` (livraison, étape 7).
- **Windows** : fichier d'échange protégé par BitLocker ; pas de moyen, depuis le processus,
  d'interdire les vidages configurés par un administrateur.

Les appels système correspondants sont dans `hirzla_keystore::platform`, seul crate où
`unsafe` est admis (ADR 0015).

## 10. Versions

- Version actuelle : **24** pour les opérations générales. Le noyau annonce les versions qu'il parle dans `Status` (`[1, 2, 7, 8, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24]`). Les profils agent (version 3, § 14), Serveur (version 4, § 15), Self (versions 5 et 9, § 16), les connexions (version 6, § 17), l'export de casier (version 10, § 19), les dossiers (version 11, § 20) et les méthodes de déverrouillage matérielles (version 12, § 21) ont leurs propres versions et ne sont pas annoncés par `Status`.
- La version 26 porte la liste des clés SSH et la signature (§ 33, ADR 0109, lot 2), puis l'issue d'une demande d'accord (lot 3) : opérations 230 à 232, profil complet seulement. Comme les connexions, elle a sa propre plage et n'est pas annoncée par `Status`. Un noyau plus ancien répond `UnknownOperation` ou `UnsupportedVersion`.
- La version 25 porte les profils (§ 32, ADR 0108) : opérations 220 à 222, profil complet seulement. Comme les connexions, elle a sa propre plage et n'est pas annoncée par `Status`. Un noyau plus ancien répond `UnknownOperation` ou `UnsupportedVersion`.
- La version 24 ajoute `ReadLogins` (23) et les clés d'opérations existantes qui portent ou demandent les autres identifiants d'un secret (§ 31, ADR 0107). Un client n'envoie la version 24 que pour elles ; un noyau plus ancien répond `UnsupportedVersion`, et le client garde l'identifiant principal seul.
- La version 23 porte le déplacement d'un secret vers un autre casier (§ 30, ADR 0103) : opérations 210 et 211. Profil complet seulement. Elle ne change rien aux autres opérations ; un client n'envoie la version 23 que pour ces deux opérations ; un noyau plus ancien répond `UnsupportedVersion` ou `UnknownOperation`, et le client ne propose alors que le déplacement dans un même casier (`SecretMove`, § 20).
- La version 21 ajoute `MatchApp` (20), `FillApp` (21), `ReadApps` (22) et les clés 8 et 9 d'`Update` (§ 29, ADR 0092 § 3). Profil complet seulement. Elle ne change rien aux autres opérations ; un client n'envoie la version 21 que pour ces trois opérations et pour un `Update` qui porte l'une de ces clés ; un noyau plus ancien répond `UnsupportedVersion`, et le client ne propose pas d'enregistrer l'application.
- La version 20 ajoute l'erreur 18 `PasswordTooShort` (§ 7.1, ADR 0097) et aucune opération. Le refus ne dépend pas de la version de la requête : comme les erreurs de la version 18 (§ 27.3), il répond aussi à des opérations plus anciennes (`Init`, version 1 ; `DeviceEnrolFinish`, version 4 ; `ChangePassword` et `RecoveryUnlock`, versions 5 et 9). Un client antérieur l'affiche comme une erreur inconnue ; rien n'est créé ni changé.
- La version 19 ajoute `SaveTargets` (18) et `CreateIn` (19), et les clés 11 et 12 de `PasskeyCreate` (§ 28, HIR-44). Profils complet et navigateur. Elle ne change rien aux autres opérations ; un client n'envoie la version 19 que pour elles ; un noyau plus ancien répond `UnsupportedVersion`.
- La version 18 porte la politique d'organisation (§ 27, ADR 0086, lot A) : opérations 200 à 205, erreurs 200 à 202, action d'accord 5. Profil complet seulement. Elle ne change rien aux autres opérations ; un client n'envoie la version 18 que pour ces opérations ; un noyau plus ancien répond `UnsupportedVersion`, et le client n'affiche pas la politique.
- La version 17 ajoute `VaultErase` (17) (§ 26, ADR 0091). Elle ne change rien aux autres opérations ; dans une requête d'une version antérieure : `UnknownOperation`. Un client n'envoie la version 17 que pour `VaultErase` ; un noyau plus ancien répond `UnsupportedVersion`, et le client dit que ce noyau ne sait pas supprimer un coffre.
- La version 16 ajoute `VaultInfo` (16) (§ 25.4, ADR 0085). Elle ne change rien aux autres opérations ; dans une requête d'une version antérieure : `UnknownOperation`. Un client n'envoie la version 16 que pour `VaultInfo`.
- La version 15 ajoute `ReadSets` (15) et les clés 4 à 7 d'`Update` (§ 24, ADR 0082). Elle ne change rien aux autres opérations. Un client n'envoie un `Update` en version 15 que s'il porte l'une de ces clés ; sinon, en version 1.
- La version 14 porte les clés d'accès (§ 23, ADR 0079) : opérations 180 à 182, erreurs 185 à 187, profils complet **et navigateur**. Elle a sa propre plage et n'est pas annoncée par `Status`.
- La version 13 porte les codes TOTP (§ 22, ADR 0078) : opérations 170 à 173, profil complet seulement. Comme les connexions, elle a sa propre plage et n'est pas annoncée par `Status`. La version 11 est celle des dossiers (§ 20) ; la version 12, celle des méthodes de déverrouillage matérielles (§ 21).
- La version 9 ajoute au mode Self la clé 4 (fichier clé) d'`ImportKdbx` (§ 16.3, ADR 0025). Elle ne change rien d'autre : toute opération Self est acceptée en version 5 ou 9, et la réponse porte la version de la requête. Un client n'envoie la version 9 que pour un import avec fichier clé ; un noyau plus ancien répond `UnsupportedVersion` avec `{2: [5]}`.
- La version 11 ajoute les opérations de dossiers 150 à 155 (§ 20, ADR 0076). Elle ne change rien aux autres opérations.
- La version 8 ajoute `ShowApp` (130) et `AppPoll` (131) (§ 18, ADR 0071), puis `AutoTyped` (132) (§ 18.1, ADR 0072). Elle ne change rien aux autres opérations ; dans une requête d'une version antérieure : `UnknownOperation`.
- La version 7 ajoute `GenerateWith` (14, § 6.2, ADR 0068). Elle ne change rien aux opérations 1 à 13. `GenerateWith` dans une requête v1 ou v2 : `UnknownOperation`. Un client l'envoie en version 7 et continue d'envoyer les autres opérations dans leur plus petite version.
- La version 2 ajoute `Match` (12), `Fill` (13), le type « origine » et les profils de client
  (§ 3.1). Elle ne change rien aux opérations 1 à 11 : une requête v1 reçoit la même réponse
  qu'avant, portant `v = 1`. Un client envoie chaque requête avec **la plus petite version qui
  connaît son opération** (1 pour les opérations 1 à 11, 2 pour 12 et 13) : un client récent
  parle donc encore à un noyau v1 pour tout ce qui existait.
- `Match` ou `Fill` dans une requête v1 : `UnknownOperation`.
- Une requête d'une autre version reçoit `UnsupportedVersion` avec la liste des versions
  acceptées.
- Le décodage refuse toute clé inconnue : **ajouter une clé, une opération ou un code d'erreur
  exige une nouvelle version** du protocole, spécifiée ici avant d'être codée. Un noyau peut
  parler plusieurs versions à la fois.

## 11. La ligne de commande `hirzla`

| Commande | Requêtes |
| --- | --- |
| `init` | `Status`, `Init` (mot de passe demandé deux fois) |
| `unlock` | `Status`, `Unlock`, `Status` |
| `lock` | `Lock` |
| `ls [RECHERCHE] [--corbeille]` | `List` |
| `get NOM \| --id ID [--champ C] [--stdout]` | `List` (résolution), `Read`, `Status` |
| `set NOM [--identifiant U] [--url U]… [--tag T]… [--note] [--generer [N]]` | `List`, (`Generate`), `Create` ou `Update` |
| `set NOM [--url U]… [--tag T]… [--retirer-url U]… [--retirer-tag T]…` (secret existant, v15 ; sans `--identifiant` ni `--generer`, la valeur n'est pas redemandée) | `List`, `ReadSets`, `Update` |
| `get NOM --champ identifiants`, `set NOM [--autre-identifiant U]… [--retirer-identifiant U]…` (v24, § 31) | `List`, `ReadLogins`, `Update` |
| `rm NOM \| --id ID [--purger]` | `List`, `Delete` |
| `gen [TAILLE] [--mode M \| --profil P] [réglages] [--stdout]` | `GenerateWith`, `Status` |
| `status`, `stop` | `Status` ; `Shutdown` |
| `coffres [liste \| ajouter \| renommer \| defaut \| retirer]` (v16) | registre des coffres ; `Status`, `VaultInfo`, `Shutdown` (§ 25.6) |

Toute commande s'adresse à **un** coffre : celui de `--coffre ALIAS` (ou `HIRZLA_COFFRE`),
sinon le coffre par défaut du registre (§ 25.5). `--socket` et `--vault` gardent leur sens
et ne passent pas par le registre.

Les commandes du mode Serveur sont au § 15.6, celles du mode Self (historique, corbeille,
import KeePass, mot de passe, réglages, recouvrement) au § 16.5, celles des connexions SSH et
RDP au § 17.5, celles des méthodes de déverrouillage matérielles au § 21.5, celle des codes
TOTP au § 22.5.

- **Aucune clé** dans la ligne de commande ; elle ne garde un secret que le temps de le
  transmettre, dans un tampon effacé.
- **Aucun secret en argument** ni en variable d'environnement. Le mot de passe maître et les
  valeurs se tapent sans écho (`/dev/tty` sous Unix, `CONIN$` sous Windows) quand l'entrée
  standard est un terminal ; sinon ils se lisent sur l'entrée standard (première ligne ; tout
  le flux pour une note), octet par octet, sans tampon intermédiaire.
- **`get`** et **`gen`** écrivent la valeur sur la sortie standard **seulement si elle n'est pas
  un terminal**, ou avec `--stdout`. Sinon, la valeur est copiée dans le presse-papiers par un
  processus d'aide détaché (ADR 0016), marquée pour rester hors des historiques et de la
  synchronisation, et effacée après `clipboard_clear_s` secondes (30 par défaut) si le
  presse-papiers la contient encore. Sans presse-papiers disponible, la commande échoue et
  invite à utiliser `--stdout`.
- **`gen`** — modes `caracteres` (défaut : 24 caractères, quatre familles, une de chaque au
  moins), `phrase` (6 mots), `prononcable` (9 syllabes), `pin` (6 chiffres), `modele`
  (`--modele MODELE`). Réglages : `--sans-minuscules`, `--sans-majuscules`, `--sans-chiffres`,
  `--sans-symboles`, `--min MIN,MAJ,CHIFFRES,SYMBOLES`, `--symboles LISTE`, `--exclure LISTE`,
  `--sans-ambigus`, `--memes-touches`, `--sans-repetition`, `--lettre-en-tete`, `--sans-suite`,
  `--separateur C`, `--majuscule`, `--chiffres N`. `--profil` prend un profil intégré et
  exclut tout autre réglage. Une option hors de son mode est une erreur d'usage. L'entropie
  s'écrit sur la **sortie d'erreur** (`Entropie : 145,1 bits (72,5 face à une recherche
  quantique).`), pour que la sortie standard ne porte que la valeur.
- `init`, `unlock` et `gen` **démarrent le noyau** s'il ne tourne pas (`hirzla-core` à côté de
  `hirzla`, détaché du terminal). Les autres commandes ne le démarrent pas.
- `--id` attend au moins 4 chiffres hexadécimaux du début de l'identifiant affiché par `ls`.
- Codes de sortie : 0 succès, 1 refus ou erreur, 2 usage.

## 12. L'hôte de messagerie native `hirzla-native-host`

Client du noyau au profil navigateur (§ 3.1), lancé par le navigateur à chaque message de
l'extension. Il traduit le JSON de la messagerie native en requêtes de cette API ; il ne
détient aucune clé, ne garde aucun état entre deux lancements et n'écrit aucun journal. Son
protocole JSON, ses refus et son installation sont décrits dans `apps/extension/README.md` ;
l'encodage JSON par l'ADR 0027 (accepté).

- Il se connecte au noyau `hirzla-core` situé à côté de lui (aucune variable ne change ce
  chemin), au point de connexion par défaut (ou `HIRZLA_SOCKET`), vérifie le noyau (§ 3.2), fait un aller-retour
  `Status` accepté, **puis seulement** durcit son processus (comme la ligne de commande : un
  processus non vidable masque son exécutable au noyau sous Linux).
- Il ne démarre pas le noyau et n'ouvre pas le coffre : verrouillé, il répond `locked` et
  l'extension invite à ouvrir le coffre avec l'application ou `hirzla unlock`.
- Il revérifie lui-même la forme de l'origine (§ 6.1) avant de la transmettre.
- Il lit et écrit ses messages sans les tampons de la bibliothèque standard (qui ne sont
  jamais effacés), dans des tampons effacés à leur libération.

## 13. L'application de poste `hirzla-desktop`

Décisions : ADR 0024. Code : `apps/desktop`.

- Client du noyau comme la ligne de commande, autorisé par son nom (`hirzla-desktop`, dans
  `DEFAULT_CLIENTS`) à côté de `hirzla-core`. Elle démarre le noyau s'il ne tourne pas.
- Elle se durcit après le premier `Status` accepté (sous Linux, un processus non vidable
  masque son exécutable au noyau), sans verrouiller sa mémoire (`mlockall` épinglerait
  l'espace réservé par le moteur web), puis garde une seule connexion, sondée par `Status`
  toutes les trois secondes. Une connexion perdue après ce durcissement ne peut pas être
  rouverte sous Linux : l'application demande alors à être redémarrée.
- Requêtes : `Status` (sondage), `Init` (sans paramètres : calibrage par le noyau ; mot de
  passe d'au moins 12 caractères, § 7.1), `Unlock`, `Lock`, `List`, `Read`
  (révélation d'un champ, ou copie faite par le processus Rust sans passer par la vue web),
  `Create`, `Update`, `Delete`, `Generate`. Un `Create` par ligne pour l'import CSV.
- Adresses et étiquettes (§ 24) : le formulaire de modification lit `ReadSets` et envoie la
  différence avec la saisie dans les clés 4 à 7 du même `Update` que les champs.
- Mode Self (§ 16) : `GetSettings`, `SetSettings`, `ChangePassword`, `RestoreSecret`,
  `History`, `ReadVersion` (révélation ou copie), `RestoreVersion`, `RecoveryStatus` (aussi sur
  l'écran de déverrouillage), `RecoveryCreate`, `RecoveryUnlock`, `RecoveryRemove`,
  `ImportKdbx`. La fiche d'un mot de passe, d'une note ou d'une clé SSH lit `History` pour
  savoir quels champs la version actuelle contient (numéros des champs, § 16.2, jamais une
  valeur) : un champ facultatif absent (notes, phrase de passe) n'est pas affiché, un champ
  principal absent est marqué « Vide », sans bouton de révélation ni de copie. Si `History`
  est refusé, la fiche affiche tous les champs comme avant. Le formulaire de modification
  s'en sert aussi (et de `has_password`, `has_notes` pour une connexion) pour proposer
  « Effacer le mot de passe actuel » et « Effacer les notes actuelles » : le champ part alors
  dans les champs à effacer d'`Update` (§ 6, clé 3). Aucun changement du protocole.
  La base KeePass et les parts sont choisies par le sélecteur du système, ouvert
  par le processus Rust ; la vue web ne reçoit que leurs noms, et les parts vont du noyau au
  dossier choisi (`0600`, sans en remplacer) sans passer par elle.
- Méthodes de déverrouillage (§ 21) : `UnlockMethods` (écran de déverrouillage et Réglages ›
  Déverrouillage), `EnrollMethod`, `UnlockWithMethod`, `RemoveMethod`. L'écran de
  déverrouillage propose la première méthode matérielle utilisable au-dessus du mot de passe
  maître ; le geste n'est lancé que sur demande. Seule `UnlockMethods` est renvoyée sur une
  nouvelle connexion : un geste n'est jamais demandé deux fois.
- Export de casier (§ 19) : `LockerExport` et `LockerImport`, depuis les réglages. Le fichier
  est choisi par le sélecteur du système ; la vue web reçoit son nom, les nombres du compte
  rendu et, une fois, la phrase de passe tirée, que le bouton « Copier » copie par le processus
  Rust.
- Sous Linux, elle écoute logind (`PrepareForSleep`, `Lock` et `LockedHint` de sa session) et
  `ActiveChanged` de l'économiseur d'écran sur D-Bus, et envoie `SystemEvent` (ADR 0033).
- Elle verrouille le coffre (`Lock`) et efface sa copie du presse-papiers quand elle
  s'arrête (« Quitter »). **Fermer sa fenêtre ne l'arrête plus** quand elle tient une icône
  dans la zone de notification (§ 18, ADR 0071) : la fenêtre est masquée, sa page rechargée,
  la copie du presse-papiers effacée, et le coffre reste ouvert jusqu'à l'un des
  verrouillages du noyau (inactivité, veille, session) ou à « Verrouiller ». Sans zone de
  notification, ou préférence désactivée, fermer la fenêtre arrête l'application.
- **Recherche rapide** (ADR 0105), désactivée par défaut : un raccourci du système montre la
  même fenêtre en petit format. Aucun message ne s'ajoute à cette API : elle emploie `List`,
  `Read` et le déverrouillage existants, et l'affichage seul n'envoie rien de plus qu'une
  ouverture de la fenêtre. La masquer recharge la page et oublie tout, **sauf la copie du
  presse-papiers**, qui garde son délai et que le verrouillage et « Quitter » effacent.
- Saisie dans une autre application (§ 18.1, ADR 0072) : elle lit le champ par `Read`, le tape
  elle-même dans la fenêtre au premier plan, puis envoie `AutoTyped`. La vue web ne reçoit que
  le nom de l'application cible. La liste « Ne plus m'avertir » est dans son fichier de
  préférences local, hors du coffre.
- Codes TOTP (§ 22) : `TotpCode` pour la fiche d'un secret qui porte un TOTP (à l'ouverture,
  puis à chaque fin de période), `TotpCode` et copie par le processus Rust pour « Copier le
  code TOTP », `TotpSet` et `TotpClear` depuis le formulaire de modification, `TotpCreate`
  pour le type « Code TOTP » et `TotpSet` après le `Create` d'un mot de passe saisi avec un
  TOTP. La fiche sait qu'un secret porte un TOTP par `History` (champ 12).
- Elle envoie `AppPoll` (§ 18) toutes les deux secondes, et `ShowApp` à son démarrage : si
  une autre instance écoute, elle s'arrête aussitôt.

## 14. Points ouverts

Décisions prises seul pendant cette étape, à confirmer :

1. **Encodage CBOR** pour l'API locale, plutôt que JSON : même profil et même code de
   validation que le format du coffre (`hirzla_vault::cbor`), aucune dépendance nouvelle.
   L'hôte de messagerie native de l'extension (étape 8) traduira le JSON du navigateur.
2. ~~**Liste d'autorisation par chemin d'exécutable**, sans vérification de signature de
   code~~ : signature du client ajoutée par l'ADR 0042 (§ 3.1). Reste à faire : le client
   vérifie encore le noyau par son seul chemin (§ 3.2).
3. **Frein du déverrouillage** en mémoire du noyau (3 essais libres, puis 1 s doublée jusqu'à
   300 s) : perdu au redémarrage du noyau.
4. **`auto_lock_s = 0`** traité comme la valeur par défaut, et non comme « jamais ».
5. ~~Verrouillage automatique non déclenché par la mise en veille ni par le verrouillage de
   la session~~ : tranché par l'ADR 0033 et la version 5 (§ 16, `SystemEvent`).
6. **Pas de gestion de `SIGTERM`** (elle demanderait du code `unsafe` ou une dépendance) : un
   noyau tué ne supprime pas sa socket, retirée au démarrage suivant ; sa mémoire est rendue
   au système sans effacement explicite.
7. **Une seule requête à la fois par connexion**, pas de multiplexage ni de notification
   poussée (l'interface sondera `Status`).
8. **Calibrage d'Argon2id** visant 1 s et 1 Gio au plus à la création du coffre.
9. **Profil navigateur** (v2, ADR 0026) : décidé par le chemin de l'exécutable, comme la
   liste d'autorisation, avec les mêmes limites (§ 3.3).
10. **`Match` et `Fill` en `https` seulement** et sans port : un site interne en `http` ne
    peut pas être rempli par l'extension. Garder le schéma et le port dans l'index demanderait
    un changement de format.

## 14. Profil agent (version 3)

Le noyau d'un agent Hornn (`docs/integration-hornn.md`) parle en plus la **version 3**, qui ne
contient que les opérations du membre machine. Codes : opérations **20 à 29** (12 et 13 sont pris
par la version 2 de l'extension, 14 à 19 restent libres pour l'application de poste), erreurs
**30 à 39**. Le noyau n'active ce profil qu'avec `--hornn-issuer HEX --hornn-key FICHIER`
(l'identifiant du locataire Hornn sur 32 chiffres hexadécimaux, et sa clé hybride de
vérification de 2 691 octets bruts). Sans ces options, une requête de code 20 à 29 reçoit
`UnknownOperation`.

### 14.1 Aiguillage

Mêmes trames, même profil CBOR, même décodage strict (§ 4, § 5). Une trame dont la clé 3 vaut 20
à 29 va au profil agent ; elle doit porter `v = 3`, sinon `UnsupportedVersion` avec `{2: [3]}`.
Les réponses portent `v = 3`. Toute autre trame suit les § 5 à 7, inchangés.

### 14.2 Opérations

| Code | Nom | Arguments | Résultat |
| --- | --- | --- | --- |
| 20 | `AgentStatus` | — | `{1: inscrit (bool), 2?: membre, 3?: appareil, 4: [casier], 5: émetteur Hornn, 6: démarrage du noyau (ms)}` ; 2 et 3 présents si et seulement si inscrit |
| 21 | `AgentEnrol` | — | `{1: enrôlement bstr (CBOR {1: MemberKeys, 2: DeviceCert}), 2: code de contrôle tstr(20)}` |
| 22 | `AgentJoin` | `{1: casier, 2?: bstr(48) op_id de la LockerCreate}` | — |
| 23 | `AgentIngest` | `{1: casier, 2: [bstr opération] (≤ 1 024, chacune ≤ 2 Mio)}` | `{1: nouvelles, 2: déjà connues}` |
| 24 | `AgentOutbox` | `{1: casier}` | `{1: [{1: op_id bstr(48), 2: opération bstr}]}` |
| 25 | `AgentAck` | `{1: casier, 2: [op_id bstr(48)]}` | — |
| 26 | `SessionOpen` | `{1: autorisation signée bstr (≤ 8 Kio)}` | `{1: {champ: tstr}, 2: [URL tstr], 3: [hôte tstr]}` |
| 27 | `Rotate` | `{1: autorisation signée bstr (≤ 8 Kio)}` | `{1: op_id bstr(48) de la SecretPut publiée, 2: confirmée (bool)}` |

- `AgentEnrol` est refusé (`AlreadyEnrolled`) si la machine a déjà son identité ; toutes les
  autres opérations sauf `AgentStatus` exigent l'identité (`NotEnrolled`).
- `SessionOpen` rend **seulement** les champs nommés par l'autorisation (10, 11, 22) et les URL et
  hôtes du secret, qui ne sont pas secrets. C'est la seule réponse du profil qui porte un secret.
- `Rotate` répond `Unsupported` tant qu'aucun transport de rotation n'est configuré (ADR 0030).

### 14.3 Erreurs

| Code | Nom | Sens | Détails |
| --- | --- | --- | --- |
| 30 | `NotEnrolled` | La machine n'a pas d'identité | — |
| 31 | `AlreadyEnrolled` | La machine a déjà une identité | — |
| 32 | `GrantRefused` | Autorisation refusée | `{1: motif}` |
| 33 | `TransportRefused` | La cible a refusé le changement ; rien n'est publié | — |
| 34 | `PublishPending` | Changé sur la cible, publication en attente | — |
| 35 | `UnknownLocker` | Casier non servi par l'agent | — |

Les codes généraux 1, 2, 3, 11, 13, 14 et 17 gardent leur sens. Motifs de `GrantRefused` (on
peut les donner à la gateway, qui est le client légitime ; ils ne contiennent rien de
l'autorisation) :

| Motif | Nom | Sens |
| --- | --- | --- |
| 1 | `malformed` | Mal formée, ou objet différent de l'opération |
| 2 | `bad_signature` | Signature hybride invalide (l'une ou l'autre moitié) |
| 3 | `wrong_issuer` | Autre instance Hornn que celle épinglée |
| 4 | `wrong_agent` | Destinée à un autre membre ou appareil |
| 5 | `not_yet_valid` | Émise dans le futur au-delà de 5 s |
| 6 | `expired` | Expirée (tolérance 5 s) |
| 7 | `lifetime` | Durée de vie nulle ou supérieure à 60 s |
| 8 | `before_start` | Émise avant le démarrage du noyau augmenté de la tolérance (5 s) |
| 9 | `replayed` | Déjà utilisée |
| 10 | `guard_full` | Trop d'autorisations vivantes en mémoire |
| 11 | `requester` | Le demandeur n'a pas de rôle qui permet l'usage |
| 12 | `agent_role` | Le rôle de la machine ne le permet pas, ou elle a pu être retirée |
| 13 | `unknown` | Casier ou secret inconnu ou inutilisable |

### 14.4 Points ouverts

1. `Status` (§ 6) n'annonce pas la version 3 : un client du profil agent la découvre par
   `AgentStatus`.
2. Les opérations 20 à 27 sont ouvertes à tout client du profil complet (§ 3.1) et refusées
   au profil navigateur (`Unauthorized`). Un profil « agent » qui les réserverait à
   l'exécutable de la gateway reste à ajouter.

## 15. Mode Serveur (version 4)

Décisions : ADR 0032 (accepté). Le noyau parle en plus la **version 4**, qui porte les
opérations du mode Serveur : rattachement à un serveur `hirzlad`, synchronisation, casiers
partagés, rôles, accords, quarantaine, révocation d'un appareil, noms affichés et courrier
scellé des demandes d'accord. Codes : opérations **40 à 49**, **90 à 99** (ADR 0044, 0045,
0059) et **120 à 129** (ADR 0069, 0070),
erreurs **40 à 49**, **90 à 99** et **120 à 129** (réservées). Toutes exigent un coffre
ouvert (`Locked` sinon, `NoVault` sans coffre). Le noyau n'ouvre une connexion réseau que
pendant les opérations marquées « réseau », et seulement vers le serveur rattaché (règle 7).

### 15.1 Aiguillage

Mêmes trames, même profil CBOR, même décodage strict (§ 4, § 5). Une trame dont la clé 3 vaut
40 à 49, 90 à 99 ou 120 à 129 va au profil Serveur ; elle doit porter `v = 4`, sinon `UnsupportedVersion` avec
`{2: [4]}`. Les réponses portent `v = 4`. Ces opérations sont refusées au profil navigateur
(`Unauthorized`). `Status` (§ 6) n'annonce pas la version 4 : un client la découvre par
`ServerStatus`.

### 15.2 Types

| Nom | Encodage |
| --- | --- |
| Adresse du serveur | `tstr` (≤ 2 048 octets) `hirzla://hôte[:port]`, port 7443 par défaut ; hôte : nom DNS ou adresse IP (IPv6 entre crochets) ; ni chemin, ni requête, ni identifiant |
| AC du site | `bstr` (≤ 64 Kio), certificats PEM : l'AC qui signe le certificat TLS du serveur |
| Empreinte | `tstr(20)`, `format.md` § 3.1 : 20 premiers caractères de `base32(key_id(clé))`, majuscules ; à la saisie, le noyau accepte minuscules, espaces et tirets et les retire avant de comparer |
| Membre | `bstr(16)` |
| Rôle | `uint`, codes de `sync-protocol.md` § 7.1 (1 `Owner` … 6 `Auditor`) |
| État d'un casier | `{1: casier, 2?: nom tstr, 3?: rôle uint, 4: curseur uint, 5: à envoyer uint, 6: en attente uint, 7: en quarantaine uint, 8: accès bool, 9: gelé bool}` ; 2 absent si le nom n'est pas encore lisible, 3 absent si le membre n'y a pas de rôle ; 9 : écritures gelées par une révocation retenue (ADR 0045) |
| État du registre | `{1: suspect bool, 2: entrées uint, 3?: motif uint, 4: [alerte]}` (ADR 0041) ; 3 présent si et seulement si 1 vaut `true` : 1 racine différente, 2 tête plus petite, 3 règle R1 à R5 violée, 4 tête d'un pair incohérente, 5 tête d'un pair non servie, 6 entrée d'une preuve différente (`transparence.md` § 6.7) |
| Alerte | `{1: type uint, 2?: rang uint, 3?: appareil bstr(16), 4?: casier bstr(16)}` : 1 clé de membre usurpée, 2 appareil inconnu inscrit à votre nom, 3 révocation inconnue (`transparence.md` § 6.4) ; 4 révocation retenue, 5 révocation non inscrite, 6 inscription retenue, 7 opération retenue (ADR 0045, § 6.4 et § 6.5) ; 8 nom affiché inconnu inscrit à votre nom (ADR 0069) ; 2 présent pour les types 1 à 4 et 8, 3 pour les types 2, 3 et 6, 4 pour les types 4, 5 et 7 ; au plus 4 096 alertes |
| Action d'accord | `uint` : 1 retrait d'un `Owner`, 2 changement de rôle d'un `Owner`, 3 changement du quorum (`sync-protocol.md` § 7.7) |
| Demande, accord, lien | `tstr` (≤ 96 Kio) dans l'enveloppe texte de `sync-protocol.md` § 11.10 : `hirzla-demande:…`, `hirzla-accord:…`, `hirzla-invitation:…` ; les blancs sont retirés avant le décodage |
| État d'une demande | `{1: request_id bstr(16), 2: casier, 3: action, 4?: cible, 5?: détail uint, 6: [membre], 7: requis uint, 8: demande tstr, 9: créée uint (ms), 10?: envoyée uint (ms), 11: [membre], 12: en attente d'envoi uint}` ; 6 : membres comptés (l'initiateur d'abord, puis les approbateurs) ; 7 : quorum en vigueur ; 4 et 5 comme dans la demande ; 10 : dernier `QuorumSend` ; 11 : propriétaires qui ont refusé ; 12 : paquets de cette demande pas encore remis au serveur (ADR 0070) |
| Demande reçue | `{1: request_id, 2: casier, 3?: nom tstr, 4: action, 5?: cible, 6?: empreinte de la cible, 7?: nom affiché de la cible, 8: empreinte de la cible comparée bool, 9?: détail uint, 10: initiateur, 11?: empreinte de l'initiateur, 12?: nom affiché de l'initiateur, 13: empreinte de l'initiateur comparée bool, 14: peut signer bool, 15: requis uint, 16: reçue uint (ms), 17: demande tstr}` (ADR 0070) |
| Opération en quarantaine | `{1: op_id bstr(48), 2: membre, 3: appareil bstr(16), 4: cause uint (1 retrait concurrent, 2 bifurcation), 5: classe uint (1 donnée, 2 contrôle), 6?: heure annoncée uint, 7?: titre tstr, 8?: secret bstr(16), 9: reçue uint, 10: échéance uint}` ; 6 à 8 pour une donnée lisible ; 9 et 10 en millisecondes (réception locale, rejet automatique) |
| Nom affiché | `tstr` (≤ 64 octets), valide selon `format.md` § 3.7 ; dans une réponse, présent seulement si le membre en a un et si le noyau l'a vérifié (§ 15.9) : jamais vide, jamais « non vérifié » |
| Refus | `uint`, pourquoi le rôle du membre courant ne permet pas une action (ADR 0041) : 1 rôle insuffisant, 2 quorum de propriétaires requis, 3 dernier propriétaire, 4 accès au casier retiré par le serveur |

### 15.3 Opérations

| Code | Nom | Réseau | Arguments | Résultat |
| --- | --- | --- | --- | --- |
| 40 | `ServerStatus` | non | — | `{1: rattaché bool, 2?: adresse, 3?: server_id bstr(16), 4?: empreinte, 5?: vérifiée bool, 6: [état d'un casier], 7?: dernière synchronisation uint, 8?: état du registre}` ; 2 à 5 et 8 présents si et seulement si rattaché ; 7 en millisecondes depuis 1970, absent sans synchronisation réussie depuis l'ouverture du coffre |
| 41 | `ServerIdentity` | non | — | `{1: MemberKeys bstr (CBOR, format § 3.1), 2: empreinte du membre, 3: appareil bstr(16), 4: code de contrôle de l'appareil tstr(20), 5?: nom affiché}` |
| 42 | `ServerJoin` | oui | `{1: adresse, 2: AC du site, 3?: empreinte attendue}` ou `{4: lien d'invitation}` (ADR 0046) | `{1: server_id, 2: empreinte, 3: vérifiée bool, 4: compte reconnu bool}` |
| 43 | `ServerConfirm` | oui | `{1: empreinte}` | `{1: compte reconnu bool}` |
| 44 | `ServerSync` | oui | — | `{1: [{1: casier, 2: reçues uint, 3: envoyées uint, 4: refusées uint, 5: accès bool}]}` |
| 45 | `SharedLockerCreate` | oui | `{1: nom tstr (1 à 256 octets)}` | `{1: casier}` |
| 46 | `RoleGrant` | oui | `{1: casier, 2: membre, 3: rôle, 4?: empreinte attendue du membre}` | `{1: empreinte du membre, 2: appareils uint, 3?: nom affiché}` |
| 47 | `RoleRevoke` | oui | `{1: casier, 2: membre}` | — |
| 48 | `LockerMembers` | non | `{1: casier}` | `{1: [{1: membre, 2: rôle, 3: appareils uint, 4: empreinte, 5: inscription prouvée bool, 6: [rôle], 7?: refus, 8?: refus, 9?: nom affiché, 10: empreinte comparée bool}], 2: membre courant, 3: [rôle], 4?: refus, 5?: quorum uint}` ; 5 absent tant que l'état d'autorisation n'est pas connu |
| 49 | `DeviceRevoke` | oui | `{1: appareil bstr(16)}` | `{1: casiers uint}` (ADR 0059) |

Détails :

1. **`ServerStatus`** — l'annexe du mode Serveur (`format.md` § 15) telle que le noyau l'a
   chargée à l'ouverture du coffre. « À envoyer » : opérations locales pas encore accusées par
   le serveur ; « en attente » et « en quarantaine » : statuts 0 et 2 de `format.md` § 5.2.
   « Accès » vaut `false` quand le serveur a refusé le casier (code 4 : membre retiré).
   - « Dernière synchronisation » (clé 7, ADR 0041) : l'heure murale de la fin de la dernière
     `ServerSync` réussie depuis l'ouverture du coffre. Elle n'est pas enregistrée : après un
     verrouillage, elle est absente jusqu'à la synchronisation suivante.
   - « État du registre » (clé 8, ADR 0040 et 0041) : le registre de transparence local tel
     que le noyau le tient, mis à jour à chaque `ServerSync`, `SharedLockerCreate`, `RoleGrant`
     et `RoleRevoke`. « Suspect » : le registre a été prouvé incohérent (`transparence.md`
     § 6.7) ; le noyau refuse alors toute attribution et toute enveloppe pour un tiers
     (`KeyLogRejected`) et le reste après un redémarrage. « Entrées » : leur nombre local.
     Les alertes portent sur les clés du membre du poste (§ 6.4) ; elles sont gardées dans
     l'annexe et rendues à chaque `ServerStatus`, sans opération pour les effacer : une
     alerte est une preuve à transmettre à l'administrateur, pas une notification.
2. **`ServerIdentity`** — données publiques à remettre à l'administrateur du serveur, qui crée
   le compte à partir de la `MemberKeys` (ADR 0028, point 8). Aucune clé privée.
3. **`ServerJoin`** — `AlreadyJoined` si un serveur est déjà rattaché. Le noyau ouvre TLS 1.3
   (groupe hybride seul, ALPN `hirzla/1`, certificat vérifié par l'AC fournie), envoie `Hello`,
   vérifie la signature du serveur sur la transcription liée à l'exportateur TLS (§ 11.3).
   - Avec une empreinte attendue : différente de celle de la clé reçue, `FingerprintMismatch`,
     la session est coupée **avant** `Auth` et rien n'est enregistré. Égale : la clé est
     épinglée comme vérifiée, puis le noyau s'authentifie en présentant le certificat de
     l'appareil (inscription au premier contact). « Compte reconnu » dit si `Auth` a été
     accepté.
   - Sans empreinte : `Hello` seulement, clé épinglée **non vérifiée**, « compte reconnu » à
     `false`. L'interface affiche l'empreinte pour une comparaison hors bande.
   - **Lien d'invitation** (clé 4, seule) : décodé selon `sync-protocol.md` § 11.10 puis traité
     comme adresse, AC et empreinte attendue. Mal formé, altéré (contrôle faux), sans
     empreinte ou d'une version inconnue : `InvitationInvalid`, rien n'est contacté.
   - Adresse ou AC invalides : `InvalidInput`. Serveur injoignable, TLS refusé, signature du
     serveur fausse : `ServerUnreachable` ; refus du serveur avec un code : `ServerRefused`.
4. **`ServerConfirm`** — `NotJoined` sans serveur. Empreinte différente de la clé épinglée :
   `FingerprintMismatch` (rien ne change). Égale : la clé devient vérifiée, puis le noyau tente
   `Auth` comme ci-dessus.
5. **`ServerSync`** — `ServerUnverified` tant que l'empreinte n'est pas vérifiée. Ouvre une
   session (clé épinglée exigée ; toute autre clé : `ServerUnreachable`, rien n'est envoyé),
   rejoint les casiers que `AuthOk` liste et que le poste ne connaît pas, puis pour chaque
   casier : `Pull` jusqu'au bout, réémission des opérations locales devenues périmées (§ 5 de
   `sync-protocol.md`), `Push`, rescellement après rotation (§ 8.4). Un casier refusé
   (code 4) est marqué « accès perdu » sans faire échouer les autres. `Auth` refusé :
   `ServerRefused`.
6. **`SharedLockerCreate`** — crée le casier (`LockerCreate` avec la preuve d'inscription du
   membre, puis ses métadonnées), le pousse et l'ajoute à l'annexe.
7. **`RoleGrant`** — membre absent du casier : le noyau demande sa clé, ses appareils et leur
   preuve d'inscription au serveur (`GetMemberKeys`), vérifie la preuve avec la clé épinglée
   (`transparence.md` § 6.2 ; échec : `KeyLogRejected`), compare l'empreinte attendue si elle
   est donnée (`FingerprintMismatch`), puis émet le `Grant` avec la preuve et le pousse. Membre
   déjà présent : changement de rôle, sans nouvelle clé. Membre inconnu du serveur :
   `UnknownMember`. Droit insuffisant selon `roles.md` (contrôle local par `hirzla-access`
   avant toute émission) ou action qui exige un quorum : `Forbidden`. Passage d'un rôle lecteur
   à un rôle non lecteur : `InvalidInput` (`sync-protocol.md` § 7.3). Casier inconnu ou
   personnel : `NotFound`.
8. **`RoleRevoke`** — émet le `Revoke` (nouvelle époque pour les lecteurs restants) et le
   pousse. Mêmes refus que `RoleGrant` ; membre sans rôle : `NotFound`.
9. **`LockerMembers`** — l'état d'autorisation de la réplique locale (`hirzla-access`) :
   membres titulaires d'un rôle, nombre d'appareils actifs, empreinte, et si leur `Grant` (ou
   la `LockerCreate`) porte une preuve d'inscription vérifiée.
   Pour que l'interface n'offre que ce qui sera accepté (ADR 0041), le noyau y joint ce que le
   **membre courant** (clé 2) peut faire, calculé par le même contrôle que `RoleGrant` et
   `RoleRevoke` (`hirzla-access`, sans accord joint) :
   - clé 3 : les rôles qu'il peut attribuer à un nouveau membre ; vide, la clé 4 dit pourquoi ;
   - clé 6 de chaque membre : les rôles vers lesquels il peut changer le sien (jamais le rôle
     actuel ; jamais un rôle non lecteur pour un lecteur, `sync-protocol.md` § 7.3) ; vide, la
     clé 7 dit pourquoi ;
   - clé 8 de chaque membre : présente si le membre courant ne peut pas le retirer, avec le
     motif ; absente, le retrait est permis (se retirer soi-même compris).

   Ce n'est qu'une indication : `RoleGrant` et `RoleRevoke` refont le contrôle avant d'émettre.
   Un casier dont le serveur a retiré l'accès donne le motif 4 partout.
10. **`DeviceRevoke`** (ADR 0059) — révoque un **autre appareil du membre**, depuis un appareil
    de certification : la réponse à l'alerte 2 « appareil inconnu inscrit à votre nom », ou à
    un appareil perdu ou volé retrouvé dans `MemberDevices` (§ 15.11). La
    clé du membre signe la `DeviceRevocation` (`format.md` § 3.6) à l'intérieur du coffre ; le
    noyau émet une `DeviceRemove` (nouvelle époque, `sync-protocol.md` § 9.7) dans chaque
    casier tenu ici que le serveur sert encore, où le membre a un rôle et où l'appareil est
    actif, et la pousse ; puis il relit le registre, où la révocation est attendue (pas
    d'alerte 3). Résultat : le nombre de casiers où la révocation a été émise. Refus, dans cet
    ordre : `NotJoined` ; `NotFound` pour l'appareil du poste, un appareil inconnu du poste ou
    d'un autre membre ; `AlreadyRevoked` si l'appareil est déjà révoqué (registre local ou
    casier tenu ici) ; `Forbidden` si le poste n'a pas la clé du membre (pas un appareil de
    certification) ; `KeyLogRejected` si le registre est suspect ; `LockerFrozen` si tous les
    casiers porteurs sont gelés (un casier gelé parmi d'autres est laissé de côté).
    Si **aucun casier tenu ici ne porte l'appareil** (cas courant d'un appareil pirate qui n'a
    encore reçu aucune clé), le noyau dépose la révocation au registre par `PostRevocation`
    (`transparence.md` § 4, ADR 0066) et rend `{1: 0}` ; un serveur qui ne connaît pas ce
    message donne `Unsupported`, et rien n'est inscrit.

Une opération réseau qui a déjà émis puis perd la connexion garde l'opération dans la réplique
et l'annexe : elle part à la synchronisation suivante (« à envoyer » de `ServerStatus`).

### 15.4 Casiers partagés dans les opérations 5 à 9

Quand un serveur est rattaché, `List`, `Read`, `Create`, `Update` et `Delete` servent aussi les
casiers partagés, sans changer leurs messages :

- `List` ajoute les secrets de chaque casier partagé lisible et ces casiers (`personnel` à
  `false`) ; la recherche porte sur les mêmes champs.
- Un sélecteur par identifiants peut désigner un secret d'un casier partagé ; un sélecteur par
  titre cherche dans tous les casiers (`Ambiguous` s'il y a plusieurs secrets actifs de ce
  titre).
- `Create` avec un casier partagé, `Update` et `Delete` (corbeille) écrivent une opération
  locale, appliquée tout de suite, envoyée à la synchronisation suivante. Sans droit d'écriture
  dans le casier : `InvalidInput`, sans dire pourquoi (`Unauthorized` désigne le client, pas le
  membre). `Delete` avec `purger` : `Unsupported`.
- `Match` et `Fill` parcourent aussi les casiers partagés lisibles, avec les mêmes règles
  (hôte exact, `https`, secret actif de type mot de passe), sur la copie du serveur comme
  `List` et `Read` (ADR 0092 § 5). Le profil navigateur obtient donc un secret partagé, et
  seulement pour l'origine exacte qu'il nomme. Jusqu'à la version 2.1.0, ils ne les voyaient
  pas.

### 15.5 Erreurs

| Code | Nom | Sens | Détails |
| --- | --- | --- | --- |
| 40 | `NotJoined` | Aucun serveur rattaché | — |
| 41 | `AlreadyJoined` | Un serveur est déjà rattaché | — |
| 42 | `ServerUnverified` | Empreinte du serveur pas encore vérifiée | — |
| 43 | `FingerprintMismatch` | L'empreinte ne correspond pas à la clé reçue ou épinglée | — |
| 44 | `ServerUnreachable` | Connexion, TLS ou authentification du serveur impossible | — |
| 45 | `ServerRefused` | Le serveur a refusé la demande | `{1: code de sync-protocol.md § 11.7}` |
| 46 | `Forbidden` | Le rôle du membre ne permet pas l'action, ou elle exige un quorum | — |
| 47 | `UnknownMember` | Membre inconnu de l'annuaire du serveur | — |
| 48 | `KeyLogRejected` | Preuve d'inscription absente ou invalide pour la clé reçue | — |
| 49 | `AlreadyRevoked` | Appareil déjà révoqué (ADR 0059) | — |
| 90 | `ApprovalInvalid` | Accord ou demande refusé : mal formé, signature fausse, approbateur non `Owner`, cible ou initiateur, déjà compté, autre demande | — |
| 91 | `QuorumNotMet` | Les accords recueillis ne suffisent pas | `{1: comptés uint, 2: requis uint}` |
| 92 | `LockerFrozen` | Casier gelé : une révocation annoncée n'a pas été reçue | — |
| 93 | `InvitationInvalid` | Lien d'invitation mal formé, altéré ou d'une version inconnue | — |
| 94 | `DeviceRevoked` | Cet appareil a été révoqué depuis un autre appareil du membre ; sa révocation, reçue à `Auth` et vérifiée avec la clé du membre, a fait effacer ses casiers partagés et son rattachement au serveur (ADR 0089, `sync-protocol.md` § 11.3) | — |
| 95 | `ReadersChanged` | Un membre que l'utilisateur n'a pas accepté gagnerait la lecture des secrets déplacés ; rien n'est écrit (§ 30.2) | — |

**`DeviceRevoked`** (94) — rendu par toute requête qui ouvre une session (`ServerSync` en
pratique) quand le serveur remet à l'appareil sa propre révocation. Le noyau la vérifie (même
membre, même appareil, signature de la clé du membre que le coffre détient) ; vérifiée, il
retire de la mémoire et du disque l'annexe du mode Serveur : casiers partagés, leurs clés,
leurs opérations en attente ou en quarantaine, registre local, rattachement. Le coffre, ses
méthodes de déverrouillage et son casier personnel restent ; `ServerStatus` dit ensuite « non
rattaché ». Une révocation qui ne se vérifie pas rend `ServerRefused` `{1: 3}` et n'efface
rien. Si l'annexe ne peut pas être supprimée du disque : `Internal` ; la session suivante
recevra de nouveau la révocation et refera l'effacement.

Les codes généraux 1, 2, 3, 4, 5, 7, 11, 13, 14, 16 et 17 gardent leur sens. Aucun message ne
contient de secret, de clé ni de détail cryptographique.

**Compatibilité** (ADR 0070) : les clés 10 à 12 de l'état d'une demande et les opérations
123 à 125 étendent la version 4 de la même façon. Les opérations 190 à 196 (ADR 0081) aussi.

**Compatibilité** (ADR 0069) : la clé 5 de `ServerIdentity`, la clé 3 de `RoleGrant`, les
clés 9 et 10 d'un membre de `LockerMembers`, les clés 10 et 11 de `QuorumInspect`, l'alerte 8
et les opérations 120 à 122 étendent la version 4 de la même façon.

**Compatibilité** (ADR 0041, 0044 à 0046, 0059) : la clé 9 de l'état d'un casier, la clé 4 de
l'alerte, la clé 5 de `LockerMembers`, la clé 4 de `ServerJoin`, les opérations 90 à 98,
l'opération 49 et l'erreur 49 étendent aussi la version 4. Les clés 7 et 8 de `ServerStatus` et 2 à 8 de `LockerMembers`
étendent la version 4 sans changer son numéro. Un client v4 strict antérieur refuserait ces
réponses ; la ligne de commande, l'application de poste et le noyau sont livrés ensemble, et
aucun autre client de la version 4 n'existe.

### 15.6 Ligne de commande

| Commande | Requêtes |
| --- | --- |
| `serveur identite [--sortie FICHIER]` | `ServerIdentity` (la `MemberKeys` est écrite dans le fichier pour l'administrateur) |
| `serveur rejoindre ADRESSE --ac PEM [--empreinte E]` | `ServerJoin` |
| `serveur rejoindre LIEN` | `ServerJoin` (lien d'invitation) |
| `serveur confirmer EMPREINTE` | `ServerConfirm` |
| `serveur etat` | `ServerStatus` |
| `serveur sync` | `ServerSync` |
| `serveur nom NOM` | `ProfileSet` (`NOM` vide : retire le nom) |
| `serveur chercher TEXTE` | `MemberSearch` |
| `serveur verifier MEMBRE EMPREINTE` | `MemberVerify` |
| `casier creer NOM` | `SharedLockerCreate` |
| `casier membres CASIER` | `LockerMembers` |
| `casier ajouter CASIER MEMBRE ROLE [--empreinte E]` | `RoleGrant` |
| `casier retirer CASIER MEMBRE` | `RoleRevoke` |
| `set NOM --casier CASIER` | `Create` ou `Update` dans un casier partagé |
| `accord preparer CASIER retrait MEMBRE`, `… role MEMBRE ROLE`, `… quorum N` | `QuorumPrepare` (la demande est écrite sur la sortie standard) |
| `accord voir DEMANDE` | `QuorumInspect` |
| `accord signer DEMANDE` | `QuorumInspect`, `QuorumApprove` (l'accord est écrit sur la sortie standard) |
| `accord ajouter ACCORD` | `QuorumCollect` |
| `accord liste [CASIER]` | `QuorumList` |
| `accord appliquer ID` | `QuorumApply` |
| `accord annuler ID` | `QuorumCancel` |
| `accord envoyer ID` | `QuorumSend` |
| `accord recues` | `QuorumInbox` |
| `accord repondre ID accepter` | `QuorumInbox`, `QuorumRespond` (rappel de la vérification de vive voix, puis confirmation « oui » au terminal ; l'accord est aussi écrit sur la sortie standard) |
| `accord repondre ID refuser` | `QuorumInbox`, `QuorumRespond` |
| `quarantaine CASIER` | `QuarantineList` |
| `quarantaine CASIER accepter OP…`, `… rejeter OP…` | `QuarantineDecide` |
| `appareil liste` | `MemberDevices` |
| `appareil revoquer APPAREIL [--oui]` | `DeviceRevoke` (sans `--oui`, confirmation « oui » au terminal ; sans terminal, `--oui` exigé) |
| `serveur invitation` | `ServerInvitation` (le lien, et son code QR quand la sortie est un terminal) |
| `appareil ajouter CODE` | `DeviceEnrolFetch`, puis confirmation « oui » au terminal après l'empreinte du membre, `DeviceEnrolApprove`, puis `DeviceEnrolComplete` toutes les 2 secondes pendant 10 minutes au plus |

`CASIER` est le nom d'un casier partagé ou au moins 4 chiffres hexadécimaux du début de son
identifiant ; `MEMBRE`, l'identifiant du membre en hexadécimal (32 chiffres) ; `ROLE`, l'un de
`proprietaire`, `gestionnaire`, `editeur`, `lecteur`, `sans-divulgation`, `auditeur`.
`DEMANDE`, `ACCORD` et `LIEN` sont le texte lui-même, ou `@FICHIER` pour le lire dans un fichier ;
`ID`, au moins 4 chiffres hexadécimaux du début du `request_id` ; `OP`, au moins 8 chiffres
hexadécimaux du début de l'`op_id` ; `APPAREIL`, l'identifiant de l'appareil en hexadécimal
(32 chiffres).

### 15.7 Points ouverts

1. Les opérations 42 à 47 tiennent le verrou du noyau pendant leurs échanges réseau (ADR 0032,
   point 9).
2. Pas de synchronisation de fond ni de notification : l'interface appelle `ServerSync`.
3. ~~Pas d'accords à plusieurs, de décisions de quarantaine~~ (faits : § 15.8, ADR 0044 et
   0045 ; noms affichés : § 15.9, ADR 0069 ; enrôlement d'un second appareil : § 15.11,
   ADR 0081). Pas de fichiers joints dans les casiers partagés : à spécifier dans une
   version suivante.
4. L'application de poste synchronise à intervalle régulier (ADR 0048) ; le noyau, la ligne de
   commande et l'extension restent sans tâche de fond.
5. Révocation d'appareil (ADR 0059) : seulement ses propres appareils (`DeviceRevoke`, seule
   la clé du membre signe une révocation, `roles.md`), et seulement dans les casiers tenus ici
   où l'appareil figure ; un appareil sans casier porteur ne peut pas encore être révoqué
   (`Unsupported`). Pour l'appareil d'un autre membre, un `Owner` retire le membre du casier
   (`RoleRevoke`). Une exclusion d'appareil signée par un `Owner` est reportée à un ADR
   ultérieur.

### 15.8 Accords et quarantaine (opérations 90 à 98)

Décisions : ADR 0044 (accords), ADR 0045 (quarantaine, gel). Toutes exigent un serveur
rattaché (`NotJoined`) et, sauf `QuorumList`, un casier partagé connu (`NotFound` sinon, ou
pour le casier personnel).

| Code | Nom | Réseau | Arguments | Résultat |
| --- | --- | --- | --- | --- |
| 90 | `QuorumPrepare` | non | `{1: casier, 2: action, 3?: cible, 4?: détail uint}` | état d'une demande |
| 91 | `QuorumInspect` | non | `{1: demande}` | `{1: casier, 2?: nom tstr, 3: action, 4?: cible, 5?: empreinte de la cible, 6?: détail, 7: initiateur, 8?: empreinte de l'initiateur, 9: peut signer bool, 10?: nom affiché de la cible, 11?: nom affiché de l'initiateur}` |
| 92 | `QuorumApprove` | non | `{1: demande}` | `{1: accord}` |
| 93 | `QuorumCollect` | non | `{1: accord}` | état d'une demande |
| 94 | `QuorumApply` | oui | `{1: request_id bstr(16)}` | — |
| 95 | `QuorumList` | non | `{1?: casier}` | `{1: [état d'une demande]}`, au plus 64 |
| 96 | `QuorumCancel` | non | `{1: request_id}` | — |
| 97 | `QuarantineList` | non | `{1: casier}` | `{1: [opération en quarantaine], 2: peut décider bool}`, au plus 4 096 |
| 98 | `QuarantineDecide` | oui | `{1: casier, 2: [op_id] (1 à 4 096, sans doublon), 3: accepter bool}` | — |

Détails :

1. **`QuorumPrepare`** — action 1 : `{3: cible}` ; action 2 : `{3: cible, 4: rôle}` ; action 3 :
   `{4: quorum}` (2 à 16). Autre combinaison : `InvalidInput`. Le noyau contrôle l'action avec
   `hirzla-access` sans accord : permise seule, `InvalidInput` (utiliser `RoleRevoke` ou
   `RoleGrant`) ; refusée pour une autre raison que le quorum, `Forbidden` (cible absente :
   `NotFound`). Sinon il tire un `request_id`, garde la demande dans l'annexe (`format.md`
   § 15, au plus 64 : `InvalidInput` au-delà) et la rend avec son texte (clé 8). Casier gelé :
   `LockerFrozen`.
2. **`QuorumInspect`** — décode la demande sans rien signer ni garder. Demande mal formée :
   `ApprovalInvalid` ; casier inconnu du poste : `NotFound`. « Peut signer » suit les règles
   de `sync-protocol.md` § 7.8.
3. **`QuorumApprove`** — signe avec la clé de l'appareil l'`ApprovalRequest` de la demande pour
   ce membre et cet appareil. Le membre ne peut pas signer (§ 7.8) : `Forbidden`.
4. **`QuorumCollect`** — ajoute l'accord à la demande gardée de même casier et même
   `request_id` (aucune : `NotFound`) après l'avoir vérifié (§ 7.8) ; refusé :
   `ApprovalInvalid`, et rien n'est gardé.
5. **`QuorumApply`** — demande inconnue : `NotFound`. Le noyau refait le contrôle avec les
   approbateurs comptés ; insuffisant : `QuorumNotMet` avec les nombres. Il met à jour le
   registre (comme `RoleGrant`), émet l'opération avec les accords, la pousse et retire la
   demande. Mêmes refus que `RoleGrant` et `RoleRevoke`, plus `LockerFrozen`.
6. **`QuorumList`**, **`QuorumCancel`** — les demandes en cours, d'un casier ou de tous ;
   l'annulation retire la demande et ses accords (inconnue : `NotFound`).
7. **`QuarantineList`** — les opérations de statut 2 du casier, de la plus ancienne reçue à
   la plus récente. Aucune valeur secrète : le titre seulement. « Reçue » est l'heure de la
   première synchronisation qui l'a vue (`sync-protocol.md` § 11.4, clé 5) ; « échéance »,
   reçue plus `quarantine_timeout_h`.
8. **`QuarantineDecide`** — non-`Owner` : `Forbidden` ; une opération qui n'est pas en
   quarantaine dans la réplique : `NotFound` ; accepter une opération de contrôle :
   `InvalidInput`. Émet `QuarantineAccept` ou `QuarantineReject` (`auto = false`) et le pousse.
9. **Rejet automatique** — fait par `ServerSync` sur un poste `Owner` (ADR 0045) ; aucune
   opération dédiée.
10. **Gel** — un casier gelé refuse `QuorumPrepare`, `QuorumApply`, `QuarantineDecide`,
    `RoleGrant`, `RoleRevoke` (`LockerFrozen`) et les écritures de secrets (`InvalidInput`,
    § 15.4).


### 15.9 Noms affichés (opérations 120 à 122)

Décision : ADR 0069. Un membre se donne un **nom affiché**, signé par sa clé de membre et
inscrit au registre de transparence (`format.md` § 3.7, `transparence.md` § 6.8). Les plages
120 à 129 (opérations et erreurs) sont réservées au mode Serveur ; aucune erreur nouvelle
n'est définie.

| Code | Nom | Réseau | Arguments | Résultat |
| --- | --- | --- | --- | --- |
| 120 | `ProfileSet` | oui | `{1: nom tstr (0 à 64 octets)}` | — |
| 121 | `MemberSearch` | oui | `{1: texte tstr (2 à 64 octets)}` | `{1: [{1: membre, 2: nom affiché, 3: empreinte, 4: empreinte comparée bool}], 2: tronqué bool}`, au plus 32 |
| 122 | `MemberVerify` | non | `{1: membre, 2: empreinte}` | — |

Détails :

1. **`ProfileSet`** — nom invalide (`format.md` § 3.7) : `InvalidInput`, rien n'est signé.
   `NotJoined` sans serveur ; `Forbidden` si le poste n'a pas la clé du membre (pas un
   appareil de certification). Le noyau met le registre à jour, lit le profil courant inscrit
   pour le membre (rang suivant ; illisible ou invérifiable : `KeyLogRejected`), fait signer
   le `MemberProfile` par la clé du membre **dans le coffre**, note son empreinte comme
   attendue (pas d'alerte 8, même après un redémarrage), l'envoie (`PutMemberProfile`) et
   relit le registre. Nom vide : le membre retire son nom. Nom égal au nom courant : rien
   n'est inscrit. Au-delà de 256 profils : `ServerRefused` (code 8).
2. **`MemberSearch`** — texte de moins de 2 ou de plus de 64 octets : `InvalidInput`. Le
   noyau met le registre à jour, interroge l'annuaire (`FindMembers`), puis **vérifie chaque
   réponse** (§ 15.9.1) et écarte sans erreur celles qui échouent. « Tronqué » : le serveur
   a plus de résultats qu'il n'en rend. Le serveur apprend le texte cherché
   (`sync-protocol.md` § 12).
3. **`MemberVerify`** — l'utilisateur a comparé hors bande l'empreinte du membre et la donne.
   Membre inconnu du poste (ni dans un casier tenu ici, ni dans une recherche faite depuis
   l'ouverture du coffre) : `NotFound`. Empreinte différente de celle de sa clé :
   `FingerprintMismatch`, rien n'est noté. Sinon le noyau garde dans l'annexe l'empreinte
   complète de la clé comparée (`format.md` § 15.2, clé 8). Rien n'est envoyé au serveur.

#### 15.9.1 Ce que le noyau vérifie avant de rendre un nom

Un nom n'est rendu (clés « nom affiché » de `ServerIdentity`, `LockerMembers`, `RoleGrant`,
`QuorumInspect`, `MemberSearch`) que si le noyau a vérifié lui-même toute la chaîne :

1. le profil est le **profil courant** du membre dans le registre local (dernière entrée de
   type 6) : `SHA-384(CBOR(MemberProfile))` égale son `object` ;
2. la clé du membre dont le noyau dispose est celle que le registre inscrit (type 1) ;
3. la signature du profil vérifie avec cette clé ;
4. son rang dépasse celui du profil que le noyau gardait pour ce membre.

Un échec, un nom retiré ou un profil pas encore lu : la clé est absente, et l'interface
affiche l'identifiant et l'empreinte. Le noyau ne rend jamais un nom « non vérifié ».

Les noms sont mis à jour à chaque `ServerSync` pour le membre du poste et pour les membres
des casiers tenus ici, puis gardés dans l'annexe : `LockerMembers`, `ServerIdentity` et
`QuorumInspect` restent sans réseau.

#### 15.9.2 Un nom ne prouve rien : « empreinte comparée »

Un nom est **déclaré par le membre lui-même**. Deux membres peuvent porter le même nom, ou
deux noms qui se ressemblent. Le noyau rend donc toujours l'empreinte avec le nom, et un
drapeau **« empreinte comparée »** : vrai si l'utilisateur a comparé hors bande l'empreinte
de la clé actuelle de ce membre, par `MemberVerify` ou par un `RoleGrant` avec une empreinte
attendue ; toujours vrai pour le membre du poste ; faux si la clé a changé depuis.

- L'interface fait comparer l'empreinte une fois avant le premier partage avec un membre
  dont l'empreinte n'est pas comparée.
- Le noyau n'en fait pas une condition de `RoleGrant` (ADR 0069, point 4).
- Aucune opération ne désigne un membre par son nom : `MemberSearch` rend des identifiants.

### 15.10 Demandes d'accord transportées par le serveur (opérations 123 à 125)

Décision : ADR 0070. Le serveur porte les demandes et les accords d'un quorum **scellés**
pour l'appareil destinataire et signés par l'appareil expéditeur (`sync-protocol.md`
§ 11.12) : il ne peut ni les lire, ni les forger, ni les modifier. L'échange par copie
(§ 15.8) reste entier : une demande envoyée peut aussi être collée, un accord rendu par
`QuorumRespond` peut aussi être rendu à la main. Aucune erreur nouvelle n'est définie.

| Code | Nom | Réseau | Arguments | Résultat |
| --- | --- | --- | --- | --- |
| 123 | `QuorumSend` | oui | `{1: request_id}` | état d'une demande |
| 124 | `QuorumInbox` | non | — | `{1: [demande reçue]}`, au plus 64, de la plus ancienne à la plus récente |
| 125 | `QuorumRespond` | oui | `{1: casier, 2: request_id, 3: accepter bool}` | accepter : `{1: accord}` ; refuser : — |

Détails :

1. **`QuorumSend`** — demande préparée ici et pas encore appliquée (sinon `NotFound`). Le
   noyau scelle la demande pour chaque appareil actif de chaque autre `Owner` du casier, dans
   sa réplique, et un **leurre** de même taille pour chaque appareil de la cible ; il note les
   appareils servis et l'heure (clé 10), met les paquets dans la file d'envoi de l'annexe
   (`format.md` § 15.2, clé 9, au plus 256 : `InvalidInput` au-delà) et la remet au serveur
   s'il est joignable. Serveur injoignable : pas d'erreur, la clé 12 compte ce qui partira au
   prochain `ServerSync`. Renvoyer une demande ne sert que les appareils pas encore servis
   (un appareil enrôlé depuis, par exemple). Accès au casier retiré : `Forbidden`.
2. **`QuorumInbox`** — pour chaque demande reçue, ce que `QuorumInspect` rendrait (nom du
   casier, action, cible et initiateur avec nom affiché et empreinte), plus « empreinte
   comparée » pour l'un et l'autre (§ 15.9.2), le quorum en vigueur, l'heure de réception et
   le texte `hirzla-demande:…`. Sans réseau. L'approbateur ne connaît pas le nombre d'accords
   déjà recueillis : seul l'initiateur le sait (`QuorumList`).
3. **`QuorumRespond`** — demande absente de la boîte de réception : `NotFound` (aussi si
   l'appareil de l'initiateur n'est plus actif : la demande est alors retirée). Accepter :
   mêmes contrôles et même signature que `QuorumApprove` (`Forbidden` si le membre ne peut
   pas signer) ; l'accord est scellé pour l'appareil de l'initiateur, et rendu aussi en texte.
   Refuser : un refus est scellé pour lui. Dans les deux cas la demande quitte la boîte de
   réception, et le paquet part tout de suite si le serveur est joignable, sinon au prochain
   `ServerSync`.
4. **Réception** — `ServerSync` remet d'abord la file d'envoi, puis relève le courrier
   (`MailGet`). Le noyau n'agit sur un paquet qu'après en avoir vérifié la signature avec le
   certificat de l'expéditeur actif dans sa propre réplique du casier, où l'expéditeur doit
   être `Owner` (`sync-protocol.md` § 11.12). Une demande que le membre peut signer entre
   dans la boîte de réception ; un accord est joint à la demande en cours comme par
   `QuorumCollect` ; un refus est noté sur la demande (clé 11), et effacé si le même
   propriétaire signe ensuite ; un retrait enlève la demande de la boîte de réception. Un
   leurre, un paquet invalide ou rejoué est jeté sans rien montrer. Chaque lot est accusé une
   fois l'annexe écrite.
5. **Retrait** — `QuorumApply` et `QuorumCancel` d'une demande envoyée mettent un retrait
   dans la file d'envoi pour les appareils servis (un leurre pour la cible). `QuorumApply` le
   remet aussitôt ; `QuorumCancel`, sans réseau, au prochain `ServerSync`.
6. **Vérification de vive voix** — l'interface rappelle, avant chaque signature, de vérifier
   auprès de l'initiateur que la demande vient bien de lui. Une demande arrivée par le serveur
   n'est pas plus sûre qu'une demande collée : elle est signée par l'appareil de
   l'initiateur, et ce poste a pu être volé. La ligne de commande affiche le rappel et demande
   « oui ».

## 16. Mode Self (versions 5 et 9)

Décisions : ADR 0025 (import KeePass, option 2), ADR 0033 (verrouillage à la mise en veille et
au verrouillage de session), ADR 0034 (kit de recouvrement à quorum). Le noyau parle en plus la
**version 5**, qui porte ce dont l'application de poste et la ligne de commande ont besoin pour
tenir un coffre seules, au-delà des versions 1 et 2 : réglages, changement du mot de passe
maître, corbeille, historique des versions, recouvrement, import KeePass, événements du
système. La **version 9** n'ajoute que le fichier clé d'`ImportKdbx` (§ 10). Codes : opérations
**60 à 79**, erreurs **60 à 69** (les plages 40 à 49 sont celles du mode Serveur, § 15). Code : `crates/hirzla-core/src/selfmode`.

### 16.1 Aiguillage

Mêmes trames, même profil CBOR, même décodage strict (§ 4, § 5). Une trame dont la clé 3 vaut
60 à 79 va au mode Self ; elle doit porter `v = 5` ou `v = 9`, sinon `UnsupportedVersion` avec
`{2: [5, 9]}`. Un code de la plage sans opération : `UnknownOperation`. Une réponse porte la
version de sa requête (5 quand la requête n'en porte aucune d'acceptée). Ces
opérations sont réservées au profil complet : le profil navigateur reçoit `Unauthorized`, et le
refus est journalisé. `Status` (§ 6) n'annonce pas la version 5 : un client la découvre en
l'essayant (un noyau plus ancien répond `UnsupportedVersion`).

### 16.2 Types

| Nom | Encodage |
| --- | --- |
| Réglages | `{1: auto_lock_s uint, 2: clipboard_clear_s uint, 3: lock_on_sleep bool, 4: lock_on_session_lock bool}`, les quatre clés toujours présentes |
| Version | `{1: op_id bstr(48), 2: lamport uint, 3: wall_ms uint, 4: état uint (0 actif, 1 corbeille, 2 purgé), 5: titre tstr, 6?: identifiant tstr, 7: [champ uint], 8: [champ uint], 9: champs personnalisés uint}` ; titre et identifiant de 4 096 octets au plus |
| Fichier de part | `bstr` (≤ 16 Kio), le fichier `.hirzla-part` tel quel (`format.md` § 4.4) |
| Compte rendu d'import | `{1: importés, 2: vides, 3: corbeille, 4: pièces jointes non importées, 5: versions antérieures, 6: champs personnalisés écartés, 7: TOTP non convertis, 8: refusés}`, tous `uint` |

Une version liste les **numéros** des champs présents (clé 7, `format.md` § 8) et ceux qui ont
changé depuis la version précédente (clé 8) : un champ compte comme changé quand l'écriture qui
l'a posé diffère, ou quand il a disparu ; **aucune valeur n'est comparée**. La plus ancienne
version liste tous ses champs. Une version ne porte jamais de valeur secrète : on lit un champ
d'une version par `ReadVersion`.

### 16.3 Opérations

| Code | Nom | Coffre | Arguments | Résultat |
| --- | --- | --- | --- | --- |
| 60 | `SystemEvent` | tout état | `{1: 1 mise en veille \| 2 verrouillage de session}` | `{1: verrouillé bool}` |
| 61 | `GetSettings` | ouvert | — | réglages |
| 62 | `SetSettings` | ouvert | réglages | — |
| 63 | `ChangePassword` | ouvert | `{1: actuel tstr, 2: nouveau tstr}` | — |
| 64 | `RestoreSecret` | ouvert | `{1: casier, 2: secret}` | — |
| 65 | `History` | ouvert | `{1: casier, 2: secret}` | `{1: [version]}`, la plus récente en premier, 4 096 au plus |
| 66 | `ReadVersion` | ouvert | `{1: casier, 2: secret, 3: op_id bstr(48), 4: champ uint}` | `{1: valeur}` (§ 5.3) |
| 67 | `RestoreVersion` | ouvert | `{1: casier, 2: secret, 3: op_id bstr(48)}` | — |
| 68 | `RecoveryStatus` | existant | — | `{1: kit bool, 2?: kit_id bstr(16), 3?: seuil uint, 4?: parts uint}` ; 2 à 4 présents si et seulement si 1 vaut `true` |
| 69 | `RecoveryCreate` | ouvert | `{1: seuil uint, 2: parts uint}`, 2 ≤ seuil ≤ parts ≤ 16 | `{1: kit_id bstr(16), 2: [fichier de part]}` |
| 70 | `RecoveryUnlock` | verrouillé | `{1: [fichier de part] (1 à 16), 2: nouveau mot de passe tstr}` | — |
| 71 | `RecoveryRemove` | ouvert | — | — |
| 72 | `ImportKdbx` | ouvert | `{1: chemin absolu tstr (≤ 4 096 octets), 2: mot de passe tstr (vide permis), 3?: casier, 4?: chemin absolu du fichier clé tstr (≤ 4 096 octets, version 9)}` | compte rendu d'import |

Détails :

1. **`SystemEvent`** — l'application de poste signale que le système va se mettre en veille ou
   que la session est verrouillée (ADR 0033). Le noyau verrouille le coffre si ses réglages le
   demandent (`lock_on_sleep`, `lock_on_session_lock`) et répond s'il l'a fait. Coffre absent
   ou verrouillé : `{1: false}`. Le noyau reçoit aussi ces événements lui-même sous Windows et
   macOS, et remarque partout une mise en veille par un saut de l'horloge murale de plus de
   30 s par rapport à l'horloge monotone ; l'opération sert là où il ne les reçoit pas
   (sessions Linux, par D-Bus).
2. **`GetSettings`, `SetSettings`** — `auto_lock_s` : 0 (délai par défaut) ou 30 à 86 400 ;
   `clipboard_clear_s` : 5 à 600 ; hors bornes, `InvalidInput`. Les deux interrupteurs valent
   `true` par défaut (`format.md` § 5.6).
3. **`ChangePassword`** — même frein que `Unlock` (§ 14 point 3) : un mot de passe actuel faux
   compte comme un échec de déverrouillage (`UnlockFailed`, puis `Throttled` avec
   `{1: secondes}`) ; un succès remet le compteur à zéro. La clé du poste est renveloppée sous
   le nouveau mot de passe, avec le coût Argon2id du mot de passe actuel et un sel neuf : aucun
   secret n'est rechiffré.
4. **`RestoreSecret`** — sort un secret de la corbeille (nouvelle version d'état actif).
   Secret absent ou purgé : `NotFound`.
5. **`History`, `ReadVersion`** — versions encore gardées par la rétention (`format.md` § 9.3).
   `ReadVersion` d'un champ absent de cette version, ou d'une version inconnue : `NotFound` ;
   d'un champ binaire : `Unsupported`.
6. **`RestoreVersion`** — écrit une nouvelle version qui reprend les champs, adresses,
   étiquettes et champs personnalisés de la version désignée ; l'état actuel reste dans
   l'historique. Version de purge : `InvalidInput` ; secret purgé : `NotFound`.
7. **`RecoveryStatus`** — lu dans l'en-tête en clair du coffre, sans clé : répond aussi coffre
   verrouillé, pour que l'écran de déverrouillage propose le kit. Sans coffre : `NoVault`.
8. **`RecoveryCreate`** — crée un kit (ADR 0034) qui **remplace** le précédent : les anciennes
   parts n'ouvrent plus le coffre. Les fichiers de part sont des secrets : le client les écrit
   tels quels, chacun pour un dépositaire, et ne les garde pas. Bornes non tenues :
   `InvalidInput`.
9. **`RecoveryUnlock`** — coffre ouvert : `AlreadyUnlocked` ; sans kit : `NotFound` (l'en-tête
   le dit déjà) ; fichier qui n'est pas une part : `InvalidInput`. Parts trop peu nombreuses,
   d'un autre kit ou d'un autre coffre, ou qui ne se recombinent pas : `UnlockFailed`, sous le
   même frein que `Unlock`. Succès : le coffre est ouvert **et** le nouveau mot de passe remplace
   l'ancien (même coût Argon2id) ; le kit reste valable.
10. **`RecoveryRemove`** — retire la méthode de recouvrement de l'en-tête. Sans kit : `NotFound` ;
    si une autre méthode la suit dans l'en-tête (son rang entre dans la clé de cette méthode,
    `format.md` § 4.2) : `Unsupported`.
11. **`ImportKdbx`** — le noyau lit le fichier lui-même (le client n'en transmet que le chemin),
    le déchiffre et crée un secret par entrée dans le casier donné (le casier personnel par
    défaut ; inconnu : `NotFound`). Chemin relatif : `InvalidInput` ; fichier illisible :
    `NotFound`. **Fichier clé** (clé 4, version 9 ; inconnue en version 5 : `Malformed`) : lu
    par le noyau comme la base, mêmes refus (chemin vide ou relatif : `InvalidInput`,
    illisible : `NotFound`) ; formats XML 1.0 et 2.0, 32 octets, 64 chiffres hexadécimaux,
    sinon empreinte du fichier. Avec un fichier clé et un mot de passe vide, le noyau essaie
    le fichier seul (KeePassXC), puis le fichier avec le mot de passe vide (KeePass 2) ; un
    refus des deux : `ImportKeyRejected`. La dérivation Argon2 de la base se fait **hors du verrou du noyau** : les autres
    clients et le verrouillage automatique ne l'attendent pas. Bases KDBX 3.1 et 4, AES-KDF ou
    Argon2 (ADR 0025). Correspondance (détail dans l'ADR 0025) : entrée qui n'a qu'un titre :
    ignorée (« vides ») ; avec mot de passe, identifiant, adresse ou TOTP : mot de passe (type 1),
    même sans mot de passe ; sinon : note ; titre absent : hôte de l'adresse, puis identifiant,
    puis « Sans titre » ; identifiant fait d'espaces : absent ; références `{REF:…@I:…}`
    remplacées par la valeur visée ; chaque groupe devient un dossier du casier (le groupe
    racine en est la racine), créés en une écriture avant les entrées, chaque entrée rangée dans
    le sien (ADR 0076 § 11 : au-delà de 32 niveaux ou de 2 048 groupes, fondus dans un ancêtre ;
    noms nettoyés) ; étiquettes KeePass gardées comme étiquettes ; champs personnalisés gardés, sensibles s'ils sont protégés dans
    KeePass ; pièces jointes importées (64 au plus, 100 Mio chacune) ; TOTP convertis (KeePassXC `otp`,
    KeePass 2 `TimeOtp-*` en base32, hexadécimal, base64 ou texte, KeeTrayTOTP), les autres
    (HOTP, Steam, hors bornes, plusieurs secrets) gardés tels quels en champs sensibles et
    comptés dans « TOTP » ; expiration, saisie automatique et valeurs au-delà d'une limite gardées en
    champs personnalisés ; corbeille KeePass et historique comptés, non importés ; entrée
    refusée par le coffre comptée dans « refusés ».

### 16.4 Erreurs

| Code | Nom | Sens | Détails |
| --- | --- | --- | --- |
| 60 | `ImportUnsupported` | Base KeePass hors du périmètre : KDBX 2 ou antérieur, Twofish, flux interne ArcFour, coût de dérivation au-delà des bornes | — |
| 61 | `ImportKeyRejected` | Mot de passe de la base faux, ou en-tête altéré | — |
| 62 | `ImportMalformed` | Pas une base KeePass, ou base malformée, altérée ou trop grande | — |

Les codes généraux 1 à 5, 7 à 11, 13, 14, 16 et 17 gardent leur sens ; `Throttled` porte
`{1: secondes}` comme au § 7. Aucun message ne contient de secret, de chemin ni de cause
cryptographique ; le journal du noyau n'écrit que l'opération et le nom du résultat
(`event=self_request op=<nom> result=<ok|nom>`), et
`event=system_watch sleep=0|1 session_lock=0|1` au démarrage (ce que le système lui signale).

### 16.5 Ligne de commande

| Commande | Requêtes |
| --- | --- |
| `history NOM \| --id ID` | `List` (résolution), `History` |
| `history NOM \| --id ID --version N --champ C [--stdout]` | `List`, `History`, `ReadVersion`, `Status` (presse-papiers comme `get`) |
| `restore NOM \| --id ID` | `List` (corbeille comprise), `RestoreSecret` |
| `restore NOM \| --id ID --version N` | `List`, `History`, `RestoreVersion` |
| `import-kdbx FICHIER [--fichier-cle FICHIER]` | `ImportKdbx` (mot de passe de la base demandé sans écho, vide permis avec un fichier clé ; version 9 avec un fichier clé) |
| `passwd` | `ChangePassword` (actuel, puis nouveau deux fois en terminal) |
| `settings [--verrouillage S] [--presse-papiers S] [--veille oui\|non] [--session oui\|non]` | `GetSettings`, (`SetSettings`) |
| `recovery status` | `RecoveryStatus` |
| `recovery create T N DOSSIER` | `RecoveryCreate` ; parts écrites `hirzla-part-<kit>-<i>.hirzla-part`, `0600`, sans en remplacer |
| `recovery unlock PART…` | `RecoveryUnlock` (nouveau mot de passe demandé) |
| `recovery remove` | `RecoveryRemove` |

`N` de `--version` est le numéro qu'affiche `history` : 1 pour la version actuelle, puis en
remontant le temps (l'application de poste numérote de même). Un nouveau mot de passe maître compte au moins 12 caractères, tapé au terminal ou lu sur l'entrée standard (§ 7.1).

### 16.6 Points ouverts

1. L'import lit un chemin donné par un client du profil complet : le noyau ouvre ce que
   l'utilisateur peut lire, ni plus ni moins que le client lui-même. Le profil navigateur ne
   peut pas l'appeler.
2. Les tampons internes de `flate2` et `quick-xml` pendant l'import ne sont pas effacés
   (ADR 0025) ; ceux du noyau le sont.
3. Pas de notification poussée : l'application apprend le verrouillage par son sondage de
   `Status`.
4. De nouveaux compteurs au compte rendu d'import (références non résolues, réglages de
   saisie automatique) demanderaient une nouvelle version du mode Self (§ 10), à spécifier
   ici d'abord.

## 17. Connexions SSH et RDP (version 6)

Décision : ADR 0067. Format : `format.md` § 8.5 (types de secret 7 et 8, format du coffre v2).
Le noyau parle en plus la **version 6**, qui crée, lit et modifie les connexions SSH et RDP, et
range une clé SSH existante. Codes : opérations **100 à 119**, erreurs **100 à 109** réservées
(aucune n'est définie : les codes généraux du § 7 suffisent). Code :
`crates/hirzla-core/src/connections`.

Le noyau **range** une connexion. Il ne se connecte à aucun hôte, ne lance aucun client et ne
calcule aucune empreinte (ADR 0067 § 7).

### 17.1 Aiguillage

Mêmes trames, même profil CBOR, même décodage strict (§ 4, § 5). Une trame dont la clé 3 vaut
100 à 119 va aux connexions ; elle doit porter `v = 6`, sinon `UnsupportedVersion` avec
`{2: [6]}`. Un code de la plage sans opération : `UnknownOperation`. Les réponses portent
`v = 6`. Ces opérations sont réservées au profil complet : le profil navigateur reçoit
`Unauthorized`, et le refus est journalisé. `Status` (§ 6) n'annonce pas la version 6 : un
client la découvre en l'essayant (un noyau plus ancien répond `UnknownOperation` ou
`UnsupportedVersion`). Ces opérations comptent comme une activité pour le verrouillage
automatique (§ 6, point 4).

### 17.2 Types

**Lien** : `{1: casier bstr(16), 2: secret bstr(16)}` (`SecretLink`, `format.md` § 8.5).

**Connexion** — les mêmes numéros servent à la création, à la modification et à la lecture :

| Clé | Nom | Type | Types | Règle |
| --- | --- | --- | --- | --- |
| 1 | titre | `tstr` | 7, 8 | 1 à 1 024 octets |
| 2 | hôte | `tstr` | 7, 8 | `format.md` § 8.5 : `A-Z a-z 0-9 . - _ :`, sans `-` initial, 255 octets au plus |
| 3 | port | `uint` | 7, 8 | 1 à 65 535 ; absent : port par défaut (22, 3389) |
| 4 | identifiant | `tstr` | 7, 8 | Ni caractère de contrôle ni `-` initial |
| 5 | domaine | `tstr` | 8 | Idem, 255 octets au plus |
| 6 | mot de passe | `tstr` | 7, 8 | **Écriture seulement** |
| 7 | clé SSH | lien | 7 | Vers un secret de type 2 |
| 8 | rebond | lien | 7, 8 | Vers une connexion SSH (type 7) |
| 9 | empreinte de l'hôte | `tstr` | 7, 8 | `SHA256:` et 43 caractères base64 |
| 10 | notes | `tstr` | 7, 8 | **Écriture seulement**, 1 Mio au plus |
| 11 | favori | `bool` | 7, 8 | |

Une clé absente est un champ absent. Une clé qui n'est pas permise pour le type (domaine d'une
connexion SSH, clé SSH d'une connexion RDP) : `InvalidInput`.

**Lien résolu** — ce que le noyau sait de la cible d'un lien :

| Clé | Nom | Type | Présence |
| --- | --- | --- | --- |
| 1 | casier | `bstr(16)` | Toujours |
| 2 | secret | `bstr(16)` | Toujours |
| 3 | état du lien | `uint` | Toujours |
| 4 | titre | `tstr` | État 0 ou 2 |
| 5 | hôte | `tstr` | Rebond, état 0 ou 2 |
| 6 | port | `uint` | Rebond, état 0 ou 2 : le port **effectif** (défaut compris) |
| 7 | identifiant | `tstr` | État 0 ou 2, si la cible en a un |
| 8 | clé publique | `tstr` | Clé SSH, état 0 ou 2, si la cible en a une |

États d'un lien : **0** valide ; **1** rompu (cible absente, purgée, ou dans un casier que ce
poste ne détient pas) ; **2** cible à la corbeille ; **3** cible d'un type inattendu ; **4**
chaîne de rebonds cyclique ou de plus de 8 sauts. Un lien résolu ne porte jamais de valeur
sensible.

**Fiche** — résultat de `ConnectionRead` :

| Clé | Nom | Type | Règle |
| --- | --- | --- | --- |
| 1 | type | `uint` | 7 ou 8 |
| 2 | état | `uint` | 0 actif, 1 corbeille |
| 3 | connexion | Connexion | Sans les clés 6 et 10 |
| 4 | mot de passe présent | `bool` | |
| 5 | notes présentes | `bool` | |
| 6 | étiquettes | `[tstr]` | Triées |
| 7 | port effectif | `uint` | Le port, ou le défaut du type |
| 8 | clé SSH | lien résolu | Présent si et seulement si la connexion porte la clé 7 |
| 9 | rebonds | `[lien résolu]` | Chaîne des rebonds, du plus proche de la connexion au plus lointain ; vide sans rebond ; 9 éléments au plus |

La chaîne des rebonds suit le champ `rebond` de chaque connexion traversée. Elle s'arrête au
premier lien d'état 1, 3 ou 4, qui en est le dernier élément. Un client ne compose une
commande (`ssh -J …`) que si tous les éléments sont à l'état 0.

### 17.3 Opérations

| Code | Nom | Coffre | Arguments | Résultat |
| --- | --- | --- | --- | --- |
| 100 | `ConnectionCreate` | ouvert | `{1?: casier, 2: type, 3: connexion, 4?: [étiquette]}` | `{1: casier, 2: secret}` |
| 101 | `ConnectionRead` | ouvert | `{1: casier, 2: secret}` | fiche |
| 102 | `ConnectionUpdate` | ouvert | `{1: casier, 2: secret, 3?: connexion, 4?: [clé à effacer]}` | — |
| 103 | `SshKeyCreate` | ouvert | `{1?: casier, 2: titre, 3: clé privée bstr, 4?: clé publique tstr, 5?: phrase de passe tstr, 6?: identifiant tstr, 7?: [étiquette]}` | `{1: casier, 2: secret}` |

Détails :

1. **`ConnectionCreate`** — type 7 (SSH) ou 8 (RDP), sinon `InvalidInput`. Les clés 1 (titre)
   et 2 (hôte) sont obligatoires. Casier personnel par défaut ; un casier partagé est permis
   selon le rôle du membre (§ 15.4). 64 étiquettes au plus. Dans un coffre encore au format v1,
   la première connexion créée le passe au format v2, dans la même transaction (`format.md`
   § 5.3).
2. **Liens à l'écriture** (`ConnectionCreate`, `ConnectionUpdate`) — la cible d'un lien doit
   exister dans un casier que ce poste détient, ne pas être purgée, et avoir le type attendu
   (2 pour la clé, 7 pour le rebond). Un rebond ne désigne pas la connexion elle-même, et la
   chaîne qu'il ouvre ne dépasse pas 8 sauts ni ne revient sur elle-même. Sinon `InvalidInput`,
   sans dire lequel de ces points manque.
3. **`ConnectionRead`** — `NotFound` si le secret est absent, purgé ou n'est pas une connexion.
   Le mot de passe et les notes ne sont **pas** dans la fiche : ils se lisent un par un par
   `Read` (6), champs 11 et 2, comme pour tout secret.
4. **`ConnectionUpdate`** — pose les clés données (clé 3) et efface les clés listées (clé 4).
   Au moins un changement ; une même clé ne peut pas être posée et effacée ; le titre (1),
   l'hôte (2) et le favori (11) ne s'effacent pas (`InvalidInput`). Effaçables : 3 à 10. Le type
   d'une connexion ne change pas. `NotFound` comme pour `ConnectionRead`.
5. **`SshKeyCreate`** — range une clé SSH **existante** dans un secret de type 2. La clé
   privée (1 octet à 64 Kio) est le fichier tel qu'OpenSSH l'écrit ; elle doit commencer par
   `-----BEGIN OPENSSH PRIVATE KEY-----`, sinon `InvalidInput`. Le noyau ne l'analyse pas, ne
   la déchiffre pas et ne vérifie pas que la clé publique (une ligne OpenSSH, 16 Kio au plus)
   lui correspond. **Aucune opération ne rend la clé privée** : le champ 20 n'est pas lisible
   par `Read`. La phrase de passe se lit par `Read` (champ 22), la clé publique par `Read`
   (champ 21).
6. **Autres opérations** — `List` (5) rend les connexions avec leur type (7, 8), leur hôte dans
   `hôtes` et leur identifiant ; la recherche porte sur ces champs. `Update` (8) accepte sur
   une connexion les champs 1, 2, 3, 10 et 11 du § 5.3. `Delete` (9), `RestoreSecret` (64),
   `History` (65), `ReadVersion` (66) et `RestoreVersion` (67) valent pour les connexions
   comme pour tout secret ; `History` nomme les champs par leur numéro de `format.md` § 8
   (50 hôte, 51 port, 52 domaine, 53 clé SSH, 54 rebond, 55 empreinte). `Match` et `Fill` ne
   rendent jamais une connexion.

### 17.4 Erreurs et journal

Les codes généraux 1 à 5, 7, 11, 13, 14, 16 et 17 gardent leur sens. Aucun message ne contient
de secret, d'hôte ni d'identifiant de secret. Le journal du noyau n'écrit que l'opération et
le nom du résultat : `event=connection_request op=<nom> result=<ok|nom>`, avec les noms
`connection_create`, `connection_read`, `connection_update`, `ssh_key_create`.

### 17.5 Ligne de commande

| Commande | Requêtes |
| --- | --- |
| `connexion ssh NOM --hote H [--port P] [--identifiant U] [--cle CLÉ] [--rebond REBOND] [--empreinte E] [--mot-de-passe] [--casier C] [--tag T]…` | `List` (résolution de CLÉ, REBOND, C), `ConnectionCreate` |
| `connexion rdp NOM --hote H [--port P] [--identifiant U] [--domaine D] [--rebond REBOND] [--empreinte E] [--mot-de-passe] [--casier C] [--tag T]…` | `List`, `ConnectionCreate` |
| `connexion voir NOM \| --id ID` | `List`, `ConnectionRead` |
| `connexion modifier NOM \| --id ID [options de création, sauf --casier et --tag] [--titre T] [--effacer CHAMP]…` | `List`, `ConnectionUpdate` |
| `cle-ssh ajouter NOM FICHIER [--publique FICHIER] [--identifiant U] [--phrase] [--casier C] [--tag T]…` | `List`, `SshKeyCreate` |

- `--mot-de-passe` et `--phrase` **demandent** la valeur sans écho (ou la lisent sur l'entrée
  standard) : aucun secret en argument (§ 11).
- CLÉ et REBOND sont le titre d'un secret actif, unique sans tenir compte de la casse, du type
  attendu ; `Ambiguous` s'il y en a plusieurs.
- `--effacer` accepte `port`, `identifiant`, `domaine`, `mot-de-passe`, `cle`, `rebond`,
  `empreinte`, `notes`.
- `connexion voir` affiche la fiche, sans le mot de passe, et, pour une connexion SSH dont
  tous les rebonds sont valides, la commande `ssh` correspondante. Le mot de passe se copie
  par `hirzla get NOM`.
- `cle-ssh ajouter` lit FICHIER (64 Kio au plus) dans un tampon effacé ; `--publique` lit la
  première ligne du fichier donné (à défaut, `FICHIER.pub` s'il existe).
- `ls`, `get`, `rm`, `history` et `restore` valent pour les connexions et les clés SSH.

### 17.6 Points ouverts

1. **Ouverture de session** : l'application de bureau lance le client OpenSSH du système (ADR 0109,
   lot 1), sans opération nouvelle ici. L'agent SSH est décrit par l'ADR 0109 ; la remise du mot de
   passe au client RDP reste à décider (ADR 0067 § 7).
2. **Génération d'une clé SSH** dans le noyau : relève de l'ADR 0010, pas encore codé.
3. **Lecture par lot** : `ConnectionRead` descelle la connexion et chaque cible de ses liens.
   Une liste de connexions avec leurs rebonds coûte un appel par connexion.
4. **`connexion modifier` ne change pas les étiquettes** : l'API n'a pas encore d'opération
   sur les ensembles d'un secret existant, quel que soit son type.

## 18. Appel de la fenêtre de l'application (version 8)

Décisions : ADR 0071. Code : `crates/hirzla-core/src/service.rs` (`AppWindow`),
`apps/desktop/src-tauri/src/tray.rs`.

Deux opérations générales, de codes 130 et 131 (plage 130–139 réservée aux ADR 0071 et
0072). Elles ne portent **aucun argument** (un argument : `Malformed`), ne touchent pas au
coffre, répondent coffre absent, verrouillé ou ouvert, et **ne comptent pas comme activité** :
elles ne repoussent pas le verrouillage automatique.

| Code | Nom | Profils | Réponse |
| --- | --- | --- | --- |
| 130 | `ShowApp` | complet, navigateur | `{1: bool}` : une application écoute |
| 131 | `AppPoll` | complet | `{1: bool}` : la fenêtre a été appelée |

- Le noyau garde un drapeau volatil, sans donnée. `AppPoll` le rend puis l'efface : un appel
  n'est remis qu'une fois.
- Une application « écoute » si son dernier `AppPoll` date de moins de 10 secondes.
  `ShowApp` sans application à l'écoute répond `false` **et abandonne l'appel** : une fenêtre
  ne doit pas surgir plusieurs minutes plus tard. Le noyau ne lance aucun exécutable.
- `ShowApp` est bornée à une par seconde ; au-delà : `Throttled`.
- `AppPoll` est refusée au profil navigateur (`Unauthorized`).
- Journal : `event=request op=show_app` et `op=app_poll`, comme toute requête.

Utilisations :

- **Extension** : le message `{"type":"show"}` de l'hôte natif devient `ShowApp`. Réponse
  `false` : l'hôte répond `no_app` et l'extension affiche « Ouvrez Hirzla sur ce poste. ».
- **Instance unique** : `hirzla-desktop` envoie `ShowApp` à son démarrage, sur une connexion
  à part, sans démarrer de noyau ni se durcir. Réponse `true` : il s'arrête, la première
  instance montre sa fenêtre. Sur `Throttled`, il réessaie une fois après 1,1 s.

### 18.1 Saisie dans une autre application (ADR 0072)

| Code | Nom | Profils | Arguments | Réponse |
| --- | --- | --- | --- | --- |
| 132 | `AutoTyped` | complet | `{1: quoi, 2: bool terminal}` | aucune |

`quoi` vaut 1 (identifiant), 2 (mot de passe), 3 (identifiant, Tab, mot de passe) ou 4 (autre
champ) ; une autre valeur : `InvalidInput`. L'opération n'écrit qu'une ligne du journal,
`event=auto_type what=<username|password|username_and_password|other>
target=<terminal|application>` : ni secret, ni identifiant de secret, ni nom d'application
(§ 8). Elle ne touche pas au coffre et ne compte pas comme activité.

La frappe elle-même est faite par `hirzla-desktop` (`hirzla_keystore::platform::type_into`),
après un `Read` par champ : le noyau ne tape rien. Systèmes pris en charge : Windows
(`SendInput`), macOS (écriture dans le champ, ADR 0072 § 9) et Linux sous X11
(XTEST) ; pas Wayland.

### 18.2 Points ouverts

1. **Fenêtre réduite pour le déverrouillage** (ADR 0071, décision 3) : pas encore faite ; la
   fenêtre revient à sa taille habituelle sur l'écran de déverrouillage.
2. **Tout client complet peut prendre l'appel** : le noyau distingue deux profils, pas
   `hirzla-desktop` de la ligne de commande. La ligne de commande n'envoie pas `AppPoll`.

## 19. Export chiffré d'un casier (version 10)

Décision : ADR 0077. Format du fichier : `format.md` § 16. Le noyau parle en plus la
**version 10**, qui écrit une copie chiffrée d'un casier du coffre et importe une telle copie
comme un nouveau casier. Codes : opérations **140 à 149**, erreurs **140 à 149** réservées.
Code : `crates/hirzla-core/src/locker_export`, `hirzla_vault::export`.

La version 9 est celle du mode Self (fichier clé d'`ImportKdbx`, § 16) : l'export prend la
version 10. Une requête d'export en version 9 reçoit `UnsupportedVersion`.

### 19.1 Aiguillage

Mêmes trames, même profil CBOR, même décodage strict (§ 4, § 5). Une trame dont la clé 3 vaut
140 à 149 va à l'export ; elle doit porter `v = 10`, sinon `UnsupportedVersion` avec `{2: [10]}`. Un code de la
plage sans opération : `UnknownOperation`. Les réponses portent `v = 10`. Réservé au profil
complet : le profil navigateur reçoit `Unauthorized`, et le refus est journalisé. `Status` (§ 6)
n'annonce pas la version 10 : un noyau plus ancien répond `UnknownOperation` dans sa propre
version.

Le noyau lit et écrit **lui-même** le fichier, au chemin absolu donné (4 096 octets au plus) : un
export peut dépasser la taille d'une trame (8 Mio). Il l'écrit en `0600`, sans jamais remplacer
un fichier existant (création exclusive), et l'efface si l'écriture échoue. Argon2id, le sceau
et l'accès au fichier se font **hors du verrou du noyau** : les autres requêtes ne
l'attendent pas. Ces opérations comptent comme une activité pour le verrouillage automatique.

### 19.2 Opérations

| Code | Nom | Arguments | Réponse |
| --- | --- | --- | --- |
| 140 | `LockerExport` | `{1: casier bstr(16), 2: chemin tstr, 3?: mot de passe tstr}` | `{1?: phrase tstr, 2: {1: secrets, 2: corbeille, 3: fichiers joints, 4: liens écartés}}` |
| 141 | `LockerImport` | `{1: chemin tstr, 2: mot de passe tstr, 3?: nom tstr}` | `{1: casier bstr(16), 2: {1: secrets, 2: fichiers joints, 3: dossiers créés, 4: refusés}}` |

- **`LockerExport`** : sans mot de passe, le noyau tire une phrase de 8 mots de la liste
  française du générateur, séparés par `-` (88 bits), et la rend dans la clé 1, **une seule
  fois** ; il ne la garde pas. Avec un mot de passe, il exige 16 caractères au moins après NFC,
  dont 8 distincts (`ExportPasswordWeak`), et la clé 1 est absente. Le casier doit être un
  casier du coffre : un casier partagé d'un serveur reçoit `ExportUnsupported` (ADR 0077 § 6).
  Les nombres disent ce qui a été écrit, ce qui est resté à la corbeille et les liens vers
  d'autres casiers retirés.
- **`LockerImport`** : le fichier est entièrement vérifié avant la première écriture
  (`format.md` § 16.4). Le nouveau casier prend le nom donné (1 à 256 octets) ou celui du
  fichier. Importer deux fois crée deux casiers.
- Chemin relatif ou vide, mot de passe vide, nom vide : `InvalidInput`. Casier inconnu ou
  fichier absent : `NotFound`. Coffre verrouillé : `Locked`, avant toute lecture ou écriture.

### 19.3 Erreurs et journal

| Code | Nom | Sens |
| --- | --- | --- |
| 140 | `ExportPasswordWeak` | Mot de passe choisi sous le plancher |
| 141 | `ExportKeyRejected` | Mot de passe faux, ou manifeste altéré |
| 142 | `ExportMalformed` | Pas un export, ou fichier altéré, tronqué ou incohérent |
| 143 | `ExportTooLarge` | Casier ou fichier au-delà des limites (`format.md` § 16.5) |
| 144 | `ExportFileExists` | Un fichier existe déjà au chemin d'export |
| 145 | `ExportUnsupported` | Casier partagé d'un serveur, ou fichier d'une version plus récente |

Les codes généraux 1 à 5, 7, 11, 13, 14, 16 et 17 gardent leur sens. Aucun message ne contient
de mot de passe, de chemin ni de nom. Le journal n'écrit que l'opération et le nom du résultat :
`event=export_request op=<locker_export|locker_import> result=<ok|nom>`.

### 19.4 Ligne de commande

| Commande | Requêtes |
| --- | --- |
| `casier exporter CASIER FICHIER [--mot-de-passe]` | `List` (résolution de CASIER parmi les casiers du coffre), `LockerExport` |
| `casier importer FICHIER [--nom NOM]` | `LockerImport` |

- Sans `--mot-de-passe`, la phrase tirée est écrite sur la **sortie d'erreur**, jamais sur la
  sortie standard. Avec, le mot de passe est demandé deux fois sans écho (ou lu sur l'entrée
  standard). Aucun secret en argument (§ 11).
- `casier importer` demande le mot de passe sans écho.
- La ligne de commande rend le chemin absolu avant de l'envoyer.

### 19.5 Points ouverts

1. **Casiers partagés** : l'action 4 de `roles.md` (export par un `Owner` avec quorum, événement
   `locker_exported`) attend un ADR qui l'ajoute au courrier des accords.
2. **Variante scellée pour la clé publique d'un collègue** : version 2 du fichier (ADR 0077 § 7).

## 20. Dossiers dans les casiers (version 11)

Décision : ADR 0076. Format : `format.md` § 7.5 (dossiers d'un casier, champ `folder` d'un
secret, format du coffre v3). Le noyau parle en plus la **version 11**, qui lit l'arbre des
dossiers de chaque casier, crée, renomme, déplace et supprime un dossier, et range un secret.
Codes : opérations **150 à 159**, erreurs **150 à 159** réservées (aucune n'est définie : les
codes généraux du § 7 suffisent). Code : `crates/hirzla-core/src/folders`.

Un dossier range les secrets d'un casier ; il ne porte ni clé ni droit. Les mêmes opérations
valent pour les casiers du coffre et pour les casiers partagés du mode Serveur.

### 20.1 Aiguillage

Mêmes trames, même profil CBOR, même décodage strict (§ 4, § 5). Une trame dont la clé 3 vaut
150 à 159 va aux dossiers ; elle doit porter `v = 11`, sinon `UnsupportedVersion` avec
`{2: [11]}`. Un code de la plage sans opération : `UnknownOperation`. Les réponses portent
`v = 11`. Ces opérations sont réservées au profil complet : le profil navigateur reçoit
`Unauthorized`, et le refus est journalisé. `Status` n'annonce pas la version 11 : un client la
découvre en l'essayant (un noyau plus ancien répond `UnknownOperation` ou
`UnsupportedVersion`, et le client montre le coffre sans dossiers).

### 20.2 Types

**Dossier** : `{1: id bstr(16), 2: nom tstr, 3?: parent bstr(16)}`. Clé 3 absente : à la
racine du casier. C'est le dossier tel que l'**arbre affiché** le place (`format.md` § 7.5 :
cycles rattachés à la racine, dossiers supprimés absents, leur contenu remonté à l'ancêtre
actif le plus proche).

**Arbre d'un casier** : `{1: casier bstr(16), 2: [dossier], 3: [{1: secret bstr(16), 2: dossier
bstr(16)}]}`. La clé 2 liste les dossiers actifs, triés par nom sans tenir compte de la casse,
puis par identifiant. La clé 3 donne, pour chaque secret non purgé qui ne s'affiche pas à la
racine, le dossier où il s'affiche ; triée par secret. Un secret absent de la clé 3 est à la
racine.

### 20.3 Opérations

| Code | Nom | Coffre | Arguments | Résultat |
| --- | --- | --- | --- | --- |
| 150 | `FolderTree` | ouvert | `{1?: casier}` | `{1: [arbre]}` |
| 151 | `FolderCreate` | ouvert | `{1: casier, 2: nom, 3?: parent}` | `{1: dossier}` |
| 152 | `FolderRename` | ouvert | `{1: casier, 2: dossier, 3: nom}` | — |
| 153 | `FolderMove` | ouvert | `{1: casier, 2: dossier, 3?: parent}` | — |
| 154 | `FolderDelete` | ouvert | `{1: casier, 2: dossier}` | `{1: secrets mis à la corbeille uint}` |
| 155 | `SecretMove` | ouvert | `{1: casier, 2: secret, 3?: dossier}` | — |

Détails :

1. **`FolderTree`** — sans casier : un arbre par casier que ce poste détient, ceux du coffre
   puis les casiers partagés. Avec un casier inconnu : `NotFound`.
2. **Nom** — 1 à 255 octets UTF-8, sans caractère de contrôle ; `/` est permis. Deux frères
   peuvent porter le même nom. Sinon `InvalidInput`.
3. **`FolderCreate`** — le noyau tire l'identifiant. Parent absent : à la racine. Le parent
   doit être un dossier actif du même casier ; 2 048 dossiers au plus par casier, supprimés
   compris ; profondeur de 32 au plus. Sinon `InvalidInput`. Dans un coffre v1 ou v2, le
   premier dossier passe le fichier en v3 dans la même transaction (`format.md` § 5.3).
4. **`FolderMove`** — parent absent : à la racine. Un dossier ne se range ni sous lui-même ni
   sous un de ses descendants, ni au-delà de 32 niveaux (`InvalidInput`).
5. **`FolderDelete`** — met à la corbeille chaque secret actif affiché dans le dossier ou un de
   ses sous-dossiers (une version par secret, qui garde son champ `folder`), puis marque le
   dossier et ses sous-dossiers supprimés. Rend le nombre de secrets mis à la corbeille.
   Restaurer un de ces secrets le montre dans l'ancêtre actif le plus proche.
6. **`SecretMove`** — dossier absent : à la racine (le champ est écrit `null`). Le dossier doit
   être actif dans le casier du secret (`InvalidInput`) ; un secret purgé ou absent :
   `NotFound`. Ranger un secret là où il est déjà n'écrit rien. Déplacer un secret vers un
   **autre casier** n'est pas un rangement et n'existe pas ici.
7. **Casiers partagés** — créer, renommer, déplacer ou supprimer un dossier écrit les
   métadonnées du casier : il faut un rôle qui écrit (`Editor` et plus) ; ranger un secret est
   une écriture de ce secret. Un rôle qui ne le permet pas : `InvalidInput`, comme les autres
   écritures refusées d'un casier partagé (§ 15.4). Les noms restent scellés : le serveur ne
   les voit jamais.
8. **Autres opérations** — `List` (5) et `Create` (7) ne changent pas : un client combine
   `List` et `FolderTree`, et crée un secret dans un dossier par `Create` puis `SecretMove`.
   La recherche de `List` porte sur tout le coffre, sans critère de dossier. `RestoreVersion`
   (67) garde le dossier **actuel** du secret. `History` compte un rangement comme un changement
   du champ 4.

### 20.4 Erreurs et journal

Les codes généraux 1 à 5, 7, 11, 13, 14, 16 et 17 gardent leur sens. Aucun message ne contient
de nom de dossier ni d'identifiant. Le journal du noyau n'écrit que l'opération et le nom du
résultat : `event=folder_request op=<nom> result=<ok|nom>`, avec les noms `folder_tree`,
`folder_create`, `folder_rename`, `folder_move`, `folder_delete`, `secret_move`.

### 20.5 Ligne de commande

| Commande | Requêtes |
| --- | --- |
| `dossier liste [--casier C]` | `List`, `FolderTree` |
| `dossier creer CHEMIN [--casier C]` | `List`, `FolderTree`, `FolderCreate` (un par dossier manquant) |
| `dossier renommer CHEMIN NOM [--casier C]` | `List`, `FolderTree`, `FolderRename` |
| `dossier deplacer CHEMIN DESTINATION [--casier C]` | `List`, `FolderTree`, `FolderMove` |
| `dossier supprimer CHEMIN [--casier C] [--oui]` | `List`, `FolderTree`, `FolderDelete` |
| `mv NOM \| --id ID DESTINATION` | `List`, `FolderTree`, `SecretMove` |

- Sans `--casier`, le casier personnel. C : nom d'un casier, sans tenir compte de la casse, ou
  début de son identifiant (4 chiffres hexadécimaux au moins).
- Un CHEMIN sépare les noms par `/` ; `/` seul désigne la racine. Un élément `#` suivi d'au
  moins 4 chiffres hexadécimaux désigne un dossier par le début de son identifiant (affiché
  par `dossier liste`) : en tête de chemin, dans tout le casier ; plus loin, parmi les
  sous-dossiers du précédent. C'est ainsi qu'on désigne un nom qui contient `/` ou deux frères
  de même nom.
- `dossier liste` affiche chaque dossier avec son identifiant abrégé et le nombre de secrets
  actifs qu'il contient directement, et le nombre de secrets à la racine.
- `dossier supprimer` dit combien de secrets iront à la corbeille et demande « oui » ; hors
  terminal, `--oui` est obligatoire.
- `mv` range le secret dans un dossier de **son** casier.

### 20.6 Points ouverts

1. **Création dans un dossier en une écriture** : `Create` ne prend pas de dossier ; créer un
   secret dans un dossier en écrit deux versions. Une clé de `Create` demanderait une nouvelle
   version de l'opération 7.
2. **Glisser-déposer** dans l'application de poste : hors de ce lot (ADR 0076 § 10).

L'export de casier (§ 19) écrit le chemin du dossier où chaque secret est affiché ; l'import
recrée ces dossiers dans le nouveau casier (ADR 0076 § 8, `format.md` § 16.4) et compte les
dossiers créés (clé 3 du compte rendu de `LockerImport`).

## 21. Méthodes de déverrouillage matérielles (version 12)

Décision : ADR 0075. Le coffre s'ouvre avec Windows Hello, Touch ID (clé de la Secure Enclave)
ou une clé de sécurité FIDO2 (`hmac-secret`, sémantique WebAuthn PRF), **à côté** du mot de
passe maître, qui reste toujours. Le format est au `format.md` § 4.2.1. Codes : opérations
**160 à 169**, erreurs **160 à 169**. Code : `crates/hirzla-core/src/methods`, facteurs
matériels dans `crates/hirzla-keystore/src/unlock`.

### 21.1 Aiguillage

Mêmes trames, même profil CBOR, même décodage strict (§ 4, § 5). Une trame dont la clé 3 vaut
160 à 169 va à cette famille ; elle doit porter `v = 12`, sinon `UnsupportedVersion` avec
`{2: [12]}`. Un code de la plage sans opération : `UnknownOperation`. Les réponses portent
`v = 12`. Profil complet seulement : le profil navigateur reçoit `Unauthorized`, et le refus est
journalisé. `Status` n'annonce pas la version 12 : un client la découvre en l'essayant.

### 21.2 Types

| Nom | Encodage |
| --- | --- |
| Méthode | `{1: rang uint (0 à 7), 2: kind uint, 3: utilisable ici bool, 4: PIN à demander bool}` |
| `kind` | 1 mot de passe, 2 TPM, 3 Secure Enclave (Touch ID), 4 FIDO2, 5 Windows Hello, 6 kit de recouvrement, 7 Android Keystore, 8 mot de passe lié au poste (`format.md` § 4.2, § 4.2.2) |
| PIN | `tstr` de 1 à 63 octets (CTAP 2.1) |

« Utilisable ici » : le mot de passe toujours ; la méthode liée (8) quand le matériel de ce
poste tient la clé qu'elle nomme ; une méthode matérielle quand ce poste a le
facteur de ce type, disponible maintenant, et lit son `keystore_blob`. « PIN à demander » : le
client doit demander le PIN de la clé de sécurité et le transmettre (FIDO2 sous Linux et
macOS) ; sous Windows, le système le demande lui-même.

### 21.3 Opérations

| Code | Nom | Coffre | Arguments | Résultat |
| --- | --- | --- | --- | --- |
| 160 | `UnlockMethods` | existant, ouvert ou non | — | `{1: [méthode], 2: [kind enrôlable sur ce poste], 3?: lié bool, 4?: liable ici bool}` |
| 161 | `EnrollMethod` | ouvert | `{1: kind (3, 4, 5 ou 7), 2: mot de passe maître tstr, 3?: PIN, 4?: risque classique accepté bool}` | `{1: rang}` |
| 162 | `UnlockWithMethod` | verrouillé | `{1: rang, 2?: PIN}` | — |
| 163 | `RemoveMethod` | ouvert | `{1: rang}` | — |
| 164 | `BindToDevice` | ouvert | `{1: mot de passe maître tstr, 2?: sans kit accepté bool}` | — |
| 165 | `Unbind` | ouvert | `{1: mot de passe maître tstr}` | — |

- `UnlockMethods` lit l'en-tête en clair quand le coffre est verrouillé ; aucun geste.
- `EnrollMethod` : frein (§ 6) ; coffre ouvert ; pour Windows Hello (5) et Touch ID (3),
  méthodes à cryptographie classique seulement, la clé 4 doit valoir `true`, sinon
  `ClassicalFactorNotAccepted`, **avant** la vérification du mot de passe (aucun essai du frein
  consommé) et avant tout geste (ADR 0075 § 4, décision du mainteneur du 2026-11-18) ; la clé
  4 est ignorée pour FIDO2, et absente vaut `false`. Puis vérification du mot de passe maître (un mot de passe faux
  compte comme un échec de déverrouillage) ; huit méthodes au plus, vérifié **avant** le
  geste ; PIN exigé avant le geste si le facteur le demande ; geste ; puis le noyau vérifie
  que le même coffre est toujours ouvert et réécrit l'en-tête. Windows Hello, Touch ID et
  Android Keystore remplacent leur méthode sur place ; chaque clé FIDO2 en ajoute une.
- Android Keystore (7, ADR 0080 § 4.1) : le noyau n'a pas de fenêtre ; le **client** affiche
  `BiometricPrompt` **avant** d'envoyer `EnrollMethod` ou `UnlockWithMethod`, et le noyau
  calcule le HMAC dans les 5 secondes qui suivent. Passé ce délai, `MethodCancelled`. La clé 4
  est ignorée : la méthode n'est pas classique seulement.
- Trousseau iOS (9, ADR 0090 § 4) : le noyau tourne dans le processus de l'application ; la
  lecture de l'élément affiche elle-même la feuille Face ID ou Touch ID du système. La clé 4
  est ignorée : l'oracle est symétrique. Remplacée sur place comme Android Keystore.
- `UnlockWithMethod` : frein ; méthode lue dans l'en-tête en clair ; geste ; ouverture avec
  tous les contrôles de `format.md` § 5.3. Un refus du matériel ou une ouverture qui échoue
  comptent comme un échec de déverrouillage (même frein que le mot de passe) ; une
  annulation, un matériel absent ou une clé disparue ne comptent pas.
- `RemoveMethod` : la dernière méthode seulement (`Unsupported` sinon) ; le mot de passe et le
  kit (`InvalidInput`) ne se retirent pas ici. La clé Windows Hello ou Android Keystore est
  ensuite supprimée du système.
- `BindToDevice` (ADR 0087, `format.md` § 4.2.2) : frein ; coffre ouvert et non lié
  (`Unsupported` sinon) ; ce poste doit pouvoir lier (Secure Enclave, Android Keystore :
  `MethodUnavailable` sinon) ; **un kit de recouvrement présent, ou la clé 2 à `true`**, sinon
  `RecoveryRequired`, avant la vérification du mot de passe ; puis mot de passe maître (un
  mot de passe faux compte comme un échec de déverrouillage), création de la clé matérielle
  **sans geste**, et réécriture de l'en-tête : la méthode liée remplace le mot de passe au rang
  0 et le fichier passe en version 4. Un lien sans kit s'écrit au journal
  `kind=bound_without_recovery`.
- `Unbind` : frein ; coffre ouvert et lié (`Unsupported` sinon) ; mot de passe maître et
  matériel de ce poste ; la méthode du mot de passe revient au rang 0, la clé matérielle est
  supprimée du système quand elle y vit (Android Keystore).
- **Coffre lié** : `Unlock` (2) avec le mot de passe ouvre le coffre lié, le noyau demandant
  au matériel de ce poste son matériau sans geste ; si ce matériel manque ou ne tient pas la
  clé (autre poste, réinitialisation), `Unsupported`, et le client propose le kit de
  recouvrement. `ChangePassword` (63) et `EnrollMethod` vérifient le mot de passe de même. Une
  ouverture par le kit impose un nouveau mot de passe, écrit **délié** : le client propose de
  lier de nouveau.
- Le geste se fait **hors du verrou du noyau** (comme l'import KeePass) : les autres clients et
  le verrouillage automatique continuent. Un seul geste à la fois : une seconde demande qui en
  exige un reçoit `Busy`. Le système abandonne après 60 s.

### 21.4 Erreurs et journal

| Code | Nom | Sens |
| --- | --- | --- |
| 160 | `MethodUnavailable` | Pas de matériel, système trop ancien, prise en charge non compilée, ou `keystore_blob` illisible par ce poste |
| 161 | `MethodCancelled` | Annulé par l'utilisateur, ou délai du système dépassé |
| 162 | `MethodInvalidated` | La clé matérielle n'existe plus ou ne correspond plus (supprimée, empreintes changées, Windows Hello réinitialisé, clé FIDO2 réinitialisée ou autre clé présentée) : le client propose le mot de passe puis le réenrôlement |
| 163 | `PinRequired` | PIN absent ou faux ; le nombre d'essais restants n'est pas donné |
| 164 | `PinBlocked` | Clé de sécurité bloquée |
| 165 | `ClassicalFactorNotAccepted` | Ajout de Windows Hello ou Touch ID sans l'acceptation explicite du risque post-quantique résiduel (clé 4 d'`EnrollMethod`) ; le client affiche l'avertissement et fait confirmer |
| 166 | `RecoveryRequired` | `BindToDevice` sans kit de recouvrement et sans l'acceptation explicite de perdre le coffre avec le poste (clé 2) ; le client propose de créer un kit, ou fait confirmer |

Les codes généraux gardent leur sens : `UnlockFailed` (mot de passe maître faux, refus du
matériel, en-tête altéré), `Throttled` avec `{1: secondes}`, `Locked`, `AlreadyUnlocked`,
`NoVault`, `NotFound` (pas de méthode à ce rang), `InvalidInput`, `Unsupported`, `Busy`. Le
journal écrit `event=unlock_method op=<nom> kind=<hello|enclave|fido|android|-> result=<ok|nom>` :
ni nom de clé, ni identifiant de clé, ni rang, ni PIN. Un ajout refusé faute d'acceptation
s'écrit `result=classical_factor_not_accepted`.

Une méthode Windows Hello ou Touch ID déjà enrôlée continue d'ouvrir le coffre
(`UnlockWithMethod` ne demande aucune acceptation).

### 21.5 Ligne de commande

| Commande | Requêtes |
| --- | --- |
| `methods` | `UnlockMethods` |
| `methods add hello\|touchid\|fido2` | `EnrollMethod` (mot de passe maître redemandé sans écho ; PIN demandé si le noyau répond `PinRequired`). `hello` et `touchid` exigent `--accepter-risque-classique` : sans elle, l'avertissement s'affiche et la commande échoue sans rien demander |
| `methods remove RANG` | `RemoveMethod` |
| `methods bind [--sans-kit]` | `BindToDevice` (mot de passe redemandé sans écho ; `--sans-kit` accepte de perdre le coffre avec le poste quand il n'a pas de kit) |
| `methods unbind` | `Unbind` (mot de passe redemandé sans écho) |
| `unlock --materiel [RANG]` | `Status`, `UnlockMethods`, `UnlockWithMethod` (sans rang : la première méthode matérielle utilisable), `Status` |

### 21.6 Points ouverts

Voir l'ADR 0075 : FIDO2 sous Linux et macOS par la fonctionnalité `fido2-hid`, activée dans le
noyau livré (une compilation sans elle répond `MethodUnavailable` pour FIDO2) ; premier plan de la fenêtre Windows Hello ou WebAuthn ouverte par un noyau sans
fenêtre.

## 22. Codes TOTP (version 13)

Décision : ADR 0078. Format : `format.md` § 8.3 (champ 12 `totp`, `TotpConfig`, types 1 et 3 ;
aucun changement). Le noyau parle en plus la **version 13**, qui calcule le code TOTP d'un
secret (RFC 6238, `hirzla_crypto::totp`, HMAC d'AWS-LC) et pose, retire ou crée un TOTP. Codes :
opérations **170 à 179**, erreurs **170 à 179** réservées (aucune n'est définie : les codes
généraux du § 7 suffisent). Code : `crates/hirzla-core/src/totp`.

Numérotation : la version 10 et la section 19 sont l'export de casier, la version 11 et la
section 20 les dossiers (ADR 0076), la version 12 et la section 21 le déverrouillage
matériel (ADR 0075).

**La graine TOTP ne quitte jamais le noyau.** Aucune opération ne la rend ; `Read` (6) du
champ 12 répond `Unsupported` (§ 5.3).

### 22.1 Aiguillage

Mêmes trames, même profil CBOR, même décodage strict (§ 4, § 5). Une trame dont la clé 3 vaut
170 à 179 va aux codes TOTP ; elle doit porter `v = 13`, sinon `UnsupportedVersion` avec
`{2: [13]}`. Un code de la plage sans opération : `UnknownOperation`. Les réponses portent
`v = 13`. Ces opérations sont réservées au profil complet : le profil navigateur reçoit
`Unauthorized`, et le refus est journalisé (ADR 0026 ne donne au profil navigateur que des
opérations liées à une origine). `Status` (§ 6) n'annonce pas la version 13 : un client la
découvre en l'essayant (un noyau plus ancien répond `UnknownOperation` ou
`UnsupportedVersion`).

### 22.2 Types

**Saisie TOTP** — `tstr`, 4 096 octets au plus (`Malformed` au-delà), non vide après retrait
des blancs (`InvalidInput`). Écriture seulement. Le noyau accepte :

- une adresse `otpauth://totp/LIBELLÉ?secret=…` ; paramètres lus : `secret` (base32,
  obligatoire), `algorithm` (`SHA1`, `SHA256`, `SHA512`), `digits`, `period`, `issuer` (à
  défaut, le préfixe `Émetteur:` du libellé) ; les autres paramètres sont ignorés ;
- une clé secrète seule en base32 (casse indifférente ; espaces, tirets et `=` ignorés), avec
  HMAC-SHA-1, 6 chiffres et 30 s.

Refusés (`InvalidInput`) : un autre schéma, `otpauth://hotp/`, `encoder=steam`, deux
paramètres `secret`, un base32 non valide, toute valeur hors des bornes de `TotpConfig`
(graine 10 à 128 octets, 6 à 8 chiffres, période 15 à 300 s, émetteur 256 octets au plus).

**Code** — résultat de `TotpCode` :

| Clé | Nom | Type | Règle |
| --- | --- | --- | --- |
| 1 | code | `tstr` | Chiffres décimaux seuls, autant que la clé 4 |
| 2 | secondes restantes | `uint` | 1 à la période : secondes avant le changement de code |
| 3 | période | `uint` | 15 à 300 |
| 4 | chiffres | `uint` | 6 à 8 |
| 5 | algorithme | `uint` | 1 SHA-1, 2 SHA-256, 3 SHA-512 |
| 6 | émetteur | `tstr` | Si la configuration en a un |
| 7 | code suivant | `tstr` | Si la requête l'a demandé ; même longueur que la clé 1 |

### 22.3 Opérations

| Code | Nom | Coffre | Arguments | Résultat |
| --- | --- | --- | --- | --- |
| 170 | `TotpCode` | ouvert | `{1: casier, 2: secret, 3?: suivant bool}` | code |
| 171 | `TotpSet` | ouvert | `{1: casier, 2: secret, 3: saisie}` | — |
| 172 | `TotpClear` | ouvert | `{1: casier, 2: secret}` | — |
| 173 | `TotpCreate` | ouvert | `{1?: casier, 2: titre tstr, 3: saisie, 4?: identifiant tstr, 5?: [étiquette]}` | `{1: casier, 2: secret}` |

Détails :

1. **`TotpCode`** — le secret doit exister dans un casier que ce poste détient, ne pas être
   purgé et porter un TOTP, sinon `NotFound` (un secret à la corbeille donne encore son code).
   Le code est calculé sur l'horloge du système à l'instant de la requête ; une horloge
   antérieure à 1970 : `Internal`. Aucune correction de décalage : le site tolère d'ordinaire
   la période voisine (RFC 6238 § 5.2), et la clé 7 donne le code suivant à qui le demande.
   **`TotpCode` ne compte pas comme une activité** pour le verrouillage automatique (§ 6,
   point 4) : une fiche ouverte qui redemande le code à chaque période ne tient pas le coffre
   ouvert.
2. **`TotpSet`** — pose ou remplace le TOTP d'un secret de type 1 (mot de passe) ou 3 (code
   TOTP) ; un autre type : `InvalidInput`. Une saisie refusée n'écrit rien. Vaut pour un casier
   partagé selon le rôle du membre (§ 15.4). Une nouvelle version du secret est écrite, comme
   par `Update`.
3. **`TotpClear`** — retire le TOTP. `NotFound` si le secret n'en a pas. Un secret de type 3
   sans TOTP reste un secret valide (titre, identifiant, notes).
4. **`TotpCreate`** — crée un secret de type 3 avec le titre (non vide, sinon `InvalidInput`),
   le TOTP, l'identifiant et les étiquettes donnés (64 au plus). Casier personnel par défaut ;
   un casier partagé est permis selon le rôle du membre (§ 15.4). Les notes et le favori
   s'ajoutent ensuite par `Update` (8).
5. **Autres opérations** — `List` (5) rend les secrets de type 3 avec leur identifiant ;
   `History` (65) nomme le champ 12 par son numéro, ce qui dit à un client qu'un secret porte
   un TOTP sans en rien révéler. `Delete`, `RestoreSecret`, `ReadVersion` et `RestoreVersion`
   valent pour les secrets de type 3 comme pour tout secret. `Match` et `Fill` ne rendent
   jamais un code.

### 22.4 Erreurs et journal

Les codes généraux 1 à 5, 7, 11, 13, 14, 16 et 17 gardent leur sens. Aucun message ne contient
de code, de saisie, d'émetteur, de titre ni d'identifiant de secret. Le journal du noyau
n'écrit que l'opération et le nom du résultat : `event=totp_request op=<nom> result=<ok|nom>`,
avec les noms `totp_code`, `totp_set`, `totp_clear`, `totp_create` (§ 8).

### 22.5 Ligne de commande

| Commande | Requêtes |
| --- | --- |
| `totp NOM \| --id ID [--stdout] [--suivant]` | `List` (résolution), `TotpCode`, `Status` |
| `totp NOM \| --id ID --definir` | `List`, `TotpSet` |
| `totp NOM \| --id ID --retirer` | `List`, `TotpClear` |
| `totp NOM --creer [--identifiant U] [--casier C] [--tag T]…` | (`List` pour C), `TotpCreate` |

- Le code suit la règle de `get` (§ 11) : copié avec effacement après `clipboard_clear_s`, ou
  écrit sur la sortie standard si elle n'est pas un terminal ou avec `--stdout`. Le temps qui
  reste s'écrit sur la **sortie d'erreur** ; dans les 5 dernières secondes, la commande
  rappelle `--suivant`, qui donne le code de la période suivante.
- `--definir` et `--creer` **demandent** la saisie sans écho (ou la lisent sur l'entrée
  standard) : aucun secret en argument.
- Une seule action par commande ; `--creer` prend un NOM et refuse `--id`.

### 22.6 Points ouverts

1. **Extension** : pas de code TOTP pour le profil navigateur. Il faudrait une opération liée
   à l'origine (ADR 0026), un message de l'hôte natif et une interface ; ADR à venir.
2. **Lecture d'un QR code** : pas faite (dépendance de traitement d'image qui verrait la
   graine).
3. **Horloge déréglée** : le noyau ne peut pas la détecter sans réseau ; un code refusé par le
   site en est le seul signe.

## 23. Clés d'accès (version 14)

Décision : ADR 0079. Format : `format.md` § 8.3 (type 4 `Passkey`, champs 40 à 47 ; aucun
changement). Le noyau parle en plus la **version 14**, qui crée une clé d'accès WebAuthn, dit
lesquelles un site peut utiliser et signe un défi (`hirzla_crypto::webauthn`, ES256 et EdDSA
d'AWS-LC, COSE par `coset`). Codes : opérations **180 à 182**, erreurs **185 à 187**, plage
**180 à 189** réservée. Code : `crates/hirzla-core/src/passkey`.

**La clé privée ne quitte jamais le noyau.** Aucune opération ne la rend ; `Read` (6) du
champ 44 répond `Unsupported` (§ 5.3).

### 23.1 Aiguillage et profils

Une requête dont l'opération est dans 180 à 189 va aux clés d'accès ; elle doit porter
`v = 14` ou `v = 19` (§ 28.2), sinon `UnsupportedVersion` avec `{2: [14, 19]}`. Les trois opérations sont permises au
profil complet **et au profil navigateur** : le noyau vérifie lui-même le `rp_id` contre
l'origine (§ 23.3).

### 23.2 Opérations

| Code | Nom | Arguments | Résultat |
| --- | --- | --- | --- |
| 180 | `PasskeyCreate` | `{1: origine tstr, 2: rp_id tstr, 3: défi bstr(16..1024), 4: user.id bstr(1..64), 5: user.name tstr, 6?: user.displayName tstr, 7: [alg int] (1 à 16), 8?: [identifiant bstr], 9: uv uint, 10?: rp.name tstr}` | `{1: casier, 2: secret, 3: identifiant bstr, 4: clientDataJSON bstr, 5: attestationObject bstr, 6: authenticatorData bstr, 7: clé publique SPKI bstr, 8: alg int}` |
| 181 | `PasskeyCandidates` | `{1: origine, 2: rp_id, 3?: [identifiant bstr]}` | `[{1: casier, 2: secret, 3: identifiant bstr, 4: titre tstr, 5?: user.name tstr, 6?: user.displayName tstr}]` (256 au plus) |
| 182 | `PasskeyAssert` | `{1: origine, 2: rp_id, 3: défi bstr(16..1024), 4: casier, 5: secret, 6: uv uint}` | `{1: identifiant bstr, 2: clientDataJSON bstr, 3: authenticatorData bstr, 4: signature bstr, 5?: user.handle bstr}` |

`uv` : 1 `discouraged`, 2 `preferred`, 3 `required`. Identifiants de clé : 1 à 1 023 octets,
64 au plus par liste. Textes : 1 024 octets au plus sur le canal ; le coffre applique ses
propres limites (§ 8.3 de `format.md`), au-delà `InvalidInput`.

### 23.3 Règles

1. **`rp_id`** : l'origine est une origine `https` canonique (§ 6.1) ; le `rp_id` est un nom
   de domaine ASCII en minuscules (lettres, chiffres, `-`, `.`), sans adresse IP, de
   255 octets au plus ; l'hôte de l'origine est le `rp_id` ou se termine par `.rp_id` ; le
   `rp_id` n'est pas un suffixe public (liste compilée dans le noyau, sections ICANN et
   privée). Sinon `InvalidInput`, avant toute lecture du coffre.
2. **`clientDataJSON`** construit par le noyau :
   `{"type":"webauthn.create"|"webauthn.get","challenge":<base64url>,"origin":<origine>,"crossOrigin":false}`.
3. **Drapeaux** : UP, BE et BS toujours ; UV si le coffre a été ouvert il y a moins de
   5 minutes. Avec `uv = 3` hors de ce délai : `VerificationRequired` (185). AT à la
   création. Compteur de signatures toujours 0.
4. **Création** : premier algorithme admis (−7, −8) dans l'ordre du site, sinon
   `AlgorithmUnsupported` (187) ; une clé du coffre pour ce `rp_id` dont l'identifiant est
   dans la liste 8 : `CredentialExcluded` (186). Le secret est créé dans le casier
   personnel, ou en version 19 dans le casier et le dossier demandés (§ 28.2) : titre `rp.name` (sinon `rp_id`), champ 10 `user.name`, champs 40 à 45 et 47
   (vrai) ; le champ 46 n'est pas écrit. Attestation `none`, AAGUID de Hirzla.
5. **Candidats** : clés actives de type 4 dont le champ 40 est exactement le `rp_id` ; avec
   la liste 3, celles dont l'identifiant y figure ; sans elle, celles qui sont
   découvrables.
6. **Signature** : la clé doit être une clé active de type 4 de ce `rp_id`, sinon
   `NotFound` sans autre détail ; message signé `authenticatorData ‖ SHA-256(clientDataJSON)`,
   ECDSA DER pour −7, Ed25519 pour −8.
7. Les trois opérations comptent comme une activité pour le verrouillage automatique.

### 23.4 Erreurs et journal

| Statut | Nom |
| --- | --- |
| 185 | `VerificationRequired` |
| 186 | `CredentialExcluded` |
| 187 | `AlgorithmUnsupported` |

Les codes généraux 1 à 5, 7, 11, 13, 16 et 17 gardent leur sens. Le journal n'écrit que
`event=passkey_request op=<passkey_create|passkey_candidates|passkey_assert> result=<ok|nom>` :
jamais le site, le compte, le défi, l'identifiant ni la signature.

### 23.5 Hôte natif

Messages `passkey_create` (`origin`, `rpId`, `rpName`, `challenge`, `userId`, `userName`,
`displayName`, `algs`, `exclude`, `uv`), `passkey_candidates` (`origin`, `rpId`, `allow`) et
`passkey_assert` (`origin`, `rpId`, `challenge`, `locker`, `id`, `uv`). Octets en base64url
sans remplissage ; listes en texte séparé par des virgules (ADR 0027 : JSON plat) ; `uv` en
toutes lettres. Réponses : `credential`, `clientData`, `attestation`, `authData`,
`publicKey`, `alg` ; `candidates` (`locker`, `id`, `credential`, `title`, `userName`,
`displayName`) ; `credential`, `clientData`, `authData`, `signature`, `userHandle`. Refus :
le nom du code (`verification_required`, `credential_excluded`, `algorithm_unsupported`,
`invalid_input`…).

### 15.11 Enrôlement d'un appareil par le serveur (opérations 190 à 198)

Décision : ADR 0081 (`sync-protocol.md` § 14). Le nouvel appareil N n'a pas de coffre ; ses
opérations (190 à 193) sont servies sans coffre ouvert. Celles de l'appareil de
certification E (194 à 196) exigent un coffre ouvert et un serveur rattaché et vérifié.

| Code | Nom | Appareil | Réseau | Arguments | Résultat |
| --- | --- | --- | --- | --- | --- |
| 190 | `DeviceEnrolStart` | N | oui | `{1: lien d'invitation}` | `{1: code de contrôle tstr(20)}` |
| 191 | `DeviceEnrolWait` | N | oui | — | `{1?: empreinte du membre}`, absente tant que le paquet n'est pas arrivé |
| 192 | `DeviceEnrolFinish` | N | oui | `{1: mot de passe maître, 2?: coût (comme `Init`), 3: empreinte du membre confirmée}` | — |
| 193 | `DeviceEnrolCancel` | N | non | — | — |
| 194 | `DeviceEnrolFetch` | E | oui | `{1: code tapé}` | `{1: empreinte du membre, 2: appareil bstr(16)}` |
| 195 | `DeviceEnrolApprove` | E | oui | `{1: appareil}` | — |
| 196 | `DeviceEnrolComplete` | E | oui | `{1: appareil}` | `{1?: casiers uint}`, absente tant que N ne s'est pas authentifié |
| 197 | `ServerInvitation` | E (ou tout appareil rattaché) | non | — | `{1: lien d'invitation, sur une ligne}` |
| 198 | `MemberDevices` | tout appareil rattaché | non | — | `{1: [appareil du membre]}` |

Détails :

1. **`DeviceEnrolStart`** — un coffre existe : `VaultExists`. Lien invalide :
   `InvitationInvalid` ; empreinte du serveur différente : `FingerprintMismatch`. Le noyau
   tire l'identifiant et les paires hybrides de N, les garde en mémoire seulement (perdues
   si le noyau s'arrête), et dépose la requête au rendez-vous du code avant `Auth`. Un
   serveur antérieur à l'ADR 0081 refuse le dépôt : `ServerRefused`. Un nouvel appel
   remplace l'enrôlement en cours.
2. **`DeviceEnrolWait`** — un relevé de la boîte de N, sans attente : l'interface rappelle
   toutes les 2 secondes. Paquet arrivé : il est ouvert et vérifié (signature de E,
   certificats sous la clé du membre reçue, clés de N), et l'empreinte du membre est rendue
   pour comparaison. Paquet qui ne s'ouvre pas ou ne se vérifie pas : `ApprovalInvalid`.
   Aucun enrôlement en cours : `NotFound`.
3. **`DeviceEnrolFinish`** — paquet pas encore arrivé : `NotFound`. Le champ 3 est
   l'empreinte que l'interface a affichée et que l'utilisateur a confirmée (saisie tolérée
   comme toute empreinte) ; si ce n'est pas celle du membre du paquet reçu :
   `FingerprintMismatch`, sans rien créer, l'enrôlement en cours est gardé. Crée le coffre avec
   l'identité reçue (`format.md` § 13, sans clé privée du membre, avec son propre casier
   personnel), l'ouvre, rattache le serveur du lien (empreinte vérifiée), s'authentifie, ce
   qui inscrit le certificat, et synchronise une fois. Après la création, un échec laisse le
   coffre créé et ouvert ; le rattachement se refait depuis l'écran du serveur.
4. **`DeviceEnrolFetch`** — appareil sans clé du membre : `Forbidden`. Code mal formé :
   `InvalidInput`. Aucun casier partagé où le membre a un rôle : `Unsupported`, avant de
   relever le rendez-vous (le même code resservira). Rien au rendez-vous (pas encore déposé, ou expiré après 10 minutes) :
   `NotFound`. Requête (identifiant et clés) qui ne redonne pas le code : `FingerprintMismatch`. L'interface affiche
   l'empreinte du membre et demande à l'utilisateur de la comparer avec celle de N.
5. **`DeviceEnrolApprove`** — appareil autre que celui de `DeviceEnrolFetch` : `NotFound`.
   Le coffre signe le certificat de N avec la clé du membre ; le noyau scelle le paquet et
   le dépose dans la boîte de N.
6. **`DeviceEnrolComplete`** — appareil autre que celui approuvé : `NotFound`. Tant que le
   certificat de N n'est pas au registre de transparence, résultat sans clé 1. Ensuite, une
   `DeviceAdd` dans chaque casier partagé où le membre a un rôle et qui n'est pas gelé ;
   aucun casier partagé : `Unsupported` (créez-en un d'abord). Un casier partagé créé plus tard
   par E reçoit aussi N.
7. **`ServerInvitation`** — serveur non rattaché : `NotJoined` ; empreinte pas encore
   confirmée : `ServerUnverified`. Le lien est reconstruit à partir de ce que l'appareil a
   vérifié (adresse, AC du site, empreinte) ; il ne contient aucun secret. L'application de
   poste et la ligne de commande l'affichent aussi en code QR, à lire avec l'appareil photo du
   téléphone, qui le colle ensuite dans « Rejoindre mon compte ».
8. **`MemberDevices`** — les appareils du membre tels que cet appareil les connaît, pour
   retrouver un téléphone perdu ou volé et le révoquer par `DeviceRevoke` (§ 15.3, ADR 0059).
   Serveur non rattaché : `NotJoined`. Sans réseau : l'état de la dernière synchronisation,
   lu dans le registre des clés local (inscriptions et révocations du membre) et dans les
   casiers tenus ici (appareils actifs et leurs certificats). Un appareil du membre est
   `{1: appareil bstr(16), 2: cet appareil bool, 3: révoqué bool, 4?: inscrit uint (ms),
   5?: émis uint (ms), 6?: code d'enrôlement tstr(20), 7: [casier]}` :
   - 2 : l'appareil de ce noyau, toujours présent ;
   - 3 : révoqué au registre ou dans un casier tenu ici ;
   - 4 : heure indicative du serveur à l'inscription du certificat au registre, absente si le
     registre local ne l'a pas encore ;
   - 5 : heure indicative d'émission du certificat, et 6 : le code que l'appareil affichait
     en rejoignant le compte (`sync-protocol.md` § 14, calculé sur son identifiant et ses
     clés publiques), présents seulement si un casier tenu ici porte le certificat (ou pour
     cet appareil) ; ce n'est pas le code de contrôle de `ServerIdentity` ;
   - 7 : casiers tenus ici où l'appareil est actif, c'est-à-dire ce qu'il a pu lire : après
     sa révocation, l'interface propose la liste de leurs secrets à changer.

   Ordre : cet appareil, puis les appareils actifs par inscription, les révoqués en dernier.
   Données publiques seulement ; le résultat ne dit rien des appareils des autres membres.

## 24. Adresses et étiquettes d'un secret (version 15)

Décision : ADR 0082. Format : `format.md` § 8.2 (ensembles `urls` et `tags` ; aucun
changement). Code : `crates/hirzla-core/src/proto.rs`, `service.rs`.

### 24.1 Opérations

| Code | Nom | Coffre requis | Arguments | Résultat |
| --- | --- | --- | --- | --- |
| 15 | `ReadSets` | ouvert | `{1: sélecteur}` | `{1: [url], 2: [étiquette]}` |
| 8 | `Update` (v15) | ouvert | `{1: sélecteur, 2?, 3?` comme en v1`, 4?: [url à ajouter], 5?: [url à retirer], 6?: [étiquette à ajouter], 7?: [étiquette à retirer]}` | — |

1. **`ReadSets`** — les éléments visibles des ensembles `urls` et `tags` du secret, sans
   doublon, étiquettes triées comme dans `List`. Un type sans adresses (note, clé SSH,
   connexion…) rend une liste 1 vide. Casier partagé : lu dans la copie du serveur, comme
   `Read`. Profil complet seulement (profil navigateur : `Unauthorized`). Compte comme une
   activité pour le verrouillage automatique.
2. **`Update`** — les clés 4 à 7 deviennent des ajouts et des retraits d'éléments de la
   **même** modification que les champs (une seule version, une seule opération de
   synchronisation). Chaque liste présente compte de 1 à 64 textes (adresse ≤ 2 048 octets,
   étiquette ≤ 128 octets), sans doublon (`Malformed` sinon) ; un élément ajouté et retiré
   dans la même requête : `InvalidInput`. Retirer un élément absent ne fait rien. Le coffre
   refuse une adresse sur un type qui n'en porte pas et un ensemble qui dépasserait ses bornes
   (32 adresses, 64 étiquettes) : `InvalidInput`.
3. Un `Update` de version 1, 2, 7 ou 8 qui porte les clés 4 à 7 : `Malformed`. `ReadSets` dans
   une requête de version antérieure : `UnknownOperation`.
4. Le client envoie la **différence** entre ce que `ReadSets` lui a rendu et ce que
   l'utilisateur a saisi, jamais la liste entière : un ajout fait entre-temps sur un autre
   appareil est conservé.

### 24.2 Journal

`event=request op=<read_sets|update> result=<ok|nom>`, comme les autres opérations générales :
jamais une adresse ni une étiquette.

## 25. Plusieurs coffres par appareil (version 16)

Décision : ADR 0085 (accepté). Première étape : registre des coffres, un noyau par coffre,
ligne de commande. Deuxième étape : création d'un coffre de plus par un point de connexion
provisoire (§ 25.9). Troisième étape : application de poste (§ 25.10). Quatrième étape :
hôte natif et extension (§ 25.11). Bascule du coffre de l'emplacement par défaut sur son
propre point de connexion : § 25.12. Cinquième étape : application Android (§ 25.13). Le
format du coffre, son annexe, le protocole de
synchronisation et la suite cryptographique ne changent pas. Code : `crates/hirzla-core/src/registry.rs`
(registre), `client/router.rs` (aiguillage), `client/creation.rs` (création),
`transport.rs`, `daemon.rs`, `service.rs` ; `apps/cli`.

Troisième étape : l'application de poste apprend l'aiguillage (§ 25.10). Quatrième étape :
l'hôte natif et l'extension (§ 25.11). Cinquième étape : l'application Android (§ 25.13),
dans son répertoire privé. `sdk/go` (point de connexion donné par l'appelant) ne connaît pas
l'aiguillage. Le § 25.5 dit comment les clients qui aiguillent cohabitent avec lui.

### 25.1 Registre des coffres

Le **registre des coffres** (`VaultRegistry`) est la liste locale des coffres de l'appareil.
Il ne contient ni clé ni secret, et il n'est pas authentifié : qui peut l'écrire peut déjà
remplacer le fichier d'un coffre. Le noyau ne lui fait donc pas confiance (§ 25.3).

| Système | Fichier |
| --- | --- |
| Linux | `$XDG_CONFIG_HOME/hirzla/coffres`, sinon `~/.config/hirzla/coffres` |
| macOS | `~/Library/Application Support/Hirzla/coffres` |
| Windows | `%APPDATA%\Hirzla\coffres` |

Contenu : `CBOR(Registry)`, au profil déterministe de `format.md` § 2.1, lu et vérifié par
`hirzla_vault::cbor` (aucune dépendance nouvelle).

| Clé | Nom | Type | Contraintes |
| --- | --- | --- | --- |
| 1 | `v` | `uint` | `1` |
| 2 | `vaults` | `array<VaultEntry>` | 0 à 16 entrées, rangées par `rank` strictement croissant |
| 3 | `default` | `bstr(16)` | Facultatif : le `vault_id` d'une entrée, coffre par défaut |

`VaultEntry` :

| Clé | Nom | Type | Contraintes |
| --- | --- | --- | --- |
| 1 | `vault_id` | `bstr(16)` | Celui de l'en-tête du coffre (`format.md` § 5.4) ; unique dans le registre |
| 2 | `path` | `tstr` | Chemin absolu du fichier du coffre, 1 à 4 096 octets, sans caractère de contrôle ; unique dans le registre |
| 3 | `alias` | `tstr` | **Alias de coffre** (`VaultAlias`) : 1 à 64 octets, sans caractère de contrôle, sans espace en tête ni en fin ; unique dans le registre, sans tenir compte de la casse |
| 4 | `rank` | `uint` | 0 à 2³² − 1 : ordre d'affichage |

L'alias est choisi par l'utilisateur et **reste en clair** : il sert à nommer un coffre
verrouillé. Un alias « Client X » révèle une relation à qui lit le disque ; la ligne de
commande le rappelle à l'inscription (« ce nom est lisible sans déverrouiller »).

**Lecture.** Un fichier absent vaut un registre vide. Sont refusés, sans réparation ni
réécriture d'office (la commande échoue et le dit) :

1. un fichier de plus de 131 072 octets, un encodage non canonique, une clé inconnue, un type
   inattendu, une version autre que 1 ;
2. plus de 16 entrées, des rangs non strictement croissants, deux entrées de même
   `vault_id`, de même chemin ou de même alias (sans tenir compte de la casse), un chemin
   relatif, un alias hors bornes, un `default` qui ne désigne aucune entrée ;
3. un fichier qui est un lien symbolique ou n'est pas un fichier ordinaire ; sous Unix, en
   plus, un chemin dont un composant est un lien symbolique (comme pour le coffre,
   `format.md` § 5.3, étape 1), un fichier dont l'utilisateur effectif n'est pas
   propriétaire, ou lisible ou inscriptible par le groupe ou les autres.

**Écriture.** Atomique : fichier temporaire `coffres.tmp` à côté (créé en `0600` sous Unix,
jamais par-dessus un fichier existant), écrit, vidé sur le disque, puis renommé. Le
répertoire est créé en `0700` sous Unix s'il manque. Deux écritures simultanées ne se
mélangent pas : la dernière l'emporte.

Les chemins qui ne sont pas de l'UTF-8 valide ne peuvent pas être inscrits.

### 25.2 Point de connexion d'un coffre

| Système | Point de connexion du coffre `<id>` |
| --- | --- |
| Linux, macOS | `core-<id>.sock` dans le répertoire du point de connexion par défaut (§ 2) |
| Windows | `\\.\pipe\hirzla-core-<SID de l'utilisateur>-<id>` |

`<id>` est le `vault_id` en hexadécimal minuscule (32 caractères). Les règles des § 2.1 et
2.2 s'appliquent telles quelles (répertoire privé, mode de la socket, DACL du tube, première
instance).

### 25.3 Noyau d'un coffre inscrit

Un noyau est lancé pour un coffre inscrit par
`hirzla-core --socket POINT --vault FICHIER --vault-id ID`, où `ID` est le `vault_id` du
registre (32 chiffres hexadécimaux). Sans `--socket` ni `HIRZLA_SOCKET`, `--vault-id` fait
écouter le noyau au point de connexion du coffre (§ 25.2).

Avec `--vault-id`, le noyau vérifie lui-même que le fichier est le coffre attendu :

1. **Au démarrage**, avant d'ouvrir son point de connexion : l'en-tête en clair du fichier
   (`format.md` § 5.4) doit porter cet identifiant. Fichier absent, illisible ou d'un autre
   coffre : le noyau ne démarre pas (code de sortie 1, événement `vault_refused`).
2. **À chaque ouverture** (`Unlock`, `UnlockWithMethod`, `RecoveryUnlock`) : le `vault_id`
   du coffre ouvert, celui que `header.auth` authentifie, est comparé à l'identifiant
   attendu. S'il diffère (fichier remplacé depuis le démarrage), le coffre est refermé
   aussitôt, la réponse est `Corrupt` et l'événement `vault_refused reason=id_mismatch` est
   journalisé.
3. **Il ne crée jamais de coffre** : `Init` et les opérations d'enrôlement qui créent le
   coffre (§ 15.11, 190 et 192) répondent `VaultExists` tant que le fichier existe, et
   `Unsupported` s'il a disparu.

Rien d'autre ne change : authentification des deux bouts (§ 3), durcissement (§ 9),
opérations et erreurs. **Une connexion ne parle qu'à un coffre** : aucun multiplexage, aucun
identifiant de coffre dans les messages. Un noyau ne lit pas le registre et ne connaît pas
les autres noyaux. Un noyau lancé sans `--vault-id` se comporte comme avant.

### 25.4 `VaultInfo`

| Code | Nom | Coffre requis | Arguments | Résultat |
| --- | --- | --- | --- | --- |
| 16 | `VaultInfo` | présent (verrouillé ou ouvert) | — | `{1: vault_id, 2?: mode, 3?: serveur}` |

1. `vault_id` — `bstr(16)` : celui du coffre ouvert, sinon celui de l'en-tête en clair du
   fichier, relu à chaque requête.
2. `mode` — `uint`, présent seulement si le coffre est ouvert : 0 Self, 1 Serveur (coffre
   rattaché, § 15). `serveur` — `tstr` (1 à 2 048 octets), adresse `hirzla://hôte:port` du
   serveur, en mode Serveur seulement.
3. Pas de fichier au chemin du coffre : `NoVault`. En-tête illisible, ou annexe du mode
   Serveur illisible : `Corrupt`.
4. Ne lit aucun secret et ne compte pas comme une activité pour le verrouillage automatique.
   Le profil navigateur ne reçoit que `vault_id` : `mode` et `serveur` sont toujours omis de
   sa réponse (l'hôte natif n'en a besoin que pour vérifier le coffre servi, § 25.11).
5. Dans une requête de version antérieure : `UnknownOperation`.
6. **L'alias n'est pas dans la réponse** : le noyau ne lit pas le registre, le client y
   trouve l'alias lui-même. Le résumé de la politique appliquée (ADR 0086) viendra avec
   elle, dans une version ultérieure.

Journal : `event=request op=vault_info result=<ok|nom>`.

### 25.5 Aiguillage et compatibilité

L'**aiguillage** (`VaultRouter`, `hirzla_core::client`) trouve le noyau d'un coffre, le lance
au besoin et le vérifie. La ligne de commande choisit ainsi :

1. `--socket` (ou `HIRZLA_SOCKET`) ou `--vault` (ou `HIRZLA_VAULT`) : **comme avant**. Le
   registre n'est ni lu ni écrit. `--coffre` avec l'une de ces options ou variables est une
   erreur d'usage ; `HIRZLA_COFFRE` seul leur cède, sans erreur.
2. Sinon `--coffre ALIAS` (ou `HIRZLA_COFFRE`) : l'entrée de cet alias, comparé sans tenir
   compte de la casse ; alias inconnu : erreur.
3. Sinon le coffre par défaut du registre (`default`) ; à défaut son unique entrée ; s'il y en
   a plusieurs sans coffre par défaut : erreur, qui liste les alias.
4. Registre absent ou vide : **poste à un seul coffre**, point de connexion par défaut (§ 2),
   noyau lancé sans argument, comme avant.

**Adoption.** Quand le registre est absent ou vide et qu'un coffre existe à l'emplacement
par défaut (`coffre.hirzla`, emplacement de `hirzla-core` sans `--vault`), le client
l'inscrit à la première commande : alias `principal`, rang 0, coffre par défaut. Si le
registre ne peut pas être écrit, la commande continue comme au point 4.

**Route d'une entrée.** Tout coffre inscrit a son point de connexion propre (§ 25.2), où
son noyau est lancé par `--socket POINT --vault FICHIER --vault-id ID`. Le coffre rangé à
l'emplacement par défaut a en plus un **ancien point de connexion**, le point par défaut
(§ 2) : voir la bascule, § 25.12.

**Vérification.** Après le contrôle du noyau (§ 3.2) et un `Status` accepté, le client
envoie `VaultInfo` et compare `vault_id` à l'entrée du registre. S'il diffère, il n'envoie
rien d'autre et le dit. Seule exception : au point de connexion par défaut (poste sans
coffre inscrit, ou ancien point de connexion du § 25.12), un noyau qui répond
`UnsupportedVersion` ou `UnknownOperation` (noyau d'une version antérieure encore en marche
après une mise à jour) est accepté comme avant.

**Lancement.** Comme au § 11 : `init`, `unlock` et `gen` lancent le noyau s'il ne tourne pas.
Pour une entrée du registre, le client vérifie d'abord que le fichier existe ; si le noyau
s'arrête avant d'écouter (§ 25.3, point 1), il le dit sans attendre le délai de démarrage.

Un processus client qui se durcit (§ 9) le fait après avoir joint **tous** les noyaux
auxquels il doit parler : sous Linux, un processus non vidable masque son exécutable aux
noyaux suivants.

### 25.6 Ligne de commande

Option globale : `--coffre ALIAS` (ou `HIRZLA_COFFRE`).

| Commande | Effet | Requêtes |
| --- | --- | --- |
| `coffres` ou `coffres liste` | Les coffres inscrits, par rang : alias, début du `vault_id`, fichier, état (ouvert, verrouillé, noyau arrêté), mode ; le coffre par défaut est marqué | pour chaque noyau en marche : `Status`, `VaultInfo` |
| `coffres ajouter ALIAS FICHIER [--defaut]` | Inscrit un coffre **existant** ; son `vault_id` est lu dans l'en-tête en clair, sans clé. Le premier coffre inscrit devient le coffre par défaut | — |
| `coffres creer ALIAS [FICHIER] [--defaut] [--kdf-memory KIO] [--kdf-passes N] [--kdf-lanes N]` | **Crée** un coffre Self et l'inscrit (§ 25.9) | `Status`, `Init`, `VaultInfo`, `Shutdown` |
| `coffres rejoindre ALIAS LIEN [FICHIER] [--defaut]` | Crée un coffre, le rattache au serveur du lien d'invitation (ADR 0046, nouveau compte) et l'inscrit | `Status`, `Init`, `ServerJoin`, `VaultInfo`, `Shutdown` |
| `coffres enroler ALIAS LIEN [FICHIER] [--defaut]` | Rejoint **son compte** sur le serveur du lien : enrôle cet appareil (ADR 0081, § 15.11, côté N), crée le coffre et l'inscrit | `Status`, `DeviceEnrolStart`, `DeviceEnrolWait` toutes les 2 secondes pendant 10 minutes au plus, `DeviceEnrolFinish`, `VaultInfo`, `Shutdown` ; `DeviceEnrolCancel` à l'abandon |
| `coffres renommer ALIAS NOUVEL_ALIAS` | Change l'alias | — |
| `coffres defaut ALIAS` | Choisit le coffre par défaut | — |
| `coffres retirer ALIAS` | Arrête le noyau du coffre s'il tourne, puis retire l'entrée. **N'efface pas le fichier** ; s'il était le coffre par défaut, il n'y en a plus | `Shutdown` |
| `coffres supprimer ALIAS` | **Efface** le coffre (§ 26) : avertissement, 5 secondes d'attente, alias à retaper, mot de passe maître ; puis retire l'entrée. Exige un terminal | `Status`, `VaultInfo`, `Lock`, `Unlock`, `VaultErase` |

- `coffres` ne lance aucun noyau et ne demande aucun mot de passe.
- `ajouter` refuse : un fichier absent ou qui n'est pas un coffre, un 17ᵉ coffre, un alias
  hors bornes ou déjà pris, un coffre ou un fichier déjà inscrit. Il rappelle que l'alias est
  lisible sans déverrouiller.
- `status` nomme le coffre auquel il a parlé quand il vient du registre.
- Codes de sortie : ceux du § 11.

- `creer`, `rejoindre` et `enroler` suivent le § 25.9. `LIEN` est le texte du lien
  d'invitation, ou `@FICHIER` (§ 15.6). Sans `FICHIER`, le coffre est créé à côté de
  l'emplacement par défaut, sous un nom tiré au hasard (§ 25.9). Ces commandes demandent le
  mot de passe maître au terminal, comme `init` ; `enroler` exige un terminal (le code de
  contrôle à taper sur l'appareil de certification, puis l'empreinte du membre à confirmer
  par « oui »).
- `init` ne change pas : sans coffre inscrit, il crée le coffre de l'emplacement par défaut
  (§ 25.5, point 4) ; avec un coffre inscrit, il s'adresse au noyau de ce coffre, qui
  répond `VaultExists`, et la commande renvoie à `coffres creer`.

### 25.7 Erreurs et journal

Aucun code d'erreur nouveau. Événement nouveau : `vault_refused` (§ 8). Le journal ne
contient ni alias, ni chemin, ni identifiant de coffre.

### 25.8 Points ouverts

1. **Création d'un coffre supplémentaire** (`Init`, invitation, enrôlement) : réglée par
   le point de connexion provisoire (§ 25.9).
2. **Coffre de l'emplacement par défaut au point de connexion par défaut** : basculé sur son
   point de connexion propre (§ 25.12).
3. **Écritures concurrentes du registre** : la dernière l'emporte, sans verrou.
4. **Alias absent de `VaultInfo`** (§ 25.4, point 6), alors que l'ADR 0085 § 4 le nomme.
5. **Longueur du chemin de la socket sous macOS** : `$TMPDIR/hirzla/core-<id>.sock` approche
   la limite de 104 octets de `sun_path`. Mesuré sur un poste réel (macOS 27, `TMPDIR` par
   défaut de 49 octets) : 98 octets, le noyau d'un coffre écoute et répond. La marge est de
   5 octets : un `TMPDIR` plus long ferait échouer le lancement ; un nom plus court reste à
   décider.
6. **`RLIMIT_MEMLOCK`** (ADR 0054) et nombre de noyaux ouverts à la fois sous Linux : non
   mesuré.

### 25.9 Création d'un coffre : point de connexion provisoire

Décision : ADR 0085, « Mise en œuvre », « Créer un coffre de plus ». Le point de connexion
d'un coffre porte son `vault_id` (§ 25.2), que le noyau ne tire qu'à la création
(`format.md` § 5.4) : un coffre à créer n'a encore ni entrée au registre ni point de
connexion. Le client le fait donc créer par un **noyau provisoire**, à un **point de
connexion provisoire**, puis l'inscrit et relance son noyau au point de connexion du coffre.
Le noyau reste le seul à tirer un identifiant de coffre ; le client n'en fournit aucun.

**Point de connexion provisoire.**

| Système | Point de connexion provisoire |
| --- | --- |
| Linux, macOS | `core-new-<aléa>.sock` dans le répertoire du point de connexion par défaut (§ 2) |
| Windows | `\\.\pipe\hirzla-core-<SID de l'utilisateur>-new-<aléa>` |

`<aléa>` : 8 octets du générateur du système, tirés par le client, en hexadécimal minuscule
(16 caractères). Ce n'est pas un secret : il évite seulement que deux créations se gênent.
Les règles des § 2.1 et 2.2 s'appliquent telles quelles (répertoire privé, mode de la
socket, DACL du tube, première instance), ainsi que l'authentification des deux bouts (§ 3).

**Noyau provisoire.** Lancé par
`hirzla-core --socket POINT --vault FICHIER --provisional`. Il sert l'API comme un noyau
sans `--vault-id` (§ 25.3), avec trois différences :

1. **Il ne sert qu'à créer.** Au démarrage, avant d'ouvrir son point de connexion, s'il
   existe quoi que ce soit au chemin du coffre (fichier, répertoire, lien), il ne démarre pas
   (code de sortie 1, événement `vault_refused reason=exists`). Un noyau provisoire ne peut
   donc pas devenir le second noyau d'un coffre existant.
2. **Il exige `--socket` et `--vault`** (ou `HIRZLA_SOCKET`, `HIRZLA_VAULT`) et refuse
   `--vault-id` : erreur d'usage, code de sortie 2.
3. **Il ne survit pas à son client.** Il s'arrête de lui-même, comme sur `Shutdown` (coffre
   verrouillé, socket supprimée, `event=stopped`), dès que sa dernière connexion acceptée se
   ferme, ou si aucun client n'a été accepté 30 secondes après le début de l'écoute. Une
   création abandonnée (client tué, fenêtre fermée) ne laisse donc aucun noyau à un point de
   connexion que personne ne connaît. Le client garde **une** connexion ouverte du début à
   la fin de la création.

**Séquence du client** (`hirzla_core::client::creation`).

1. **Avant de lancer quoi que ce soit** : le registre se lit ; il tient moins de 16 coffres ;
   l'alias est acceptable et libre ; le chemin est absolu, acceptable (§ 25.1) et n'est pas
   déjà inscrit ; rien n'existe à ce chemin. Sinon la création est refusée, sans noyau lancé.
   Sans chemin donné, le client choisit `coffre-<aléa>.hirzla` (16 chiffres hexadécimaux
   tirés de même) dans le répertoire de l'emplacement par défaut du coffre.
2. Il tire le point de connexion provisoire, lance le noyau provisoire, s'y connecte et le
   vérifie comme tout noyau (§ 3.2). `Status` doit répondre « aucun coffre ».
3. **Création**, sur cette connexion, par l'une des trois voies :
   - coffre Self : `Init` ;
   - nouveau compte sur un serveur : `Init`, puis `ServerJoin` avec le lien d'invitation
     (ADR 0046) ;
   - appareil de plus du même membre : `DeviceEnrolStart`, `DeviceEnrolWait`…,
     `DeviceEnrolFinish` (§ 15.11).
4. `VaultInfo` rend le `vault_id` tiré par le noyau. Le client inscrit le coffre au registre
   (identifiant, chemin, alias ; le premier coffre inscrit devient le coffre par défaut).
5. `Shutdown` : le noyau provisoire s'arrête.
6. Le client relance le noyau du coffre par sa route (§ 25.5). Le coffre y est
   **verrouillé** : l'utilisateur le déverrouille comme tout autre coffre. Le mot de passe
   maître n'est pas gardé par le client pour le faire à sa place.

**Échecs.**

- Avant que le coffre existe (étape 3 refusée, client interrompu) : rien n'est inscrit, le
  noyau provisoire s'arrête, aucun fichier ne reste.
- **Après la création** (par exemple `Init` réussi puis `ServerJoin` refusé, ou
  `DeviceEnrolFinish` qui échoue après avoir créé le coffre, § 15.11, point 3) : le coffre
  existe et il est valide. Le client l'inscrit quand même (étapes 4 à 6), puis rapporte
  l'échec ; le rattachement se refait depuis le coffre inscrit.
- Le registre ne peut pas être écrit à l'étape 4 : le fichier du coffre reste, le noyau
  provisoire est arrêté, et le client donne le chemin, à inscrire avec `coffres ajouter`.
- Un client qui se durcit (§ 9) le fait après s'être connecté au noyau provisoire et ne
  peut plus, sous Linux, se faire reconnaître du noyau relancé à l'étape 6 : il le lance
  sans s'y connecter, et ne signale qu'un noyau arrêté aussitôt lancé.

Journal : rien de nouveau hors `vault_refused reason=exists` ; ni alias, ni chemin, ni
identifiant.

### 25.10 Application de poste

Décision : ADR 0085 § 4. L'API locale ne change pas : l'application est un client de plus de
l'aiguillage (§ 25.5). Code : `apps/desktop/src-tauri/src/link.rs`, `vaults.rs`, `tray.rs` ;
`apps/desktop/ui/js/vaults.js`.

**Choix des coffres.**

1. `HIRZLA_SOCKET` ou `HIRZLA_VAULT` défini : **comme avant** (§ 25.5, point 1), un seul
   lien, au point de connexion de `HIRZLA_SOCKET` ou à défaut au point par défaut ; le
   registre n'est ni lu ni écrit, aucun sélecteur n'est montré.
2. Sinon l'application lit le registre (avec l'adoption du § 25.5) et tient **un lien par
   coffre inscrit**, dans l'ordre des rangs : une connexion par noyau, à la route de l'entrée
   (§ 25.5), vérifiée par `VaultInfo`.
3. Registre vide et aucun coffre à l'emplacement par défaut : un seul lien, au point de
   connexion par défaut ; l'écran de création y envoie `Init` comme avant, et le coffre créé
   est adopté à la lecture suivante du registre.

**Démarrage et durcissement.** À sa première requête, l'application joint **tous** les
noyaux des coffres inscrits : elle lance ceux qui ne tournent pas (un coffre verrouillé
garde son noyau, ADR 0085 § 3) et attend de chacun un `Status` accepté, puis seulement se
durcit (§ 9, § 25.5). Un coffre dont le fichier manque, ou dont le noyau refuse, n'empêche
pas les autres : il est montré « indisponible ».

**Registre relu.** L'application relit le registre à chaque rafraîchissement de la liste des
coffres (toutes les 3 secondes, fenêtre visible). Entrée nouvelle : un lien de plus. Entrée
retirée : son lien est fermé (le noyau n'est pas arrêté par l'application). Alias ou coffre
par défaut changés : repris tels quels. Un registre refusé (§ 25.1) laisse les liens en
place. Sous Linux, un lien ouvert **après** le durcissement ne peut pas être reconnu de son
noyau : le coffre est montré indisponible, avec la demande de redémarrer l'application
(`core_lost`).

**Coffre actif.** Un seul coffre est **actif** : toutes les commandes de l'interface
(déverrouillage, liste, fiche, réglages, mode Serveur…) vont à son noyau. Au démarrage, c'est
le coffre par défaut du registre, sinon le premier. Changer de coffre actif efface ce que
l'interface et le processus tenaient du précédent (fiche affichée, presse-papiers, mot de
passe généré, fichiers choisis en attente) ; il ne verrouille ni ne déverrouille rien :
chaque coffre se verrouille seul (ADR 0085 § 5).

**Sélecteur.** Avec au moins deux coffres inscrits, le menu en haut à gauche montre
chaque coffre, et une barre le fait sur l'écran de déverrouillage : alias, état (ouvert, verrouillé, à créer, indisponible), coffre actif. L'alias
vient du registre : il est lisible sans déverrouiller (§ 25.1).

**Recherche commune.** Depuis l'accueil de la liste, la recherche interroge, en plus du coffre
actif, chaque **autre coffre ouvert** dès qu'un texte est saisi : `List` avec la recherche, corbeille
exclue, au plus 8 résultats par coffre. Chaque résultat porte l'alias de son coffre ; le
choisir rend ce coffre actif puis montre la fiche. Un coffre verrouillé n'est ni interrogé ni
déverrouillé ; un noyau qui ne répond pas est passé sous silence. Cette recherche est une
activité pour le verrouillage automatique des coffres interrogés.

**Zone de notification** (ADR 0071). Avec plusieurs coffres : l'infobulle donne le nombre de
coffres ouverts ; le menu liste chaque coffre (alias et état, lignes inactives) entre
« Ouvrir Hirzla » et « Tout verrouiller », qui verrouille **tous** les coffres. Avec un seul
coffre, le menu et l'infobulle ne changent pas. Aucun titre de secret ni nom de casier n'y
figure.

**Fenêtre unique** (§ 18, `ShowApp`, `AppPoll`). L'application envoie `AppPoll` au noyau de
chaque coffre toutes les 2 secondes, ce qui garde aussi chaque connexion ouverte. Un second
lancement envoie `ShowApp` aux noyaux **en marche** des coffres inscrits, sans en lancer
aucun, et s'arrête dès que l'un répond qu'une application écoute.

**À la fermeture** (« Quitter ») : `Lock` à chaque noyau, comme avant pour le coffre unique.

**Hors de cette étape.** Inscrire, créer, renommer ou retirer un coffre se fait par la
ligne de commande (§ 25.6) ; l'application les voit à la lecture suivante du registre. La
copie d'un secret d'un coffre à un autre n'existe pas (ADR 0085 § 6).

### 25.11 Hôte natif et extension

Décision : ADR 0085 § 4. Le protocole entre l'extension et l'hôte est décrit dans
`apps/extension/README.md` (« Protocole de l'hôte ») ; ce paragraphe dit ce que l'hôte fait
des noyaux. Code : `apps/native-host/src/main.rs`, `host.rs`, `passkey.rs`.

**Seul changement de l'API locale** : le profil navigateur peut envoyer `VaultInfo`, dont la
réponse est alors réduite à `vault_id` (§ 25.4). Il n'y a pas de nouvelle version : la
version 16 n'a pas été livrée avant ce changement.

**Choix des coffres.** `HIRZLA_SOCKET` défini, registre absent, vide ou refusé : **comme
avant**, un seul noyau, au point de connexion de `HIRZLA_SOCKET` ou à défaut au point par
défaut. Sinon un lien par coffre inscrit, à la route de l'entrée (§ 25.5). L'hôte **lit**
le registre et ne l'écrit jamais : pas d'adoption (§ 25.5), pas de réparation.

**Ce que l'hôte ne fait toujours pas** : lancer un noyau, déverrouiller un coffre, garder
quoi que ce soit entre deux lancements, écrire un journal.

**Connexion.** Au premier message, l'hôte tente de joindre le noyau de **chaque** coffre
inscrit : contrôle du noyau (§ 3.2), un `Status` accepté, puis `VaultInfo`, dont le
`vault_id` doit être celui de l'entrée (§ 25.5, « Vérification »). Il ne se durcit (§ 9)
qu'ensuite. Un coffre dont le noyau ne tourne pas, refuse, ou sert un autre coffre est
**indisponible** pour ce lancement ; les autres servent.

**Coffre visé.** Un message de l'extension peut nommer un coffre (`vault`, l'identifiant en
hexadécimal). Coffre inconnu du registre : `unknown_vault`. Sans `vault` :

| Message | Coffre(s) |
| --- | --- |
| `status` | Tous : l'état de chacun, et un état d'ensemble (ouvert si l'un l'est ; sinon verrouillé si l'un l'est ; sinon absent) |
| `match`, `passkey_candidates` | Chaque coffre **ouvert**, dans l'ordre des rangs ; chaque élément de la réponse porte l'identifiant et l'alias de son coffre. Aucun coffre ouvert : `locked` si l'un est verrouillé, sinon `no_vault` |
| `fill`, `save`, `generate`, `passkey_assert`, `passkey_create` | Le **coffre de destination** : le coffre par défaut du registre s'il est ouvert ; sinon le premier coffre ouvert dans l'ordre des rangs ; sinon le coffre par défaut (qui répond `locked`), à défaut le premier |
| `lock` | Tous les coffres joints |
| `show` | Chaque noyau joint, jusqu'à ce que l'un réponde qu'une application écoute |

L'extension renvoie toujours le `vault` de l'élément choisi : un identifiant proposé par un
coffre n'est jamais demandé à un autre. `status` marque le coffre de destination, pour que
l'extension le nomme avant d'enregistrer.

**Un coffre verrouillé n'est ni interrogé ni déverrouillé** (ADR 0085 § 4) : l'extension le
nomme, et renvoie à l'application.

**Rien d'autre ne change** : origine exacte, profil navigateur, bornes des messages
(`apps/extension/README.md`). Avec un seul coffre hors registre, les réponses sont celles
d'avant, sans `vault` ni `alias`.

### 25.12 Bascule du coffre de l'emplacement par défaut

Décision : ADR 0085 § 7 et « Mise en œuvre », point 4. Les clients des postes (ligne de
commande, application, hôte natif) savent tous l'aiguillage : le coffre rangé à
l'emplacement par défaut cesse d'être un cas à part. Code : `client/router.rs`.

**Règle.** Le noyau d'un coffre inscrit est **lancé** à son point de connexion propre
(§ 25.2), où qu'il soit rangé. Le point de connexion par défaut (§ 2) ne sert plus qu'à :

1. un poste **sans coffre inscrit** : c'est là que le premier coffre est créé (`hirzla
   init`, écran de création de l'application), par un noyau lancé sans argument, comme
   avant ;
2. un client hors registre (`--socket`, `HIRZLA_SOCKET`, `--vault`, `HIRZLA_VAULT`,
   `sdk/go`) : inchangé ;
3. l'**ancien point de connexion** du coffre rangé à l'emplacement par défaut, ci-dessous.

**Ancien point de connexion.** Un noyau peut encore servir ce coffre au point par défaut :
celui qui vient de le créer (point 1), ou celui d'une version antérieure resté en marche
après une mise à jour. Pour ce coffre seulement, un client procède ainsi :

1. il tente le point de connexion du coffre ;
2. si aucun noyau n'y écoute, il tente le point par défaut : un noyau qui y répond, passe le
   contrôle du § 3.2 et la vérification du § 25.5 (même `vault_id`, ou noyau antérieur qui
   ne connaît pas `VaultInfo`) **est utilisé tel quel** ;
3. sinon seulement, et si la commande lance le noyau, il le lance au point de connexion du
   coffre.

Un client ne lance donc jamais un second noyau sur un fichier qu'un noyau sert déjà à
l'ancien point. Un noyau au point par défaut qui sert un autre coffre, ou aucun, est ignoré.
Quand le noyau de l'ancien point s'arrête (`hirzla stop`, fermeture de session,
redémarrage), le suivant est lancé au point de connexion du coffre : la bascule se fait
d'elle-même, sans migration ni réglage.

**Ce qui ne change pas.** L'adoption (§ 25.5), le registre, les arguments du noyau, l'API.
`hirzla stop` et `coffres retirer` arrêtent le noyau là où il répond.

**Limite connue.** Deux noyaux sur un même fichier restent possibles hors de ces règles (un
noyau lancé à la main par `--socket` sur le fichier d'un coffre déjà servi) : aucun verrou
de fichier n'existe. Un tel verrou est une évolution à part.

### 25.13 Application Android

Décision : ADR 0085, « Étape 5 : Android », et ADR 0080 § 2. Le point ouvert 1 de l'ADR 0085
est tranché : **un processus par coffre**, comme sur un poste. Code :
`crates/hirzla-core/src/slots.rs` (disposition du répertoire privé), `daemon.rs`
(`run_android`), `apps/mobile/core` (entrée JNI), `apps/mobile/src-tauri/src/vaults.rs`,
`gen/android` (`CoreService`, `HirzlaPlugin`).

**Emplacements.** Android ne crée un processus que pour un composant déclaré au manifeste.
L'application déclare donc seize services non exportés, `CoreService0` à `CoreService15`,
chacun dans son processus (`:core0` à `:core15`) : seize **emplacements de noyau**, le
maximum du registre (§ 25.1). Un emplacement sert au plus un coffre, et un coffre garde son
emplacement tant qu'il est inscrit. Un service déclaré mais jamais lancé ne coûte rien :
Android ne crée son processus qu'à son premier lancement.

**Disposition du répertoire privé** (`filesDir`, résolu : `/data/data/<paquet>/files`) :

| Chemin | Rôle |
| --- | --- |
| `coffres` | le registre (§ 25.1) |
| `coffre.hirzla` | le coffre de l'emplacement 0 (l'emplacement par défaut, inchangé) |
| `coffre-<n>.hirzla` | le coffre de l'emplacement `n`, de 1 à 15 |
| `core/core-<id>.sock` | le point de connexion du coffre `<id>` (§ 25.2) |
| `core/core.sock` | le point de connexion par défaut (premier coffre, voir « Premier coffre ») |
| `core/core-new-<n>.sock` | le point de connexion provisoire de l'emplacement `n` (§ 25.9) |
| `core/core-<n>.log` | le journal du noyau de l'emplacement `n` |

**L'emplacement d'un coffre se lit dans le chemin de son fichier** : le registre ne change
pas de format et aucun autre fichier ne tient cette correspondance. Une entrée du registre
dont le chemin n'est aucun de ces seize chemins est refusée par l'application
(`registry`). Le point de connexion provisoire porte le numéro de l'emplacement et non un
aléa : un emplacement ne crée qu'un coffre à la fois, et le répertoire est privé.

**Lancement d'un noyau.** L'interface (processus principal) demande à Android de lancer le
service de l'emplacement, avec un mode :

| Mode | Emplacement | Ce que fait le noyau |
| --- | --- | --- |
| `first` | 0 seulement | comme avant ce lot : écoute au point par défaut, sert ou crée `coffre.hirzla`, sans identifiant attendu |
| `vault` + `vault_id` | tous | noyau d'un coffre inscrit (§ 25.3) : écoute au point de connexion du coffre, vérifie l'identifiant, ne crée jamais |
| `new` | tous | noyau provisoire (§ 25.9) : écoute au point provisoire de l'emplacement, ne démarre pas si un fichier existe, ne survit pas à son client |

Le noyau **déduit le fichier du coffre de son emplacement** ; l'interface ne lui passe aucun
chemin. Le service n'est pas exporté : seul le code de l'application peut le lancer, ce qui
est la frontière de l'ADR 0080 § 2 (même UID). Un mode inconnu, un identifiant mal formé, ou
le mode `first` hors de l'emplacement 0 : le noyau ne démarre pas. Un processus déjà lancé
ignore toute demande suivante : pour changer de mode, le noyau doit d'abord s'arrêter
(`Shutdown`, ou fin de sa dernière connexion pour un noyau provisoire), ce qui termine son
processus. Il n'y a donc jamais deux noyaux sur le fichier d'un emplacement.

**Lancement à la demande.** L'application ne lance que le noyau du **coffre actif**, celui
que l'utilisateur regarde ; le noyau d'un autre coffre est lancé quand ce coffre est choisi.
Un coffre dont le noyau ne tourne pas est **verrouillé** par construction (ses clés ne
vivent que dans ce processus) : l'application l'affiche ainsi sans rien lancer. Comme
avant, Android arrête les services d'une application passée à l'arrière-plan ; chaque
processus se termine alors et son coffre est verrouillé.

**Premier coffre.** Un téléphone sans coffre inscrit se comporte comme avant : l'emplacement
0 est lancé en mode `first`, l'écran de création ou d'enrôlement (ADR 0081) crée
`coffre.hirzla`, qui reste ouvert. L'application l'**adopte** ensuite (§ 25.5) sous l'alias
`principal`. Le point par défaut est alors l'**ancien point de connexion** de ce coffre
(§ 25.12) : le noyau qui vient de le créer est utilisé tel quel, et le suivant est lancé en
mode `vault`. Un coffre créé par une version antérieure est adopté de même au premier
lancement, sans migration.

**Coffre de plus.** Suit le § 25.9, le lancement du service remplaçant celui de l'exécutable :

1. l'application vérifie le registre (moins de 16 coffres, alias acceptable et libre) et
   prend le plus petit emplacement **libre** : aucune entrée du registre ne le désigne et
   rien n'existe à son chemin ;
2. elle lance cet emplacement en mode `new` et s'y connecte ; `Status` doit répondre
   « aucun coffre » ;
3. création sur cette connexion, gardée ouverte : `Init` (coffre Self) ou l'enrôlement de
   l'appareil (`DeviceEnrolStart`, `DeviceEnrolWait`…, `DeviceEnrolFinish`, § 15.11) ;
4. `VaultInfo` rend l'identifiant ; l'application inscrit le coffre (identifiant, chemin de
   l'emplacement, alias) ;
5. `Shutdown` : le processus de l'emplacement se termine ;
6. le nouveau coffre devient le coffre actif : son noyau est lancé en mode `vault` et le
   coffre y est **verrouillé**. Le mot de passe maître n'est pas gardé pour l'ouvrir à la
   place de l'utilisateur.

Les échecs suivent le § 25.9 : un coffre créé dont le rattachement échoue est inscrit quand
même ; une création abandonnée ne laisse ni fichier ni entrée, et l'emplacement redevient
libre. Si le registre ne peut pas être écrit à l'étape 4, le fichier reste à son
emplacement, qui n'est plus libre, et l'application le signale ; rien sur le téléphone ne
permet encore de l'inscrire après coup.

**Coffre actif.** Au lancement, c'est le coffre par défaut du registre. L'écran « Coffres »
liste les coffres inscrits (alias, « ouvert » ou « verrouillé », coffre actif), en choisit
un, en ajoute un et propose « Tout verrouiller » (`Lock` à chaque noyau qui tourne). Le
choix n'est pas gardé d'un lancement à l'autre. Toutes les commandes existantes de
l'application visent le coffre actif.

**Saisie automatique** (ADR 0080 § 6.1). Pour le domaine d'un navigateur de la liste figée,
`Match` est envoyé à **chaque coffre ouvert** ; chaque proposition porte l'alias de son
coffre, et `Fill` est envoyé au noyau du coffre de la proposition choisie. Pour le
formulaire d'une application dont le certificat a pu être lu, `MatchApp` et `FillApp` font
de même avec la liaison de l'application (§ 29.3, ADR 0092 § 3). Un coffre
verrouillé n'est ni lancé ni ouvert d'office. La recherche manuelle d'un autre secret
porte sur le coffre actif. Rien d'autre ne change : avertissement, liste des navigateurs,
pas d'enregistrement depuis un formulaire.

**Supprimer un coffre** : § 26 (ADR 0091). **Hors de ce lot.** Renommer un coffre, le
retirer sans l'effacer et choisir le coffre par défaut : pas encore dans l'application. La copie entre
coffres (ADR 0085 § 6). Le contrôle du certificat de l'APK par le noyau (ADR 0080 § 2), qui
reste à écrire pour une version de livraison.

Journal : rien de nouveau ; ni alias, ni chemin, ni identifiant.

**Dossiers.** L'application lit et modifie les dossiers du coffre actif avec la famille « dossiers »
existante (§ 20 : `FolderTree`, `FolderCreate`, `SecretMove`), et ajoute un identifiant dans un dossier avec
`CreateIn` (§ 28) : le protocole ne change pas. Un déplacement ne change jamais de casier.
Code : `apps/mobile/src-tauri/src/folders.rs`.

## 26. Supprimer un coffre (version 17)

Décision : ADR 0091, partie A (acceptée). Le noyau du coffre l'efface lui-même sur une preuve
fraîche de l'utilisateur ; le client retire ensuite l'entrée du registre. La désinscription
d'un appareil du serveur (partie B) n'est pas spécifiée : un coffre Serveur supprimé laisse
l'appareil inscrit. Code : `crates/hirzla-core/src/service.rs` (`erase`), `daemon.rs` (arrêt),
`apps/cli/src/vaults.rs`, `apps/desktop`, `apps/mobile/vaults`, `apps/mobile/src-tauri`,
`apps/ios`.

### 26.1 `VaultErase` (17)

Requête : `{1: vault_id bstr(16)}`, en version 17. Profil complet seulement ; le profil
navigateur reçoit `Unauthorized`. Le noyau vérifie, dans cet ordre :

1. un coffre au chemin du noyau, sinon `NoVault` ; ouvert, sinon `Locked` ;
2. `vault_id` est celui du coffre ouvert, sinon `NotFound` ;
3. le coffre a été ouvert (`Unlock`, `UnlockWithMethod`, ou `Init`) **il y a moins de
   60 secondes**, sinon `Locked` après l'avoir verrouillé : le client doit refaire la preuve.

Puis il efface :

1. les clés matérielles : celle de chaque méthode de l'en-tête (`format.md` § 4.2) et la clé
   de liaison au poste (ADR 0087), par le facteur de leur `kind`, au mieux : un facteur absent
   ou un refus du système n'arrête pas la suppression ;
2. il verrouille le coffre (`Locked`, raison `erase`) ;
3. l'annexe `<coffre>.serveur` et `<coffre>.serveur.tmp`, s'ils existent ;
4. le fichier du coffre.

Un échec de suppression aux étapes 3 ou 4 répond `Internal` ; le coffre reste verrouillé et
le noyau continue. Sinon le noyau répond (corps absent), puis **s'arrête** comme après
`Shutdown` (§ 6) : point de connexion libéré, processus terminé (fil terminé sous iOS).

Journal : `vault_erased` (aucun champ), après l'étape 4 ; ni alias, ni chemin, ni identifiant.

### 26.2 Parcours d'un client

Le même sur tous les clients :

1. **Première confirmation.** Le client nomme le coffre (alias) et dit ce qui sera perdu :
   « Le coffre et tous ses secrets seront effacés de cet appareil. Sans sauvegarde ni autre
   appareil, ils ne pourront pas être récupérés. » Pour un coffre en mode Serveur
   (`VaultInfo` clé 2), il ajoute : « Cet appareil reste inscrit au serveur. Révoquez-le
   depuis un appareil de certification pour que les casiers partagés changent de clé. »
   L'action de confirmation reste **inactive 5 secondes**, avec un décompte.
2. **Seconde confirmation.** Le client envoie `Lock`, puis demande le mot de passe maître
   (`Unlock`) ou une méthode inscrite et utilisable (`UnlockWithMethod`, § 21). Un échec suit
   les règles habituelles (`UnlockFailed`, `Throttled`) et laisse le coffre verrouillé.
3. Aussitôt après : `VaultErase` avec l'identifiant du coffre (lu par `VaultInfo`).
4. Le client retire l'entrée du registre (§ 25.1). Si c'était le coffre par défaut et
   qu'il en reste, le premier par rang devient le coffre par défaut. Le coffre par défaut
   devient l'actif ; sans coffre restant, le client revient à l'écran de création.

Annuler à l'étape 1 ou 2 ne change rien, sauf que le coffre est verrouillé après l'étape 2.
Un refus à l'étape 2 laisse l'écran de confirmation ouvert, avec « Rien n'a été supprimé », pour
réessayer ; l'écran de verrouillage ne vient qu'à sa fermeture.

### 26.3 Par client

- **Ligne de commande** (§ 25.6) : `hirzla coffres supprimer ALIAS`. Elle exige un terminal.
  Elle affiche l'avertissement, attend 5 secondes, demande de **retaper l'alias** (première
  confirmation), puis le mot de passe maître (seconde confirmation). Un noyau arrêté est
  lancé comme pour toute commande. Sans terminal : refus, code de sortie 2.
- **Application de poste** (§ 25.10) : « Supprimer ce coffre… » dans les réglages du coffre
  actif. La seconde confirmation propose le mot de passe et chaque méthode utilisable
  (Windows Hello, Touch ID, clé FIDO2). Commande Tauri `erase_vault`.
- **Application Android** (§ 25.13) : écran « Coffres », action « Supprimer » d'un coffre.
  La seconde confirmation propose le mot de passe et l'empreinte (StrongBox). L'emplacement
  du coffre redevient libre une fois son fichier effacé et l'entrée retirée. Le noyau de
  l'emplacement s'arrête ; le service Android se termine avec lui.
- **Application iOS** (ADR 0090) : écran « Coffres », action « Supprimer ». La seconde
  confirmation propose le mot de passe et Face ID ou Touch ID (`kind` 9). Le fil du noyau
  s'arrête.

### 26.4 Ce qui ne change pas

Le format du coffre, l'annexe, le protocole de synchronisation et le serveur. `coffres
retirer` garde son sens : retirer l'entrée sans effacer le fichier.

## 27. Politique d'organisation (version 18)

Décision : ADR 0086 (accepté), lot A. Types de compte, casier de politique et règles 1 à 5, 9
et 10. Les appareils d'approbation et les règles 6 à 8 viennent avec l'ADR 0084 (lot B).
Opérations **200 à 205**, plus **206** (version 22), erreurs **200 à 202**, profil complet seulement (le profil
navigateur reçoit `Unauthorized`). Toutes exigent un coffre ouvert en mode Serveur
(`Locked`, `NoVault` ; en mode Self : `Unsupported`).

### 27.1 Types

| Nom | Encodage |
| --- | --- |
| Type de compte | `uint` : 1 interne, 2 prestataire, 3 machine (`sync-protocol.md` § 7.3) |
| Règles | map `Rules` de l'ADR 0086 § 3, mêmes clés, types et bornes |
| Désignation | `{1: casier bstr(16), 2: empreinte tstr(20), 3: vérifiée bool}` ; empreinte : `format.md` § 5.5 |
| Réglage imposé | `{1: clé de Rules uint, 2: valeur locale, 3: valeur appliquée}` : un réglage local ramené à la règle |
| Alerte | `uint` : 1 désignation différente du casier épinglé reçue (refusée) ; 2 `AccountPut` ou `OrgPolicy` acceptée dans un autre casier que le casier épinglé ; 3 secret dans le casier de politique ; 4 compte machine `Owner` ou `Manager` d'un casier tenu ici (ADR 0086 § 1, § 2, § 2.1). Un code inconnu est à afficher comme « alerte inconnue » |
| Action d'accord | valeur **5** ajoutée au type du § 15.2 : changement de la politique d'organisation (`OrgPolicy`, `sync-protocol.md` § 7.7) ; 4 reste le contrôle local d'export |

### 27.2 Opérations

| Code | Nom | Réseau | Arguments | Résultat |
| --- | --- | --- | --- | --- |
| 200 | `OrgPolicyRead` | non | — | `{1?: désignation, 2: type de compte, 3?: échéance uint (ms), 4: règles appliquées, 5: [réglage imposé], 6: politique reçue bool, 7: [clé de Rules uint], 8: [alerte]}` ; 1 absent sans casier épinglé ; 6 `false` tant qu'aucune `OrgPolicy` n'est lue (règles du type prestataire, ADR 0086 § 1) ; 7 : clés connues mais pas encore appliquées (6 à 8 au lot A) ; 8 : alertes en cours, triées, sans doublon (§ 27.4) |
| 201 | `PolicyLockerCreate` | oui | — | `{1: désignation}` : crée le casier de politique (`LockerCreate`), le membre courant en est `Owner` ; l'empreinte est à donner à l'administrateur |
| 202 | `PolicyLockerConfirm` | non | `{1: empreinte}` | — : passe `verified` à `true` si l'empreinte est égale (comparaison à temps constant), sinon `InvalidInput` |
| 203 | `AccountKindSet` | oui | `{1: membre, 2: type de compte, 3?: échéance uint (ms)}` | — : publie l'`AccountPut`, puis le `Grant` de `Reader` si le membre n'a pas de rôle dans le casier de politique |
| 204 | `AccountKindList` | non | — | `{1: [{1: membre, 2: type de compte, 3?: échéance uint, 4?: nom affiché, 5: lecteur bool, 6: expiré bool}]}` : comptes connus du casier de politique ; 5 `false` si le `Grant` manque ; 6 `true` si l'échéance est passée à l'heure du serveur estimée : l'interface propose aux propriétaires le `Revoke` du compte dans les casiers où il tient un rôle (ADR 0086 § 1) |
| 205 | `OrgPolicyPropose` | oui | `{1: {type de compte: règles}}` | état d'une demande (§ 15.2) : prépare une `OrgPolicy` ; le quorum se réunit par `QuorumSend`, `QuorumInbox` et `QuorumRespond` (§ 15), action 5 ; la demande porte les règles proposées (`sync-protocol.md` § 7.8, clé 9) |
| 206 | `OrgRulesRead` (v22) | non | — | `{1?: {type de compte: règles}}` : la politique entière en vigueur, pour tous les types ; 1 absent tant qu'aucune `OrgPolicy` n'est lue |

- **Règle 11 `update_source`** (ADR 0094) : elle passe dans les règles appliquées (clé 4
  de 200) et dans les règles proposées (205) comme les autres, sans nouvelle version du
  protocole : l'encodage des règles reste la map `Rules`. Elle ne touche aucun réglage du
  coffre et n'entre jamais dans les réglages imposés (clé 5) : c'est l'application de bureau
  qui l'applique (ADR 0094 point 11). Un noyau antérieur à l'ADR 0094 la tient pour une clé
  inconnue et répond `PolicyUnreadable`.
- **206 est en version 22**, les autres restent en version 18 ; une opération demandée dans la
  version d'une autre répond `UnknownOperation`. Une `OrgPolicy` remplace toute la politique :
  un client lit d'abord 206, pour repartir des règles en vigueur de chaque type et ne pas en
  retirer sans le dire. 206 exige un rôle dans le casier de politique (sinon
  `Unauthorized`) : ce membre tient déjà l'opération signée qui porte ces règles.
- **Règles d'une demande** : avant de signer une demande d'action 5, l'approbateur voit les
  règles proposées (ADR 0086 § 3). Elles sont dans le texte `hirzla-demande:` (`offer` de
  `QuorumInspect` et `QuorumInbox`, clé 9) ; le client les lit par
  `hirzla_core::org::proto::offer_rules`, sans opération de plus.
- 201, 203 et 205 exigent que le membre courant soit `Owner` du casier de politique (201 : qu'il
  n'y en ait pas encore d'épinglé) ; sinon `Unauthorized`.
- 201, 203 et 205 répondent aussi les codes du mode Serveur (§ 15.5).
- 203 refuse `Owner` ou `Manager` pour un compte machine dans tout `RoleGrant` ultérieur
  (`InvalidInput`), et une échéance pour un compte interne. `QuorumApply` d'un changement de
  rôle qui laisserait `Manager` un compte machine répond aussi `InvalidInput`.

### 27.3 Erreurs

| Code | Nom | Sens | Détails (`body`) |
| --- | --- | --- | --- |
| 200 | `PolicyEnforced` | Refusé par la politique de l'organisation (export, copie entre coffres, inscription d'une méthode non permise) | `{1: clé de Rules uint}` |
| 201 | `AccountExpired` | Échéance du compte passée : coffre verrouillé, ouverture refusée | `{1: échéance uint (ms)}` |
| 202 | `PolicyUnreadable` | Politique illisible par cette version : coffre verrouillé, ouverture refusée | — |

`AccountExpired` et `PolicyUnreadable` répondent aussi à `Unlock` et `UnlockWithMethod`
(versions 1 et 12) : c'est le seul cas où ces opérations renvoient un code d'une version plus
récente. Un client antérieur l'affiche comme une erreur inconnue, sans ouvrir le coffre.

### 27.4 Application par le noyau

- À chaque ouverture et après chaque synchronisation du casier de politique, le noyau calcule
  les règles du type du compte et applique le plus strict entre elles et les réglages locaux
  (§ 6 réglages ; ADR 0086 § 3). Le réglage local n'est pas réécrit.
- Le type, l'échéance et les règles se lisent dans la réplique du casier épinglé tant que le
  membre courant y tient un rôle. Un refus du serveur sur ce casier (erreur 4,
  `sync-protocol.md`) n'y change rien : la dernière politique lue reste appliquée (ADR 0086
  § 5, décision 17).
- `LockerExport` (§ 19) répond `PolicyEnforced` si `export` vaut `false`.
- Une méthode inscrite hors de `unlock_methods` répond `MethodUnavailable` (§ 21) ;
  `EnrollMethod` d'une telle méthode répond `PolicyEnforced`. Le mot de passe (`kind = 1`) et
  le kit de recouvrement (`kind = 6`) restent permis.
- Échéance : heure du serveur estimée (ADR 0086 § 3.2) ; la dernière heure du serveur est gardée dans l'annexe du mode Serveur (`format.md` § 15.2, clé 10).
- Échéance passée à l'ouverture : quand `Unlock` ou `UnlockWithMethod` (versions 1 et 12)
  aboutirait à `AccountExpired`, le noyau, une fois le facteur vérifié, synchronise le **seul**
  casier de politique (session, registre des clés, `Pull` et `Push` de ce casier), puis
  réévalue. Aucune autre opération n'est servie pendant ce temps et aucun autre casier n'est
  touché. Une échéance prolongée entre-temps ouvre le coffre ; sinon (échéance toujours passée,
  serveur injoignable, session refusée), le coffre reste verrouillé et l'opération répond
  `AccountExpired`. Un verrouillage en cours de session (tick) ne synchronise pas.
- Alertes (clé 8 de `OrgPolicyRead`) : calculées à chaque lecture depuis les répliques tenues
  ici (2 à 4) ; l'alerte 1 est notée à la réception d'une désignation différente (`GetPolicyLocker`
  ou lien d'invitation) et vaut jusqu'au verrouillage du coffre ; chaque synchronisation la
  note de nouveau. L'alerte 2 n'existe qu'avec un casier
  épinglé. Les opérations en cause gardent leur statut (ADR 0086 § 2) : l'alerte ne rejette
  rien.
- Journal local du noyau (§ 8) : `org_policy_applied` (clés de `Rules` appliquées, en bits,
  sans valeur locale), `account_expired`, `policy_unreadable`, `policy_locker_pinned`,
  `policy_locker_confirmed`, `org_alert` (code de l'alerte, à son apparition) ; jamais
  d'identifiant de casier ni d'empreinte.

### 27.5 Par client

- **Ligne de commande** : `hirzla organisation politique` (200),
  `hirzla organisation creer-politique` (201), `hirzla organisation confirmer EMPREINTE` (202),
  `hirzla organisation comptes` (204), `hirzla organisation type MEMBRE TYPE [--echeance DATE]`
  (203), `hirzla organisation proposer FICHIER` (205).

  Le FICHIER de `proposer` est un texte UTF-8, une section par type de compte, chacune suivie
  de lignes `clé = valeur` :

  ```text
  # Les lignes vides et celles qui commencent par « # » sont ignorées.
  [prestataire]
  verrouillage_max = 300
  verrouillage_veille = oui
  methodes = mot-de-passe, fido2, kit
  export = non
  source_maj = https://maj.exemple.fr/hirzla/

  [interne]
  verrouillage_max = 900
  ```

  | Section | Type |
  | --- | --- |
  | `[interne]` | 1 |
  | `[prestataire]` | 2 |
  | `[machine]` | 3 |

  | Clé | Règle (`Rules`) | Valeur |
  | --- | --- | --- |
  | `verrouillage_max` | 1 | secondes, 30 à 86 400 |
  | `verrouillage_veille` | 2 | `oui` ou `non` |
  | `verrouillage_session` | 3 | `oui` ou `non` |
  | `methodes` | 4 | 1 à 16 noms séparés par des virgules, sans doublon : `mot-de-passe` (1), `tpm` (2), `touchid` (3), `fido2` (4), `hello` (5), `kit` (6), `empreinte-android` (7), `poste` (8) |
  | `presse_papiers_max` | 5 | secondes, 5 à 600 |
  | `approbation` | 6 | `0` ou `1` |
  | `approbateur_distinct` | 7 | `oui` ou `non` |
  | `grace_max` | 8 | secondes, 0 à 3 600 |
  | `copie_entre_coffres` | 9 | `oui` ou `non` |
  | `export` | 10 | `oui` ou `non` |
  | `source_maj` | 11 | `aucune` (recherche de mise à jour interdite) ou adresse `https://` qui finit par `/` (source imposée), ADR 0094 |

  Le parseur est strict : une section, une clé ou une valeur inconnue, une valeur hors bornes,
  une clé ou une section en double, une ligne hors section ou sans `=`, et un fichier sans
  section sont refusés avec le numéro de la ligne ; rien n'est envoyé. Une section vide est
  permise (aucune contrainte pour ce type). Un type absent du fichier n'a pas de règles.
- **Application de poste, Android, iOS** : écran « Organisation » (sa propre page sur le poste,
  Réglages sur un téléphone), présent seulement si un serveur est joint : type du compte et
  échéance, alertes, identifiant et empreinte du casier de politique, confirmation (202),
  règles appliquées (200). Pour un `Owner` du casier de politique : types des comptes (203,
  204) et politique, dont le formulaire part de celle en vigueur (206) et se propose par 205.
  Ce qui est lu, les mots et le formulaire sont communs (`crates/hirzla-screens`) ; aucun
  client ne décide d'une règle, le noyau seul les applique.
  - **Réglages imposés** : un réglage ramené (clé 5 de 200) est grisé sur la valeur appliquée,
    avec « Imposé par l'organisation » ; enregistrer les réglages renvoie sa valeur locale
    inchangée. Un délai limité sans être ramené ne propose plus les valeurs au-delà. L'export
    interdit et les méthodes non permises ne se proposent plus.
  - **Comptes** : ceux de 204, puis les membres des casiers partagés sans type publié, à
    publier d'un seul geste, « interne » étant proposé. Un compte absent de tout casier se
    cherche par son nom (`MemberSearch`) ou par son identifiant. Un compte échu se retire en
    un geste des casiers partagés où le rôle du membre le permet, jamais du casier de
    politique, qui porte son échéance.
  - **Politique** : le formulaire ne couvre pas les règles 6 à 8 (lot B) ni une règle
    inconnue ; elles sont gardées telles quelles, et l'écran le dit. Avant un accord, chaque
    client affiche toutes les règles proposées, type par type ; une demande dont les règles ne
    se lisent pas ne se signe pas depuis cet écran.

## 28. Destination d'un enregistrement depuis le navigateur (version 19)

Ticket : HIR-44 (décision du mainteneur, sans ADR, 2026-12-07). Le profil navigateur ne
créait que dans le casier personnel, à sa racine (§ 3.1, § 23.3). Avec la **version 19**,
l'extension peut choisir le casier et le dossier où elle enregistre un identifiant ou crée
une clé d'accès. Deux opérations générales s'ajoutent, et deux clés à `PasskeyCreate`.

**Ce que le profil navigateur apprend de plus** : les noms des casiers où ce poste peut
écrire et les noms de leurs dossiers. Il ne voit toujours ni la liste des secrets, ni leurs
champs, ni les casiers en lecture seule. Une extension ou un hôte compromis peut donc lire
cette arborescence, et déposer un identifiant dans un casier partagé où le membre écrit.

### 28.1 Opérations

| Code | Nom | Coffre | Arguments | Résultat |
| --- | --- | --- | --- | --- |
| 18 | `SaveTargets` (v19) | ouvert | — | `{1: [{1: casier bstr(16), 2: nom tstr, 3: personnel bool, 4: [dossier]}]}` |
| 19 | `CreateIn` (v19) | ouvert | `{1: casier bstr(16), 2?: dossier bstr(16), 3: type, 4: {champ: valeur}, 5?: [url], 6?: [étiquette]}` | `{1: casier, 2: secret}` (comme `Create`) |

Dossier : le type du § 20.2 (`{1: id, 2: nom, 3?: parent}`).

1. **`SaveTargets`** — les casiers où ce poste peut créer un secret, avec leurs dossiers
   actifs (triés comme `FolderTree`). Ordre : le casier personnel, les autres casiers du
   coffre, puis les casiers partagés dont le nom est lisible, chaque groupe trié par nom sans
   casse. Un casier partagé n'y figure que si le rôle du membre écrit (`Editor` et plus), si
   l'appareil y a accès, s'il n'est pas gelé (§ 15.4) et si ce n'est pas le casier de
   politique (§ 27).
2. **`CreateIn`** — `Create` (7) dans un casier et, en option, un dossier donnés. Les mêmes
   règles et les mêmes limites s'appliquent. Le dossier doit être actif dans ce casier, sinon
   `InvalidInput` ; un casier inconnu : `NotFound` ; un casier partagé où le membre n'écrit
   pas : `InvalidInput` (§ 15.4). Le dossier est écrit dans la même version que le secret
   (champ `folder`, `format.md` § 7.5).
3. **Profils** — les deux opérations sont permises au profil complet et au profil
   navigateur. Pour le profil navigateur, `CreateIn` ne crée qu'un secret de type mot de
   passe portant au moins une URL ; `Create` reste limité au casier personnel.
4. **Version** — un client n'envoie la version 19 que pour ces deux opérations. Un noyau plus
   ancien répond `UnsupportedVersion` ; l'extension enregistre alors dans le casier
   personnel, sans proposer de choix.
5. **Journal** — `op=save_targets` et `op=create_in`, avec le résultat seulement : jamais un
   nom de casier ou de dossier.

### 28.2 Clés d'accès : `PasskeyCreate` en version 19

Les opérations 180 à 182 acceptent `v = 14` ou `v = 19` ; la réponse porte la version de la
requête. En version 19 seulement, `PasskeyCreate` accepte deux clés de plus :
`11?: casier bstr(16)` et `12?: dossier bstr(16)` (12 exige 11). Sans elles, la clé d'accès
va dans le casier personnel, à la racine (§ 23.3, règle 4). Avec elles, mêmes vérifications
que `CreateIn`. Les clés 11 et 12 en version 14 : `Malformed`.

### 28.3 Hôte natif

- `targets` (`vault?`) : `SaveTargets`. Réponse
  `{"ok":true,"lockers":[{"locker":H,"name":N,"personal":B,"folders":[{"folder":H,"name":N,"parent":H?}]}]}`
  (identifiants en hexadécimal).
- `save` accepte `locker` et `folder` (hexadécimal) : avec `locker`, l'hôte envoie
  `CreateIn` ; sans, `Create` comme avant. `folder` exige `locker`.
- `passkey_create` accepte `locker` et `folder` de la même façon, et passe alors en
  version 19.
- Un noyau qui ne connaît pas la version 19 : `unsupported_version`.

### 28.4 Extension

- Formulaire « Nouvel identifiant » (enregistrement d'une saisie ou d'un mot de passe
  généré) : listes « Casier » et « Dossier », remplies par `targets` du coffre choisi. Le
  casier personnel, à la racine, est choisi par défaut.
- Fenêtre de consentement d'une création de clé d'accès : les mêmes listes.
- `targets` refusé (noyau ancien, coffre verrouillé) : pas de liste, enregistrement dans le
  casier personnel comme avant.

## 29. Liaisons d'application d'un secret (version 21)

Décision : ADR 0092 § 3 (accepté). Format : `format.md` § 8.3 (ensemble `apps`, `AppLink`,
format v5) et § 10 (clé 12 de l'index). Ticket : HIR-32. Code :
`crates/hirzla-core/src/proto.rs`, `service.rs` ; `apps/mobile`.

Une **liaison d'application** dit dans quelle application l'utilisateur a accepté qu'un
secret soit rempli sans avertissement : `{1: plateforme, 2: identifiant, 3: empreinte}`, avec
les règles de `format.md` § 8.3 (plateforme `1` Android ; nom de paquet ; SHA-256 du
certificat de signature, 32 octets). Sur le canal, une liaison qui n'a pas cette forme (pas
un map de ces trois clés, empreinte d'une autre longueur, identifiant vide ou de plus de
255 octets) est `Malformed` ; une plateforme inconnue ou un identifiant qui n'est pas un nom
de paquet est `InvalidInput`.

### 29.1 Opérations

| Code | Nom | Coffre requis | Arguments | Résultat |
| --- | --- | --- | --- | --- |
| 20 | `MatchApp` | ouvert | `{1: liaison}` | `{1: [entrée]}` |
| 21 | `FillApp` | ouvert | `{1: casier, 2: secret, 3: liaison}` | `{1?: identifiant, 2: mot de passe}` |
| 22 | `ReadApps` | ouvert | `{1: sélecteur}` | `{1: [liaison]}` |
| 8 | `Update` (v21) | ouvert | comme en v15, et `8?: [liaison à ajouter], 9?: [liaison à retirer]` | — |

1. **`MatchApp`** — les secrets **actifs** de type mot de passe dont les `apps` de l'index
   (`format.md` § 10) contiennent **exactement** la liaison demandée : même plateforme, même
   identifiant octet pour octet, même empreinte. Même ordre et mêmes entrées que `Match`
   (§ 6, point 11), réduites de même : `hôtes` et `étiquettes` sont vides. Liste vide si rien
   ne correspond. Aucun rapprochement : une application homonyme signée par une autre clé ne
   correspond pas, pas plus que la même application après un changement de clé de signature.
   Les casiers partagés lisibles en font partie, comme pour `Match`.
2. **`FillApp`** — l'identifiant (s'il existe) et le mot de passe d'**un** secret, **si et
   seulement si** il est actif, de type mot de passe, et que ses `apps` contiennent
   exactement la liaison. Sinon `NotFound`, sans dire lequel de ces points manque. Pas de
   mot de passe : `NotFound`. Un secret d'un casier partagé est lu dans la copie du serveur,
   comme `Read`.
3. **`ReadApps`** — les liaisons visibles du secret, chacune une fois, triées dans l'ordre de
   leur encodage canonique. Un type sans liaisons (note, clé SSH, connexion…) rend une liste
   vide. Casier partagé : lu dans la copie du serveur, comme `Read`.
4. **`Update`** — les clés 8 et 9 ajoutent et retirent des liaisons dans la **même**
   modification que les champs et les clés 4 à 7 (une seule version, une seule opération de
   synchronisation). Chaque liste présente compte de 1 à 32 liaisons, sans doublon
   (`Malformed` sinon) ; une liaison ajoutée et retirée dans la même requête :
   `InvalidInput`. Retirer une liaison absente ne fait rien. Le coffre refuse une liaison sur
   un type qui n'en porte pas et un ensemble qui dépasserait 32 liaisons : `InvalidInput`.
   La première liaison écrite monte le fichier du coffre en v5 (`format.md` § 5.3).
5. **Profils** — profil complet seulement. Le profil navigateur ne reçoit aucune de ces
   opérations (`Unauthorized`), et `Update` lui était déjà refusé : l'extension ne remplit
   pas d'application et n'écrit pas dans un secret existant (ADR 0026).
6. **Versions** — `MatchApp`, `FillApp` ou `ReadApps` dans une requête d'une version
   antérieure : `UnknownOperation`. Un `Update` d'une version antérieure qui porte la clé 8
   ou 9 : `Malformed`. Un `Update` sans ces clés reste envoyé dans sa plus petite version
   (1 ou 15).
7. `MatchApp`, `FillApp` et `ReadApps` comptent comme une activité pour le verrouillage
   automatique, comme `Match` et `Fill`.
8. Le client qui ajoute une liaison lit d'abord `ReadApps` et n'envoie l'ajout que si la
   liaison n'y est pas, en différence (§ 24.1, point 4).

### 29.2 Journal

`event=request op=<match_app|fill_app|read_apps|update> result=<ok|nom>`, comme les autres
opérations générales : jamais un nom de paquet, une empreinte ni un identifiant de secret.

### 29.3 Application Android

Le service de saisie automatique lit le nom de paquet de l'application qui montre le
formulaire et l'empreinte de son certificat (`certificateOf`, ADR 0080 § 6). Une empreinte
vide (certificat illisible, plusieurs signataires) ne donne pas de liaison : l'application
se comporte alors comme avant cette version.

- **Proposer.** Pour le formulaire d'une application (pas de domaine web), `MatchApp` est
  envoyé à chaque coffre ouvert. Un secret lié est proposé en tête, avec l'alias de son
  coffre, et rempli sur un seul geste par `FillApp`, sans avertissement, comme un secret
  enregistré pour le domaine exact d'un site.
- **Enregistrer.** L'écran de confirmation d'un autre secret (ADR 0072 § 3) porte la case
  « Enregistrer l'application *Nom* (*paquet*) pour ce secret », cochée par défaut, qui nomme
  le paquet en entier. Le remplissage se fait d'abord ; ensuite, case cochée, l'application
  lit `ReadApps` puis envoie `Update` avec la liaison à ajouter. Un refus (lecture seule,
  32 liaisons, noyau antérieur à la version 21) laisse le formulaire rempli et donne
  seulement « La cible n'a pas été enregistrée pour ce secret. ».
- **Voir et retirer.** La fiche d'un secret montre ses applications enregistrées (nom de
  paquet et début de l'empreinte) et permet de retirer chacune (`ReadApps`, puis `Update`
  avec la liaison à retirer). C'est le seul moyen de défaire une liaison faite par erreur.

Le formulaire web d'un navigateur ne donne jamais lieu à une liaison d'application : son
domaine est la cible (§ 25.13). Une application dont le formulaire peut être une page web
(navigateur de la liste fixe ou non, champ de contenu web) n'est pas liée non plus, même
sans domaine : elle vaudrait alors pour toutes les pages dont elle ne donne pas le domaine.
L'application Android n'envoie ni `MatchApp` ni `FillApp` pour elle et n'affiche pas la
case ; l'avertissement reste, à chaque remplissage (ADR 0092 § 3.1).

Le choix de l'utilisateur répond à la demande qu'il a vue : chaque demande porte un numéro,
rendu avec la réponse. Si une autre demande l'a remplacée, rien n'est rempli ni enregistré.

L'application de poste, l'application iOS et la ligne de
commande n'affichent pas encore les liaisons ; elles les conservent à chaque modification
du secret.

## 30. Déplacer un secret vers un autre casier (version 23)

ADR 0103, ticket HIR-87. `SecretMove` (155, § 20) range un secret dans un dossier de **son**
casier ; `SecretTransfer` le fait passer dans un **autre** casier du même coffre : une copie est
créée à l'arrivée, puis l'original va à la corbeille. Aucun champ du secret ne sort du noyau.
Profil complet seulement. Famille propre, `v = 23`, opérations 210 à 219, erreurs du mode Serveur
(§ 15) et erreurs générales (§ 7).

### 30.1 Opérations

| Code | Nom | Coffre | Arguments | Résultat |
| --- | --- | --- | --- | --- |
| 210 | `SecretTransfer` | ouvert | `{1: casier de départ bstr(16), 2: [secret bstr(16)], 3: casier d'arrivée bstr(16), 4?: dossier d'arrivée bstr(16), 5: [lecteur accepté]}` | `{1: [résultat], 2: liens laissés uint}` |
| 211 | `TransferPreview` | ouvert | `{1: casier de départ bstr(16), 2: [secret bstr(16)]}` | `{1: [arrivée], 2: [bloqué]}` |

La liste des secrets en compte de 1 à 100, sans doublon ; sinon `Malformed`.

- **lecteur accepté** : `{1: membre bstr(16), 2: empreinte tstr}`, un par membre que l'utilisateur
  a accepté de voir gagner la lecture : la clé 7 de l'arrivée choisie, telle que
  `TransferPreview` l'a rendue et que l'interface l'a montrée. La liste peut être vide, jamais
  absente.
- **résultat** : `{1: secret, 2: issue, 3?: nouvel identifiant, 4?: raison}`, un par secret
  demandé, dans l'ordre de la demande. Issue : `0` déplacé (3 présent, 4 absent) ; `1` copié,
  mais original gardé actif (3 présent) ; `2` refusé, rien n'est écrit pour ce secret (3 absent,
  4 présent).
- **raison** : `{1: statut uint, 2?: détails}`, le statut et les détails d'une erreur du § 15.
- **arrivée** : `{1: casier, 2: nom tstr, 3: personnel bool, 4: partagé bool, 5: [dossier],
  6?: raison, 7: [membre], 8: [membre], 9: [secret]}`. Dossier : type du § 20.2. 7 : membres qui
  **gagnent** la lecture ; 8 : membres du casier de départ qui n'ont pas l'arrivée ; 9 : secrets
  de la demande que cette arrivée refuse à cause d'un fichier joint.
- **membre** : `{1: membre bstr(16), 2: empreinte tstr, 3?: nom affiché tstr}`, sans le membre de
  ce poste.
- **bloqué** : `{1: secret, 2: raison}`, un secret qu'aucune arrivée n'accepte.

### 30.2 Règles de `SecretTransfer`

1. **Refus de toute la demande**, rien n'est écrit :

   | Cas | Erreur |
   | --- | --- |
   | Arrivée = départ, ou dossier absent de l'arrivée | `InvalidInput` |
   | Casier de départ ou d'arrivée inconnu | `NotFound` |
   | Le membre n'écrit pas à l'arrivée (rôle, accès perdu, casier gelé, casier de politique) | `Forbidden` |
   | D'un casier partagé vers un casier du coffre, `export = false` (§ 27) | `PolicyEnforced`, sans détail |
   | Arrivée partagée et synchronisation impossible | l'erreur de la synchronisation |
   | Après la synchronisation, un membre gagnerait la lecture sans être parmi les lecteurs acceptés, ou avec une autre empreinte | `ReadersChanged` (95) |

2. **Refus d'un secret**, les autres continuent :

   | Cas | Raison |
   | --- | --- |
   | Secret inconnu ou purgé | `NotFound` |
   | Le membre ne peut pas écrire ce secret au départ (rôle ou `SecretRole`) | `Forbidden` |
   | Secret à la corbeille | `InvalidInput` |
   | Fichier joint, et l'un des deux casiers est partagé | `Unsupported` |

3. **Ce qui est copié** : l'état courant, tous champs et ensembles visibles, sauf le dossier.
   Nouvel identifiant, nouveaux points d'ajout, nouveaux identifiants de champs personnalisés.
   L'historique et les `SecretRole` restent avec l'original. Entre deux casiers du coffre, les
   fichiers joints sont relus, vérifiés et rescellés sous une nouvelle clé.
4. **Arrivée dans le coffre** : chaque secret est copié puis son original mis à la corbeille,
   l'un après l'autre. Au départ d'un casier partagé, la mise à la corbeille part à la prochaine
   synchronisation, comme toute écriture (§ 15.4) : le déplacement fonctionne hors ligne.
5. **Arrivée partagée** : le noyau synchronise d'abord, pour juger sur des droits et des membres
   à jour ; un échec refuse la demande. Il écrit ensuite toutes les copies, synchronise une fois, et ne met à
   la corbeille que les originaux dont la copie est appliquée **et** acceptée par le serveur. Il
   synchronise une dernière fois si un casier partagé a changé depuis ; un échec de cette dernière
   synchronisation ne change pas la réponse, l'écriture partira à la suivante.
6. **Original gardé** (issue `1`) : la copie n'est pas confirmée, ou la mise à la corbeille a
   échoué ; la raison dit pourquoi. Sans raison : l'original a changé pendant la synchronisation,
   et la copie ne porte pas ce changement. Le noyau ne reprend rien plus tard de lui-même. Une
   copie non confirmée reste à envoyer : elle peut apparaître à l'arrivée à la synchronisation
   suivante.
7. **Liens entrants** : après les déplacements, chaque connexion **active** (types 7 et 8) dont
   la clé SSH ou le rebond désigne un secret déplacé est réécrite vers sa nouvelle place, copies
   comprises. Celles que ce poste ne peut pas écrire sont comptées dans la clé 2 du résultat.

### 30.3 Règles de `TransferPreview`

`TransferPreview` ne fait aucun accès réseau et n'écrit rien. Elle juge sur ce que ce poste
sait ; `SecretTransfer` juge à nouveau, sur les droits comme sur les lecteurs.

1. Les arrivées sont tous les autres casiers lisibles, dans l'ordre de `SaveTargets` (§ 28),
   y compris ceux qui refusent, avec leur raison (`Forbidden` ou `PolicyEnforced`). Le casier de
   politique n'y figure pas. Casier de départ inconnu : `NotFound`.
2. L'interface montre les clés 7 et 8 **avant** d'accepter (ADR 0103 § 4), et renvoie la clé 7
   montrée dans `SecretTransfer`. Sur `ReadersChanged`, elle relit l'aperçu, montre la nouvelle
   liste et redemande l'accord ; elle ne renvoie jamais d'elle-même une liste que l'utilisateur
   n'a pas vue. Elle ne dit jamais
   qu'un déplacement retire la connaissance d'un secret : ceux qui l'ont lu le connaissent, et
   l'original reste dans la corbeille du casier de départ.

### 30.4 Journal

`event=transfer_request op=<secret_transfer|transfer_preview> result=<ok|nom> moved=N kept=N
refused=N` : des nombres, jamais un titre ni un identifiant de secret, de casier ou de membre.
L'événement d'audit `secret_moved` (36, `evenements.md` § 4.4) est réservé pour le journal de
l'appareil ; le noyau n'écrit pas encore ce journal.

### 30.5 Ligne de commande

- `hirzla mv NOM [DOSSIER] --casier CASIER` et `hirzla mv --id ID [DOSSIER] --casier CASIER`.
  Sans `--casier`, `mv` garde le sens du § 20. Avec le casier où le secret se trouve déjà, `mv`
  range dans le dossier donné, comme sans l'option.
- Vers une arrivée où des membres gagnent la lecture, la commande les nomme et demande une
  confirmation ; `--oui` la donne d'avance, pour les membres nommés seulement. Si les membres ont
  changé entre-temps, elle les nomme et demande à nouveau ; avec `--oui`, elle s'arrête en erreur.
- `hirzla ls --casier CASIER` ne montre qu'un casier (filtre du client sur la réponse de `List`).

## 31. Autres identifiants d'un secret (version 24)

Décision : ADR 0107 (accepté). Format : `format.md` § 8.3 (ensemble `logins`, `Login`, format v7)
et § 10 (clé 13 de l'index). Ticket : HIR-106. Code : `crates/hirzla-core/src/proto.rs`,
`service.rs`.

Un secret de type mot de passe garde son **identifiant principal** (champ 10) et peut en porter
d'autres, pour le même compte : `{1: valeur, 2?: étiquette}`. Une valeur ou une étiquette vide ou
trop longue, une clé inconnue, une liste vide ou un doublon dans une liste sont `Malformed`.

### 31.1 Opérations

| Code | Nom | Ajout de la version 24 |
| --- | --- | --- |
| 5 | `List` | `3?: bool` : rendre les autres identifiants |
| 8 | `Update` | `10?: [identifiant à ajouter], 11?: [identifiant à retirer]` |
| 12 | `Match` | `2?: bool` : rendre les autres identifiants |
| 13 | `Fill` | `4?: tstr` : l'identifiant voulu (1 à 1 024 octets) |
| 19 | `CreateIn` | `7?: [identifiant]` |
| 20 | `MatchApp` | `2?: bool`, comme `Match` |
| 21 | `FillApp` | `4?: tstr`, comme `Fill` |
| 23 | `ReadLogins` | nouvelle : `{1: sélecteur}` → `{1?: [identifiant]}`, clé absente s'il n'y en a pas |

1. **Entrée de liste** — elle gagne la clé `10?: [identifiant]`, absente s'il n'y en a pas. Le noyau
   ne la donne que si la requête la demande : un client plus ancien ne la reçoit jamais.
2. **Ordre et doublons** — partout, les identifiants montrés selon `format.md` § 8.3 : chaque
   valeur une fois, jamais celle du principal, dans l'ordre canonique.
3. **Recherche** — `List` cherche aussi dans les valeurs, pas dans les étiquettes, quelle que soit
   la version de la requête.
4. **`Match`, `MatchApp`** — mêmes secrets qu'avant. Demander les identifiants n'élargit pas le
   choix : l'hôte ou l'application doit toujours correspondre exactement.
5. **`Fill`, `FillApp`** — l'identifiant voulu est comparé, octet pour octet, au principal et aux
   autres identifiants du secret. S'il n'y est pas : `NotFound`, la même réponse que pour un secret
   qui ne correspond pas à l'origine. La réponse porte alors cet identifiant à la place du
   principal. Le noyau n'écrit jamais dans une page une valeur que le secret ne contient pas.
6. **`Update`** — les clés 10 et 11 s'appliquent dans la même version du secret que les champs.
   Changer de principal : champ 10 écrit, nouveau principal retiré des autres, ancien ajouté. Le
   coffre refuse (`InvalidInput`) une valeur déjà présente, celle du principal, plus de 8
   identifiants ou un autre type de secret. Un retrait demande la valeur **et** l'étiquette rendues
   par `ReadLogins`. Un identifiant ajouté et retiré dans la même requête : `InvalidInput`.
   Le premier identifiant écrit monte le fichier du coffre en v7 (`format.md` § 5.3).
7. **Profils** — complet : tout. Navigateur : `Match` et `Fill` avec leurs nouvelles clés ; `CreateIn`
   seulement sans la clé 7 ; `ReadLogins` et `Update` refusés (`Unauthorized`).
8. **Casiers partagés** — mêmes règles, sur la copie du serveur, avec les droits habituels.

### 31.2 Journal

`event=request op=read_logins result=<ok|nom>`, comme les autres opérations générales : jamais un
identifiant, une étiquette ni leur nombre.

## 32. Profils (version 25)

Décision : ADR 0108 (accepté), étape 1. Format : `format.md` § 8.6 (type de secret 9, format v7).
Ticket : HIR-112. Code : `crates/hirzla-core/src/profiles`. Codes : opérations **220 à 229** ; aucun
code d'erreur propre, les codes généraux du § 7 suffisent.

Ces opérations rangent, lisent et modifient un profil. Le **remplissage d'une page** (ADR 0108 § 3)
n'en fait pas partie : il aura ses propres opérations.

### 32.1 Aiguillage

Mêmes règles qu'au § 17.1 : `v = 25`, sinon `UnsupportedVersion` avec `{2: [25]}` ; code de la plage
sans opération : `UnknownOperation` ; `Status` n'annonce pas cette version. **Profil complet
seulement** : le profil navigateur reçoit `Unauthorized`.

### 32.2 Types

**Profil** — map dont les clés sont les numéros de champ de `format.md` : `1?` titre, `2?` notes
(**écriture seulement**), `3?` favori (`bool`), `60?` à `72?` coordonnées (`tstr`). Toute autre clé :
`Malformed`.

**Fiche** : `{1: état (0 actif, 1 corbeille), 2: profil sans la clé 2, 3: notes présentes (bool),
4: [étiquette]}`, étiquettes triées.

### 32.3 Opérations

| Code | Nom | Coffre | Arguments | Résultat |
| --- | --- | --- | --- | --- |
| 220 | `ProfileCreate` | ouvert | `{1?: casier, 2: profil, 3?: [étiquette]}` | `{1: casier, 2: secret}` |
| 221 | `ProfileRead` | ouvert | `{1: casier, 2: secret}` | fiche |
| 222 | `ProfileUpdate` | ouvert | `{1: casier, 2: secret, 3?: profil, 4?: [clé à effacer]}` | — |

1. **`ProfileCreate`** — titre obligatoire. Casier personnel par défaut ; un casier partagé est permis
   selon le rôle du membre (§ 15.4). Le premier profil monte le fichier du coffre en v7 (`format.md`
   § 5.3).
2. **`ProfileRead`** — `NotFound` si le secret est absent, purgé ou n'est pas un profil. Les notes se
   lisent par `Read` (6), champ 2.
3. **`ProfileUpdate`** — au moins un changement ; une même clé ne peut pas être posée et effacée ; le
   titre et le favori ne s'effacent pas (`InvalidInput`).
4. **Valeurs** — le coffre applique `format.md` § 8.6, et le noyau refuse un pays inconnu
   (`InvalidInput`, sans dire quel champ).
5. **Autres opérations** — `List` rend un profil avec son type (9), son titre et ses étiquettes, sans
   aucune coordonnée ; la recherche ne porte pas sur elles. `Update`, `Delete`, l'historique, les
   dossiers et le déplacement valent comme pour tout secret. `Match` et `Fill` ne rendent jamais un
   profil.

### 32.4 Journal

`event=profile_request op=<nom> result=<ok|nom>`, avec les noms `profile_create`, `profile_read` et
`profile_update` : jamais une coordonnée, ni la liste de celles que porte un profil.

### 32.5 Ligne de commande et affichage

| Commande | Requêtes |
| --- | --- |
| `profil ajouter NOM [--<coordonnée> V]… [--casier C] [--tag T]…` | `List` (résolution de C), `ProfileCreate` |
| `profil voir NOM \| --id ID` | `List`, `ProfileRead` |
| `profil modifier NOM \| --id ID [--<coordonnée> V]… [--titre T] [--effacer CHAMP]…` | `List`, `ProfileUpdate` |
| `get NOM --champ <coordonnée>` | `List`, `ProfileRead` |

- Coordonnées, dans l'ordre des champs 60 à 72 : `civilite`, `prenom`, `autres-prenoms`, `nom`,
  `naissance`, `societe`, `mail`, `telephone`, `adresse` (répétée, une fois par ligne),
  `code-postal`, `ville`, `region`, `pays`. `--effacer` accepte aussi `notes`.
- Les applications écrivent la date et l'adresse postale par `hirzla_core::profiles::display` : la
  date dans l'ordre jour, mois, année ; l'adresse avec la rue, le code postal et la ville, puis la
  région, sans le pays.

## 33. Clés SSH : liste et signature (version 26)

Décision : ADR 0109 (accepté), lot 2. Ticket : HIR-124. Code : `crates/hirzla-core/src/ssh` et
`hirzla_crypto::ssh`. Codes : opérations **230 à 239** ; aucun code d'erreur propre, les codes
généraux du § 7 suffisent. Le format du coffre ne change pas.

Ces opérations servent à l'agent SSH de l'application de bureau (lot 3, § 33.6). **La clé privée et sa phrase
de passe ne quittent pas le noyau, et le noyau ne signe pas des octets quelconques.**

### 33.1 Aiguillage

Mêmes règles qu'au § 17.1 : `v = 26`, sinon `UnsupportedVersion` avec `{2: [26]}` ; code de la plage
sans opération : `UnknownOperation` ; `Status` n'annonce pas cette version. **Profil complet
seulement** : le profil navigateur reçoit `Unauthorized`.

### 33.2 Types

**Identité** :

| Clé | Nom | Type | Présence |
| --- | --- | --- | --- |
| 1 | casier | `bstr(16)` | Toujours |
| 2 | secret | `bstr(16)` | Toujours |
| 3 | titre | `tstr` | Toujours |
| 4 | état | `uint` | Toujours |
| 5 | type | `uint` | États 0 et 1 |
| 6 | clé publique | `bstr` | États 0 et 1 : format binaire SSH (RFC 4253 § 6.6), lue dans le fichier de la clé et non dans le champ 21 |

États : **0** utilisable ; **1** fichier protégé, sans phrase de passe rangée ; **2** type refusé (RSA,
P-521, DSA, clé matérielle) ; **3** fichier illisible. Types : **1** `ssh-ed25519`, **2**
`ecdsa-sha2-nistp256`, **3** `ecdsa-sha2-nistp384`. Un agent n'annonce que les clés à l'état 0 ; les
autres états servent à dire à l'utilisateur pourquoi une clé ne sert pas. Une phrase de passe fausse
ne se voit qu'à la signature : la vérifier ici coûterait une dérivation par clé.

### 33.3 Opérations

| Code | Nom | Coffre | Arguments | Résultat |
| --- | --- | --- | --- | --- |
| 230 | `SshIdentities` | ouvert | — | `{1: [identité]}` |
| 231 | `SshSign` | ouvert | `{1: casier, 2: secret, 3: identifiant de session bstr, 4: clé d'hôte bstr, 5: demande bstr}` | `{1: signature bstr}` |
| 232 | `SshConsent` | tous | `{1: issue uint}` | aucun |

1. **`SshIdentities`** — les secrets de type 2 actifs de tous les casiers que ce poste détient, dans
   l'ordre des titres. Ne compte **pas** comme une activité pour le verrouillage automatique : un
   programme qui interroge l'agent ne tient pas le coffre ouvert.
2. **`SshSign`** — `NotFound` si le secret est absent, à la corbeille, purgé ou n'est pas une clé SSH.
   Clé d'hôte : 16 Kio au plus ; demande : 32 Kio au plus (`Malformed` au-delà). Les clés 3 et 4 sont
   celles que l'agent a reçues et vérifiées par `session-bind@openssh.com`.
3. **Ce que le noyau vérifie** avant de lire la phrase de passe. La demande est exactement, sans octet
   de plus : l'identifiant de session de la clé 3 (20 à 64 octets), `SSH_MSG_USERAUTH_REQUEST` (50),
   un nom d'utilisateur en UTF-8, le service `ssh-connection`, une méthode, `TRUE`, le nom
   d'algorithme de la clé et sa clé publique. Méthodes admises : `publickey` (RFC 4252 § 7) et
   `publickey-hostbound-v00@openssh.com`, qu'OpenSSH emploie depuis la version 8.9 et qui ajoute la
   clé d'hôte à la fin ; elle doit alors être celle de la clé 4. Sinon `InvalidInput`, sans dire quel
   point manque. Un fichier, un commit Git (`SSHSIG`) ou un certificat est donc refusé.
4. **Clé inutilisable** — `Unsupported` : type refusé, fichier illisible, phrase de passe absente ou
   fausse, moitiés de clé qui ne correspondent pas, plus de 1 024 tours de `bcrypt-pbkdf` (le nombre
   vient du fichier ; `ssh-keygen` en met 16 à 24).
5. **Signature** — au format binaire SSH : nom d'algorithme, puis signature (RFC 8709 § 6, RFC 5656
   § 3.1.2).
6. La dérivation et la signature se font **hors du verrou du noyau**. Si le coffre se verrouille
   pendant ce temps, la signature est jetée et la réponse est `Locked`.

7. **`SshConsent`** — l'application dit au journal ce qu'est devenue une demande à l'agent. Ne compte pas
   comme une activité et ne change rien d'autre. Issues : **1** accordée par « Ouvrir » ; **2** accordée
   dans la fenêtre ; **3** accordée par un accord mémorisé ; **4** refusée dans la fenêtre ; **5** sans
   réponse à temps ; **6** empreinte d'hôte différente ; **7** agent transféré ; **8** liaison de session
   absente ou mal signée. Un nombre et rien d'autre : ni clé, ni connexion, ni programme.

L'accord de l'utilisateur, la vérification de la liaison de session et le refus d'un agent transféré
appartiennent à l'application (ADR 0109 § 4 et 5). Le noyau ne peut pas les constater.

### 33.4 Journal

`event=ssh_request op=<nom> result=<ok|nom>`, avec les noms `ssh_identities` et `ssh_sign` : jamais un
titre, un hôte, un nom d'utilisateur, une clé ni une empreinte.

`SshConsent` écrit une seule ligne : `event=ssh_consent outcome=<mot>`, avec `opened`, `allowed`,
`remembered`, `refused`, `expired`, `host_changed`, `forwarded` ou `not_bound`.

### 33.5 Points ouverts

- `ssh-key` 0.6.7 ne lit pas une clé ECDSA dont OpenSSH a raccourci le nombre privé (il commence par un
  octet nul : environ une clé sur 256). Sans phrase de passe, la clé est à l'état 3 ; avec une phrase de
  passe, `SshSign` répond `Unsupported`. Les clés Ed25519 ne sont pas concernées.

### 33.6 L'agent de l'application de bureau

Code : `apps/desktop/src-tauri/src/ssh_agent`. Ce canal n'est **pas** celui de cette API : `ssh` n'est
pas un client du noyau. Protocole : `PROTOCOL.agent` d'OpenSSH.

1. **Canal** — une socket par connexion ouverte, `agent-<8 octets au hasard>.sock`, dans le dossier privé
   du § 2 (0700), en mode 0600. Le compte du pair est lu dans le noyau du système ; un autre compte est
   déconnecté sans réponse. Windows : un tube `\\.\pipe\hirzla-agent-<SID>-<8 octets au hasard>`, réservé
   au compte courant et fermé au réseau ; ses fichiers sont dans `%LOCALAPPDATA%\Hirzla\agent`.
2. **Messages** — 64 Kio au plus, 8 connexions simultanées par canal, 10 minutes sans message au plus
   (sauf sous Windows, où un tube ne borne pas l'attente).
   Réponse à trois demandes : liste des clés (11), signature (13), extension
   `session-bind@openssh.com` (27). Toute autre reçoit `SSH_AGENT_FAILURE`.
3. **Liaison de session** — obligatoire, une seule par connexion, avant toute autre demande utile. La
   signature de l'hôte sur l'identifiant de session est vérifiée (`crypto.md`). Une liaison mal signée,
   transférée, répétée, ou vers un hôte dont l'empreinte diffère de celle de la connexion ferme la porte
   à toute demande suivante sur cette connexion. Sans liaison, la liste est vide.
4. **Liste** — la seule clé de la connexion, avec le commentaire fixe `Hirzla`. Vide si le coffre est
   verrouillé.
5. **Signature** — la clé demandée doit être celle du canal. Puis l'accord (ADR 0109 § 5), puis
   `SshSign`, qui vérifie la demande elle-même.
6. **Verrouillage** — tout accord et tout canal porte le numéro d'ouverture du coffre. L'application
   change ce numéro dès qu'elle voit le coffre verrouillé : les accords tombent, la fenêtre se ferme, les
   canaux et leurs fichiers sont supprimés. Un coffre verrouillé puis rouvert par un autre client entre
   deux lectures de l'état (3 secondes) n'est pas vu ; la signature demande tout de même un coffre
   ouvert.
