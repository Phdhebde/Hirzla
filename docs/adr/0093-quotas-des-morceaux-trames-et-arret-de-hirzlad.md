# ADR 0093 — Quotas des morceaux, trames avant authentification, verrou et arrêt de `hirzlad`

- Statut : **accepté** (2026-12-23, par Claude, à qui le mainteneur a délégué les décisions
  techniques ; ticket HIR-30). La limite d'éléments par opération du point 6 et l'événement
  d'audit du point 7 avaient été décidés par le mainteneur le 2026-12-02
- Date : 2026-12-02
- Complété par : ADR 0100 (qui dépose un morceau, HIR-27), ADR 0101 (contenu scellé, HIR-33)

| Point | Décision du 2026-12-23 |
| --- | --- |
| 1. Quota des morceaux | Confirmé, avec deux changements : **1 Gio** par casier au lieu de 4, et un plafond de **4 Gio** pour tous les casiers réunis. Implémenté |
| 2. Trames avant `Auth` | Confirmé : 64 Kio, et 128 Kio sur le port d'administration |
| 3. Verrou du répertoire de données | Confirmé |
| 4. Retrait des morceaux | Option **B** (lié à une `Compact` stable), avec **D** en complément. À implémenter avec le transport des morceaux par les clients |
| 5. Arrêt sur `SIGTERM` | Option **D** : ne rien changer |
| 6. Budget d'éléments | Confirmé. Contenu scellé : 2^20 éléments (ADR 0101) |
| 7. File d'administration | Confirmé : 256 échecs et 256 autres événements |

## Contexte

Une revue de sécurité de `hirzlad` (tickets HIR-24, HIR-25, HIR-29 et HIR-31,
`docs/evaluation/revue-interne.md`, R12 à R20) relève sept défauts, puis deux autres à la
relecture du correctif du sixième (R19 et R20, point 6 de la décision) :

1. **Morceaux sans quota (R12).** `PutChunk` range chaque morceau de fichier joint dans le
   journal et en mémoire sans borne. Les quotas du § 11.8, point 6, de `sync-protocol.md`
   (`QUOTA_OPS`, `QUOTA_BYTES`) ne valent que pour les opérations. Un membre qui a un rôle
   de lecture (`Reader` compris) sur un seul casier choisit librement l'identifiant du
   fichier joint et le rang (jusqu'à 2^20 morceaux de 4 Mio chacun) : il épuise la mémoire
   et le disque. Le serveur redémarre alors scellé et attend le quorum des dépositaires.
2. **Morceaux jamais retirés (R13).** Rien ne retire un morceau. Le serveur est aveugle : il
   ne voit pas quelle opération scellée cite quel fichier joint.
3. **Trames avant authentification (R14).** Le port des appareils acceptait toute trame
   jusqu'à 16 Mio avant `Auth`. Avec 1 024 connexions non authentifiées (ADR 0051), cela fait
   environ 16 Gio de mémoire retenue.
4. **Aucun verrou sur le répertoire de données (R15).** Deux `hirzlad serve` sur le même
   `--data` ajouteraient tous deux à `records.log`, sous les mêmes rangs.
5. **Pas d'arrêt propre sur `SIGTERM` (R16).** Seul `hirzlad admin arreter` lève le drapeau
   d'arrêt. La bibliothèque standard n'a pas d'interface de signaux ; toute caisse de signaux
   apporte de l'`unsafe` et une dépendance, que `CLAUDE.md` demande de soumettre d'abord.

6. **Décodage d'une trame sans budget (R17).** `cbor::decode` construit une `Value` par
   élément (32 octets, plus la marge des vecteurs), puis la réencode pour vérifier la forme
   canonique. Les seules bornes étaient la profondeur (16) et 2^20 éléments par tableau ou
   map, rien sur le total. Mesuré sur une construction non optimisée : une trame de 15 Mio
   faite de tableaux de 2^20 entiers d'un octet (ou de tableaux vides imbriqués) est acceptée
   comme canonique par `Message::decode` et porte le processus à environ 1 Gio ; deux
   connexions, 1,9 Gio. Avant `Auth`, le plafond de 64 Kio du point 2 ferme la porte ; après,
   un appareil authentifié envoie des trames de 16 Mio, sur 32 connexions par source.
7. **File d'événements d'administration sans borne pendant le scellement (R18).** Tant que le
   noyau est scellé, `admin_event` met chaque événement d'administration dans une file en
   mémoire, écrite dans le journal d'audit au descellement, un événement synchronisé à la
   fois. Quiconque atteint le port d'administration, sans certificat client, fait échouer la
   poignée de main autant de fois qu'il veut : la file grandit sans fin et le descellement
   s'allonge d'autant.

Les défauts 1, 3, 4, 6 et 7 se corrigent sans toucher au format du coffre, au format
d'audit, à la suite cryptographique ni au modèle de rôles : ils sont implémentés (décision,
points 1, 2, 3, 6 et 7). Les défauts 2 et 5 demandent une décision (points 4 et 5) : ils ne
le sont pas. Le point 7 ajoute un événement au catalogue d'audit.

## Décision

### 1. Quota des morceaux par casier (implémenté)

- Le serveur compte, par casier, les octets scellés des morceaux qu'il garde (champ `box` de
  `PutChunk`, chaque morceau une seule fois). Au-delà de **1 Gio** par casier
  (`QUOTA_CHUNK_BYTES`), `PutChunk` est refusé avec le code 8. La première version de ce point
  disait 4 Gio.
- **Plafond global (2026-12-23).** Tous les casiers réunis, le serveur garde au plus **4 Gio**
  de morceaux (`QUOTA_CHUNK_BYTES_TOTAL`), même refus. Il les tient tous en mémoire, et tout
  membre peut créer des casiers : un quota par casier seul ne borne rien. 1 Gio par casier
  laisse la place à dix fichiers joints de la plus grande taille, et aucun casier ne prend à lui
  seul tout le plafond. Un membre qui crée quatre casiers peut encore le remplir : il bloque les
  nouveaux fichiers joints du serveur, pas les secrets, et le serveur ne tombe pas. Un quota
  par membre et des valeurs réglables attendront que les morceaux soient lus sur le disque au
  lieu d'être tenus en mémoire.
- Ce quota est **distinct** de celui du journal (`QUOTA_BYTES`, 4 Gio) : qui le remplit bloque
  les nouveaux fichiers joints du casier, pas les écritures de secrets.
- Le compte est reconstruit à chaque démarrage depuis les enregistrements `Chunk` du
  journal : un redémarrage ne le remet pas à zéro.
- Un morceau qui annonce un nombre total de morceaux différent de celui des morceaux déjà
  gardés du même fichier joint est refusé (code 1). Le nombre est lié à l'AAD du morceau
  (`format.md` § 8.4) : un poste honnête n'envoie jamais deux totaux.
- Aucun changement du format ni du protocole : le code 8 existe (§ 11.7).

### 2. Plafond de trame avant authentification (implémenté)

- Tant que l'`Auth` d'un appareil n'est pas acceptée, une trame qui annonce plus de
  **64 Kio** coupe la connexion dès l'arrivée de son préfixe de longueur, avant que le corps
  soit lu. Les messages permis alors sont `Hello`, `Auth`, `MailboxGet`, `MailboxPut` (paquet
  de 8 Kio au plus, ADR 0081), `Ping` et `Bye` ; le plus grand est `Auth` avec son
  `DeviceCert`, 13 883 octets mesurés (test
  `the_ceiling_before_auth_holds_an_auth_with_its_certificate`), d'où une marge de plus de 4.
- Après `Auth`, le plafond est celui du protocole, 16 Mio (§ 11.2).
- Port d'administration : **128 Kio** (le plus grand message est une part du sceau, 64 Kio au
  plus, ou les clés d'un membre).
- 1 024 connexions non authentifiées retiennent au plus 64 Mio, au lieu de 16 Gio.
- Le codec commun garde son comportement : `FrameBuffer` reçoit une limite réglable
  (`with_limit`, `set_limit`), 16 Mio par défaut ; le client du noyau n'est pas touché.

### 3. Verrou exclusif sur le répertoire de données (implémenté)

- `hirzlad serve` (pour toute la vie du processus, scellé ou non) et `hirzlad init` prennent un
  verrou consultatif exclusif sur le fichier vide `hirzlad.lock` du répertoire de données,
  par `std::fs::File::try_lock` (stable depuis Rust 1.89, la `rust-version` de l'espace de
  travail : rien à relever, aucune dépendance ajoutée).
- Un second processus est refusé avec une erreur de configuration (« the data directory is in
  use by another hirzlad process ») avant d'ouvrir les ports.
- Le système libère le verrou à la fin du processus, quelle qu'elle soit (arrêt, plantage,
  `SIGKILL`) : aucun verrou périmé à effacer à la main.
- `Running::stop` et `Running::wait` attendent aussi la fin des connexions : le verrou n'est
  rendu qu'une fois que plus rien ne touche le répertoire.

### 4. Retrait des morceaux (décidé : B, avec D ; à implémenter)

Le serveur ne sait pas quels fichiers joints sont encore cités : la référence
(`AttachmentRef`) est dans une version scellée d'un secret. Toute règle de retrait est donc
une décision du protocole. Options :

| Option | Ce que fait le serveur | Effet sur la règle du serveur aveugle | Format et protocole |
| --- | --- | --- | --- |
| A. Message de retrait signé par un rédacteur | Sur un nouveau message `DeleteAttachment` `{locker, attachment_id, sig}` signé par un appareil `Editor` ou plus (droit vérifié dans sa vue du casier), il retire les morceaux, éventuellement après un délai de grâce | Il apprend quel fichier joint est retiré et quand (il voyait déjà les accès, § 12). Il ne peut pas vérifier qu'aucune version conservée ne le cite encore : un rédacteur malveillant ou un poste en retard efface un fichier encore utile (restauration d'une ancienne version, poste hors ligne qui n'a pas encore lu le fichier) | Nouveau type de message et nouveau domaine de signature dans `hirzla-crypto` (ADR) ; ajout compatible dans la version 1 du protocole, comme les messages 35 à 38 et 50 à 53 |
| B. Retrait lié à la compaction stable | La `Compact` porte, en clair, la liste des fichiers joints que plus aucune opération conservée ne cite après l'élagage. Quand la `Compact` devient stable (§ 10.2, ADR 0040), le serveur retire ces morceaux, puis les efface à la réécriture suivante du journal | Il apprend quels fichiers joints deviennent inutiles, rien d'autre. Il n'exécute que ce qu'une opération de contrôle signée, vérifiée par chaque poste (§ 10.2, étape 3) et accusée par tous les appareils attendus a décidé | Nouveau champ du corps de contrôle `Compact` : changement de format (`format.md`, `sync-protocol.md` § 7.2 et § 10) avec numéro de version ; les postes doivent vérifier la liste comme ils vérifient `prune` |
| C. Rétention par âge | Il efface les morceaux plus vieux que N jours, ou non lus depuis N jours | Aucun apprentissage de plus, mais il efface des fichiers encore cités : perte de données, sauf si les postes « renouvellent » les fichiers qu'ils gardent (bail), ce qui révèle en plus quels fichiers chaque poste garde | Sans bail : aucun changement, mais inacceptable. Avec bail : nouveau message |
| D. Fichiers joints incomplets | Il efface les morceaux d'un fichier joint resté incomplet (moins de morceaux que le total annoncé) au-delà de N jours | Aucun apprentissage de plus : il voit déjà le total et les rangs | Aucun changement ; ne règle que les envois abandonnés, pas les fichiers retirés d'un secret |

**Recommandation** : B comme règle, avec D en complément immédiat (sans changement de format).
B réutilise la seule décision collective que le serveur sait déjà suivre sans rien lire (la
stabilité d'une `Compact`), garde le serveur aveugle et ne laisse aucun appareil seul décider
d'un effacement. A est plus simple à coder mais donne à un seul rédacteur le pouvoir d'effacer
un fichier qu'une version conservée cite encore. C est écarté sans bail.

**Décision (2026-12-23) : B, avec D.** Rien n'est codé maintenant, pour deux raisons :

- aucun client n'envoie encore de morceaux par le serveur : il n'y a rien à retirer ;
- la liste portée par la `Compact` est un champ du corps de contrôle en clair. Un poste qui ne
  le connaît pas rejette la `Compact`, et son état diverge de celui des autres. Le champ doit
  donc arriver avec le lot qui fait envoyer les morceaux par les clients, dans la même version
  du protocole.

Ce lot ne doit pas être livré sans ce retrait (HIR-77). D (envois incomplets) y entre aussi : elle
demande la date de réception de chaque morceau, que `records.log` ne garde pas encore.

En attendant, les quotas du point 1 bornent la croissance : 1 Gio de morceaux par casier et
4 Gio en tout, même si aucun n'est jamais retiré.

### 5. Arrêt sur `SIGTERM` (décidé : ne rien changer)

Aujourd'hui, `SIGTERM` (et `SIGINT`) arrête le processus aussitôt. Ce n'est pas une perte :
chaque enregistrement de `records.log` et chaque événement du journal d'audit est écrit et
`fsync` avant la réponse ; un dernier enregistrement déchiré est coupé à l'ouverture ; une
réécriture du journal interrompue laisse l'ancien intact ; le verrou du point 3 est rendu par
le système ; un poste coupé au milieu d'une demande la renvoie (toutes les demandes sont
idempotentes, § 11.6). Le journal d'audit n'a pas d'événement d'arrêt : le démarrage suivant
écrit `log_resumed`, comme après `hirzlad admin arreter`.

| Option | Effet | Coût |
| --- | --- | --- |
| A. `signal-hook` | `SIGTERM` lève le drapeau d'arrêt ; les connexions finissent leur demande | Nouvelle dépendance avec de l'`unsafe` (gestionnaire de signal), hors de `hirzla-keystore` : contraire à la règle 6 sans exception écrite |
| B. `rustix` (ou `libc`) et `sigwait` sur un fil dédié | Même effet, sans gestionnaire asynchrone | Même objection : dépendance système, `unsafe` ou surface FFI à évaluer |
| C. systemd `ExecStop=hirzlad admin arreter …` | Arrêt propre par le port d'administration | Le certificat et la clé d'un administrateur doivent rester sur l'hôte du serveur, lisibles par le service : affaiblit la séparation de l'administration (ADR 0028, point 6) |
| D. Laisser tel quel | Arrêt immédiat, sans perte (voir ci-dessus) | Une demande en cours n'a pas de réponse ; le poste la renvoie |

**Décision (2026-12-23)** : D. L'arrêt immédiat ne perd rien et n'ajoute ni dépendance ni
`unsafe`. Le guide le dit (`guide-agd.md` § 5.3) et garde `hirzlad admin arreter` pour un
arrêt propre. À reconsidérer si le catalogue d'événements gagne un événement d'arrêt signé, qui
demanderait l'option B avec une exception écrite à la règle 6.

### 6. Budget d'éléments par trame (implémenté)

- Une trame du protocole se décode en un nombre borné d'**éléments CBOR** : chaque entier,
  chaîne, booléen, `null`, tableau et map compte pour un, une entrée de map pour deux (clé et
  valeur). C'est une limite du protocole sur les trames (`sync-protocol.md` § 11.2), comme
  leur taille.
- Les éléments sont comptés **pendant** la lecture, et un tableau ou une map qui annonce plus
  d'éléments qu'il n'en reste au budget est refusé dès son en-tête, avant toute allocation
  pour lui : une trame au-delà est refusée sans que sa valeur soit construite (test
  `a_large_input_over_the_budget_is_refused_quickly`, trame de 15 Mio refusée dès le premier
  en-tête).
- Deux budgets, selon le sens :

  | Sens | Constante | Budget | Plus grand message légitime |
  | --- | --- | --- | --- |
  | Vers le serveur (appareil, administrateur) | `MAX_ITEMS_TO_SERVER` | 2^19 = 524 288 | `Subscribe` de 65 536 casiers : 327 689 éléments (marge 1,6). `Push` (64 opérations en chaînes d'octets) : moins de 100 ; administration : trames de 128 Kio |
  | Du serveur vers l'appareil | `MAX_ITEMS_FROM_SERVER` | `MAX_FRAME / 3` = 5 592 405 | `AuthOk` qui remplit une trame : un `LockerCursor` fait au moins 23 octets pour 7 éléments, donc au plus 5,1 millions d'éléments dans 16 Mio. `Ops` (1 000 éléments, 17 au plus chacun) : moins de 20 000 ; `KeyLogEntries` (10 000 entrées en chaînes d'octets) : environ 10 000 ; `MemberKeysResult` (1 024 certificats et 1 024 révocations) : quelques dizaines de milliers |

  Le budget du sens serveur vers appareil ne refuse donc aucune réponse que le serveur peut
  envoyer : la taille de trame limite déjà `AuthOk` en dessous de lui. Un budget unique de
  2^19 aurait refusé un `AuthOk` de plus de 74 000 casiers, qu'un serveur honnête envoie si
  d'autres membres ajoutent quelqu'un à autant de casiers.
- Pire cas mesuré (construction non optimisée, empreinte mémoire maximale du processus, la
  trame de 16 Mio comprise) :

  | Lecteur | Forme la plus coûteuse trouvée | Mémoire |
  | --- | --- | --- |
  | Serveur, `MAX_ITEMS_TO_SERVER` | map de 131 000 entrées dont chaque valeur est une map d'une chaîne de 118 octets | environ 115 Mo (114 196 984 octets) |
  | Serveur, autres formes | 524 000 entiers : 21 Mo ; map de 262 000 entiers : 45 Mo ; une chaîne de 16 Mio : 68 Mo | |
  | Appareil, `MAX_ITEMS_FROM_SERVER` | six maps de 466 000 entrées | environ 270 Mo |
  | Avant le budget | tableaux de 2^20 entiers d'un octet, 15 Mio | environ 1 Gio |

  Pour un appareil authentifié avec 32 connexions par source, cela fait au plus environ
  3,7 Go au lieu de 32 Gio. Le reste du coût tient à la taille de trame (la trame, la copie
  des chaînes dans la valeur, le réencodage canonique : environ quatre fois la trame, même
  pour une seule chaîne de 16 Mio) ; le réduire demanderait des trames plus petites ou moins
  de connexions par source (ADR 0051), pas un budget d'éléments.
- **Vérification canonique des maps.** `write_value` encode chaque clé et chaque valeur d'une
  map dans son propre tampon, puis trie. Avec le budget, ce coût est borné : une map de
  262 000 entrées (le maximum sous 2^19) coûte 45 Mo contre 21 Mo pour un tableau du même
  nombre d'éléments, et le tri porte sur au plus 2^18 paires. Ce n'est plus un problème de
  mémoire ; le réécrire (comparaison en flux sans réencodage) n'est pas fait.
- Le format du coffre ne change pas : `cbor::decode` garde son comportement (aucun budget),
  pour tous ses appelants. Le budget passe par une nouvelle entrée, `cbor::decode_bounded`,
  utilisée seulement sur le chemin réseau (`Message::decode`, `read_message`,
  `FrameBuffer::next_message`).
- `Message::decode` ne copie plus le corps du message : il le sort de la valeur décodée, ce
  qui évite de doubler la mémoire tenue.
- **Limite d'éléments par opération (R19, décidé par le mainteneur le 2026-12-02,
  implémenté).** Le budget des trames compte une opération d'un `Push` pour un seul élément,
  une chaîne d'octets. Le serveur la décodait ensuite avec `Operation::decode` sans budget
  (`check_and_store`, étape 1, avant tout contrôle d'accès), sous le verrou du noyau ; les
  appareils du casier la décodent de même quand ils la reçoivent. 4 Mio d'entiers d'un octet
  font 4,2 millions d'éléments, de l'ordre de 130 à 200 Mo (estimation à la lecture du code,
  non mesurée). Une opération se décode désormais en au plus **2^19 éléments**
  (`MAX_OPERATION_ITEMS`), règle du format (`format.md` § 7.1) appliquée dans
  `Operation::decode`, donc par le serveur et par les appareils. Le pire cas tombe vers
  30 Mo (estimation).
  - Plus grandes opérations légitimes, mesurées (test
    `the_largest_control_bodies_fit_the_item_budget_of_an_operation`) : `Compact` et
    `QuarantineAccept` de 65 536 identifiants, 65 573 éléments ; `QuarantineReject`, 65 575 ;
    `Rotate` de 2 000 enveloppes et 4 096 époques enveloppées (3,96 Mio), 63 095 ;
    `EnvelopeAdd` de 2 200 enveloppes (3,97 Mio), 19 837. La limite laisse une marge de 8.
  - `FORMAT_VERSION` ne change pas : aucun appareil n'a pu écrire une opération au-delà de
    la limite, donc aucun coffre ni journal existant n'est refusé.
- **Contenu scellé d'une opération (R20, décidé le 2026-12-23, implémenté).** Une fois
  descellé, le contenu (`SealedPayload`, jusqu'à 4 Mio) était décodé sans budget par chaque
  appareil du casier : environ 170 Mo mesurés pour la pire forme. La limite de 2^19 ne convient
  pas : le passé causal d'une `Compact` qui remplit une opération atteint 546 381 éléments
  (mesuré). Le contenu scellé a sa propre limite, 2^20 éléments : ADR 0101.

### 7. File bornée des événements d'administration pendant le scellement (implémenté)

- Tant que le serveur est scellé, la file garde au plus **256** `admin_login_failed`
  (`MAX_SEALED_FAILED_LOGINS`) et **256** autres événements (`MAX_SEALED_OTHER_EVENTS`, des
  `admin_login`, qui exigent un certificat de l'autorité d'administration) : 512 en tout.
  Deux bornes séparées, pour qu'un flot d'échecs ne chasse pas les connexions des
  dépositaires : un sceau a 255 parts au plus, donc 256 couvre une connexion de chacun.
- Au-delà, l'événement est abandonné et compté. Au descellement, les événements gardés sont
  écrits dans l'ordre, puis, si la file a débordé, un événement `admin_events_dropped` porte
  le nombre d'événements abandonnés.
- Le descellement écrit et synchronise au plus 513 événements, quelle que soit la durée du
  scellement : moins d'une seconde à quelques secondes selon le disque.
- La file tient au plus 512 événements de quelques dizaines d'octets.
- **Événement d'audit pour la perte (décidé).** Aucun événement du catalogue ne pouvait
  porter « N événements d'administration non enregistrés pendant le scellement » :
  `log_resumed` compte les entrées non couvertes du journal, pas des événements jamais
  écrits. Le catalogue gagne `admin_events_dropped`, code 45 (`evenements.md` § 4.5), origine
  serveur, gravité avertissement, champ 2 `count` : `Count`. La perte est ainsi inscrite dans
  le journal signé ; le serveur n'écrit rien d'autre sur sa sortie.
- **Version du fichier de journal.** Elle reste 1, comme pour l'ajout de la méthode
  `android_keystore` (ADR 0080) : le code 45 sort de la plage réservée, l'encodage des entrées
  ne change pas. Un vérificateur antérieur refuse un journal qui contient cet événement (code
  inconnu, `evenements.md` § 6.1) : il faut le `hirzla-audit-verify` de la même version que
  le serveur. Un journal sans débordement reste lisible par les deux.

## Conséquences

- Un membre ne peut plus remplir le serveur par des morceaux : au plus 1 Gio par casier et
  4 Gio en tout, sans bloquer les écritures de secrets. Un lecteur n'en dépose plus aucun
  (ADR 0100).
- Les opérations n'ont pas de plafond global : un membre qui crée beaucoup de casiers garde de
  quoi consommer davantage. Un quota par membre reste à faire (« quotas réglables », ADR 0028,
  point 11).
- Les bornes du décodeur de `PutChunk` sont celles du format depuis l'ADR 0100 (101 morceaux,
  1 Mio de contenu bourré par morceau).
- Un appareil qui envoie un `Auth` de plus de 64 Kio est coupé : impossible avec les clés
  actuelles ; une suite future plus lourde devra relever le plafond (constante
  `PREAUTH_MAX_FRAME`).
- Un second `hirzlad` sur le même répertoire refuse de démarrer, y compris en tests ; un
  répertoire de données ne se partage pas entre nœuds (la réplication passe par l'ADR 0029).
- Le verrou est consultatif : un outil tiers qui écrit dans le répertoire sans le prendre
  n'est pas arrêté. Sous Windows, `hirzlad.lock` est illisible par un autre processus tant que
  le serveur tourne ; il est toujours vide.
- Un appareil authentifié ne fait plus construire au serveur plus de 2^19 éléments par trame ;
  un serveur hostile, pas plus de `MAX_FRAME / 3` à un appareil. Aucun message légitime n'est
  refusé : chaque type a déjà une borne par tableau qui le tient sous le budget. Le contenu
  des opérations d'un `Push`, décodé ensuite, a sa propre limite : 2^19 éléments par
  opération, pour le serveur comme pour les appareils (point 6, R19). Le contenu scellé,
  que seuls les appareils décodent, a la sienne : 2^20 (R20, ADR 0101).
- Pendant le scellement, des échecs de connexion d'administration au-delà de 256 ne sont plus
  journalisés un à un : le journal signé en porte le nombre (`admin_events_dropped`), pas
  l'adresse source de chacun. Les connexions réussies restent journalisées jusqu'à 256.
- Un journal du serveur qui contient `admin_events_dropped` demande un vérificateur de cette
  version ou d'une version ultérieure.
- Tests : `apps/server/tests/limits.rs`
  (`attachment_chunks_are_bounded_per_locker_and_counted_again_at_restart`,
  `a_large_frame_before_auth_cuts_the_connection`,
  `the_ceiling_before_auth_holds_an_auth_with_its_certificate`,
  `a_data_directory_serves_one_process_at_a_time`), test unitaire
  `a_data_directory_in_use_is_refused_until_released` (`store.rs`),
  `a_frame_above_the_buffer_limit_is_refused_from_its_prefix` (`hirzla-sync`) ;
  point 6 : `the_item_budget_counts_every_item`,
  `a_container_beyond_the_budget_is_refused_before_its_items_are_read`,
  `a_large_input_over_the_budget_is_refused_quickly`,
  `the_budget_admits_exactly_the_items_of_a_value` (`hirzla-vault`),
  `a_frame_over_the_item_budget_is_refused_before_it_is_built`,
  `the_largest_legitimate_messages_fit_the_item_budgets` (`hirzla-sync`),
  `an_operation_over_the_item_budget_is_refused` (`hirzla-vault`),
  `the_largest_control_bodies_fit_the_item_budget_of_an_operation` (`hirzla-access`), cible de fuzz
  `decode_sync_message` (les deux budgets et `FrameBuffer`) ; point 7 :
  `the_sealed_queue_is_bounded_and_counts_what_it_drops` (`apps/server/src/net.rs`).

## Alternatives écartées

- **Budget d'éléments dans `cbor::decode` lui-même** : changerait ce que le format du coffre
  accepte (un fichier local peut légitimement dépasser 2^19 éléments). Le budget reste propre
  au réseau.
- **Budget unique dans les deux sens** : 2^19 refuserait un `AuthOk` légitime de plus de
  74 000 casiers ; 5,6 millions laisserait au serveur un coût de 270 Mo par trame.
- **Compter après le décodage** : la mémoire serait déjà prise.
- **File d'administration sans borne mais sans synchronisation par événement** : réduit la
  durée du descellement, pas la mémoire.
- **Une seule borne pour toute la file** : un flot d'échecs la remplirait avant que les
  dépositaires se connectent, et leurs `admin_login` seraient perdus.

- **Compter les morceaux dans le quota du journal** (`QUOTA_BYTES`) : plus simple, mais un
  `Reader` qui remplit le quota empêche les rédacteurs d'écrire des secrets.
- **Réserver `PutChunk` aux rédacteurs** : écarté ici parce que c'est un changement du modèle
  de rôles vu par le serveur, à trancher à part. Décidé depuis par l'ADR 0100.
- **Plafond de trame unique abaissé pour tout le monde** : une opération de 4 Mio, un `Push`
  (16 Mio au total) ou une réponse `Ops` ont besoin du plafond du § 11.2.
- **Verrou par caisse externe (`fs2`, `fd-lock`, `libc`)** : la bibliothèque standard le
  fournit depuis Rust 1.89.
- **Fichier PID** : ne résiste pas à un plantage (fichier périmé) et ne garantit rien entre
  deux démarrages simultanés.
