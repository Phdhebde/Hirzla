# ADR 0089 — Effacement d'un appareil révoqué

- Statut : proposé
- Date : 2026-12-01

## Contexte

Un membre qui perd son téléphone, ou se le fait voler, le révoque depuis un appareil de
certification (ADR 0059, ADR 0066), en le retrouvant dans « Vos appareils » (`MemberDevices`,
`docs/api-locale.md` § 15.11). La révocation fait trois choses :

1. le serveur refuse désormais les sessions de l'appareil (code 3 à `Auth`) ;
2. la clé de chaque casier où il figurait tourne : il ne peut pas déchiffrer ce qui est écrit
   ensuite ;
3. la révocation, signée par la clé de membre, est inscrite au registre des clés (entrée
   kind 3, `transparence.md` § 5.1).

Elle n'efface rien sur l'appareil. Constaté pendant le test de bout en bout du 2026-12-01 :
après la révocation du Pixel « Essai », la synchronisation est refusée, mais tous les secrets
des casiers partagés restent lisibles sur le téléphone, coffre ouvert.

Ce que la copie locale oppose aujourd'hui à un voleur :

- le coffre est chiffré ; il faut l'ouvrir avec le mot de passe maître, ou avec l'empreinte,
  qui passe par une clé gardée dans la puce StrongBox du téléphone. Cette puce est conçue pour
  résister à l'extraction de ses clés ; une attaque matérielle sur la puce, un défaut de
  celle-ci ou un mot de passe maître faible restent des risques ;
- le coffre lié au poste (ADR 0087) rend la copie du fichier inexploitable hors du téléphone
  sans la puce ; il n'est pas encore proposé par l'interface ;
- un téléphone volé **déverrouillé**, coffre ouvert, ne lui oppose rien : c'est le cas du test.

Trois contraintes cadrent toute réponse :

- **Le serveur est aveugle** (règle 3) et ne peut rien effacer lui-même : la copie est sur
  l'appareil.
- **Aucun canal ne réveille un téléphone** (ADR 0080, règle 7 : pas de Firebase). L'appareil
  ne l'apprend qu'en se connectant.
- **Le refus du serveur ne dit pas pourquoi.** Le code 3 sert aussi bien à un appareil
  inconnu, révoqué ou mal configuré (`sync-protocol.md` § 11.7 : « aucun détail
  exploitable »). Effacer sur ce seul refus donnerait à un serveur malveillant, ou à une
  panne, le pouvoir de faire effacer les données d'un appareil légitime.

## Décision proposée

Un appareil révoqué efface de lui-même le coffre concerné **quand, et seulement quand, il a
vérifié sa propre révocation signée par la clé de membre**. C'est une mesure coopérative :
elle réduit l'exposition dans le cas courant (téléphone volé allumé, qui se reconnecte), elle
ne remplace pas le changement des mots de passe exposés.

### 1. Déclencheur : la révocation vérifiée, jamais un simple refus

La preuve est la `DeviceRevocation` de l'appareil (`format.md` § 3.6), signée par la clé
hybride du membre. L'appareil détient la clé **publique** du membre dans son coffre ; il
vérifie la signature et que la révocation porte bien sur lui (`member`, `device`).

- Le serveur ne détient pas la clé privée du membre : il ne peut pas fabriquer une révocation.
  Il peut **la retenir** ; l'appareil n'efface alors rien, comme aujourd'hui. L'erreur
  possible va dans le sens de la conservation, jamais de la perte.
- Un refus sans révocation vérifiable (code 3 seul, réseau coupé, réponse mal formée) ne
  déclenche rien : le message actuel s'affiche (« Le serveur refuse cet appareil… »).

### 2. Remise de la révocation à l'appareil révoqué (protocole)

À `Auth`, quand l'appareil présenté est révoqué au registre, le serveur vérifie d'abord la
signature de l'appareil sur la transcription (preuve qu'il détient la clé de l'appareil), puis
répond un nouveau message au lieu du code 3 :

| Type | Nom | Sens | Contenu |
| --- | --- | --- | --- |
| à fixer (bloc 70) | `DeviceRevokedNotice` | S → P | `{1: revocation (DeviceRevocation)}` |

et ferme la session. Seul l'appareil révoqué, qui prouve détenir sa clé, reçoit sa propre
révocation ; un tiers qui ne présente qu'un identifiant d'appareil reçoit toujours le code 3.
La révocation est déjà publique pour les membres (registre de transparence) : la remettre à
l'appareil concerné n'apprend rien de nouveau à personne. Un serveur antérieur continue de
répondre le code 3 : rien n'est effacé.

Changement de `sync-protocol.md` § 11 (nouveau type) et de `transparence.md` § 4 ; numéro de
version du protocole à relever.

### 3. Ce qui est effacé

Pour le seul coffre révoqué (les autres coffres de l'appareil, ADR 0085, ne sont pas touchés) :

- le fichier du coffre, son annexe du mode Serveur et ses sauvegardes locales ;
- la clé matérielle du coffre (StrongBox, Secure Enclave, TPM), et le cas échéant celle du
  coffre lié au poste (ADR 0087) ;
- son entrée au registre des coffres de l'appareil.

L'effacement ne demande pas de déchiffrer : il porte sur les fichiers et les clés. Il est fait
par le noyau, avant toute réponse à l'interface, puis l'interface affiche « Cet appareil a été
révoqué depuis un autre de vos appareils. Son coffre a été effacé. » Le journal du noyau
inscrit `event=revoked_erased` (sans identifiant de secret).

Point à trancher (§ Points ouverts, 1) : effacer tout le coffre, casier personnel de
l'appareil compris, ou seulement les casiers partagés.

### 4. Quand l'appareil le découvre

À chaque `Auth` : synchronisation manuelle ou automatique, coffre ouvert. Un coffre verrouillé
ne se connecte pas ; il est effacé à sa prochaine ouverture suivie d'une synchronisation. Un
voleur qui garde l'appareil hors ligne, ou qui utilise un client modifié, n'est pas concerné :
d'où le caractère coopératif de la mesure, et la liste des secrets à changer proposée au membre
après chaque révocation (`MemberDevices`, champ 7).

### 5. Tous les clients

Android d'abord (cas du téléphone volé), puis le poste et la ligne de commande avec le même
noyau. L'extension et l'hôte natif n'ont pas de coffre propre.

## Conséquences

- Un téléphone volé allumé, qui se reconnecte une fois, perd sa copie des secrets ; le voleur
  ne garde que ce qu'il a lu ou copié avant.
- Un serveur malveillant ou défaillant ne peut pas déclencher d'effacement ; il peut seulement
  l'empêcher (en retenant la révocation), ce qui revient à l'état actuel.
- Une révocation par erreur efface un appareil légitime. La révocation est déjà définitive
  (l'appareil ne peut plus se synchroniser) ; l'effacement rend aussi définitive la perte de ce
  qui n'existait que sur lui (casier personnel de l'appareil, si on l'efface). La confirmation
  de « Révoquer » doit le dire.
- Nouveau message de protocole : tests de bout en bout (appareil révoqué effacé ; serveur qui
  retient la révocation : rien n'est effacé ; révocation d'un autre appareil ou mal signée :
  rien n'est effacé ; serveur antérieur : code 3, rien n'est effacé), tests négatifs du
  décodage, entrée au journal.
- Dossier CSPN : la mesure est décrite comme coopérative, avec ses limites (§ 4), sans la
  présenter comme un effacement garanti.

## Alternatives écartées

- **Effacer sur tout refus `Auth` (code 3)** : un serveur malveillant ou une panne ferait
  effacer des appareils légitimes ; le code 3 ne distingue pas la révocation (§ 11.7).
- **Garder à l'appareil révoqué la lecture du registre** (`GetKeyLog`, `GetKeyLogObject`) pour
  qu'il y cherche sa révocation : élargit ce qu'un appareil révoqué peut faire auprès du
  serveur, pour le même résultat que le § 2.
- **Effacement poussé par le serveur** (notification) : aucun canal sans service tiers
  (ADR 0080) ; et un ordre du serveur n'est pas une preuve.
- **Effacement après une durée sans synchronisation** (« homme mort ») : efface un appareil
  légitime resté hors ligne (voyage, réseau isolé, règle 7).
- **Ne rien faire** : laisse le cas le plus courant, téléphone volé allumé, sans réponse ; la
  liste des secrets à changer reste nécessaire mais ne retire rien de l'appareil.

## Points ouverts

1. **Périmètre** : tout le coffre révoqué (recommandé : l'appareil est présumé compromis, et
   son casier personnel est lisible par le voleur comme le reste), ou seulement les casiers
   partagés.
2. **Numéro du message** et relèvement de la version du protocole (`sync-protocol.md` § 11).
3. **Poste et ligne de commande** : même règle dès le premier lot, ou Android seul d'abord.
4. **Texte de la confirmation de « Révoquer »** : mentionner l'effacement à la prochaine
   connexion, et son caractère non garanti.

## Vocabulaire proposé

- « Effacement à la révocation » (*revocation erase*) : ce mécanisme.
- « Avis de révocation » (`DeviceRevokedNotice`) : le message du § 2.
