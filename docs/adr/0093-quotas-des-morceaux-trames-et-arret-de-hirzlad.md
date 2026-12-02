# ADR 0093 — Quotas des morceaux, trames avant authentification, verrou et arrêt de `hirzlad`

- Statut : proposé (points 1 à 3 implémentés, à confirmer par le mainteneur ; points 4 et 5
  à trancher)
- Date : 2026-12-02

## Contexte

Une revue de sécurité de `hirzlad` (ticket HIR-24, `docs/evaluation/revue-interne.md`,
R12 à R16) relève cinq défauts :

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

Les points 1, 3 et 4 se corrigent sans toucher au format, au protocole, à la suite
cryptographique ni au modèle de rôles : ils sont implémentés. Les points 2 et 5 demandent une
décision : ils ne le sont pas.

## Décision

### 1. Quota des morceaux par casier (implémenté)

- Le serveur compte, par casier, les octets scellés des morceaux qu'il garde (champ `box` de
  `PutChunk`, chaque morceau une seule fois). Au-delà de **4 Gio** par casier
  (`QUOTA_CHUNK_BYTES`), `PutChunk` est refusé avec le code 8.
- Ce quota est **distinct** de celui du journal (`QUOTA_BYTES`, 4 Gio) : un lecteur qui le
  remplit bloque les nouveaux fichiers joints du casier, pas les écritures de secrets.
  Un quota commun aurait permis à un `Reader` d'empêcher les `Editor` d'écrire.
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

### 4. Retrait des morceaux (à trancher)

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

En attendant, le quota du point 1 borne la croissance : un casier ne garde pas plus de 4 Gio
de morceaux, même si aucun n'est jamais retiré.

### 5. Arrêt sur `SIGTERM` (à trancher)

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

**Recommandation** : D. L'arrêt immédiat ne perd rien et n'ajoute ni dépendance ni
`unsafe`. Le guide le dit (`guide-agd.md` § 5.3) et garde `hirzlad admin arreter` pour un
arrêt propre. À reconsidérer si le catalogue d'événements gagne un événement d'arrêt signé, qui
demanderait l'option B avec une exception écrite à la règle 6.

## Conséquences

- Un lecteur d'un casier ne peut plus remplir le serveur par des morceaux : il en range au
  plus 4 Gio par casier où il lit, et ne bloque pas les écritures de secrets.
- Le quota est par casier : un membre qui crée beaucoup de casiers garde de quoi consommer
  davantage, comme pour les opérations aujourd'hui. Un quota par membre ou global est un
  reste à faire (« quotas réglables », ADR 0028, point 11).
- Les bornes du décodeur de `PutChunk` restent celles du protocole (2^20 morceaux, 4 Mio par
  morceau), plus larges que celles du format (100 Mio par fichier joint, morceaux de 1 Mio,
  `format.md` § 8.4). Les resserrer est un changement du protocole, laissé à l'option B.
- Un appareil qui envoie un `Auth` de plus de 64 Kio est coupé : impossible avec les clés
  actuelles ; une suite future plus lourde devra relever le plafond (constante
  `PREAUTH_MAX_FRAME`).
- Un second `hirzlad` sur le même répertoire refuse de démarrer, y compris en tests ; un
  répertoire de données ne se partage pas entre nœuds (la réplication passe par l'ADR 0029).
- Le verrou est consultatif : un outil tiers qui écrit dans le répertoire sans le prendre
  n'est pas arrêté. Sous Windows, `hirzlad.lock` est illisible par un autre processus tant que
  le serveur tourne ; il est toujours vide.
- Tests : `apps/server/tests/limits.rs`
  (`attachment_chunks_are_bounded_per_locker_and_counted_again_at_restart`,
  `a_large_frame_before_auth_cuts_the_connection`,
  `the_ceiling_before_auth_holds_an_auth_with_its_certificate`,
  `a_data_directory_serves_one_process_at_a_time`), test unitaire
  `a_data_directory_in_use_is_refused_until_released` (`store.rs`),
  `a_frame_above_the_buffer_limit_is_refused_from_its_prefix` (`hirzla-sync`).

## Alternatives écartées

- **Compter les morceaux dans le quota du journal** (`QUOTA_BYTES`) : plus simple, mais un
  `Reader` qui remplit le quota empêche les rédacteurs d'écrire des secrets.
- **Réserver `PutChunk` aux rédacteurs** : un `Reader` n'a pas à ajouter de fichier joint, mais
  c'est un changement du modèle de rôles vu par le serveur, à trancher à part (`CLAUDE.md`,
  « Quand t'arrêter et demander »).
- **Plafond de trame unique abaissé pour tout le monde** : une opération de 4 Mio, un `Push`
  (16 Mio au total) ou une réponse `Ops` ont besoin du plafond du § 11.2.
- **Verrou par caisse externe (`fs2`, `fd-lock`, `libc`)** : la bibliothèque standard le
  fournit depuis Rust 1.89.
- **Fichier PID** : ne résiste pas à un plantage (fichier périmé) et ne garantit rien entre
  deux démarrages simultanés.
