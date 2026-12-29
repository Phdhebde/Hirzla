# Protocole de synchronisation — spécification v1

- Statut : proposé pour relecture (étape 1 de `docs/PROMPTS.md`)
- Documents liés : `docs/format.md` (structures et encodage), `docs/crypto.md`,
  `docs/roles.md`, ADR 0003, 0004, 0005, 0008, 0011.

Ce document s'appuie sur `docs/format.md` pour tout encodage : CBOR déterministe (§ 2),
`SealedBox`, `KeyEnvelope`, `DeviceCert`, `DeviceRevocation` (§ 3), `Operation` et
`SealedPayload` (§ 7), `SecretBody` (§ 7.3). « Doit » est une obligation. Toute entrée non
conforme est refusée.

Révision du lot d'intégration (2026-11-15) : la `Compact` porte, scellé, le passé causal des
opérations qu'elle élague (ADR 0017, § 10.2) ; les corps de contrôle et le calcul
d'autorisation n'ont qu'une définition, celle de `hirzla-access` (ADR 0018) ; les choix
d'interprétation faits à cette occasion sont dans l'ADR 0023. Rien n'ayant été publié, ces
changements restent dans la v1 : `v = 1` et `format.md` § 7 ne changent pas de numéro.

## 1. Principes

1. Toute modification est une **opération** : créer ou modifier un secret, changer les
   métadonnées d'un casier, attribuer ou retirer un rôle, ajouter ou retirer un appareil,
   faire tourner une clé, compacter.
2. Le noyau scelle l'opération avec la clé du casier et la signe avec la clé de **son
   appareil**, certifiée par la clé du membre (ADR 0011).
3. L'opération s'applique tout de suite au coffre local.
4. Les postes échangent uniquement les opérations qui leur manquent.
5. La fusion est déterministe : mêmes opérations, même état, quel que soit l'ordre d'arrivée.
6. Le serveur ordonne, stocke et redistribue. Il ne lit aucun contenu. Il filtre, mais n'est
   pas la source de vérité : chaque poste revalide tout.

## 2. Notation

| Terme | Sens |
| --- | --- |
| `past(o)` | Passé causal de `o` : toutes les opérations atteignables depuis `o.deps`, récursivement |
| Concurrentes | `a` et `b` sont concurrentes si `a ∉ past(b)` et `b ∉ past(a)` |
| Têtes | Opérations d'un ensemble qui ne sont dans le passé d'aucune autre |
| Ordre total | Tri par `(lamport, op_id)` croissant, `op_id` comparé en octets |
| `S(X)` | État d'autorisation calculé à partir des opérations de contrôle acceptées de `X` (§ 9) |
| Lecteurs | Membres dont le rôle permet de lire : `Owner`, `Manager`, `Editor`, `Reader` |
| Appareils lecteurs | Appareils non révoqués des lecteurs |
| Participants de `o` | L'appareil auteur de `o` et les appareils dont un accord est joint à `o` (§ 7.7), avec leurs membres |

L'ordre total prolonge l'ordre causal : si `a ∈ past(b)`, alors `lamport(a) < lamport(b)` (§ 4.3).

## 3. Journaux

- Chaque casier a **son propre journal** : un graphe orienté sans cycle d'opérations,
  identifié par `locker_id`. Les journaux sont indépendants.
- Chaque membre a un **casier personnel**, créé avec son compte (`LockerCreate` avec
  `personal = true`). Il y est seul. Il porte ses secrets personnels et la liste de référence
  de ses appareils (`DeviceAdd`, `DeviceRemove`). On ne peut y attribuer aucun rôle.
- Les certificats d'appareil d'un membre sont aussi publiés dans chaque casier où il a un
  rôle (`Grant`, `DeviceAdd`). Chaque journal se suffit pour vérifier ses signatures.
- Un poste ne reçoit que les journaux des casiers dont son membre est titulaire.

## 4. Identité, horloge logique, dépendances

### 4.1 Identité d'une opération

| Identité | Définition | Usage |
| --- | --- | --- |
| `op_id` | SHA-384 de l'opération encodée complète | Dépendances, déduplication |
| `ref` (`OpRef`) | `(member, device, seq)` | Époques, points d'ensemble, données associées |
| `block_id` | Aléa de 16 octets, propre à l'opération | Données associées du contenu scellé |

`ref` est connue avant la signature. C'est pourquoi les époques et les données associées
l'utilisent : `op_id` dépend de la signature.

### 4.2 Chaîne de l'appareil

- `seq` commence à 1 dans chaque casier, pour chaque appareil, et augmente de 1.
- `prev` est l'`op_id` de l'opération `seq − 1` du même appareil dans le même casier.
- `prev` figure toujours dans `deps`.
- Deux opérations distinctes avec le même `(locker_id, member, device, seq)` forment une
  **bifurcation** (§ 9.6).

### 4.3 Horloge logique

L'horloge est une horloge de Lamport par casier.

- `lamport = 1 + max(lamport(d) pour d ∈ deps)` ; `lamport = 1` si `deps` est vide.
- L'égalité est exigée, pas seulement l'inégalité. Un auteur ne peut donc pas gonfler son
  horloge pour gagner toutes les fusions futures.
- La règle vaut aussi quand une dépendance a été élaguée (§ 10) : son `lamport` est celui
  que porte la `Compact` qui la liste (§ 10.2).
- `wall_ms` est indicatif. Il sert à l'affichage, jamais à décider.

### 4.4 Dépendances causales

- `deps` = les têtes du journal connues de l'auteur au moment d'écrire, plus `prev`.
- Au plus 256 éléments. S'il y a plus de têtes, l'auteur garde `prev` puis les têtes de plus
  grand `lamport`. Les autres restent des têtes et seront reprises plus tard.
- Toutes les dépendances doivent être présentes, en entier ou comme souches acceptées
  (§ 10.3), avant qu'une opération soit validée.

## 5. Émettre une opération

1. Calculer l'état du casier : têtes, état d'autorisation, époque courante (§ 7.4).
   S'il n'existe pas d'époque courante, émettre d'abord une rotation (§ 7.3).
2. `seq` = dernier `seq` de l'appareil + 1 ; `prev` = son `op_id`.
3. `deps`, puis `lamport` (§ 4.3, § 4.4).
4. Construire le `SealedPayload` (`format.md` § 7.2). Tirer un `block_id` neuf.
5. Le sceller sous la clé de l'époque courante, avec l'AAD de `format.md` § 7.2.
   Une opération qui crée une époque (`LockerCreate`, `Revoke`, `Rotate`, `DeviceRemove`)
   est scellée sous sa **propre** nouvelle clé : son `epoch` est son propre `ref`.
6. Construire l'`Operation`, la signer avec la clé de l'appareil, calculer `op_id`.
7. L'enregistrer avec `status = 4`, l'appliquer localement, l'envoyer.

**Tirer avant de pousser.** Avant tout envoi, le poste récupère ce qui lui manque. Une
opération locale non envoyée dont l'époque n'est plus courante est **réémise** : le poste la
supprime et réécrit la même intention sur l'état à jour. C'est sans risque : elle n'a jamais
quitté le poste.

Un appareil n'émet dans un casier qu'après y avoir été ajouté (`LockerCreate`, `Grant` ou
`DeviceAdd` qui porte son certificat).

## 6. Recevoir et valider une opération

Dans cet ordre. Le statut renvoie à `format.md` § 5.2.

| Étape | Contrôle | En cas d'échec |
| --- | --- | --- |
| 1 | Taille ≤ 4 Mio, CBOR canonique, `v = 1`, suite lisible | Rejetée (3) |
| 2 | Certificat de `ref.device` connu dans le casier, signé par la clé du membre | En attente (0) |
| 3 | Signature hybride valide avec la clé de l'appareil | Rejetée (3) |
| 4 | `prev` présent, `seq = seq(prev) + 1` ; pas de bifurcation | En attente (0), ou bifurcation (§ 9.6) |
| 5 | Clé de l'époque `epoch` disponible | En attente (0) |
| 6 | `sealed` se descelle et se décode en 2^20 éléments CBOR au plus (`format.md` § 7.2) | Rejetée (3) |
| 7 | `deps` disponibles, `prev ∈ deps`, règle de `lamport` | En attente (0), ou rejetée (3) si la règle est violée |
| 8 | Règles du type d'opération (§ 7, § 8), accords joints (§ 7.7) | Rejetée (3) |
| 9 | Autorisation, révocations d'appareil et époque (§ 7.4, § 9) | Rejetée (3) ou en quarantaine (2) |
| 10 | Appliquer | Appliquée (1) |

- Étape 3 : la clé de vérification est celle du certificat que le casier connaît pour
  `ref.device`. L'étape 9 vérifie que ce certificat est bien celui que l'état d'autorisation
  tient pour l'appareil actif ; sinon l'opération est rejetée.
- Étape 8, mode Serveur : la `keylog_proof` d'une `LockerCreate` ou d'un `Grant` doit se
  vérifier contre la clé épinglée du serveur (`transparence.md` § 6.3). Une preuve absente
  laisse l'opération valide ; une preuve invalide la fait rejeter.
- Étape 9 : une opération d'un appareil en bifurcation (§ 9.6) est en quarantaine.
- Une opération en attente est réexaminée à chaque nouvelle arrivée.
- La file d'attente est bornée à 100 000 opérations ou 256 Mio par casier. Au-delà, le poste
  arrête de recevoir ce casier et le signale.
- Une erreur ne contient jamais de contenu descellé.
- Une arrivée peut changer le statut d'opérations déjà validées (§ 9). Le poste recalcule
  alors l'état du casier. Le résultat ne dépend que de l'ensemble des opérations reçues.

## 7. Opérations de contrôle et époques

### 7.1 Corps de contrôle (`ControlBody`)

Une opération de contrôle (`class = 2`) porte un `ControlBody` **en clair**. Le serveur doit
pouvoir le lire pour filtrer (ADR 0004). Il ne contient aucun secret. Son `sealed` porte
l'horloge et les dépendances, avec `kind = 0` et sans `content`, sauf la `Compact`, dont le
`content` est obligatoire (`CompactPast`, § 10.2). Un `content` sur un autre type de
contrôle, ou son absence sur une `Compact`, fait rejeter l'opération (étape 8).

Une seule implémentation fait foi pour l'encodage et le décodage de ces corps :
`hirzla_access::control`, que `hirzla-sync` réutilise (ADR 0018).

| Clé | Nom | Type | Contraintes |
| --- | --- | --- | --- |
| 1 | `kind` | `uint` | Tableau du § 7.2 |
| 2 à 9 | Selon `kind` | | Tableau du § 7.2 |

Codes de rôle :

| Code | Rôle | Lecteur |
| --- | --- | --- |
| 1 | `Owner` | Oui |
| 2 | `Manager` | Oui |
| 3 | `Editor` | Oui |
| 4 | `Reader` | Oui |
| 5 | `BlindUser` | Non |
| 6 | `Auditor` | Non |

### 7.2 Types d'opérations de contrôle

| `kind` | Nom | Champs | Qui peut l'émettre |
| --- | --- | --- | --- |
| 10 | `LockerCreate` | 2 `creator` : `MemberKeys` ; 3 `creator_device` : `DeviceCert` ; 4 `envelope` : `KeyEnvelope` ; 5 `personal` : `bool` ; 6 `keylog_proof` : `bstr?` | Tout appareil. Doit avoir `seq = 1` et `deps` vide. Crée l'époque initiale |
| 11 | `Grant` | 2 `member` : `MemberKeys` ; 3 `role` : `uint` ; 4 `devices` : `array<DeviceCert>` ; 5 `envelopes` : `array<KeyEnvelope>` ; 6 `request_id` : `ID16?` ; 7 `approvals` : `array<Approval>?` ; 8 `keylog_proof` : `bstr?` | Voir § 7.3 |
| 12 | `Revoke` | 2 `member` : `ID16` ; 3 `envelopes` ; 4 `prev` : `array<EpochWrap>` ; 5 `request_id` : `ID16?` ; 6 `approvals` : `array<Approval>?` | `Owner` (§ 9.2), ou la cible elle-même |
| 13 | `Rotate` | 3 `envelopes` ; 4 `prev` | `Owner`, `Manager`, `Editor` |
| 14 | `EnvelopeAdd` | 2 `envelopes` | `Owner`, `Manager`, `Editor` ; ou un appareil du même membre que tous les destinataires |
| 15 | `QuarantineAccept` | 2 `ops` : `array<OpId>` | `Owner` |
| 16 | `QuarantineReject` | 2 `ops` : `array<OpId>` ; 3 `auto` : `bool` | `Owner` |
| 17 | `Compact` | 2 `prune` : `array<OpId>` ; contenu scellé : `CompactPast` (§ 10.2) | `Owner`, `Manager`, `Editor` |
| 18 | `Policy` | 2 `owner_removal_quorum` : `uint` (2 à 16) ; 3 `request_id` : `ID16` ; 4 `approvals` | `Owner`, avec le quorum en vigueur (§ 9.2) |
| 20 | `DeviceAdd` | 2 `cert` : `DeviceCert` ; 3 `envelopes` | Un appareil du même membre déjà présent ; ou `Owner`, `Manager`, `Editor` |
| 21 | `DeviceRemove` | 2 `revocation` : `DeviceRevocation` ; 3 `envelopes` ; 4 `prev` | Tout appareil titulaire d'un rôle dans le casier |
| 30 | Réservé | | Changement de clé d'un membre (`transparence.md` § 8) |
| 31 | `GroupPut` | 2 `group` : `ID16` ; 3 `members` : `array<ID16>` | `Owner`, `Manager` (`roles.md`) |
| 32 | `GroupBind` | 2 `group` : `ID16` ; 3 `role` : `uint` | Selon le rôle (`roles.md`) |
| 33 | `SecretRole` | 2 `secret` : `ID16` ; 3 `member` : `ID16` ; 4 `role` : `uint` | `Owner`, `Manager` (`roles.md`) |
| 34 | `Checkpoint` | 2 `head` : `KeyLogHead` | Tout appareil lecteur (`transparence.md` § 3.6) |
| 35 | `AccountPut` | 2 `member` : `ID16` ; 3 `account_kind` : `uint` ; 4 `not_after_ms` : `uint?` | `Owner`, casier de politique seulement (§ 7.3, ADR 0086) |
| 36 | `OrgPolicy` | 2 `request_id` : `ID16` ; 3 `approvals` ; 4 `rules` : `map<uint, Rules>` | `Owner`, avec le quorum en vigueur, casier de politique seulement (§ 7.3, ADR 0086) |
| 37 à 39 | Réservés | | |

`EpochWrap` = `{1: epoch (OpRef), 2: wrap (bstr(40))}` : AES-256-KW-pad de l'ancienne clé de
casier sous la nouvelle. Une nouvelle époque emballe **toutes** les époques têtes de l'arbre
des époques dans son passé. Qui détient la clé courante peut donc remonter tout l'historique.

`keylog_proof` est la preuve d'inscription au registre de transparence (ADR 0008), spécifiée
dans `transparence.md` (§ 3.4 et § 6.3). Absente, l'opération reste valide et le membre est
signalé « inscription non prouvée ». En mode Self, la clé d'un membre est épinglée et
vérifiée par comparaison d'empreinte hors bande (`format.md` § 5.9).

Les opérations de données (`class = 1`) : `SecretPut` (`kind = 1`) et `LockerMetaPut`
(`kind = 2`), émises par un appareil d'un `Owner`, d'un `Manager` ou d'un `Editor`.

### 7.3 Règles de validité propres à chaque type

**`LockerCreate`** : un casier n'a qu'une `LockerCreate`. Chaque poste épingle son `op_id` :
celui de la sienne s'il a créé le casier, sinon celui de la `LockerCreate` du passé de la
première `Grant` qui l'y admet. Toute autre `LockerCreate` du même casier est rejetée : sans
cette règle, le serveur pourrait injecter une seconde racine avec son propre créateur.
`creator_device` est l'appareil auteur, et `envelope` lui est destinée.

**`Grant`**

| Rôle attribué | Qui peut attribuer |
| --- | --- |
| `Owner`, `Manager` | `Owner` |
| `Editor`, `Reader`, `BlindUser`, `Auditor` | `Owner`, `Manager` |

- Nouveau membre : `devices` contient ses certificats non révoqués, au moins un, tous signés
  par `member.sig`. Si le rôle est lecteur, `envelopes` contient exactement une enveloppe par
  appareil de `devices`, pour l'époque courante de `past(grant)`. Sinon `envelopes` est vide.
- Membre déjà présent : `member` porte la même clé qu'avant ; `devices` est vide. Si le membre
  devient lecteur, `envelopes` couvre ses appareils non révoqués de `S(past(grant))`.
- Un `Grant` qui ferait passer un lecteur à un rôle non lecteur est invalide. Il faut
  `Revoke`, puis `Grant`, pour que la clé tourne.
- Modifier le rôle d'un `Owner` existant suit la règle d'ancienneté et de quorum du § 9.2.
- Interdit dans un casier personnel.

**`Revoke`**

- La cible doit être titulaire d'un rôle dans `S(past(revoke))`.
- Règle d'ancienneté et de quorum : § 9.2.
- `envelopes` : exactement une enveloppe par appareil lecteur de l'état **après**
  révocation, pour la `KemPublicKey` de son certificat. Ni plus, ni moins.
- `prev` emballe les époques têtes du passé.
- Un `Owner` qui se retire lui-même alors qu'il est le seul `Owner` : invalide.

**`Rotate`** : mêmes règles d'`envelopes` et de `prev`, sans changer les rôles.

**`EnvelopeAdd`** : chaque enveloppe vise un appareil lecteur de `S(past(op))`, pour une
époque de `past(op)`. N'ajoute aucun droit : elle ne fait que réparer un manque (§ 7.4).

**`Policy`** : voir § 9.2. Interdit dans un casier personnel.

**`DeviceAdd`**

- `cert` est signé par la clé du membre, telle que la connaît `S(past(op))`.
- Le membre est titulaire d'un rôle dans le casier (ou propriétaire du casier personnel).
- Le `device_id` n'a jamais été révoqué dans le casier.
- Si le membre est lecteur, `envelopes` contient exactement une enveloppe pour le nouvel
  appareil, pour l'époque courante. Sinon `envelopes` est vide.

**`DeviceRemove`** : § 9.7.

**`AccountPut`** et **`OrgPolicy`** (ADR 0086) :

- Interdites dans un casier personnel. Dans un casier partagé, leur validité ne dépend pas de
  l'épinglage, pour que leur statut soit le même sur tous les postes (§ 6). Seules celles du
  **casier de politique** épinglé (`format.md` § 5.5, `ServerInfo` clé 5) ont un effet ; le
  poste signale celles qu'il trouve dans un autre casier et le noyau refuse d'en émettre.
- `AccountPut` : `account_kind` vaut 1 (interne), 2 (prestataire) ou 3 (machine) ;
  `not_after_ms` est absent pour un compte interne (présent : mal formé). Un `account_kind`
  inconnu (0, ou plus grand que 3) laisse l'opération **valide**, `not_after_ms` compris, par
  la même exception que `OrgPolicy` ci-dessous ; le poste dont le compte a un type inconnu
  refuse d'ouvrir le coffre (ADR 0086 § 3). Émetteur : un `Owner`. Le membre visé n'a
  pas à tenir de rôle dans le casier. Effet : registre ; pour un membre, l'`AccountPut`
  acceptée la plus grande dans l'ordre total l'emporte.
- `OrgPolicy` : mêmes règles de quorum et d'accords joints que `Policy` (§ 9.2, § 7.7),
  `approvals` obligatoire et éventuellement vide. `rules` a pour clés des `account_kind`,
  triées, sans doublon ; chaque valeur est une map `Rules` (ADR 0086 § 3) dont les clés 1 à
  10 sont décodées strictement : type et bornes du tableau de l'ADR ; `unlock_methods` (clé 4)
  compte 1 à 16 éléments, triés, sans doublon, et un code de méthode inconnu y est valide
  (ignoré à l'application, la liste ne fait que permettre). Un `account_kind` hors
  de 1 à 3, ou une clé de `Rules` hors de 1 à 10, laisse l'opération **valide** pour le calcul
  d'autorisation, par exception au décodage strict (le statut
  doit rester le même sur tous les postes) ; c'est le noyau qui, à l'application, refuse
  d'ouvrir le coffre (ADR 0086 § 3). L'`OrgPolicy` acceptée la plus grande dans l'ordre total
  remplace la précédente. Ses accords sont ceux de l'action 5 (§ 7.7) : chacun porte
  `rules_hash`, l'empreinte de sa clé 4.
- Un poste antérieur à ces types les rejette à l'étape 8 : aucune autre opération n'en
  dépend pour sa validité.

**`Compact`** : § 10.

**Décodage strict, commun à tous les types** :

- les listes d'enveloppes (`envelopes`), d'accords (`approvals`) et d'emballages (`prev`)
  sont sans doublon : une même `(member, device)`, un même approbateur, une même époque ;
- une liste d'accords vide est refusée dans `Grant` et `Revoke` (absente veut dire aucune) ;
  dans `Policy`, le champ est obligatoire et peut être vide ;
- `EnvelopeAdd` porte au moins une enveloppe ;
- `QuarantineAccept`, `QuarantineReject` et `Compact` portent une liste non vide, triée et
  sans doublon.

### 7.4 Époque courante

Une **époque** est une clé de casier. Elle est identifiée par le `ref` de l'opération qui l'a
créée (`LockerCreate`, `Revoke`, `Rotate`, `DeviceRemove`).

Destinataires d'une époque vus depuis un ensemble `X` : les appareils qui ont une enveloppe
pour elle dans une opération acceptée de `X` (création de l'époque, `Grant`, `DeviceAdd`,
`EnvelopeAdd`).

**Époque courante de `X`** : parmi les époques créées par des opérations acceptées de `X`,
celles dont **tous** les destinataires sont encore des appareils lecteurs dans `S(X)`. On
prend la plus grande dans l'ordre total. S'il n'y en a aucune, il n'y a pas d'époque courante.

Conséquences :

- Après le retrait d'un membre ou d'un appareil, toute époque qui l'avait pour destinataire
  est écartée. Seules les époques postérieures restent candidates.
- Deux rotations concurrentes donnent deux époques. Tous les postes choisissent la même.
- Une rotation concurrente d'un retrait, qui inclut encore le membre ou l'appareil retiré, est
  valide mais jamais courante.

Règles :

- Une opération qui ne crée pas d'époque est valide seulement si `epoch` est l'époque
  courante de `past(o)`. Une opération qui crée une époque a pour `epoch` son propre `ref`.
- Un appareil lecteur sans enveloppe pour l'époque courante (par exemple ajouté pendant une
  rotation concurrente) est réparé : tout appareil `Editor` ou plus, ou un autre appareil du
  même membre, émet un `EnvelopeAdd`.

### 7.5 Rotation pendant que des postes sont hors ligne

Situation : un casier est à l'époque `E1`. Le poste D est hors ligne. Une révocation (d'un
membre ou d'un appareil) crée `E2`.

| Cas | Ce qui se passe | Pourquoi c'est sûr |
| --- | --- | --- |
| D écrit hors ligne | Ses opérations sont scellées sous `E1`. Leur `past` ne contient pas la révocation : `E1` y est courante. Elles sont valides | L'auteur avait le droit, et le poste ne pouvait pas savoir |
| D revient, opérations non envoyées | « Tirer avant de pousser » (§ 5) : D reçoit la révocation, ouvre son enveloppe `E2`, réémet ses opérations non envoyées sous `E2` | Rien de ce que D a écrit hors ligne ne part sous une clé que le retiré connaît |
| D avait déjà publié sous `E1` (fichier d'échange, envoi juste avant la révocation) | Opérations valides. Les postes **rescellent** les versions concernées sous `E2` (§ 8.4) | Le serveur ne les sert plus au retiré (§ 11.8). Risque résiduel : § 7.6 |
| D a manqué plusieurs rotations | Il lui suffit de l'enveloppe de la dernière époque. Les `EpochWrap` lui ouvrent les précédentes | |
| D est l'appareil retiré, ou un appareil du membre retiré | Ses opérations concurrentes du retrait partent en quarantaine (§ 9.3, § 9.7) | |
| Deux appareils font tourner la clé en même temps | Deux époques, une seule courante (§ 7.4). L'autre reste lisible par ses destinataires | |
| D n'a pas d'enveloppe pour l'époque courante | Il attend un `EnvelopeAdd`. Ses opérations reçues restent en attente (statut 0) | |

### 7.6 Ce qu'une rotation ne protège pas

- Un membre ou un appareil retiré garde tout ce qu'il a pu lire avant, et les clés des
  anciennes époques. Seule la rotation du mot de passe sur la cible protège vraiment (`roles.md`).
- Une version publiée sous l'ancienne époque, de façon concurrente au retrait, est lisible par
  le retiré s'il en obtient le chiffré. Cela suppose un serveur compromis ou un fichier
  d'échange intercepté. Le rescellement et la compaction réduisent cette fenêtre sans la fermer.

### 7.7 Accords de validation à plusieurs (`Approval`)

Certaines opérations exigent l'accord de plusieurs `Owner` (§ 9.2). Les accords sont des
signatures **jointes** à l'opération, recueillies avant sa publication. Un `Owner` visé par un
retrait ne voit donc rien venir avant que le retrait soit publié : ni dans le journal, ni par
le serveur, qui ne peut pas désigner la cible du courrier scellé (§ 11.12, ADR 0070). Un
client modifié de la cible apprend seulement qu'une demande la concerne peut-être.

`Approval` :

| Clé | Nom | Type | Contraintes |
| --- | --- | --- | --- |
| 1 | `member` | `ID16` | Membre qui donne son accord |
| 2 | `device` | `ID16` | Appareil qui signe |
| 3 | `sig` | `HybridSignature` | Clé de l'appareil, sur `"hirzla/v1/approval"` ‖ `0x00` ‖ `CBOR(ApprovalRequest)` |

`ApprovalRequest` :

| Clé | Nom | Type | Contraintes |
| --- | --- | --- | --- |
| 1 | `locker_id` | `ID16` | |
| 2 | `request_id` | `ID16` | Aléa tiré par l'initiateur, égal au champ de l'opération |
| 3 | `action` | `uint` | 1 retrait d'un `Owner`, 2 changement de rôle d'un `Owner`, 3 politique, 5 politique d'organisation (`OrgPolicy`, ADR 0086) ; 4 est le contrôle local d'export (`roles.md`), jamais joint à une opération |
| 4 | `target` | `ID16?` | Membre visé (actions 1 et 2) |
| 5 | `detail` | `uint?` | Nouveau rôle (action 2) ou nouveau quorum (action 3) ; absent pour l'action 5 |
| 6 | `issuer` | `ID16` | Membre qui publiera l'opération |
| 7 | `approver_member` | `ID16` | Égal à `Approval.member` |
| 8 | `approver_device` | `ID16` | Égal à `Approval.device` |
| 9 | `rules_hash` | `bstr(48)?` | `SHA-384(CBOR(rules))`, `rules` étant la clé 4 de l'`OrgPolicy` ; présent si et seulement si `action` vaut 5 |

Règles :

- L'appareil signataire a un certificat valide dans `S(past(op))`, non révoqué.
- Un membre ne compte qu'une fois. L'initiateur compte pour un, sans accord joint.
- Un `request_id` ne sert qu'une fois par casier. Une seconde opération qui le reprend est rejetée.
- Action 5 : un accord ne vaut que pour les règles dont il porte l'empreinte. Une `OrgPolicy`
  dont les règles ne redonnent pas `rules_hash` a des accords invalides : elle est rejetée.
- La demande circule par tout canal : courrier scellé du serveur (§ 11.12), réseau local,
  fichier, copier-coller. Elle ne contient aucun secret. L'appareil de l'approbateur affiche
  ce qu'il signe.

### 7.8 Demande et accord en texte (ADR 0044)

Pour circuler hors bande (copier-coller, fichier, messagerie), une demande et un accord sont
des objets texte dans l'enveloppe du § 11.10. Ils ne passent par le serveur que scellés dans
le courrier du § 11.12 (ADR 0070), jamais en clair.

**Demande** (`ApprovalOffer`), préfixe `hirzla-demande:` :

| Clé | Nom | Type | Contraintes |
| --- | --- | --- | --- |
| 1 | `v` | `uint` | `1` |
| 2 | `locker_id` | `ID16` | |
| 3 | `request_id` | `ID16` | Aléa de l'initiateur |
| 4 | `action` | `uint` | 1, 2, 3 ou 5 (`ApprovalRequest.action`) |
| 5 | `target` | `ID16?` | Présent si et seulement si `action` vaut 1 ou 2 |
| 6 | `detail` | `uint?` | Présent si et seulement si `action` vaut 2 (rôle, 2 à 6) ou 3 (quorum, 2 à 16) |
| 7 | `issuer` | `ID16` | Membre initiateur |
| 8 | `issuer_device` | `ID16` | Appareil initiateur |
| 9 | `rules` | `map<uint, Rules>?` | Présent si et seulement si `action` vaut 5 : les règles proposées, décodées comme la clé 4 de `OrgPolicy` (§ 7.3) ; l'approbateur les affiche et signe leur empreinte (`rules_hash`, § 7.7) |

Ni nom de casier ni secret : l'approbateur lit le nom dans sa propre réplique.

**Accord** (`ApprovalToken`), préfixe `hirzla-accord:` :

| Clé | Nom | Type | Contraintes |
| --- | --- | --- | --- |
| 1 | `v` | `uint` | `1` |
| 2 | `locker_id` | `ID16` | |
| 3 | `request_id` | `ID16` | |
| 4 | `approval` | `Approval` | § 7.7 |

Règles du poste :

- L'approbateur ne signe que s'il est `Owner` du casier avec un appareil actif, n'est ni la
  cible ni l'initiateur, et si l'action vaut encore dans son état (cible toujours `Owner`,
  nouveau rôle différent de l'actuel, quorum de 2 à 16). Il signe l'`ApprovalRequest` du § 7.7
  construite à partir de la demande et de sa propre identité.
- L'initiateur n'ajoute un accord qu'à une demande qu'il a préparée et pas encore appliquée ;
  il le vérifie aussitôt (signature par le certificat actif de l'approbateur dans son état,
  approbateur `Owner`, ni cible ni initiateur, membre pas encore compté). Un accord refusé
  n'est pas gardé.
- Quand les accords suffisent (§ 9.2), l'initiateur publie l'opération (`Revoke`, `Grant`,
  `Policy` ou `OrgPolicy`) avec `request_id` et `approvals` ; la demande est alors retirée et son
  `request_id` ne resservira pas.

## 8. Fusion

### 8.1 Têtes d'un secret

Les **versions de tête** d'un secret sont ses `SecretPut` appliquées (statut 1) qui ne sont
citées dans les `parents` d'aucune autre version appliquée. Les versions en quarantaine ou
rejetées ne comptent pas.

Contrôles d'une `SecretPut` :

- `parents` sont des `SecretPut` du même `secret_id`, dans `past(o)` ;
- `type` est celui de la création ;
- si la fusion des `parents` est à l'état purgé, la version est rejetée ;
- les entrées non modifiées sont identiques à celles de la fusion des `parents`
  (`format.md` § 7.3).

### 8.2 Règle par type de champ

Fusionner les têtes `H₁ … Hₙ`, champ par champ :

| Type de champ | Règle | Résultat |
| --- | --- | --- |
| **R** registre (`fields`, `custom`, champs de `LockerBody`) | Garder l'entrée de plus grande `Stamp` | Une valeur |
| **C** compteur (`sign_count`) | Garder la plus grande valeur ; à valeur égale, la plus grande `Stamp` | Une valeur |
| **S** ensemble (`sets`) | `elems` = union, dédupliquée par `dot` ; `removed` = union ; visibles = éléments dont le `dot` n'est pas dans `removed` | Un ensemble |
| Champ personnalisé supprimé | Registre dont la valeur est `null` | Absent de l'affichage |
| `state` | Si une tête vaut 2 (purgé) : 2, et l'état fusionné ne garde **aucun** contenu (`fields`, `sets`, `custom` vides). Sinon registre | Actif, corbeille ou purgé |
| Dossiers (`folders` de `LockerBody`, v3) | Union des identifiants ; chaque registre d'un dossier (`name`, `parent`, `state`) en R. Un dossier n'est jamais retiré (§ 8.5) | Un map de dossiers |

Une `Stamp` est unique pour un champ donné : deux entrées concurrentes d'un même champ ont
toujours des `Stamp` différentes. La règle n'a donc jamais d'égalité à départager.

Pour un ensemble :

- **ajouter** : nouvel `OrElem`, `dot = (ref de l'opération, idx)` ;
- **retirer** : ajouter les `dot` de l'élément à `removed` ;
- **modifier** un élément : retirer, puis ajouter.

Un ajout concurrent d'un retrait survit, car son `dot` est nouveau.

Chaque règle est un demi-treillis : la fusion est commutative, associative et idempotente.
L'état fusionné ne dépend donc ni de l'ordre d'arrivée, ni des doublons. Le test de propriétés
de l'étape 9 doit le vérifier.

### 8.3 Valeurs concurrentes et historique

- Une valeur qui perd la fusion reste dans sa version. Elle n'est jamais effacée par la fusion.
- L'interface signale un secret dont un champ a eu des valeurs concurrentes. Elle propose la
  valeur perdante.
- Le prochain auteur qui écrit le secret cite toutes les têtes dans `parents` : le secret
  revient à une seule tête.

### 8.4 Rescellement après rotation

Après un `Revoke`, un `Rotate` ou un `DeviceRemove`, tout appareil `Editor` ou plus rescelle
les secrets dont une version de tête est scellée sous une époque qui n'est plus courante :

1. D'abord les versions **concurrentes du retrait**, puis toutes les têtes.
2. Le rescellement est une `SecretPut` avec `reseal = true`. Il recopie toutes les entrées
   et leurs `Stamp` à l'identique, avec `parents` = les têtes.
3. Pour éviter que tous les postes rescellent en même temps, chacun attend un délai tiré au
   hasard entre 0 et 10 minutes, puis vérifie qu'un autre ne l'a pas déjà fait.
4. Les anciennes versions restent sous l'ancienne époque jusqu'à leur élagage (§ 10).

Un rescellement ne change aucune valeur : deux rescellements concurrents fusionnent sans effet.

Exception : si la fusion des têtes montre plus de 64 autres identifiants (`format.md` § 8.3), la
recopier à l'identique donnerait une version illisible. L'appareil écrit alors une `SecretPut`
ordinaire (`reseal = false`) sous l'époque courante, qui retire les identifiants non montrés et
garde toutes les autres entrées et leurs `Stamp`.

### 8.5 Dossiers d'un casier (ADR 0076)

Les dossiers (`format.md` § 7.5) voyagent dans les `LockerMetaPut` du casier ; le dossier d'un
secret est son champ `folder`, registre ordinaire de ses `SecretPut`. Aucune opération
nouvelle, aucun type de contrôle nouveau : le serveur ne voit qu'une opération de données
scellée.

Contrôles d'une `LockerMetaPut`, en plus de ceux de ses `fields` :

- chaque dossier de la fusion des `parents` est présent dans la version (un dossier n'est
  jamais retiré ; le supprimer, c'est poser `state = 1`) ;
- chaque registre d'un dossier qui ne porte pas la `Stamp` de l'opération est identique à
  celui de la fusion des `parents` ;
- un dossier absent de cette fusion ne porte que la `Stamp` de l'opération.

Une version qui manque à l'un d'eux est rejetée (`TypeRule`). La fusion est l'union des
dossiers, registre par registre : elle reste commutative, associative et idempotente, et
l'arbre affiché se calcule ensuite de façon déterministe à partir de l'état fusionné
(`format.md` § 7.5), sans aucune écriture. Les cycles nés de déplacements concurrents et les
dossiers supprimés pendant qu'un autre poste y rangeait un secret n'appellent donc ni
arbitrage, ni opération de réparation.

Droits : une `LockerMetaPut` demande le droit d'écrire les métadonnées du casier (`Editor` et
plus, `roles.md`) ; ranger un secret est une écriture de ce secret.

Un intent `LockerMetaPut` non envoyé, réémis après un changement d'époque (§ 8.4), garde ses
registres de dossiers : ceux que l'auteur avait écrits reçoivent la `Stamp` de la nouvelle
opération, les autres sont repris de la fusion courante.

Un noyau qui ne lit pas la version 3 rejette (`TypeRule`) la `LockerMetaPut` portant des
dossiers et la version portant un `folder`, comme tout contenu qu'il ne sait pas décoder. Les
opérations restent stockées ; après mise à jour, il les réexamine (§ 6) et les applique.

### 8.6 Liaisons d'application d'un secret (ADR 0092)

Les liaisons d'application (`format.md` § 8.3, v5) sont l'ensemble `apps` d'une `SecretPut` :
un ensemble ordinaire, fusionné par la règle S du § 8.2. Aucune opération nouvelle, aucun
contrôle nouveau : le serveur ne voit qu'une opération de données scellée. Lier une
application est une écriture du secret, avec les mêmes droits.

Un noyau qui ne lit pas la version 5 rejette (`TypeRule`) la version qui porte `apps`, comme
tout contenu qu'il ne sait pas décoder, et garde la dernière version lisible du secret. Les
versions suivantes du même secret la citent dans leurs `parents` et portent le même
ensemble : il ne les applique pas non plus. Les opérations restent stockées ; après mise à
jour, il les réexamine (§ 6) et les applique. Tant qu'un poste d'un casier partagé n'est pas
à jour, il ne voit donc plus les modifications d'un secret lié à une application : la note de
version le dit.

### 8.7 Autres identifiants d'un secret (ADR 0107)

Les autres identifiants (`format.md` § 8.3, v7) sont l'ensemble `logins` d'une `SecretPut` : un
ensemble ordinaire, fusionné par la règle S du § 8.2, sans opération ni contrôle nouveau.

`username` est un registre et `logins` un ensemble : leur fusion peut répéter une valeur, ou
dépasser les 8 éléments qu'un poste accepte d'écrire. Ce n'est pas un refus. Chaque poste montre
le même état, calculé à partir de l'état fusionné, sans aucune écriture (`format.md` § 8.3). Deux
changements concurrents de l'identifiant principal peuvent en écarter un de l'état courant ; il
reste dans l'historique.

Un noyau qui ne lit pas la version 7 rejette (`TypeRule`) la version qui porte `logins` et garde
la dernière version lisible du secret, dans les conditions du § 8.6 : il ne voit plus ses
modifications, mot de passe compris, tant qu'il n'est pas à jour.

## 9. Autorisations, révocation, quarantaine

### 9.1 Principe

Une opération est autorisée si son auteur avait le droit **dans son passé causal**. C'est la
traduction exacte de « au moment où elle a été émise » (`roles.md`) : l'heure murale ne prouve
rien, le passé causal est signé.

Une limite reste : un membre ou un appareil retiré peut prétendre n'avoir pas vu son retrait.
Il lui suffit de choisir des `deps` anciennes. Toute opération à laquelle il participe et qui
est **concurrente** de son retrait est donc suspecte. Elle part en quarantaine.

### 9.2 Ancienneté et quorum

- Le **rang** d'un `Owner` est la position, dans l'ordre total, de l'opération acceptée qui
  l'a fait `Owner` en dernier (`LockerCreate` pour le créateur).
- Plus le rang est petit, plus l'`Owner` est **ancien**.

Retirer un `Owner`, ou changer son rôle :

| Initiateur | Condition |
| --- | --- |
| La cible elle-même (se retirer) | Aucune, sauf s'il est le seul `Owner` |
| Un `Owner` plus ancien que la cible | Aucune : il agit seul |
| Un `Owner` plus récent que la cible | **Quorum** : au moins `q` `Owner` distincts parmi les participants (initiateur compris, cible exclue), avec des accords joints (§ 7.7) |

Retirer un membre qui n'est pas `Owner` : un `Owner` seul suffit.

- `q` est le quorum en vigueur dans `S(past(op))` : la dernière opération `Policy` acceptée
  dans l'ordre total, ou **2** par défaut.
- Une `Policy` est acceptée si ses participants comptent au moins `q` `Owner` distincts, `q`
  étant le quorum en vigueur avant elle. `q` va de 2 à 16.
- Avec deux `Owner` et `q = 2`, le plus récent ne peut pas retirer le plus ancien : le seul
  autre participant possible serait la cible. C'est voulu.

L'ancienneté reste ce qui rend le calcul **déterministe** (§ 9.4). En cas de conflit entre
opérations concurrentes, l'emporte celle dont le participant le plus ancien est le plus ancien.

Propriété : un `Owner` nommé par X est toujours plus récent que X, car l'attribution de X est
dans son passé. Un membre retiré ne peut donc pas créer, même en antidatant, un `Owner` plus
ancien que celui qui l'a retiré.

### 9.3 Opération émise avant une révocation mais reçue après

Exemple. Bob est `Editor`. Il modifie un secret hors ligne (opération `o`). Pendant ce temps,
Alice, `Owner`, retire Bob (opération `r`). `o` arrive ensuite.

| Situation | Statut de `o` | Raison |
| --- | --- | --- |
| `o ∈ past(r)` : Alice avait reçu `o` avant de retirer Bob | Appliquée | Bob avait le droit, et Alice l'a vue |
| `o` concurrente de `r` | **Quarantaine** | Impossible de distinguer une écriture légitime faite hors ligne d'une écriture antidatée après le retrait |
| `r ∈ past(o)` : Bob avait reçu sa révocation | Rejetée | Bob n'a plus le droit dans le passé de `o` |

Le même tableau vaut pour un appareil retiré (§ 9.7).

Sortie de quarantaine :

- Un `Owner` examine `o`. L'interface montre son contenu, son auteur, son heure murale
  annoncée et, en mode Serveur, l'accusé de réception du serveur (§ 11.5).
  Un accusé antérieur à la révocation est un indice, pas une preuve, car le serveur n'est pas
  de confiance.
- `QuarantineAccept` applique `o`. Seules les opérations de **données** peuvent être
  acceptées. Une opération de contrôle en quarantaine ne l'est jamais : le propriétaire refait
  l'action lui-même s'il le souhaite.
- `QuarantineReject` la classe définitivement.
- **Rejet par défaut.** Si aucune décision n'est prise dans le délai `quarantine_timeout_h`
  du casier (`format.md` § 7.4, 7 jours par défaut), le premier appareil d'`Owner` qui constate
  l'échéance émet `QuarantineReject` avec `auto = true`. Le délai court depuis la réception de
  `o` par cet appareil. C'est l'opération émise, et non l'horloge, qui fixe l'état : tous les
  postes convergent.
- Décisions concurrentes sur une même opération : une acceptation explicite l'emporte sur un
  rejet automatique. Entre décisions explicites, la première dans l'ordre total l'emporte.
- Une opération en quarantaine n'est ni appliquée, ni élaguée, ni transmise aux membres sans
  rôle `Owner` (§ 11.8). Sans appareil d'`Owner` actif, elle reste en quarantaine.

### 9.4 Calcul de l'état d'autorisation

Entrée : les opérations de contrôle du casier qui ont passé les étapes 1 à 8 du § 6.
Sortie : l'ensemble `A` des opérations acceptées et l'ensemble `Q` des opérations en quarantaine.

```text
# 0. Bifurcations (§ 9.6).
Q ← { o : o vient d'un appareil en bifurcation, à partir du seq en double }

# 1. Retraits d'appareils : définitifs, signés par la clé du membre.
D ← { DeviceRemove hors Q dont la DeviceRevocation est signée par la clé du membre
      telle que la connaît l'état S(A₀), où A₀ = rejouer(contrôle hors Q) }
Q ← Q ∪ { o : un appareil d participe à o, une r ∈ D qui retire d est concurrente de o }
# Une révocation de D s'applique dans le passé de chaque opération qui la suit, même si
# sa DeviceRemove est elle-même rejetée (enveloppes fausses, auteur sans rôle) : la
# révocation est définitive et monotone (§ 9.7, ADR 0023).

# 2. Retraits de membres, par ordre de priorité.
traités ← ∅
répéter :
    A ← rejouer(opérations de contrôle hors Q)
        # Dans l'ordre total. Chaque opération o est acceptée si son auteur
        # a le droit dans S(A ∩ past(o)), si ses accords sont valides et si les
        # règles des § 7.3 et § 9.2 tiennent.
    R ← { r ∈ A : r retire un membre ou change le rôle d'un Owner, r ∉ traités }
    si R est vide : arrêter
    r ← l'élément de R de plus petite priorité, où
        priorité(r) = (rang du participant de r le plus ancien, lamport(r), op_id(r))
        # un participant qui n'est pas Owner a un rang infini
    X ← le membre visé par r
    si r retire X :
        Q ← Q ∪ { o : X participe à o, o concurrente de r }   # contrôle et données
    traités ← traités ∪ {r}
```

Puis :

- les opérations de données de `Q` qui figurent dans un `QuarantineAccept` accepté et
  prioritaire (§ 9.3) sortent de `Q` ;
- une opération de données est appliquée si elle n'est pas dans `Q`, si son appareil auteur
  n'est pas révoqué dans son passé, si son auteur a le droit d'écrire dans `S(A ∩ past(o))`,
  et si son époque est courante (§ 7.4).

Le calcul se termine : chaque tour traite un retrait, et il y en a un nombre fini. Il est
déterministe : à ensemble égal, mêmes rejeux, même ordre de traitement. La priorité suit
l'ancienneté : entre deux retraits concurrents qui se contredisent, celui que porte l'`Owner`
le plus ancien est traité d'abord, et la quarantaine qu'il provoque invalide l'autre.

Ce calcul ne porte que sur les opérations de contrôle, peu nombreuses. Il est refait à chaque
arrivée d'une opération de contrôle.

### 9.5 Ce que fait le serveur

Le serveur applique une version simplifiée des mêmes règles, dans l'ordre de réception, à
partir des corps de contrôle en clair (§ 11.8). Il ne voit pas les dépendances, scellées.
Son filtrage réduit l'exposition. Il ne remplace jamais la validation par les postes.

### 9.6 Bifurcation

Deux opérations distinctes avec le même `(locker_id, member, device, seq)` signalent un
appareil compromis, ou une copie de coffre utilisée sur deux postes.

- Les deux opérations, et toutes celles de cet appareil dans ce casier à partir de ce `seq`,
  partent en quarantaine.
- Le membre et les `Owner` sont alertés. La réponse attendue est de **retirer cet appareil**
  (§ 9.7). Les autres appareils du membre ne sont pas touchés.
- Une restauration de sauvegarde ne crée pas de bifurcation en mode Serveur : le poste
  rattrape ses propres opérations avant d'émettre (§ 11.6).

### 9.7 Retrait d'un appareil

- Le membre signe une `DeviceRevocation` (`format.md` § 3.6) avec la clé du membre, sur un
  appareil de certification.
- Ses autres appareils la publient par une `DeviceRemove` dans son casier personnel et dans
  chaque casier où il a un rôle. Tout appareil qui apprend une révocation valide (par
  `GetMemberKeys` ou un autre casier) et qui voit l'appareil encore présent dans un casier la
  publie aussi dans ce casier.
- Une `DeviceRemove` crée une époque. `envelopes` couvre exactement les appareils lecteurs
  après le retrait.
- Effet sur les opérations de l'appareil retiré `d`, casier par casier :

| Situation | Statut |
| --- | --- |
| Dans le passé de la `DeviceRemove` | Valide |
| Concurrente de la `DeviceRemove` | Quarantaine (§ 9.3) |
| Après la `DeviceRemove` | Rejetée |

- Un accord (§ 7.7) signé par `d` et concurrent de son retrait ne compte pas.
- La révocation est définitive et monotone : deux révocations, même croisées, s'ajoutent.
  Si deux appareils de certification se révoquent l'un l'autre, les deux sont retirés.
- Une `DeviceRemove` rejetée (enveloppes qui ne couvrent pas exactement les lecteurs,
  auteur sans rôle) ne crée pas d'époque, mais sa `DeviceRevocation`, si elle est signée par
  la clé du membre, retire quand même l'appareil (§ 9.4, ADR 0023).
- Le serveur refuse les sessions de `d` dès que la révocation est publiée dans le casier personnel.
- Un appareil qui ne figure dans aucun casier tenu par l'émetteur n'a pas de porteur : la
  révocation est alors déposée directement au registre par `PostRevocation`
  (`transparence.md` § 4, ADR 0066). Le serveur l'inscrit (kind 3) et refuse dès lors les
  sessions de `d` ; les autres postes ne lui enveloppent plus aucune clé
  (`transparence.md` § 6.2), et la publient dans un casier s'ils l'y voient (§ 6.5).

## 10. Compaction

Le journal grossit. La compaction élague le corps des opérations de données devenues
inutiles. Elle ne réécrit jamais une opération et ne fabrique jamais d'état.

### 10.1 Ce qui est élaguable

Une opération `p` est élaguable par une opération `Compact` `c` si toutes ces conditions tiennent :

1. `p ∈ past(c)`, `p` est une opération de données appliquée ;
2. et l'une de ces conditions :
   - `p` est une version d'un secret purgé dans l'état de `past(c)`, autre que les têtes de purge ;
   - `p` n'est pas une tête dans l'état de `past(c)`, et n'est pas parmi les `keep_versions`
     versions les plus récentes de son secret ou des métadonnées du casier (ordre total).

Les opérations de contrôle, en quarantaine ou en attente ne sont **jamais** élaguées.

### 10.2 Déroulement

1. Un appareil `Editor` ou plus émet `Compact` avec la liste `prune`, triée, d'au plus
   65 536 éléments. Au-delà, il émet plusieurs `Compact`.
2. Le `content` scellé de la `Compact` est un `CompactPast` : un `PrunedPast` par élément
   de `prune`, dans le même ordre (ADR 0017). Il porte ce qu'un poste qui n'a jamais vu
   l'opération complète doit connaître pour rebâtir le graphe causal, les têtes et les
   contrôles de version, jamais le contenu. Le serveur n'en apprend rien (§ 12).
3. Chaque poste vérifie que **chaque** élément de `prune` est élaguable (§ 10.1) et que le
   `PrunedPast` porté est exactement celui de l'opération qu'il détient (en entier, ou par
   les métadonnées qu'il a gardées en l'élaguant). Sinon la `Compact` est rejetée.
4. Après vérification, chaque poste envoie un accusé `Ack` (§ 11.5).
5. La compaction est **stable** quand tous les appareils lecteurs ont accusé réception. Les
   appareils inactifs depuis plus de 90 jours (réglage du serveur) ne sont pas attendus.
6. Le serveur annonce la stabilité (`Stable`). Le serveur et les postes remplacent alors le
   corps des opérations élaguées par une souche (`format.md` § 5.2, statut 5). Un poste garde
   le `PrunedPast` de chaque opération qu'il élague.

`CompactPast` = `array<PrunedPast>`, 1 à 65 536 éléments, les `op_id` égaux à `prune` dans
l'ordre. `PrunedPast` :

| Clé | Nom | Type | Contraintes |
| --- | --- | --- | --- |
| 1 | `op_id` | `OpId` | |
| 2 | `ref` | `OpRef` | |
| 3 | `prev` | `OpId` ou `null` | `null` si et seulement si `ref.seq = 1` |
| 4 | `lamport` | `uint` | ≥ 1 |
| 5 | `deps` | `array<OpId>` | Trié, sans doublon, 1 à 256 éléments |
| 6 | `epoch` | `OpRef` | Époque qui a scellé l'opération |
| 7 | `kind` | `uint` | 1 `SecretPut`, 2 `LockerMetaPut` |
| 8 | `secret_id` | `ID16` | Si `kind = 1` seulement |
| 9 | `secret_type` | `uint` | Si `kind = 1` seulement (`format.md` § 8.1) |
| 10 | `parents` | `array<OpId>` | Trié, sans doublon, au plus 256 éléments |

Taille : environ 350 octets par élément ; la `Compact` entière reste sous 4 Mio (§ 6,
étape 1), soit environ 10 000 éléments typiques. Au-delà, l'émetteur la découpe.

### 10.3 Souches

Une souche garde `op_id`, `locker_id`, `ref`, `prev` et `server_seq`. Un poste n'accepte une
souche que si une `Compact` signée, descellée et bien formée la liste, et si son `ref` et son
`prev`, fournis par le relais et non signés, sont ceux du `PrunedPast` de cette `Compact`.
Sinon la souche est rejetée. Si deux `Compact` décrivent différemment la même opération, sa
souche est rejetée. Le reste du passé (`lamport`, `deps`, `epoch`, secret, parents) vient du
`PrunedPast` : un appareil qui rejoint après une compaction stable calcule donc le même
graphe, la même autorisation et le même état que les autres.

Une opération complète l'emporte toujours sur une souche du même `op_id`.

- Seule une `Compact` qui n'est pas rejetée rend une souche acceptable. Le poste écarte les
  listes des `Compact` rejetées et recalcule, jusqu'à stabilité. Sans cette règle, un membre
  sans droit de compacter, avec l'aide d'un relais, injecterait des rangs inventés (et donc
  des bifurcations) dans le graphe d'un appareil entrant.
- Une souche refusée vient du relais, pas de l'auteur : ce qui en dépend reste en attente
  au lieu d'être rejeté, et une souche refusée est remplacée par la suivante reçue pour le
  même `op_id`. Un relais ne peut donc pas bloquer un poste pour toujours avec une `ref`
  fausse.

En mode Self, la stabilité est atteinte quand tous les appareils du membre ont échangé un
vecteur qui couvre la `Compact` (§ 13).

## 11. Échanges entre poste et serveur

### 11.1 Transport

- TLS 1.3 uniquement. Groupes : `SecP384r1MLKEM1024`, ou `X25519MLKEM768` en compatibilité
  (`crypto.md`). ALPN `hirzla/1`. Port par défaut : 7443.
- Le certificat TLS du serveur n'est pas la preuve d'identité : ses signatures sont classiques.
  L'identité du serveur et celle de l'appareil sont prouvées au niveau applicatif, par
  signatures hybrides liées à la session TLS (§ 11.3).

### 11.2 Trames

- Une trame = longueur sur 4 octets gros-boutiste, puis un message CBOR canonique.
- Taille maximale d'une trame : 16 Mio. Avant que l'`Auth` de l'appareil soit acceptée, le
  serveur n'accepte que 64 Kio par trame (le plus grand message permis alors est `Auth` avec
  son certificat, environ 14 Kio) ; son port d'administration, 128 Kio (ADR 0093). Une trame
  plus grande coupe la connexion dès l'arrivée de son préfixe de longueur.
- Nombre d'éléments CBOR d'une trame (chaque entier, chaîne, booléen, `null`, tableau et map
  compte pour un, une entrée de map pour deux) : au plus 2^19 (524 288) dans une trame envoyée
  au serveur, au plus 5 592 405 (16 Mio / 3) dans une trame envoyée par le serveur. Le plus
  grand message légitime vers le serveur, `Subscribe` de 65 536 casiers, en compte 327 689 ;
  dans l'autre sens, un `AuthOk` qui remplit une trame en compte au plus 5,1 millions. Le
  lecteur compte les éléments pendant le décodage et refuse la trame (connexion coupée côté
  serveur) dès que le budget est dépassé, sans construire sa valeur (ADR 0093, point 6).
- `Message` = `{1: type (uint), 2: req (uint), 3: body (map)}`. `req` relie une réponse à sa
  demande. `req = 0` marque un message spontané du serveur.
- Après `AuthOk`, un message spontané peut arriver à tout moment, y compris entre une demande
  et sa réponse. Le poste le met de côté et continue d'attendre la réponse de même `req`.

### 11.3 Ouverture de session et authentification

`exporter` = TLS-Exporter (RFC 8446 § 7.5), étiquette `"EXPORTER-hirzla-v1-auth"`, contexte
vide, 48 octets. Il lie les signatures à cette session TLS : une signature rejouée sur une
autre session ne vaut rien.

`transcript` = `{1: exporter, 2: client_nonce, 3: server_nonce, 4: server_id, 5: member, 6: device}`.

| Ordre | Message | Sens | Contenu |
| --- | --- | --- | --- |
| 1 | `Hello` (1) | Poste → serveur | `{1: versions (array<uint>), 2: member, 3: device, 4: client_nonce (bstr(32))}` |
| 2 | `HelloAck` (2) | Serveur → poste | `{1: version, 2: server_id, 3: server_nonce (bstr(32)), 4: sig, 5: server_key (SigPublicKey)}`. `sig` signe `"hirzla/v1/server-auth"` ‖ `0x00` ‖ `CBOR(transcript)` avec la clé du serveur |
| 3 | `Auth` (3) | Poste → serveur | `{1: sig, 2: cert (DeviceCert)?}`. `sig` signe `"hirzla/v1/device-auth"` ‖ `0x00` ‖ `CBOR(transcript)` avec la clé de l'appareil |
| 4 | `AuthOk` (4) | Serveur → poste | `{1: lockers (array<LockerCursor>), 2: server_time_ms}` |

- **Compte échu** (ADR 0086 § 1) : un compte dont l'`AccountPut` en vigueur dans le casier de
  politique enregistré porte un `not_after_ms` passé à l'horloge du serveur reçoit l'erreur 3,
  comme toute autre authentification refusée.

- **Clé du serveur** : au premier contact, le poste l'épingle (`format.md` § 5.5). Si le lien
  d'invitation porte une empreinte, le poste la compare lui-même. Sinon il affiche l'empreinte
  pour une comparaison hors bande. Ensuite, toute autre clé fait couper la session sans rien
  envoyer d'autre.
- **Appareil** : le serveur vérifie `sig` avec la clé de l'appareil, prise dans `cert` ou dans
  le casier personnel. Le certificat doit être signé par la clé du membre que le serveur a
  enregistrée à la création du compte. L'appareil doit être présent (`DeviceAdd`) et non
  révoqué dans le casier personnel. `cert` n'est utile qu'au premier contact.
- **Appareil révoqué** (ADR 0089) : si le registre des clés porte une révocation de
  l'appareil (entrée kind 3), le serveur vérifie d'abord `sig` ; signature fausse : erreur 3.
  Signature juste : il répond `DeviceRevokedNotice` (70) avec cette révocation, signée par la
  clé du membre, et ferme la session. Seul l'appareil qui prouve détenir sa clé la reçoit ;
  tout autre refus reste l'erreur 3. Le poste ne s'y fie qu'après l'avoir vérifiée lui-même
  (même membre, même appareil, signature de la clé du membre qu'il détient) ; il efface alors
  ses casiers partagés et son rattachement au serveur, et garde son casier personnel. Une
  révocation qui ne se vérifie pas vaut l'erreur 3 : rien n'est effacé. Un poste antérieur
  reçoit un type inconnu et coupe la session : rien n'est effacé non plus.
- Version : le serveur choisit la plus haute version commune. Sans version commune : erreur.

`LockerCursor` = `{1: locker_id, 2: head_seq (dernier server_seq), 3: my_seq (dernier seq de
cet appareil connu du serveur)}`.

### 11.4 État local de synchronisation

Contenu de `sync_state.box` (`format.md` § 5.8), un par casier :

| Clé | Nom | Type | Sens |
| --- | --- | --- | --- |
| 1 | `cursor` | `uint` | Dernier `server_seq` reçu et enregistré |
| 2 | `peers` | `array<PeerVector>` | Mode Self : dernier vecteur connu de chaque autre appareil |
| 3 | `exported` | `array<VectorEntry>` | Mode Self : vecteur du dernier fichier d'échange exporté |
| 4 | `pending_acks` | `array<OpId>` | `Compact` vérifiées dont l'accusé n'est pas encore parti |
| 5 | `quarantine_seen` | `array<{1: op_id, 2: received_ms}>` | Heure locale de réception des opérations en quarantaine, pour le délai du § 9.3 |

`VectorEntry` = `{1: member, 2: device, 3: seq}` : plus grand `seq` contigu reçu de cet
appareil. `PeerVector` = `{1: device, 2: vector (array<VectorEntry>)}`. Tableaux triés.

### 11.5 Messages

| Type | Nom | Sens | Contenu |
| --- | --- | --- | --- |
| 10 | `Pull` | P → S | `{1: locker, 2: after (server_seq), 3: limit (≤ 1000)}` |
| 11 | `Ops` | S → P | `{1: locker, 2: items (array<OpItem>), 3: more (bool)}` |
| 12 | `Push` | P → S | `{1: ops (array<bstr>)}` : au plus 64 opérations encodées, 16 Mio au total, dans l'ordre des `seq` |
| 13 | `PushResult` | S → P | `{1: results (array<PushItem>)}`, dans l'ordre de `Push` |
| 14 | `Subscribe` | P → S | `{1: lockers (array<{1: locker, 2: after}>)}`. Le serveur envoie ensuite des `Ops` spontanés |
| 15 | `Ack` | P → S | `{1: locker, 2: compact (OpId)}` |
| 16 | `Stable` | S → P | `{1: locker, 2: compact (OpId)}`, spontané : en réponse à `Ack`, et poussé aux sessions ouvertes (§ 11.9) |
| 20 | `PutChunk` | P → S | `{1: locker, 2: attachment_id, 3: chunk, 4: chunks, 5: box (bstr)}`. `chunks` de 1 à 101, `box` d'au plus un morceau plein scellé (`format.md` § 8.4). Réservé aux rôles qui écrivent (§ 11.8, ADR 0100) |
| 21 | `GetChunk` | P → S | `{1: locker, 2: attachment_id, 3: chunk}` |
| 22 | `Chunk` | S → P | `{1: box (bstr)}` |
| 30 | `GetMemberKeys` | P → S | `{1: member}` |
| 31 | `MemberKeysResult` | S → P | `{1: keys (MemberKeys), 2: devices (array<DeviceCert>), 3: revoked (array<DeviceRevocation>), 4: keylog_proof (bstr)?}` |
| 32 | `MailboxPut` | P → S | `{1: device (destinataire), 2: blob (bstr(≤ 64 Kio))}`. Conservé 10 minutes (§ 7.7, § 14) |
| 33 | `MailboxGet` | P → S | `{1: device}` → réponse `MailboxBlob` (34) `{1: blob}` |
| 35 à 38 | Courrier des accords | | § 11.12 (ADR 0070) |
| 40 | `Error` | S → P | `{1: code (uint)}` |
| 50 à 53 | Profils de membre | | § 11.11 (ADR 0069) |
| 60 à 69 | Registre de transparence | | `transparence.md` § 4 |
| 70 | `DeviceRevokedNotice` | S → P | `{1: revocation (DeviceRevocation)}`, en réponse à `Auth` d'un appareil révoqué (§ 11.3, ADR 0089) |
| 71 | `GetPolicyLocker` | P → S | `{}`, après `AuthOk` (ADR 0086 § 2.1) |
| 72 | `PolicyLockerInfo` | S → P | `{1: locker (ID16), 2: create_op (OpId)}`, ou `{}` si aucun casier de politique n'est enregistré |
| 41 | `Ping` / 42 `Pong` | Les deux | `{}` |
| 43 | `Bye` | Les deux | `{}` |

`PolicyLockerInfo` : le poste épingle la désignation au premier contact et l'applique aussitôt ;
une désignation différente d'un casier déjà épinglé est refusée et signalée (ADR 0086 § 2.1).
Un serveur antérieur répond `Error` 1 à `GetPolicyLocker` : le poste le traite comme `{}`,
sans couper la session.

`MemberKeysResult` : le poste épingle `keys` au premier contact, ou vérifie l'égalité avec la
clé épinglée (`format.md` § 5.9). Il vérifie chaque certificat et chaque révocation avec cette
clé, et écarte les appareils révoqués.

`OpItem` = `{1: server_seq, 2: op (bstr)}` pour une opération complète, ou
`{1: server_seq, 3: stub (Stub)}` pour une souche, avec un champ optionnel `4: late (true)`
(§ 11.8). `Stub` = `{1: op_id, 2: ref, 3: prev}`.

`PushItem` = `{1: op_id, 2: status, 3: server_seq?, 4: code?, 5: receipt?}`, où `status` vaut
0 acceptée, 1 déjà connue, 2 refusée.

`Receipt` (accusé du serveur) :

| Clé | Nom | Type |
| --- | --- | --- |
| 1 | `server_id` | `ID16` |
| 2 | `locker_id` | `ID16` |
| 3 | `op_id` | `OpId` |
| 4 | `server_seq` | `uint` |
| 5 | `server_time_ms` | `uint` |
| 6 | `sig` | `HybridSignature` sur `"hirzla/v1/receipt"` ‖ `0x00` ‖ `CBOR(clés 1 à 5)` |

Deux accusés signés avec le même `(locker_id, server_seq)` et des `op_id` différents prouvent
que le serveur ment. Le poste les garde et alerte.

### 11.6 Reprise

- Toutes les demandes sont idempotentes. Renvoyer une opération déjà connue donne `status = 1`.
- Après `AuthOk`, pour chaque casier :
  1. si `my_seq` est **plus grand** que le dernier `seq` local publié, le poste a été restauré
     d'une sauvegarde : il tire ses propres opérations manquantes, puis réémet ses opérations
     non envoyées au-dessus (§ 5) ;
  2. si `my_seq` est **plus petit**, le serveur a perdu des données : le poste renvoie ses
     opérations publiées manquantes ;
  3. puis `Pull` depuis `cursor`, jusqu'à `more = false` ;
  4. puis `Push` des opérations locales, dans l'ordre des `seq`.
- Coupure : nouvelle connexion avec un délai exponentiel de 1 seconde à 5 minutes,
  ± 50 % d'aléa.
- Un `Push` partiellement accepté reprend à la première opération refusée pour cause de `gap`.

### 11.7 Codes d'erreur

Les erreurs ne donnent aucun détail exploitable.

| Code | Sens |
| --- | --- |
| 1 | Message mal formé |
| 2 | Version non prise en charge |
| 3 | Authentification refusée |
| 4 | Accès refusé à ce casier |
| 5 | `gap` : `prev` inconnu ou `seq` non contigu |
| 6 | `fork` : `seq` déjà occupé par une autre opération |
| 7 | Signature invalide |
| 8 | Quota dépassé |
| 9 | Trop grand |
| 10 | Indisponible, réessayer plus tard |

### 11.8 Contrôles du serveur

À chaque `Push`, le serveur vérifie :

1. le décodage canonique, la taille et le nombre d'éléments (`format.md` § 7.1), `v`, une
   suite autorisée ;
2. la signature, avec la clé de l'appareil auteur, certifiée par la clé du membre ;
3. `ref.member` = membre de la session, et l'appareil auteur non révoqué ;
4. la contiguïté de la chaîne d'appareil (codes 5 et 6) ;
5. le droit de l'auteur dans **son** état, calculé dans l'ordre de réception à partir des
   corps de contrôle en clair ;
6. les quotas, par casier : au plus 1 000 000 opérations et 4 Gio d'opérations encodées dans
   son journal (refus : code 8).

Un morceau de fichier joint (`PutChunk`) n'est accepté que d'un appareil actif dont le membre a
un rôle qui écrit dans le casier (`Owner`, `Manager`, `Editor`) ; sinon, code 4 (ADR 0100). Un
appareil révoqué au journal des clés (`PostRevocation`, ADR 0066) n'est plus actif, même si le
casier ne porte pas encore son retrait et même si sa session était déjà ouverte.

Les morceaux ont leurs propres quotas, comptés à part du journal, sur les octets scellés (champ
`box`), chaque morceau une fois : **1 Gio** par casier et **4 Gio** pour tous les casiers du
serveur ; au-delà, code 8 (ADR 0093). Les remplir ne bloque pas les écritures de secrets. Le
compte est reconstruit au démarrage du serveur.

Renvoyer un morceau déjà gardé, à l'identique, est sans effet. Un autre contenu pour le même
rang, ou un nombre total de morceaux différent de celui des morceaux déjà gardés du même fichier
joint, est refusé (code 1).

Le serveur ne retire encore aucun morceau. La règle décidée, liée à une `Compact` stable, viendra
avec le transport des morceaux par les clients (ADR 0093, point 4).

Ensuite :

- Une opération de données d'un membre ou d'un appareil déjà retiré dans l'état du serveur est
  acceptée, marquée `late`, et **transmise aux seuls `Owner`** du casier. Ce sont eux qui la
  jugent (§ 9.3). Le serveur efface son corps après sa propre durée de rétention (30 jours par
  défaut, réglable de 8 à 365 jours, ADR 0058), qui doit dépasser le délai de quarantaine des
  casiers.
- Le serveur cesse de servir un casier aux appareils d'un membre retiré dès qu'il reçoit la
  révocation, et à un appareil retiré dès qu'il reçoit la `DeviceRemove`.
- Le serveur ne peut ni fabriquer, ni modifier, ni réordonner une opération sans être
  détecté. Il peut en **retenir** une. La parade est l'inscription des retraits au registre de
  transparence et l'échange de têtes entre postes (`transparence.md` § 6.5 et § 6.6).

### 11.9 Ajouts de l'étape 11 (`hirzlad`, ADR 0028, proposé)

- **Groupe TLS en vigueur** : `SecP384r1MLKEM1024` en premier depuis `rustls` 0.23.49
  (2026-12-18), `X25519MLKEM768` accepté pour les postes livrés jusqu'à la 2.3.0 (ADR 0028,
  point 1). Aucun groupe classique n'est accepté.
- **`MailboxGet` avant `Auth`** : après `Hello`, un appareil en cours d'enrôlement (§ 14), qui
  n'a pas encore de certificat, peut lire la boîte aux lettres de son propre `device`, et rien
  d'autre. Rien ne prouve encore qui demande (ADR 0099) : la lecture rend le premier paquet non
  expiré **sans le retirer** et le replace en fin de file, où il reste jusqu'à son expiration ;
  la boîte d'un appareil inscrit au registre est refusée. Sans paquet ou refusé : code 4.
  Après `Auth`, une lecture retire le premier paquet non expiré.
- **`MailboxPut` avant `Auth`** (ADR 0081) : après `Hello`, une fois par session, vers une
  adresse quelconque, `blob` ≤ 8 Kio (sinon code 4) ; au plus 256 paquets déposés avant
  `Auth` gardés à la fois, tous destinataires confondus (sinon code 8), en mémoire seulement.
- **`MailboxGet` d'une autre adresse** (ADR 0081) : un appareil authentifié peut lire une
  adresse qui n'est le `device` d'aucun appareil inscrit au registre (un rendez-vous) ; la
  boîte d'un autre appareil inscrit reste refusée (code 4).
- **Droits vus par le serveur** (étape 5 du § 11.8) : calcul de `hirzla-access` sur les corps de
  contrôle stockés, dans l'ordre de réception ; refus (code 4) seulement pour un défaut de droit
  qu'aucun ordre causal ne lève (ADR 0028, point 7).
- **Un `Grant` nomme un membre inscrit** sur ce serveur, avec la clé inscrite au registre.
- **Interface d'administration** : port distinct, certificat client, messages 100 à 107
  (`AdminStatus`, `AdminStatusResult`, `AdminUnseal`, `AdminCreateAccount`, `AdminAccount`,
  `AdminCheckpoint`, `AdminCheckpointResult`, `AdminShutdown`), refusés sur le port des postes.
- **Enregistrement du casier de politique** (ADR 0086 § 2.1, `hirzlad admin
  casier-de-politique`) : messages d'administration 108 `AdminPolicyLocker`
  `{1: locker (ID16), 2: fingerprint (tstr(20))}` et 109 `AdminPolicyLockerResult`
  `{1: locker (ID16), 2: create_op (OpId)}`. Le serveur cherche la `LockerCreate` du casier et
  compare l'empreinte (`format.md` § 5.5) en temps constant. Refus : code 4 si le casier est
  inconnu ou personnel, code 7 si l'empreinte ne correspond pas, code 6 si un casier de
  politique est déjà enregistré (un second enregistrement est toujours refusé, même pour le
  même casier). L'enregistrement est un enregistrement scellé du journal du serveur (répertoire
  de données version 6), recopié en clair dans l'en-tête pour `hirzlad invitation`.
- ~~`Ack` est vérifié puis ignoré, `Stable` n'est jamais envoyé~~ : compaction stable mise en
  œuvre (ADR 0040). Le serveur enregistre chaque `Ack` d'un appareil lecteur pour une
  `Compact` connue du casier : un accusé d'un appareil qui ne lit pas le casier est refusé
  (code 4) et ne compte pas ; un accusé pour une `Compact` inconnue est ignoré. La `Compact`
  devient stable quand tous les appareils attendus ont accusé : appareils actifs, non révoqués
  (dans le casier et au registre), des membres dont le rôle lit le casier, hors ceux qui ne se
  sont pas authentifiés depuis plus de 90 jours. Le serveur envoie alors `Stable` à l'appareil
  qui accuse, et le renvoie à tout appareil qui accuse de nouveau une `Compact` déjà stable :
  un poste accuse à chaque synchronisation les `Compact` appliquées dont il n'a pas reçu la
  stabilité.
- **`Stable` poussé aux sessions ouvertes** (ADR 0057) : quand une `Compact` devient stable,
  le serveur envoie aussi `Stable` à chaque autre session authentifiée déjà ouverte dont
  l'appareil lit le casier (règle de `Pull`), sans `Subscribe`, une fois par session. Une
  session ouverte ensuite l'apprend en accusant. Le serveur garde en mémoire les 1 024
  dernières annonces ; une session plus en retard rattrape les autres par `Ack`. Un poste
  ignore un `Stable` pour une `Compact` qu'il n'a pas appliquée.
- **Après `Stable`**, le serveur sert la souche (`OpItem` clé 3) au lieu de l'opération pour
  chaque élément de `prune` qui est une opération de données du même casier, non `late`, reçue
  avant la `Compact`. Il efface les corps plus tard, en réécrivant son journal (ADR 0040).
- **Opérations `late`** (ADR 0047) : le serveur date leur réception (enregistrement
  `LateSeen`, répertoire de données v3) et, après 30 jours, ne sert plus leur corps à
  personne ; il l'efface à la réécriture suivante du journal. La durée se règle par
  `hirzlad serve --late-retention-days N`, de 8 à 365 jours (ADR 0058) ; une valeur hors
  bornes ou mal écrite fait refuser le démarrage.

### 11.10 Enveloppe texte et lien d'invitation (ADR 0046)

**Enveloppe texte** : `préfixe` ‖ `base64url(CBOR(objet) ‖ SHA-384(CBOR(objet))[0..4])`, base64url
de la RFC 4648 § 5 sans bourrage, CBOR canonique (§ 2). Le contrôle de 4 octets ne détecte que
les erreurs de copie : l'intégrité vient de l'empreinte ou de la signature que porte l'objet.
Décodage strict : préfixe exact, caractères base64url seulement (les blancs sont retirés à la
saisie), contrôle juste, objet canonique sans clé inconnue. Au plus 96 Kio de texte.

| Préfixe | Objet |
| --- | --- |
| `hirzla-invitation:` | Lien d'invitation, ci-dessous |
| `hirzla-demande:` | Demande d'accord (§ 7.8) |
| `hirzla-accord:` | Accord (§ 7.8) |

**Lien d'invitation**, versions 1 et 2 :

| Clé | Nom | Type | Contraintes |
| --- | --- | --- | --- |
| 1 | `v` | `uint` | `1` ou `2` ; une autre valeur fait refuser le lien |
| 2 | `address` | `tstr` | `hirzla://hôte[:port]` (`api-locale.md` § 15.2) |
| 3 | `tls_roots` | `bstr` | Certificats PEM de l'AC du site, ≤ 64 Kio |
| 4 | `fingerprint` | `tstr` | Empreinte de la clé du serveur (`format.md` § 3.1), 20 caractères, obligatoire |
| 5 | `policy_locker` | `{1: locker (ID16), 2: create_op (OpId)}` | Version 2 seulement, et alors obligatoire : casier de politique (ADR 0086 § 2.1) |

Le poste qui reçoit un lien le traite exactement comme les trois champs séparés **avec**
empreinte : il compare la clé reçue dans `HelloAck` à l'empreinte avant d'envoyer `Auth`
(§ 11.3). `hirzlad invitation` produit le lien à partir de l'en-tête en clair de son
répertoire de données : version 2 si un casier de politique est enregistré, version 1 sinon ou
avec `--v1`. Le poste épingle `policy_locker` comme une réponse `PolicyLockerInfo` (§ 11.5) et
affiche son empreinte pour la confirmation hors bande (ADR 0086 § 2.1).

### 11.11 Profils de membre et annuaire (ADR 0069)

| Type | Nom | Sens | Contenu |
| --- | --- | --- | --- |
| 50 | `PutMemberProfile` | P → S | `{1: profile (bstr)}` : `CBOR(MemberProfile)` (`format.md` § 3.7), ≤ 8 Kio |
| 51 | `MemberProfileResult` | S → P | `{1: index (uint)}` : rang de l'entrée kind 6 inscrite |
| 52 | `FindMembers` | P → S | `{1: query (tstr, 2 à 64 octets)}` |
| 53 | `MembersFound` | S → P | `{1: items (array<{1: keys (MemberKeys), 2: profile (bstr)}>), 2: more (bool)}` |

**`PutMemberProfile`** — le serveur inscrit le profil (entrée kind 6, `transparence.md`
§ 5.1) si : `member` est le membre de la session (sinon code 4) ; la signature vérifie avec
la clé inscrite du membre (sinon code 7) ; le nom est valide et `seq` dépasse celui du profil
courant (sinon code 1) ; le membre a moins de 256 profils (sinon code 8). Un profil déjà
inscrit est refusé (R7). Le serveur garde le profil complet pour `GetKeyLogObject`.

**`FindMembers`** — au plus 32 membres dont le **nom courant** (non vide) contient `query`,
casse ignorée (minuscules Unicode), triés par nom puis identifiant ; `more` vaut `true` s'il y
en a davantage. Chaque élément porte la `MemberKeys` inscrite et le profil courant encodé. Le
poste n'en croit rien : il applique à chaque élément les contrôles de `transparence.md` § 6.8
et écarte ceux qui échouent. Le serveur peut cacher un membre, pas en inventer un ni lui
prêter un nom.

### 11.12 Courrier scellé des demandes d'accord (ADR 0070)

Un **courrier** durable, distinct de la boîte aux lettres d'enrôlement, porte les demandes et
les accords d'un quorum (§ 7.7, § 7.8) entre propriétaires d'un même casier partagé.

| Type | Nom | Sens | Contenu |
| --- | --- | --- | --- |
| 35 | `MailPut` | P → S | `{1: mails (array<bstr>)}` : 1 à 64 `ApprovalMail` de 32 Kio au plus |
| 36 | `MailPutResult` | S → P | `{1: statuses (array<uint>)}`, dans l'ordre : 0 gardé (ou déjà gardé), sinon un code du § 11.7 |
| 37 | `MailGet` | P → S | `{1: ack (array<bstr(16)>, ≤ 256), 2: limit (1 à 64)}` |
| 38 | `MailItems` | S → P | `{1: items (array<{1: mail_id bstr(16), 2: received_ms uint, 3: mail bstr}>), 2: more (bool)}` |

**`ApprovalMail`** — `CBOR({1: v (= 1), 2: from_member, 3: from_device, 4: to_member,
5: to_device, 6: mail_id bstr(16), 7: key (KeyEnvelopeEntry), 8: box (bstr), 9: sig (bstr)})`,
sur le modèle du fichier d'échange (§ 13.1) :

- `mail_id` est tiré au hasard par l'expéditeur ;
- `key` enveloppe (KEM hybride, `format.md` § 2.4) une clé de paquet tirée au hasard pour
  l'appareil `to_device`, contexte `ctx = CBOR({1: "hirzla/v1/quorum-mail", 2: from_member,
  3: from_device, 4: mail_id, 5: to_member, 6: to_device})` ;
- `box` scelle sous cette clé (AEAD, AAD `ctx`) un `MailContent` complété à **8 192 octets**
  exactement ;
- `sig` est la signature hybride de l'appareil expéditeur, domaine `hirzla/v1/quorum-mail`
  (`format.md` § 3.4), sur `CBOR` des clés 1 à 8.

`MailContent` = `{1: kind uint, 2?: locker bstr(16), 3?: request bstr(16), 4?: text tstr
(≤ 7 680 octets), 5: sent_ms uint, 6: pad bstr (zéros)}`. Types : 0 **leurre** (sans 2, 3,
4), 1 **demande** (texte `hirzla-demande:…`), 2 **accord** (texte `hirzla-accord:…`),
3 **refus**, 4 **retrait** (demande appliquée ou annulée ; 3 et 4 sans texte). Le bourrage
`pad` porte la longueur à 8 192 octets ; un contenu d'une autre longueur, au bourrage non nul
ou aux champs qui ne vont pas avec son type est refusé.

**`MailPut`** — le serveur lit l'en-tête en clair (clés 1 à 6) et garde le paquet si :
`from_member` et `from_device` sont ceux de la session (sinon code 4) ; `to_device` n'est pas
révoqué au registre, et l'expéditeur et le destinataire sont tous deux `Owner`, avec un
appareil actif, d'un même casier non personnel qu'il sert (sinon code 4) ; l'appareil
destinataire a moins de **256** paquets en attente (sinon code 8). Un paquet déjà gardé
(même `to_device`, même `mail_id`) est accepté sans être doublé ; un paquet illisible reçoit
le code 1. Le serveur garde chaque paquet sur disque (enregistrement « courrier » de son
répertoire de données, version 5) jusqu'à son accusé, **30 jours** au plus.

**`MailGet`** — le serveur efface d'abord les paquets de `ack` adressés à l'appareil de la
session (enregistrement « courrier remis »), puis rend au plus `limit` paquets en attente pour
cet appareil, du plus ancien au plus récent. Aucun autre appareil ne lit ni n'accuse ces
paquets.

**Côté poste** — le noyau ouvre chaque paquet reçu et n'agit qu'après avoir vérifié la
signature avec le certificat de `from_device` **actif dans sa propre réplique** du casier
nommé par le contenu, où l'expéditeur doit être `Owner`. Une demande doit venir de
l'initiateur et de l'appareil qu'elle nomme, un accord de l'approbateur qu'il nomme. Un
paquet qui ne tient pas, un leurre, un paquet rejoué sont jetés et accusés sans rien montrer.
Le noyau accuse un lot une fois son effet enregistré dans l'annexe (`format.md` § 15.2) : un
paquet relu après un arrêt est sans effet.

**Leurre** — pour un retrait ou un changement de rôle d'un `Owner`, l'initiateur envoie la
demande à chaque appareil actif de chaque autre `Owner`, et un leurre de même taille à chaque
appareil de la cible ; le retrait (annulation ou application) suit le même envoi. Le serveur
voit partir un paquet vers chaque autre propriétaire et ne peut pas désigner la cible.

## 12. Ce que le serveur apprend malgré le chiffrement

| Il apprend | D'où | Pourquoi c'est nécessaire | Réduction |
| --- | --- | --- | --- |
| Identité des membres et des appareils, adresses IP, heures de connexion | Session | Authentifier, router | Aucune en v1. Un relais d'anonymisation est hors périmètre |
| Liste des casiers, de leurs membres, de leurs rôles, de leurs clés publiques et des certificats de leurs appareils | Corps de contrôle en clair | Filtrer et distribuer (ADR 0004) | Les noms de casiers sont scellés. Les identifiants sont aléatoires |
| Nombre, heure, auteur et appareil de chaque opération, par casier | En-tête d'opération | Ordonner, vérifier les chaînes | — |
| Classe de l'opération (donnée ou contrôle) et type des opérations de contrôle | En-tête | Filtrer | Le type d'une opération de données (secret ou métadonnées) est scellé |
| Taille arrondie des opérations | Trames | Inévitable | Bourrage Padmé, minimum de 512 octets (`format.md` § 11). Une `LockerMetaPut` grandit avec le nombre de dossiers du casier (ADR 0076) |
| Nombre et taille arrondie des fichiers joints, heure d'accès | `PutChunk`, `GetChunk` | Stocker | Morceaux de taille fixe |
| Qui tire quel casier, et quand | `Pull` | Distribuer | Un poste tire tout le casier, jamais un secret isolé |
| Opérations en quarantaine (`late`) | Son propre filtrage | Limiter la diffusion | — |
| Qu'une action à plusieurs a eu lieu, et qui l'a approuvée | Accords joints en clair | Vérifier le quorum | Les accords ne circulent pas en clair avant publication (§ 7.7) |
| Qu'un propriétaire écrit à tous les autres propriétaires d'un casier qu'ils partagent, quand, et que certains lui répondent | `MailPut`, `MailGet` (§ 11.12, ADR 0070) | Porter les demandes d'accord sans copier-coller | Paquets scellés pour un appareil, signés, de taille fixe (8 192 octets de contenu) ; leurre pour la cible : ni l'action, ni la cible, ni le casier s'ils en partagent plusieurs |
| Destinataire, taille et heure des paquets de la boîte aux lettres ; identifiant et adresse IP d'un appareil en cours d'enrôlement | `MailboxPut`, `MailboxGet` (§ 11.9) | Acheminer l'enrôlement et les accords | Paquets chiffrés pour le destinataire, gardés 10 minutes, en mémoire seulement |
| Le nom affiché que chaque membre s'est donné, ses changements, et les textes cherchés dans l'annuaire | `PutMemberProfile`, `FindMembers` (§ 11.11, ADR 0069) | Trouver un membre avant de partager avec lui | Nom facultatif et libre (pseudonyme possible) ; le serveur n'apprend pas quelles empreintes ont été comparées |
| Quels appareils ont accusé quelle `Compact` ; jour de la dernière authentification de chaque appareil | `Ack`, session (§ 10.2, ADR 0040) | Décider de la stabilité, écarter les appareils inactifs | Le `CompactPast` reste scellé ; dernière authentification gardée au jour près |

Il n'apprend **pas** : les titres, adresses, noms d'utilisateur, valeurs, notes, noms de
casiers, noms et arborescence des dossiers, dossier de chaque secret, types de secrets, le secret visé par une opération (`secret_id` scellé, `block_id`
aléatoire à chaque opération), le nombre de secrets d'un casier, les dépendances causales,
l'horloge logique, la lecture d'un secret sur un poste (aucun échange réseau).

Point d'attention : les événements d'usage envoyés au journal d'audit (`architecture.md`)
révèlent quand un membre utilise un secret d'un casier, et pas lequel par défaut. Leur format
et ce que le serveur en apprend sont spécifiés dans `evenements.md` (§ 7.2 et § 9) et
l'ADR 0021.

## 13. Mode Self

### 13.1 Fichier d'échange

Un fichier `.hirzla-sync` transporte des opérations entre les appareils d'une même personne,
sur clé USB par exemple.

| Clé | Nom | Type | Contraintes |
| --- | --- | --- | --- |
| 1 | `magic` | `tstr` | `"hirzla-sync"` |
| 2 | `v` | `uint` | `1` |
| 3 | `member` | `ID16` | |
| 4 | `from_device` | `ID16` | |
| 5 | `file_id` | `ID16` | Aléa |
| 6 | `envelopes` | `array<KeyEnvelope>` | Une par appareil non révoqué du membre |
| 7 | `box` | `SealedBox` | |
| 8 | `sig` | `HybridSignature` | Sur `"hirzla/v1/exchange-file"` ‖ `0x00` ‖ `CBOR(clés 1 à 7)`, clé de `from_device` |

- Une **clé de fichier** de 32 octets est tirée. Elle est la `KEK` de `box`.
- Chaque enveloppe porte la clé de fichier pour un appareil, avec `contexte` =
  `CBOR({1: "hirzla/v1/exchange-file", 2: member, 3: from_device, 4: file_id, 5: device
  destinataire})`.
- AAD de `box` : `CBOR({1: "hirzla/v1/exchange-file", 2: member, 3: from_device, 4: file_id})`.
- Contenu de `box` : `{1: ops (array<bstr>), 2: chunks (array<ChunkItem>), 3: vector
  (array<VectorEntry>)}`. `ChunkItem` reprend les champs 1 à 5 de `PutChunk`,
  avec les mêmes bornes.
- Export : par défaut, les opérations absentes du vecteur `exported` ; ou tout le journal.
- Import : vérifier que `from_device` est un appareil non révoqué du membre et que la
  signature est valide ; ouvrir son enveloppe ; desceller ; traiter chaque opération comme une
  réception (§ 6). L'import est idempotent.

Le fichier entier est scellé : même les en-têtes d'opérations ne sont pas lisibles sans la
clé d'un appareil du membre.

### 13.2 Appairage direct sur le réseau local

- **Activation explicite** : le poste n'écoute que lorsque l'utilisateur lance l'appairage,
  pendant au plus 10 minutes.
- **Découverte** : DNS-SD sur mDNS, service `_hirzla._tcp.local`. Nom d'instance aléatoire à
  chaque activation. Enregistrement TXT réduit à `v=1`. Aucun identifiant n'est annoncé.
- **Canal** : TLS 1.3 avec les groupes hybrides, certificat éphémère autosigné. Le certificat
  ne prouve rien. L'authentification suit.
- **Authentification mutuelle** : chacun envoie `PeerHello` (50)
  `{1: versions, 2: member, 3: device, 4: nonce, 5: cert (DeviceCert)}`, puis `PeerAuth` (51)
  `{1: sig}`. La signature, par la clé de l'appareil, porte sur `"hirzla/v1/device-auth"` ‖
  `0x00` ‖ `CBOR({1: exporter, 2: nonce de l'initiateur, 3: nonce du répondeur, 4: device de
  l'initiateur, 5: device du répondeur, 6: member})`. Chacun vérifie que le certificat de
  l'autre est signé par la clé du membre, la sienne, et non révoqué.
- **Échange** : chacun envoie `Vector` (52) `{1: lockers (array<{1: locker, 2: vector}>)}`.
  Chacun répond par des `Ops` (11, sans `server_seq` : `OpItem` = `{2: op}`), dans l'ordre des
  `seq` par appareil, puis par les morceaux de fichiers joints manquants (`Chunk` étendu des
  champs de `PutChunk`).
- Fin : `Bye`. Les vecteurs reçus sont rangés dans `peers`.

## 14. Enrôlement d'un appareil

Le nouvel appareil N obtient un certificat d'un **appareil de certification** E, qui détient
la clé privée du membre (ADR 0011).

1. N tire un `device_id` et ses paires hybrides définitives (signature et établissement).
   Il affiche un code QR `{1: device_id, 2: sig (SigPublicKey), 3: kem (KemPublicKey)}`, et
   en dessous le code de contrôle : 20 premiers caractères de
   `base32(SHA-384(CBOR({1: sig, 2: kem})))`.
2. E, déverrouillé, lit le QR. Ou l'utilisateur saisit le code et E récupère les clés par la
   boîte aux lettres du serveur ou par le réseau local. L'utilisateur confirme sur E.
3. E signe le `DeviceCert` de N avec la clé du membre.
4. E construit le paquet d'enrôlement :
   - établissement hybride vers la `kem` de N, avec `contexte` =
     `CBOR({1: "hirzla/v1/device-enrol", 2: member, 3: device_id de N})` ;
   - `box` = `SealedBox` sous la `KEK` obtenue, AAD = ce `contexte`, contenu =
     `{1: member (MemberKeys), 2: cert (DeviceCert de N), 3: personal_locker, 4: mode,
     5: server (ServerInfo)?, 6: member_private (MemberPrivateKey)?}`. Le champ 6 n'est
     présent que si l'utilisateur désigne N comme appareil de certification ;
   - paquet = `{1: ct_ecdh, 2: ct_mlkem, 3: box, 4: sig, 5: e_cert (DeviceCert de E)}`, `sig`
     par la clé de l'appareil E sur `"hirzla/v1/device-enrol"` ‖ `0x00` ‖ `CBOR(clés 1, 2, 3, 5)`.
5. Transport du paquet : boîte aux lettres du serveur (`MailboxPut`), réseau local ou fichier.
   Le paquet est illisible sans la clé privée de N.

   **Mise en œuvre par le serveur (ADR 0081)** : N dépose avant `Auth` sa requête
   `CBOR({1: device_id, 2: sig, 3: kem})` à l'adresse de rendez-vous
   `R = SHA-384("hirzla/v1/enrol-rendezvous" ‖ 0x00 ‖ code)[0..16]`. Ici le code couvre la
   requête entière, identifiant compris : 20 premiers caractères de
   `base32(SHA-384(CBOR({1: device_id, 2: sig, 3: kem})))`, pour que le serveur ne puisse
   pas faire certifier les clés de N sous un autre identifiant. E, à qui l'utilisateur
   donne le code, lit R, vérifie à temps constant que la requête redonne le code, et dépose le
   paquet dans la boîte de N. Le paquet suit l'assemblage du fichier d'échange (§ 13.1) :
   `{1: v = 1, 2: envelope (KeyEnvelopeEntry de N, contexte ci-dessus), 3: box (SealedBox
   bourrée, AAD = contexte), 4: sig, 5: e_cert}`, `sig` sur `CBOR(clés 1, 2, 3, 5)`. Le
   champ 3 du contenu porte le casier personnel de E ; N crée le sien. Le casier personnel
   n'étant pas synchronisé par le serveur, la `DeviceAdd` de l'étape 7 est publiée dans les
   casiers partagés, une fois N authentifié (son certificat doit être au registre pour qu'on
   lui scelle une clé, `transparence.md` § 6.2).
6. N ouvre le paquet, vérifie `sig` avec le certificat de E, et vérifie les deux certificats
   avec la clé du membre reçue. E et N affichent l'**empreinte du membre** (`format.md` § 3.1).
   L'utilisateur confirme qu'elles sont égales. Cela empêche N de rejoindre le compte d'un autre.
7. E publie une `DeviceAdd` pour N dans le casier personnel et dans chaque casier où le
   membre a un rôle, avec l'enveloppe de l'époque courante si le membre y est lecteur.
8. N crée son coffre (`format.md` § 13) et s'authentifie avec son certificat.

## 15. Tests attendus à l'étape 9

- Propriété : pour tout ensemble d'opérations et tout ordre de livraison, avec doublons, tous
  les postes calculent le même état (secrets, autorisations, appareils, époque courante,
  quarantaine).
- Simulation déterministe d'un réseau défaillant : pertes, doublons, réordonnancement, partitions.
- Refus : opération forgée, rejouée dans un autre casier, signée par un appareil sans
  certificat ou révoqué, `lamport` gonflé, `prev` faux, contenu déplacé, `block_id` modifié,
  époque non courante, `request_id` réutilisé, accord d'un non-`Owner`.
- Révocation : chaque ligne du tableau du § 9.3 ; retraits mutuels concurrents ; révocation
  antidatée par un membre retiré ; création antidatée d'un `Owner` par un membre retiré ;
  retrait d'un `Owner` plus ancien avec et sans quorum ; conflit entre un retrait au quorum et
  un retrait concurrent par l'`Owner` visé ; rejet automatique après le délai, et acceptation
  explicite concurrente.
- Appareils : retrait d'un appareil, opérations concurrentes en quarantaine, révocations
  croisées entre deux appareils de certification, bifurcation.
- Rotation : chaque ligne du tableau du § 7.5.
- Compaction : liste `prune` abusive rejetée ; souche sans `Compact` refusée.

## 16. Points ouverts

Décisions prises seul pendant la rédaction. Chacune est à confirmer ou à corriger.

1. ~~Opérations signées par la clé du membre~~ : remplacé par les clés d'appareil (ADR 0011).
   Reste ouvert : le vol d'un appareil de certification déverrouillé permet de certifier des
   appareils pirates. La parade, la rotation de la clé du membre, est réservée à l'étape 10.
2. **Priorité des retraits concurrents** : celle du participant le plus ancien (§ 9.4). Un
   `Owner` ancien malveillant qui agit **avant d'avoir reçu** un retrait au quorum le visant
   peut encore l'emporter. Les accords non publiés à l'avance (§ 7.7) réduisent ce risque.
3. **Accords joints à l'opération**, plutôt qu'une opération signée par chaque approbateur
   comme le disait `roles.md` (mis à jour). Ainsi la cible d'un retrait ne le voit pas venir.
4. **Quorum par casier**, porté par une opération `Policy` en clair (le serveur doit le lire
   pour filtrer). Minimum 2, maximum 16. Changer le quorum exige le quorum en vigueur.
5. **Délai de quarantaine compté depuis la réception locale** par l'appareil d'`Owner` qui
   émet le rejet automatique. Sans appareil d'`Owner` actif, rien n'est rejeté.
6. **Acceptation explicite prioritaire** sur un rejet automatique concurrent.
7. **`Editor` peut faire tourner la clé** (`Rotate`, `EnvelopeAdd`, `Compact`, `DeviceAdd`).
   Cela n'ajoute aucun droit et évite qu'un casier reste bloqué sans époque courante.
8. **Les appareils d'un membre peuvent ajouter ses nouveaux appareils** à un casier, quel que
   soit son rôle, et tout titulaire peut publier une révocation d'appareil.
9. **Seul l'`Owner` peut retirer.** Le `Manager` attribue, mais ne retire pas.
10. **Deux derniers `Owner` qui se retirent eux-mêmes en même temps** : le casier peut se
    retrouver sans propriétaire. Cas non traité.
11. **Les nouveaux membres lisent tout l'historique** grâce aux `EpochWrap`. Une politique
    « sans historique » est possible, mais elle n'est pas spécifiée.
12. **Fichiers joints et rotation** : le rescellement ne rechiffre pas un fichier joint, dont la
    clé ne change pas. Un fichier ajouté de façon concurrente à un retrait reste lisible par le
    retiré s'il en obtient le chiffré.
13. **Transport** : trames CBOR sur TLS brut avec ALPN, port 7443, plutôt que HTTP. Plus simple
    à spécifier, mais moins facile à faire passer par certains mandataires d'entreprise.
14. **Liaison au canal par l'exportateur TLS** et authentification applicative hybride, parce
    que les certificats TLS restent à signature classique.
15. **Seuils arbitraires** : 256 dépendances, 64 opérations par `Push`, file d'attente de
    100 000 opérations, inactivité de 90 jours, boîte aux lettres de 10 minutes, rescellement
    sous 10 minutes, rétention des opérations `late` de 30 jours.
16. **Le serveur garde les opérations `late`** et les transmet aux `Owner`, au lieu de les refuser.
17. ~~**Dépendances élaguées** : la règle de `lamport` est relâchée~~ : résolu par l'ADR 0017,
    la règle reste stricte (§ 4.3).
18. **Confiance au premier contact** pour la clé du serveur, avec comparaison d'empreinte hors
    bande (décision validée). Les clés de membre sont vérifiées contre le registre de
    transparence en mode Serveur (`transparence.md`, étape 10).
19. **Rôles d'organisation et par secret, groupes** : types 31 à 33 (`roles.md`, ADR 0020) ;
    `Checkpoint` : type 34 (`transparence.md`, ADR 0019). Changement de clé d'un membre : type
    30, toujours réservé.
20. **Partage par export chiffré pour un destinataire en mode Self** (`architecture.md`) :
    hors du protocole de synchronisation. Export d'un casier par fichier protégé par mot de
    passe, importé comme nouveau casier : ADR 0077, `format.md` § 16, `api-locale.md` § 19.
21. **`LockerCreate` épinglée** par chaque poste (§ 7.3), décidé à l'étape 10.
22. **Enveloppes de `Grant`, `DeviceAdd` et `EnvelopeAdd`** : `KeyEnvelope` ne porte pas
    d'époque ; elles visent l'époque `epoch` de leur opération, donc l'époque courante de leur
    passé (lecture retenue à l'étape 10 pour « une époque de `past(op)` » du § 7.3).
23. **Retraits d'appareil hors quarantaine** : une `DeviceRemove` n'est jamais mise en
    quarantaine par le § 9.4 (étapes 1 et 2), pour que deux révocations croisées s'ajoutent
    (§ 9.7). La révocation, signée par la clé du membre, est définitive.

### Ajouts de l'étape 9 (implémentation)

Précisions apparues en codant `hirzla-sync`. Les numéros 24 à 28 sont appliqués par
l'implémentation ; les suivants restent ouverts.

24. **Frontière avec `hirzla-access`** : trait `Authorizer` défini par `hirzla-sync`
    (ADR 0018). Résolu au lot d'intégration : `hirzla-sync` dépend de `hirzla-access`
    (`access ← sync`, comme le dit `CLAUDE.md`), et `AccessAuthorizer` implémente le trait
    au-dessus de `hirzla_access::authz`. Seule implémentation, il a depuis remplacé le trait
    (note de mise en œuvre de l'ADR 0018, 2026-12-22).
25. **Ancrage de la genèse** (ADR 0018) : genèse donnée à l'ouverture, ou unique
    `LockerCreate` reçue ; plusieurs rendent le casier ambigu (tout en attente) ; toute
    opération qui descend d'une autre `LockerCreate` est rejetée.
26. **Époque des enveloppes** : toujours l'`epoch` de l'opération, y compris pour `Grant`,
    `DeviceAdd` et `EnvelopeAdd` (ADR 0018).
27. **Décodage strict** : une liste d'accords vide est refusée (absente veut dire aucune) ;
    les listes d'opérations (`QuarantineAccept`, `QuarantineReject`, `Compact`) sont triées et
    sans doublon ; un `VectorEntry` de rang 0 est refusé (jamais encodé). Complété au lot
    d'intégration (§ 7.3) : pas de doublon d'enveloppe, d'approbateur ni d'époque emballée,
    `EnvelopeAdd` non vide.
28. **Réémission des opérations locales (§ 7.5, ligne 2)** : seule la fin de chaîne qui n'a
    **jamais quitté l'appareil** est réécrite. Une opération remise à un pair, écrite dans un
    fichier d'échange, ou revenue du réseau compte comme publiée (ligne 3 : rescellement), même
    si le serveur ne l'a pas encore accusée. Une opération de contrôle dans cette fin de chaîne
    est réémise sur l'état courant (nouvelles enveloppes, accords repris), pas abandonnée.
    Une donnée dont l'intention ne s'applique plus (secret purgé, ensemble plein) est retirée
    et signalée.
29. ~~**Souches sans passé causal**~~ : résolu par l'ADR 0017 (§ 10.2, § 10.3). L'élagage
    peut être réactivé en mode Serveur.
30. **Bifurcations et vecteurs** : deux opérations de même `(member, device, seq)` ont le même
    rang dans un vecteur ; l'échange différentiel (§ 13.2) ne transmet donc pas la seconde.
    Sur le réseau local, une bifurcation n'est détectée que si l'un des postes reçoit les deux
    par un autre chemin (serveur, fichier d'échange). Piste : échanger aussi l'`op_id` du
    dernier rang de chaque appareil.
31. **Vecteur du fichier d'échange** : un `VectorEntry` ne porte pas de casier ; le vecteur
    n'a de sens que si le fichier ne contient qu'un casier. À corriger avec un
    `LockerCursor` par casier (§ 13.1).
32. **Appareils `BlindUser` et `Auditor`** : sans clé d'époque, ils ne descellent ni les
    opérations de contrôle ni leurs dépendances, et restent en attente sur tout le journal.
    Le § 6 ne leur donne pas de chemin de validation.
33. ~~**Contrôle de version d'une opération dont les parents sont élagués**~~ : résolu,
    la `Compact` porte les `parents` (ADR 0017).
34. ~~**Référence d'une souche**~~ : résolu, `ref` et `prev` d'une souche doivent être ceux
    du `PrunedPast` de la `Compact` signée qui la liste (§ 10.3).
35. **Appairage direct (§ 13.2)** : messages, transcription et vérification du pair codés ;
    la couche réseau (TLS 1.3 + exportateur, mDNS) n'est pas implémentée, faute de dépendance
    réseau validée.
36. **« Instantanés chiffrés » (`docs/PROMPTS.md`, étape 9)** : non retenus ; l'implémentation suit
    la compaction par élagage du § 10.

### Ajouts du lot gouvernance (ADR 0044 à 0048)

37. ~~**`Stable` poussé aux sessions ouvertes**~~ : résolu par l'ADR 0057 (§ 11.2, § 11.9).
    Les `Ops` restent poussés aux seules sessions abonnées (`Subscribe`).
38. ~~**Rétention des opérations `late` fixe**~~ : résolu par l'ADR 0058, option
    `--late-retention-days` de 8 à 365 jours, 30 par défaut, toujours comptés depuis la
    première réception par `hirzlad`. Le serveur ne peut pas vérifier qu'elle dépasse le délai
    de quarantaine des casiers, qu'il ne lit pas.
39. **Rotation avant une décision de quarantaine** : quand des retraits concurrents laissent
    le casier sans époque courante, le noyau fait tourner la clé (`Rotate`) avant d'émettre
    `QuarantineAccept`, `QuarantineReject` ou le rejet automatique (ADR 0045).
