# ADR 0086 — Types de compte, politique d'organisation, appareils d'approbation

- Statut : **accepté** (2026-12-03, décisions du mainteneur, voir « Décisions du mainteneur »).
  Lot A (types de compte, casier de politique, règles 1 à 5, 9 et 10) : codé sur `dev` après
  la 2.2.0 (noyau, serveur, ligne de commande `hirzla organisation`) ; écrans de l'application
  de poste, d'Android et d'iOS codés sur `dev` après la 2.3.0 (HIR-39).
  Lot B (appareils d'approbation, règles 6 à 8) : accepté sur le principe, spécifié et livré
  avec l'ADR 0084.
- Date : 2026-11-24 ; révisé le 2026-12-03
- Amende : `roles.md` (casier d'organisation, types de compte) ; `sync-protocol.md` § 7.2,
  § 7.3, § 7.7, § 7.8, § 11.5, § 11.10 ; `format.md` § 5.5, § 15 (annexe version 6) ;
  `api-locale.md` § 27 (version 18) ;
  ADR 0085 § 6 (copie entre coffres)

## Contexte

Un compte, aujourd'hui, est une clé de membre inscrite au registre par l'administrateur du
serveur (ADR 0028 point 8, ADR 0053). Il n'a pas de type. Trois manques en découlent :

1. **Un prestataire est un compte comme un autre.** Le client qui l'accueille ne peut ni lui
   imposer des règles plus strictes qu'à ses salariés, ni borner sa mission dans le temps.
2. **Aucune politique ne s'impose à un poste.** La seule opération `Policy` (18) règle le
   quorum d'un casier (`sync-protocol.md` § 9.2). Le délai de verrouillage, les méthodes de
   déverrouillage et la copie hors du coffre sont des réglages locaux du coffre (`format.md`
   § 5.6), que l'utilisateur choisit seul. `roles.md` dit que l'administrateur du serveur
   « gère les comptes et les politiques », mais il n'est pas un rôle porté par une clé : une
   politique qu'il poserait seul ne serait signée par personne.
3. **Une machine n'est pas reconnaissable.** L'ADR 0031 (point 3) limite le rôle d'un membre
   machine par un contrôle local, faute de marquage, et note le « type de membre machine »
   comme alternative « à reconsidérer ».

L'ADR 0084 ajoute deux besoins : savoir, pour chaque compte, **quels appareils approuvent** un
descellement, et laisser l'organisation décider si l'accord est exigé. La liste des appareils
d'un membre ne peut pas porter cette information : le casier personnel n'est pas synchronisé
(ADR 0081), chaque appareil a le sien.

Constat fait à la relecture (2026-12-03) : `roles.md` dit que l'identifiant du casier
d'organisation est « épinglé à l'enrôlement, avec la clé du serveur ». Ni `format.md` § 5.5,
ni le paquet d'enrôlement, ni le code ne le gardent. Aucun appareil ne sait donc aujourd'hui
quel casier est celui de l'organisation. Le casier de politique ne peut pas être désigné par
lui ; il a sa propre désignation (§ 2.1).

## Décision

**Un compte a un type, signé par les propriétaires de l'organisation. Une politique
d'organisation, signée de même, s'impose aux coffres rattachés, par type de compte. Les deux
vivent dans un casier de politique, que chaque appareil épingle et que l'utilisateur confirme
hors bande. Chaque membre désigne ses appareils d'approbation par un objet signé de sa clé de
membre (lot B).**

### 1. Type de compte (`AccountKind`)

| Code | Type | Usage |
| --- | --- | --- |
| 1 | Interne | Membre de l'organisation qui tient le serveur |
| 2 | Prestataire | Personne extérieure, mission bornée |
| 3 | Machine | Agent (Hornn, rotation), ADR 0031 |

- Le type est fixé par une opération de contrôle **`AccountPut`** (35) du casier de politique :
  `{1: kind = 35, 2: member (ID16), 3: account_kind (uint), 4: not_after_ms (uint)?}`, émise
  par un `Owner` de ce casier. Pour un même membre, l'`AccountPut` acceptée la plus grande dans
  l'ordre total l'emporte. `not_after_ms` n'est permis que pour un prestataire ou une machine.
- **Sans `AccountPut`, un compte est traité comme prestataire sans échéance** : le type le
  plus strict. Un appareil qui n'a pas encore épinglé de casier de politique, ou qui n'y a pas
  encore de rôle, applique aussi les règles du type prestataire (§ 3, « Règles en l'absence
  de politique ») et l'interface dit « Politique de l'organisation pas encore reçue ».
- La création d'un compte garde ses deux temps : l'administrateur inscrit la clé de membre
  (`hirzlad admin creer-compte`, inchangé), puis un propriétaire de l'organisation publie le
  type. L'administrateur seul ne peut ni choisir ni changer un type. L'interface du
  propriétaire publie, en un geste, l'`AccountPut` et le `Grant` de `Reader` du compte dans le
  casier de politique (deux opérations).
- **Migration** : à la création du casier de politique, l'interface propose de publier en un
  geste les `AccountPut` et les `Grant` de tous les comptes de l'annuaire (ADR 0069), avec le
  type « interne » par défaut, chacun modifiable avant l'envoi.
- **Échéance** : passé `not_after_ms`, le serveur refuse les sessions du compte (erreur 3,
  sans détail), et le noyau de ses appareils verrouille le coffre et refuse de l'ouvrir. Les
  propriétaires des casiers où il tient un rôle reçoivent la proposition de `Revoke`. Seul le
  `Revoke` (rotation de la clé) retire réellement l'accès : l'échéance n'efface pas ce qui a
  été lu. L'heure qui fait foi est au § 3.2.
- **Machine** : un appareil qui émet un `Grant` refuse d'attribuer `Owner` ou `Manager` à un
  compte machine, et un poste qui reçoit un tel `Grant` le signale. Le contrôle reste local,
  comme dans l'ADR 0031 : le rendre global ferait dépendre la validité d'un casier d'un autre
  casier (écarté par l'ADR 0020).

### 2. Casier de politique

Le type des comptes et la politique doivent être vérifiables par **chaque** appareil rattaché,
y compris celui d'un prestataire qui n'a aucun rôle dans le casier d'organisation, et ne
doivent pas pouvoir être fabriqués par le serveur.

- L'organisation gagne un **casier de politique**, séparé du casier d'organisation : un
  casier partagé ordinaire, qui ne contient aucun secret.
- Ses `Owner` sont les propriétaires de l'organisation. **Chaque compte y est `Reader`.**
- Il porte les `AccountPut` (35) et les `OrgPolicy` (36). Ces deux opérations n'ont d'effet
  que dans le casier de politique épinglé ; ailleurs, le noyau refuse de les émettre et le
  poste qui en reçoit le signale. Leur validité, elle, ne dépend pas de l'épinglage, pour que
  leur statut reste le même sur tous les postes (`sync-protocol.md` § 7.3). Toutes
  les règles existantes s'y appliquent sans changement : signature par appareil, ordre total,
  ancienneté, quorum, quarantaine (`sync-protocol.md` § 9). Aucune règle nouvelle du calcul
  d'autorisation.
- Ce qu'un prestataire y apprend : la liste des comptes et leur type. L'annuaire (ADR 0069)
  lui donne déjà les noms affichés. Il n'y voit ni les groupes ni les casiers.
- Le noyau refuse d'y émettre un `SecretPut` (il n'y a pas de secret à y ranger) ; un
  `SecretPut` reçu n'est pas rejeté, pour la même raison de statut commun, mais signalé. Le nom
  du casier (`LockerMetaPut`) reste permis.

#### 2.1 Désignation, épinglage et confirmation

1. **Création** : un propriétaire de l'organisation crée le casier depuis son poste
   (`LockerCreate` ordinaire, puis `Grant` d'`Owner` aux autres propriétaires). Son interface
   affiche l'**empreinte du casier de politique** : les 20 premiers caractères de
   `base32(SHA-384(CBOR({1: "hirzla/v1/policy-locker", 2: locker_id, 3: op_id})))`, `op_id`
   étant celui de sa `LockerCreate`. Même construction et même longueur que l'empreinte d'un
   membre (`format.md` § 3.1), sur un objet différent.
2. **Enregistrement** : l'administrateur du serveur l'enregistre une seule fois,
   `hirzlad admin casier-de-politique OPTIONS --casier ID --empreinte EMPREINTE`. `hirzlad`
   vérifie que le casier existe et que sa `LockerCreate` redonne l'empreinte. Un second
   enregistrement est refusé : changer de casier de politique, c'est changer d'organisation.
3. **Transport** : le lien d'invitation version 2 porte `{1: locker_id, 2: op_id}`
   (`sync-protocol.md` § 11.10). Un appareil déjà enrôlé le demande après `AuthOk`
   (`GetPolicyLocker`, message 71, § 11.5). Un serveur antérieur répond « message mal formé »
   (erreur 1) : le poste en conclut qu'il n'y a pas de casier de politique.
4. **Épinglage** : à la première désignation reçue, le poste l'épingle dans le `ServerInfo` de
   l'annexe du mode Serveur (`format.md` § 5.5, clé 5, et § 15.2, annexe version 6) et
   **l'applique aussitôt**. Une désignation
   différente reçue ensuite est refusée et signalée ; l'épinglage ne change jamais.
5. **Confirmation hors bande** : le poste affiche l'empreinte, marquée « non vérifiée »,
   jusqu'à ce que l'utilisateur la compare à celle que lui donne un propriétaire ou
   l'administrateur (même parcours que l'empreinte de la clé du serveur, `format.md` § 5.9).
   La confirmation passe le champ `verified` à `true`.

Le poste applique la politique **avant** la confirmation : un faux casier ne peut qu'être plus
souple ou plus strict que le vrai. Plus souple, il ne fait pas pire que l'absence de
politique ; plus strict (fausse échéance), il ne fait que ce que le serveur peut déjà faire en
refusant les sessions. La confirmation sert à **détecter** la substitution, que l'interface
signale tant qu'elle n'est pas faite.

### 3. Politique d'organisation (`OrgPolicy`)

Opération de contrôle **`OrgPolicy`** (36), émise par un `Owner` du casier de politique **avec
le quorum en vigueur** de ce casier, comme `Policy` (accords joints, § 7.7). Les accords sont
ceux de l'action 5 `org_policy` : chacun signe l'empreinte des règles (`rules_hash`,
`sync-protocol.md` § 7.7), et la demande en texte porte les règles pour que l'approbateur les
affiche (§ 7.8) :

`{1: kind = 36, 2: request_id, 3: approvals, 4: rules (map<account_kind, Rules>)}`

La `OrgPolicy` acceptée la plus grande dans l'ordre total remplace entièrement la précédente.
Un type absent de `rules` suit les règles en l'absence de politique.

`Rules`, toutes les clés optionnelles (absente = pas de contrainte) :

| Clé | Nom | Type | Sens | Lot |
| --- | --- | --- | --- | --- |
| 1 | `auto_lock_max_s` | `uint` (30 à 86 400) | Délai de verrouillage maximal | A |
| 2 | `lock_on_sleep` | `bool` | `true` : verrouillage à la veille imposé | A |
| 3 | `lock_on_session_lock` | `bool` | `true` : verrouillage avec la session imposé | A |
| 4 | `unlock_methods` | `array<uint>` (1 à 16, triés, sans doublon) | Méthodes de déverrouillage permises (`format.md` § 4.2) ; un code inconnu est ignoré | A |
| 5 | `clipboard_clear_max_s` | `uint` (5 à 600) | Délai maximal avant effacement du presse-papiers | A |
| 6 | `approval` | `uint` | 0 non exigé, 1 exigé pour tous les casiers partagés (ADR 0084) | B |
| 7 | `approver_distinct` | `bool` | `true` : l'accord vient d'un **autre** appareil que le demandeur | B |
| 8 | `grace_max_s` | `uint` (0 à 3 600) | Durée maximale de la fenêtre de grâce (ADR 0084) | B |
| 9 | `cross_vault_copy` | `bool` | `true` : copie vers un autre coffre permise (ADR 0085) | A |
| 10 | `export` | `bool` | `false` : export chiffré d'un casier (ADR 0077) refusé | A |
| 11 | `update_source` | `tstr` (vide, ou adresse `https://` de 8 à 512 octets finissant par `/`) | Vide : recherche de mise à jour interdite ; sinon source imposée (ADR 0094 point 11). Remplace le réglage local, sans notion de « plus strict » | ADR 0094 |

- **Règles en l'absence de politique** (aucune `OrgPolicy`, type absent, ou poste sans casier
  de politique épinglé) : `cross_vault_copy = false` ; le reste sans contrainte. Les valeurs
  par défaut des clés 6 à 8 (`approval = 1`, `approver_distinct = false`, `grace_max_s = 300`)
  sont fixées par le lot B et ne s'appliquent pas avant lui.
- **Lot A** : un poste du lot A qui lit une clé 6, 7 ou 8 la conserve sans l'appliquer et
  l'interface dit « règle d'accord pas encore prise en charge par cette version ». C'est la
  seule exception à la règle de refus ci-dessous : ces clés sont connues et spécifiées.
- **Règle d'application** : le noyau applique, pour chaque réglage, le plus strict entre le
  réglage local du coffre et la règle du type de son compte. Un réglage local plus souple que
  la règle est ramené à la règle, et l'interface le montre grisé avec la mention « imposé par
  l'organisation ». Le réglage local n'est pas réécrit : il reprend effet si la règle tombe.
- **Méthodes de déverrouillage** : le mot de passe maître (`kind = 1`) et le kit de
  recouvrement (`kind = 6`) restent toujours permis, sinon une politique pourrait rendre un
  coffre inouvrable. Une méthode inscrite hors de la liste devient inutilisable (le noyau
  répond `MethodUnavailable`) sans être effacée ; l'inscription d'une telle méthode est
  refusée (`PolicyEnforced`).
- La politique vaut pour tout le coffre (un coffre = un serveur, ADR 0085). Une règle plus
  stricte par casier n'est pas dans ce lot.
- **Limite, à dire dans l'interface et la cible de sécurité** : la politique est signée et
  vérifiée, mais c'est le noyau du poste qui l'applique. Un client modifié l'ignore. Seul
  l'accord par un autre appareil (ADR 0084) tient sans la bonne volonté du poste.
- Une politique que le poste ne sait pas lire (clé inconnue, type de compte inconnu, valeur
  hors bornes) verrouille le coffre et en refuse l'ouverture, avec le message « La politique
  de votre organisation demande une version plus récente de Hirzla » : refus prudent, jamais
  d'application partielle.

#### 3.1 Mode Self

Sans organisation, il n'y a ni casier de politique ni type de compte : seuls les réglages
locaux existent.

#### 3.2 Heure de l'échéance

- Le serveur juge l'échéance à son horloge.
- Le noyau du poste juge à l'**heure du serveur estimée** : la dernière `server_time_ms` reçue
  dans `AuthOk`, plus le temps écoulé depuis sur une horloge monotone. Après un redémarrage
  sans nouveau contact, l'horloge monotone repart de zéro : l'estimation est alors le maximum
  entre la dernière heure du serveur connue et l'horloge locale. Reculer l'horloge locale ne
  fait donc jamais revenir avant la dernière heure du serveur connue.
- La dernière heure du serveur est gardée dans l'annexe du mode Serveur (ADR 0040 ;
  `format.md` § 15.2, clé 10).
- **Limite** : un poste qui ne se reconnecte jamais et dont l'horloge locale est reculée ne
  verrouille pas à la date exacte. Seuls le refus de session par le serveur et le `Revoke`
  tiennent dans ce cas.

### 4. Appareils d'approbation (`ApproverSet`) — lot B

- Objet signé par la **clé du membre**, sur le modèle du profil de membre (ADR 0069) :
  `{1: v = 1, 2: member, 3: seq (≥ 1), 4: devices (array<ID16>, 1 à 4, ordonné)}`, signature
  hybride, domaine nouveau `hirzla/v1/approver-set`. Il est inscrit au registre de
  transparence (entrée de type 7) et servi comme les profils (`sync-protocol.md` § 11.11).
- `devices` est **ordonné** : le rang 1 reçoit les demandes en premier (ADR 0084). Chaque
  appareil cité doit être un appareil actif du membre.
- **Par défaut, le téléphone** : à l'enrôlement d'un téléphone (ADR 0081), l'appareil de
  certification propose de le placer au rang 1. Sans téléphone, le poste qui tient la clé du
  membre est au rang 1 : c'est le repli.
- Un appareil d'approbation doit avoir une méthode de déverrouillage matérielle avec geste de
  l'utilisateur (ADR 0075, ADR 0080). L'appareil le déclare ; rien ne le prouve à distance.
- Changer la liste se fait sur un appareil de certification. Si la politique exige l'accord,
  le changement exige lui-même l'accord d'un appareil d'approbation en place.
- **Perte de tous les appareils d'approbation** : la clé du membre publie une nouvelle liste,
  **contresignée par un `Owner` du casier de politique** ; l'ancienne liste est révoquée par la
  même publication. Sans contresignature, une nouvelle liste n'est pas acceptée tant qu'un
  appareil de l'ancienne reste actif.
- Les autres membres lisent cet objet pour savoir à quels appareils envelopper la clé
  d'accord d'un casier (ADR 0084). Ils le vérifient contre le registre, comme une clé.
- Encodage de la contresignature, numéros et tests : spécifiés avec l'ADR 0084.

### 5. Ce que le serveur apprend

Le type de chaque compte, l'échéance d'un prestataire, la politique, et (lot B) quels
appareils d'un membre approuvent : tout cela est en clair pour lui (opérations de contrôle,
registre). Il connaissait déjà les comptes, les rôles et les appareils. Il ne peut ni
fabriquer un type, ni assouplir une politique, ni désigner un appareil d'approbation : il lui
manque les signatures. Il peut **retenir** une opération ou taire la désignation du casier de
politique ; la surveillance datée (ADR 0045) s'étend au casier de politique, et un poste sans
casier épinglé le dit.

### 6. Compatibilité

- **Protocole** : ajout compatible dans la version 1, comme les messages 35 à 38 et 50 à 53.
  Opérations de contrôle 35 et 36 (plage réservée 35 à 39) ; messages 71 et 72 ; lien
  d'invitation version 2. Un poste antérieur rejette les opérations 35 et 36 à l'étape 8 :
  elles ne vivent que dans le casier de politique, qu'il ne connaît pas, et aucune autre
  opération n'en dépend pour sa validité. Un poste antérieur refuse un lien version 2 ;
  `hirzlad invitation --v1` produit encore un lien version 1, sans casier de politique.
- **Format** : `ServerInfo` gagne la clé 5 `policy_locker`, écrite seulement dans l'annexe du
  mode Serveur, qui passe en version 6 (`format.md` § 5.5, § 15.2) avec la dernière heure du
  serveur (clé 10) et les règles d'une demande `OrgPolicy` en cours (`PendingRequest` clé 11).
  Le coffre lui-même ne change pas de version.
- **`hirzlad`** : répertoire de données version 6 (enregistrement du casier de politique) ;
  refus des sessions d'un compte échu, journalisé `authentication_failed` raison 4 `expired` ;
  commande `admin casier-de-politique`.
- **Journal d'audit** : événements 26 `account_kind_set` et 27 `org_policy_changed`, liste
  fermée `AccountKind`, `ControlKind` 35 et 36 (`evenements.md`). `hirzla-audit-verify` doit
  être mis à jour en même temps que le serveur.
- **API locale** : version 18 (`api-locale.md` § 27) : lecture de la politique appliquée et du
  type du compte, création et confirmation du casier de politique, publication d'un type et
  d'une politique. Les appareils d'approbation viennent avec le lot B.
- Aucune primitive nouvelle : un domaine d'empreinte de plus (lot A), un domaine de signature
  de plus (lot B).

## Conséquences

- Un client impose ses règles à un prestataire sans toucher à ses autres coffres (ADR 0085).
- Le casier de politique a ses propres propriétaires, à tenir alignés avec ceux du casier
  d'organisation : deux listes peuvent diverger. L'interface les montre ensemble et signale
  l'écart.
- Créer un compte demande un propriétaire de l'organisation en plus de l'administrateur :
  plus lent, mais c'est ce qui empêche le serveur de choisir un type.
- Le marquage « machine » existe enfin ; le contrôle de ses rôles reste local.
- La copie entre coffres (ADR 0085 § 6) devient possible, quand la politique la permet.
- Chaque poste fait une comparaison d'empreinte de plus à l'arrivée dans une organisation.
- L'écart de `roles.md` sur l'épinglage du casier d'organisation est corrigé dans le texte ;
  épingler réellement ce casier reste à décider (hors de ce lot).
- À surveiller : un prestataire dont l'échéance passe pendant qu'il est hors ligne garde sa
  réplique lisible jusqu'à la rotation ; le coût d'un `Grant` de `Reader` par compte dans le
  casier de politique (taille du journal pour une grande organisation).

## Alternatives écartées

- **Prestataires dans un groupe** (ADR 0020) : pas de changement de format, mais un groupe ne
  donne aucun droit et ne se vérifie pas hors du casier d'organisation ; le mainteneur demande
  un vrai type de compte.
- **Type fixé par l'administrateur du serveur** : il n'a pas de clé de signature dans le
  modèle ; un serveur compromis requalifierait un prestataire en interne pour assouplir ses
  règles.
- **Type et politique dans le casier d'organisation, chaque compte y étant `Reader`** : un
  seul casier, mais un prestataire lirait les groupes et leur composition.
- **Objets signés hors casier, chaînés à un ensemble de propriétaires épinglé** : un second
  système d'autorisation à spécifier et à prouver, à côté de celui des casiers.
- **Politique signée par la clé du serveur** : contraire à l'esprit de la règle 3 ; le serveur
  pourrait désactiver l'accord ou permettre la copie.
- **Appareils d'approbation dans le casier personnel** : il n'est pas synchronisé (ADR 0081).
- **Désigner le casier de politique par une opération du casier d'organisation** : ce casier
  n'est épinglé nulle part (constat du contexte).
- **Épinglage par le serveur seul, sans confirmation** : un serveur compromis avant le premier
  contact substituerait un faux casier sans que rien ne le montre.
- **N'appliquer la politique qu'après confirmation** : un prestataire qui ne confirme jamais y
  échapperait.
- **Livrer l'accord d'appareil (clés 6 à 8) dans le même lot** : la valeur par défaut
  `approval = 1` exigerait, dès la mise à jour, un accord que l'ADR 0084, non tranché, ne sait
  pas encore donner.

## Décisions du mainteneur (2026-12-03)

1. **Casier de politique séparé** du casier d'organisation (ancien point ouvert 1).
2. **Perte de tous les appareils d'approbation** : contresignature d'un `Owner` du casier de
   politique et révocation de l'ancienne liste (ancien point ouvert 2, lot B).
3. **Échéance** : heure du serveur estimée, jamais l'horloge locale seule (§ 3.2, ancien
   point ouvert 3).
4. **Mode Self** : aucune politique (§ 3.1, ancien point ouvert 4).
5. **Deux lots** : A (types, casier de politique, règles 1 à 5, 9, 10), B (appareils
   d'approbation, règles 6 à 8) livré avec l'ADR 0084.
6. **Compte sans accès au casier de politique** : règles du type prestataire, montré par
   l'interface (§ 1).
7. **Désignation du casier de politique** : transportée par le serveur, épinglée au premier
   contact et **confirmée hors bande par l'utilisateur** (§ 2.1).

Précisions du mainteneur à l'implémentation du lot A (2026-12-03) :

8. **Accords d'une `OrgPolicy`** : action d'accord 5 `org_policy` (4 est le contrôle local
   d'export) ; `ApprovalRequest` clé 9 `rules_hash` = `SHA-384(CBOR(rules))`, `ApprovalOffer`
   clé 9 `rules`. Une `OrgPolicy` dont les règles ne redonnent pas `rules_hash` est rejetée.
9. **Épinglage dans l'annexe** : la clé 5 de `ServerInfo` vit dans l'annexe du mode Serveur
   (version 6), là où le noyau garde `ServerInfo` ; pas de coffre version 5.
10. **Annexe version 6** : clé 10 `server_time` ; `PendingRequest` clé 11 `rules`.
11. **Type de compte inconnu** : un `account_kind` inconnu laisse `AccountPut` valide (avec ou
    sans `not_after_ms`) ; le poste dont le compte a un type inconnu refuse d'ouvrir
    (`PolicyUnreadable`).
12. **`unlock_methods`** : 1 à 16 éléments, triés, sans doublon ; un code inconnu est valide et
    ignoré à l'application.

Précisions du mainteneur (2026-12-04) :

13. **Signalement** : « signalé » se lit dans la clé 8 `alertes` de `OrgPolicyRead`
    (`api-locale.md` § 27.1, codes 1 à 4) et dans l'événement de journal `org_alert` ; la
    proposition de `Revoke` d'un compte échu s'appuie sur le drapeau `expiré` de
    `AccountKindList`.
14. **Codes d'erreur** : 201, 203 et 205 répondent aussi les codes du mode Serveur.
15. **Échéance prolongée** : à l'ouverture d'un coffre dont l'échéance est passée, le noyau,
    une fois le facteur vérifié, synchronise le seul casier de politique puis réévalue ; sinon
    une prolongation ne parviendrait jamais au poste (§ 1, « Échéance »).
16. **Fichier de `hirzla organisation proposer`** : texte, une section par type, lignes
    `clé = valeur`, parseur strict (`api-locale.md` § 27.5). Aucune dépendance.
17. **Refus du serveur sur le casier de politique** : un poste qui tient un rôle dans le
    casier épinglé garde le type, l'échéance et les règles lus dans sa réplique quand le
    serveur lui refuse ce casier (erreur 4). Le repli sur les règles du type prestataire (§ 1,
    décision 6) ne vaut que sans casier épinglé ou sans rôle dans la réplique : un refus n'est
    pas signé, et le serveur n'assouplit pas une politique (§ 5). Conséquence : un compte
    retiré du casier de politique, à qui le serveur ne sert plus le `Revoke`, garde la
    dernière politique reçue.
18. **Machine et quorum** : le contrôle local qui refuse `Owner` ou `Manager` à un compte
    machine vaut aussi pour le changement de rôle d'un `Owner` appliqué par quorum.

## Points ouverts

1. Épingler aussi le casier d'organisation (groupes), pour que `roles.md` dise vrai : hors de
   ce lot, à proposer dans un ADR.
2. Lot B : encodage de la contresignature d'`ApproverSet`, numéros et tests (avec l'ADR 0084).

## Vocabulaire

Inscrit dans `glossaire.md` le 2026-12-03.

| Français | Code | Sens |
| --- | --- | --- |
| Type de compte | `AccountKind` | Interne, prestataire ou machine ; signé par un propriétaire de l'organisation |
| Casier de politique | `PolicyLocker` | Casier sans secret où chaque compte est lecteur ; porte les types et la politique |
| Politique d'organisation | `OrgPolicy` | Règles imposées aux coffres rattachés, par type de compte |
| Échéance | `NotAfter` | Date après laquelle un compte prestataire ou machine n'ouvre plus de session |
| Appareil d'approbation | `ApproverDevice` | Appareil d'un membre qui donne l'accord avant un descellement |
| Liste d'approbation | `ApproverSet` | Appareils d'approbation d'un membre, ordonnés, signés par sa clé |
