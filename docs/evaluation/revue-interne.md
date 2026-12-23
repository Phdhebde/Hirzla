# Revue de sécurité interne — 2026-11-15

Passe sur le code de `dev` (commit `ae0512c`) contre les règles non négociables de
`CLAUDE.md`, en préparation de la CSPN. Ce n'est pas un audit externe : c'est ce qu'un
évaluateur trouverait en premier, et ce qu'il faut corriger ou déclarer avant le dépôt.

Gravités : **Élevée** (exploitable, à corriger avant le dépôt) ; **Moyenne** (affaiblit une
fonction de sécurité ou une hypothèse de la cible) ; **Faible** (défense en profondeur,
hygiène) ; **Info** (écart de documentation, rien à corriger dans le code).

## 1. Méthode

| Règle | Vérification | Résultat |
| --- | --- | --- |
| 6. `unsafe` seulement dans `hirzla-keystore`, justifié | `grep` de `unsafe` sur tout le dépôt ; décompte des blocs et des `// SAFETY:` par fichier ; `unsafe_code = "deny"` dans l'espace de travail et `#![forbid(unsafe_code)]` à chaque racine (test `tests/unsafe_policy.rs`) | Conforme : aucun `unsafe` hors de `hirzla-keystore` ; chaque bloc y porte son `// SAFETY:` |
| Erreurs : pas d'`unwrap`/`expect` hors tests | Lints `clippy::unwrap_used`, `expect_used`, `panic` à `deny` pour tout l'espace de travail ; inventaire des `#[allow]` | Conforme : toutes les exceptions sont dans des modules `#[cfg(test)]`, des aides de test (`test_support`, `testing`, fonctionnalité `test-support`) ou le script de construction de l'application (`build.rs`, panique de compilation) |
| 5. Secrets typés, jamais dans un `Debug`, une erreur, un journal | Recherche des champs `String`/`Vec<u8>` porteurs de secrets ; analyse des `#[derive(Debug)]` sur des types à champs `Zeroizing` ; lecture des `#[error(...)]` interpolés ; lecture des événements du journal du noyau | Deux écarts corrigés (C1, C2) ; journal du noyau fait d'événements typés sans donnée ; messages d'erreur sans donnée secrète ; essai réel : aucun secret ni titre dans `core.log` |
| Temps constant | Recherche des comparaisons `==`/`!=` sur étiquettes, empreintes, mots de passe | Conforme sur le fond : comparaisons de secrets par `hirzla_crypto::util::constant_time_eq` (AWS-LC) ; écart de libellé avec `CLAUDE.md` (R5) |
| 7. Aucun appel réseau non configuré | Recherche de `TcpStream`, résolutions de noms, clients HTTP, URL dans l'interface et la configuration Tauri | Conforme : une seule connexion sortante, vers le serveur rattaché (`hirzla_sync::net::client`) ; `hirzlad` n'en ouvre aucune (test `no_outbound_connection` sous `strace`) ; CSP de l'application limitée à l'IPC |
| Fichiers orphelins, dépendances inutiles | Comparaison des fichiers suivis avec les modules déclarés ; avertissements de Cargo | Un fichier orphelin (C3), une dépendance inutile (C4) |
| Décodeurs exposés | Inventaire des décodeurs de données externes et des cibles de fuzzing | Onze cibles ajoutées (`interfaces.md` § 5) ; essai de fumée sans panique |

## 2. Constats corrigés dans cette demande de fusion

| N° | Fichier : ligne | Gravité | Constat | Correction |
| --- | --- | --- | --- | --- |
| C1 | `crates/hirzla-core/src/selfmode/proto.rs:170` | Faible | `VersionInfo` (réponse `History`) dérivait `Debug` et l'aurait affiché avec le titre et le nom d'utilisateur (métadonnées confidentielles, B2). `Zeroizing<T>` transmet le `Debug` de son contenu | `Debug` écrit à la main, compteurs et états seulement ; test dans `selfmode/proto/tests.rs` — commit `fix(core): keep titles, user names and locker names out of Debug` |
| C2 | `crates/hirzla-core/src/server_mode/proto.rs:217` | Faible | `LockerStatus` dérivait `Debug` avec le nom du casier ; `ServerReply`, qui dérive aussi `Debug`, le contient | Idem, test `debug_never_shows_locker_names`. **Zone du mode Serveur** (autre agent) : modification locale, signalée |
| C3 | `apps/server/src/proto.rs` | Info | Copie de 1 234 lignes du codec du protocole, plus déclarée par `lib.rs` (qui réexporte `hirzla_sync::net::proto` depuis l'ADR 0032) et divergente (sans `Ack`/`Stable` ni `KeyLogEntries`). Un relecteur ou un évaluateur pouvait analyser ou corriger le mauvais fichier | Fichier supprimé — commit `fix(server): remove the stale, uncompiled copy of the protocol codec`. **Zone de `hirzlad`** : signalé |
| C4 | `crates/hirzla-core/Cargo.toml:24` | Info | `hirzla-audit` déclaré mais jamais utilisé par le noyau (avertissement `unused_dependencies` de Cargo) | Dépendance retirée ; le noyau ne lie plus `hirzla-audit` — commit `fix(core): drop the unused hirzla-audit dependency` |

## 3. Constats restants (pour le mainteneur)

| N° | Fichier : ligne | Gravité | Constat | Recommandation |
| --- | --- | --- | --- | --- |
| R1 | `apps/server/src/net.rs:178` | Moyenne | `hirzlad` crée un fil par connexion acceptée, sans plafond, **avant** toute authentification (poignée de main TLS de 10 s au plus). Une inondation de connexions épuise fils et mémoire du serveur ; l'hypothèse H4 parle de quotas, qui n'existent que par casier | Plafond global de connexions simultanées et plafond par adresse IP (sémaphore), refus immédiat au-delà ; compter les poignées de main en cours ; test de charge. Zone de `hirzlad` : non corrigé ici |
| R2 | `apps/server/src/net.rs:171` | Faible | `Err(_) => continue` sans pause : une erreur persistante d'`accept` (`EMFILE`, `ENFILE`) fait tourner la boucle à 100 % d'un cœur | Dormir `POLL` sur toute erreur, comme pour `WouldBlock` ; journaliser une fois |
| R3 | `crates/hirzla-keystore/src/platform/linux.rs:42` | Moyenne | `mlockall` n'est tenté que si `RLIMIT_MEMLOCK` est illimité ou le processus privilégié. Sur un poste ordinaire (limite de 8 Mio), la mémoire du noyau **n'est pas verrouillée** et rien ne l'empêche de démarrer : les secrets peuvent partir dans le fichier d'échange (F4) | Exigence du guide (`LimitMEMLOCK=infinity`, fichier d'échange chiffré : `guide-agd.md` § 2) et avertissement visible ; décider si une version de livraison doit refuser de démarrer sans mémoire verrouillée (ADR 0050, point 6) |
| R4 | `crates/hirzla-keystore/src/lib.rs:17` | Faible | Le prototype TPM (`tss-esapi`, donc la bibliothèque C tpm2-tss) est compilé et lié dans le noyau sous Linux alors qu'il n'est pas utilisé : surface native sans fonction dans la configuration évaluée | Placer les prototypes derrière une fonctionnalité Cargo désactivée par défaut jusqu'au branchement de `Keystore` |
| R5 | `crates/hirzla-crypto/src/util.rs:89` ; `CLAUDE.md` (Conventions) | Info | `CLAUDE.md` exige `subtle` pour les comparaisons de secrets ; le code passe par `aws_lc_rs::constant_time::verify_slices_are_equal` (enveloppé dans `constant_time_eq`). Même garantie, bibliothèque déjà auditée et retenue (ADR 0009) ; `secrecy` n'est pas utilisé non plus (seulement `zeroize`) | Aligner le texte de `CLAUDE.md` et de `crypto.md` § dépendances sur la pratique (décision du mainteneur : `CLAUDE.md` n'est pas modifié par cette demande) |
| R6 | — (tous les types de l'API) | Faible | Cause commune de C1 et C2 : `Zeroizing<T>` affiche son contenu en `Debug`. Toute nouvelle structure qui dérive `Debug` avec un champ `Zeroizing` fuit à nouveau | Type enveloppe à `Debug` masqué pour les champs secrets, ou test de politique (comme `unsafe_policy.rs`) qui refuse `#[derive(Debug)]` sur une structure portant un champ `Zeroizing` hors tests |
| R7 | `crates/hirzla-core/src/release/update.rs:175` | Info | Empreintes SHA-384 comparées par `!=` entre le paquet et le manifeste des clients. Les deux valeurs sont publiques et signées : aucun secret, aucun besoin de temps constant. Le hachage des fichiers eux-mêmes est comparé à temps constant (`update.rs`, ADR 0043) | Rien à corriger ; signalé pour répondre à l'évaluateur |
| R8 | `crates/hirzla-core/src/server_mode/mod.rs:685` | Info | La résolution du nom du serveur rattaché passe par le résolveur du système (DNS) : requête réseau configurée par l'utilisateur, conforme à la règle 7, mais visible du réseau | Le dire dans le guide ; recommander une adresse IP littérale en réseau sensible |
| R9 | `crates/hirzla-core/src/client.rs` | Info | Le client vérifie le compte et le chemin du noyau, pas sa signature (ADR 0042, « reste à faire ») : un noyau remplacé dans un répertoire inscriptible recevrait le mot de passe maître | Vérification de la signature du noyau par ses clients ; d'ici là, hypothèse H13 (répertoire posé par root) |
| R10 | `CLAUDE.md` (sens des dépendances) | Info | `CLAUDE.md` indique `access, audit ← sync` ; `hirzla-sync` ne dépend pas de `hirzla-audit` | Corriger le schéma (décision du mainteneur) |
| R11 | `fuzz/` | Faible | Pas de cible pour le conteneur SQLite d'un coffre fourni par un tiers (Argon2id déclenché à l'ouverture) ni pour les réponses du noyau lues par les clients | Crochet `fuzzing` dans `hirzla-vault` qui s'arrête avant la dérivation ; cible `Reply::decode` si l'évaluateur la demande (`interfaces.md` § 5) |

### 3.1 Suite donnée (demande de fusion `feat/durcissement`)

| N° | Statut | Ce qui a été fait | Décision | Tests |
| --- | --- | --- | --- | --- |
| R1 | **Levé** | Plafond de connexions simultanées par port (1 024 appareils, 16 administration) et par source (32 et 4 ; IPv4, ou préfixe IPv6 /64), refus immédiat avant tout travail TLS et sans fil ; délai **total** de poignée de main (10 s) ; un appareil doit s'authentifier dans la minute (`apps/server/src/net.rs`) | ADR 0051 | `apps/server/tests/limits.rs` (5 tests), tests unitaires de `net.rs` |
| R2 | **Levé** | Temporisation progressive de la boucle `accept` (50 ms doublés jusqu'à 1 s, remise à zéro au premier succès) ; `Interrupted` réessayé ; création de fil refusée traitée de même | ADR 0051 | `accept_backoff_grows_then_caps` (la condition `EMFILE` elle-même n'est pas provoquée en test) |
| R3 | **Levé, avec risque résiduel déclaré** | Limite souple `RLIMIT_MEMLOCK` relevée à la limite dure ; `mlockall` si illimitée, root ou `CAP_IPC_LOCK` ; sinon événement `memory_not_locked limit_kib=…` et avertissement de `hirzla status` ; exigence du guide (§ 2). Le verrouillage ciblé des tampons du noyau et `MADV_DONTDUMP` sont écartés, raisons dans l'ADR | ADR 0054 | `memlock_limit_is_raised_to_the_hard_limit`, `every_event_renders_fixed_words_and_numbers_only` |
| R4 | **Levé** | Prototype TPM derrière la fonctionnalité `tpm2-prototype` de `hirzla-keystore`, désactivée par défaut ; le job « TPM prototype (swtpm) » l'active ; tpm2-tss n'est plus installé par les autres jobs ni par la livraison ; `cargo tree -p hirzla-core -i tss-esapi` est vide | ADR 0052 | job swtpm |
| R5 | Inchangé | Décision du mainteneur (`CLAUDE.md`) | — | — |
| R6 | **Levé** | Test de politique sur tout l'espace de travail : aucun `#[derive(Debug)]` sur un type à champ `Zeroizing` ou à champ brut au nom secret (exceptions revues et listées, aucune obsolète) ; types de clés de `hirzla-crypto` et `hirzla-vault` sans `Debug` (vérifié à la compilation) ; requêtes et réponses de l'API locale rendues sans le secret qu'elles portent | — (test seul) | `crates/hirzla-core/tests/debug_policy.rs` (7 tests) |
| R7, R8, R10, R11 | Inchangés | Information ou décision du mainteneur | — | — |
| R9 | **Levé** (versions de livraison) | `CoreSignature`, miroir de la vérification des clients : `Client::connect` vérifie, avant tout envoi, que le noyau figure au manifeste des clients signé, sur les trois systèmes (ADR 0063 § 1 ; sous Linux, noyau installé haché, le système cachant le processus durci), ou, en mode `systeme` seulement, qu'il est signé par le même éditeur ; échec fermé ; fonctionnalité `livraison` ajoutée à l'hôte natif et à l'application ; le manifeste nomme `hirzla-core` | ADR 0055, 0063 | `client_checks_the_core_against_the_manifest`, `core_signature_off_accepts_without_looking`, `client_checks_the_running_core_against_the_manifest` (`apps/cli/tests/e2e.rs`) |

Zones d'autres chantiers touchées a minima : `apps/desktop/src-tauri/Cargo.toml` (fonctionnalité
`livraison`, une section ajoutée) ; `crates/hirzla-core/tests/server_mode.rs` n'est pas modifié
(`net::start` garde sa signature, les bornes passent par `net::start_with_limits`).

### 3.2 Revue de `hirzlad` (2026-12-02, HIR-24, HIR-25, HIR-29)

Passe ciblée sur le serveur, à partir de `dev` (commit `fb8e0b3`).

| N° | Fichier | Gravité | Constat | Statut | Ce qui a été fait | Décision | Tests |
| --- | --- | --- | --- | --- | --- | --- | --- |
| R12 | `apps/server/src/core.rs` (`PUT_CHUNK`) | Élevée | Morceaux de fichiers joints rangés sans quota : un membre qui lit un seul casier (`Reader` compris) choisit identifiant et rang (2^20 morceaux de 4 Mio) et épuise mémoire et disque ; le serveur redémarre scellé et attend le quorum | **Levé** | Quota de morceaux scellés compté à part du journal, 1 Gio par casier et 4 Gio pour le serveur (4 Gio par casier seulement avant HIR-30), refus code 8 ; compte reconstruit au démarrage ; total de morceaux incohérent pour un même fichier joint refusé (code 1) | ADR 0093, point 1 (accepté) | `attachment_chunks_are_bounded_per_locker_and_counted_again_at_restart` (`apps/server/tests/limits.rs`) |
| R13 | `apps/server/src/core.rs` (`chunks`) | Moyenne | Aucun morceau n'est jamais retiré ; le serveur aveugle ne voit pas quelle opération cite quel fichier joint | **Ouvert** | Options écrites (message de retrait signé, retrait à la stabilité d'une `Compact`, rétention par âge, fichiers incomplets) ; recommandation : retrait lié à la compaction stable, plus purge des envois incomplets. Le quota de R12 borne la croissance en attendant ; aucun client n'envoie encore de morceaux | ADR 0093, point 4 (décidé : à livrer avec le transport des morceaux par les clients) | — |
| R14 | `crates/hirzla-sync/src/net/proto.rs` (`FrameBuffer`), `apps/server/src/net.rs` | Moyenne | Trames de 16 Mio acceptées et lues avant l'authentification : 1 024 connexions non authentifiées retiennent environ 16 Gio | **Levé** | 64 Kio par trame avant `Auth` (le plus grand message permis, `Auth` avec certificat, fait 13 883 octets), 16 Mio après, 128 Kio sur le port d'administration ; refus dès le préfixe de longueur ; limite réglable de `FrameBuffer`, inchangée pour le client | ADR 0093, point 2 (accepté) | `a_large_frame_before_auth_cuts_the_connection`, `the_ceiling_before_auth_holds_an_auth_with_its_certificate`, `a_frame_above_the_buffer_limit_is_refused_from_its_prefix` |
| R15 | `apps/server/src/net.rs`, `store.rs` | Moyenne | Aucun verrou sur le répertoire de données : deux `hirzlad serve` ajouteraient au même `records.log` sous les mêmes rangs | **Levé** | Verrou consultatif exclusif sur `hirzlad.lock` (`std::fs::File::try_lock`, Rust 1.89, sans dépendance), pris par `serve` pour la vie du processus et par `init` ; second processus refusé (erreur de configuration) ; `Running::stop` attend la fin des connexions | ADR 0093, point 3 (accepté) | `a_data_directory_serves_one_process_at_a_time`, `a_data_directory_in_use_is_refused_until_released` |
| R16 | `apps/server/src/main.rs` | Faible | Pas d'arrêt propre sur `SIGTERM` : seul `hirzlad admin arreter` lève le drapeau d'arrêt | **Accepté** (laissé tel quel) | Analyse : l'arrêt immédiat ne perd rien (enregistrements et audit `fsync` un par un, enregistrement déchiré coupé, demandes idempotentes) ; une caisse de signaux apporterait de l'`unsafe` et une dépendance ; comportement décrit dans le guide (§ 5.3) | ADR 0093, point 5 (accepté : ne rien changer) | — |
| R17 | `crates/hirzla-vault/src/cbor.rs` (`decode`), `crates/hirzla-sync/src/net/proto.rs` | Élevée | Une trame se décode en une `Value` par élément, sans borne sur leur total : 15 Mio d'entiers d'un octet (ou de tableaux vides) acceptés comme canoniques, environ 1 Gio par trame (1,9 Gio pour deux connexions) ; un appareil authentifié a droit à des trames de 16 Mio sur 32 connexions par source | **Levé** (HIR-25) | Budget d'éléments compté pendant la lecture, refus dès qu'il est dépassé et dès l'en-tête d'un tableau ou d'une map trop longs : 2^19 éléments vers le serveur (le plus grand message, `Subscribe`, en a 327 689), 16 Mio / 3 depuis le serveur (au-dessus du plus grand `AuthOk` possible) ; nouvelle entrée `cbor::decode_bounded`, `cbor::decode` et le format du coffre inchangés ; corps du message sorti sans copie. Pire cas mesuré : environ 115 Mo par trame côté serveur, 270 Mo côté appareil | ADR 0093, point 6 (accepté) | `a_large_input_over_the_budget_is_refused_quickly`, `a_container_beyond_the_budget_is_refused_before_its_items_are_read`, `the_budget_admits_exactly_the_items_of_a_value`, `a_frame_over_the_item_budget_is_refused_before_it_is_built`, `the_largest_legitimate_messages_fit_the_item_budgets` ; fuzz `decode_sync_message` |
| R18 | `apps/server/src/net.rs` (`admin_event`, `unseal`) | Moyenne | Pendant le scellement, chaque échec de poignée de main sur le port d'administration (sans certificat) s'ajoute à une file en mémoire sans borne, écrite et synchronisée événement par événement au descellement | **Levé** (HIR-29) | File bornée : 256 `admin_login_failed` et 256 autres événements ; au-delà, abandon compté, nombre inscrit dans le journal d'audit au descellement par un nouvel événement, `admin_events_dropped` (code 45, `evenements.md` § 4.5) | ADR 0093, point 7 (accepté) | `the_sealed_queue_is_bounded_and_counts_what_it_drops` |
| R19 | `apps/server/src/core.rs` (`check_and_store`), `crates/hirzla-vault/src/model.rs` (`Operation::decode`) | Moyenne | Le budget de R17 compte une opération d'un `Push` pour un élément ; le serveur la décodait ensuite sans budget, avant tout contrôle d'accès, et les appareils du casier de même : 4 Mio d'entiers d'un octet font 4,2 millions d'éléments au plus, de l'ordre de 130 à 200 Mo (estimé, non mesuré) | **Levé** (HIR-31) | Au plus 2^19 éléments par opération, règle du format (`format.md` § 7.1) appliquée dans `Operation::decode` par le serveur et les appareils ; la plus grande opération légitime en compte 65 575 ; `FORMAT_VERSION` inchangé | ADR 0093, point 6 (décidé) | `an_operation_over_the_item_budget_is_refused`, `the_largest_control_bodies_fit_the_item_budget_of_an_operation` |
| R20 | `crates/hirzla-vault/src/model.rs` (`SealedPayload::decode`) | Faible à moyenne | Le contenu descellé d'une opération (jusqu'à 4 Mio) est décodé sans budget par chaque appareil du casier : un membre qui peut y écrire fait tenir environ 170 Mo à chaque appareil (mesuré) ; le serveur n'est pas concerné | **Levé** (HIR-33) | Au plus 2^20 éléments par contenu scellé (`format.md` § 7.2), appliqué dans `SealedPayload::decode` ; les plus grands contenus légitimes en comptent 546 381 (`Compact` pleine) et 443 839 (version de secret) ; le contenu n'est plus copié après décodage. Pire cas mesuré : environ 115 Mo | ADR 0101 | `a_sealed_payload_over_the_item_budget_is_refused`, `the_largest_secret_body_fits_the_item_budget_of_a_payload`, `the_largest_compact_past_fits_the_item_budget_of_a_payload` |
| R21 | `apps/server/src/core.rs` (`PUT_CHUNK`), `crates/hirzla-vault/src/secret.rs` (`AttachmentRef`) | Moyenne | Un `Reader` pouvait déposer un morceau avant l'auteur du fichier joint : le premier reçu gagnait, un autre contenu était ignoré sans erreur, et la référence ne portait aucune empreinte. Pas exploitable : aucun client n'envoie encore de morceaux | **Levé** (HIR-27) | `PutChunk` réservé aux rôles qui écrivent ; autre contenu pour un rang gardé refusé (code 1) ; SHA-384 du contenu dans `AttachmentRef` (format v6), vérifié à la lecture ; bornes de `PutChunk` ramenées à celles du format | ADR 0100 | `a_reader_stores_no_chunk_and_a_held_chunk_is_not_replaced`, `a_chunk_beyond_the_format_is_refused`, `a_content_sealed_by_another_holder_of_the_key_is_refused`, `a_reference_written_before_version_6_still_reads` |
| R22 | `apps/server/src/core.rs` (`on_mailbox_get`) | Moyenne | Un pair non authentifié qui annonce l'identifiant d'un appareil inscrit retire le message de sa boîte (déni de remise, contenu toujours scellé) ; un paquet expiré à une adresse jamais relue restait en mémoire | **Levé** (HIR-26) | Avant `Auth`, une lecture ne retire rien et la boîte d'un appareil inscrit est fermée ; paquets expirés effacés quelle que soit l'adresse | ADR 0099 | `enrolment_of_a_second_device`, `expired_mailbox_blobs_leave_memory` (`apps/server/tests/e2e.rs`) |
| R23 | `apps/server/src/core.rs`, `net.rs`, journal d'audit | Moyenne | Chaque échec d'authentification, sans plafond de tentatives, ajoute une entrée à un fichier unique jamais découpé : un inconnu remplit le disque et noie les événements utiles | **Levé** (HIR-28) | Rotation par taille, suite de fichiers vérifiable ; 8 échecs écrits par origine et par 10 minutes, les suivants comptés en une entrée | ADR 0102 | `apps/server/tests/audit_log.rs`, `crates/hirzla-audit/tests/{log_file,cli}.rs` |

Hors du lot, inchangé : la signature ML-DSA du serveur sur chaque `Hello` non authentifié
(une par connexion, bornée par l'ADR 0051).

## 4. Écarts entre la cible v1 et le code

Ce ne sont pas des défauts du code mais des promesses de la cible v1 que le code ne tient pas ;
la cible v2 les marque, l'ADR 0050 propose le périmètre qui en tient compte.

| Écart | Gravité pour l'évaluation | Où c'est traité |
| --- | --- | --- |
| Garde matérielle de la clé du poste (TPM, Secure Enclave, FIDO2) non branchée | Élevée si la cible l'annonce ; nulle si elle sort de la configuration évaluée | ADR 0050 point 2 ; cible § 3.2, F3 |
| F15 (TOTP, WebAuthn, agent SSH) non implémentée | Idem | ADR 0050 point 3 ; cible § 3.4 |
| TLS : `X25519MLKEM768` encore accepté pour les postes livrés avant la bascule vers `SecP384r1MLKEM1024` (2026-12-18) | Faible (à déclarer, à retirer à la version suivante) | ADR 0028, ADR 0050 point 4 |
| Sceau HSM et TPM de `hirzlad` : interfaces seulement | Nulle (hors configuration) | Cible F14 |
| Pas de journal d'audit local du noyau ni d'événement d'usage signé ; transport syslog TLS non écrit | Moyenne si la cible l'annonce | Cible F6 |
| ~~Pas d'outil d'administration de `hirzlad` en ligne de commande~~ **Levé** : `hirzlad admin etat, desceller, creer-compte, point-de-controle, arreter` | Élevée pour la reproductibilité de l'évaluation | ADR 0053 ; guide § 5.1 ; `apps/server/tests/admin_cli.rs` |
| ~~Compilation reproductible et SBOM annoncées, non produites~~ **Levé** pour les exécutables Linux : deux compilations comparées en CI, nomenclature CycloneDX par exécutable | Moyenne | ADR 0056 ; cible F7 ; `.github/scripts/reproducible-build.sh`, `.github/scripts/sbom.py` |
| Essais sur postes réels Windows et macOS (veille, Authenticode, signature Apple) non faits | Nulle si la plateforme de référence est Linux | ADR 0033, 0042, 0050 point 1 |

## 5. Ce qui a été vu et trouvé solide

- Décodage CBOR strict par réencodage, `Value` qui efface ses chaînes à sa libération.
- SQLite ouvert en mode défensif, réglages relus après application, `NOFOLLOW`.
- Bornes posées avant tout calcul coûteux (Argon2id du coffre et de KDBX, décompression,
  profondeur XML, trames, manifestes) ; signatures vérifiées avant tout décodage (paquets,
  manifeste des clients).
- Journal du noyau en événements typés ; `Debug` des requêtes et réponses limité au nom de
  l'opération.
- Lecture des mots de passe sans écho, en tampons effacés réservés à l'avance ; jamais en
  argument de ligne de commande.
- Durcissement du processus avant la lecture des arguments ; signature des clients qui échoue
  fermé (`required_signatures_fail_closed`), rejouée à la main (`guide-agd.md` § 6.2).

## 6. Résultats des commandes

Sur la branche de cette demande de fusion, Linux x86-64, Rust 1.100 :

| Commande | Résultat |
| --- | --- |
| `cargo fmt --all -- --check` | ok |
| `cargo clippy --workspace --all-targets -- -D warnings` | ok |
| `cargo test --workspace` | ok : 625 tests réussis, 0 échec, 9 ignorés (prototypes matériels, dudect) |
| `cargo deny check` | `advisories ok, bans ok, licenses ok, sources ok` |
| `cargo build --bins` dans `fuzz/` (stable) puis 25 s par nouvelle cible | aucune panique |

Après la demande de fusion `feat/durcissement` (constats R1, R2, R3, R4, R6, R9 et prérequis
de l'ADR 0050), même plateforme :

| Commande | Résultat |
| --- | --- |
| `cargo fmt --all -- --check` | ok |
| `cargo clippy --workspace --all-targets -- -D warnings` | ok (aussi `hirzla-keystore` en croisé pour `x86_64-pc-windows-msvc` et `aarch64-apple-darwin`, et avec `--features tpm2-prototype`) |
| `cargo test --workspace` | ok : 648 tests réussis, 0 échec, 4 ignorés (les prototypes TPM ne sont plus compilés sans leur fonctionnalité) |
| `cargo deny check` | `advisories ok, bans ok, licenses ok, sources ok` |
| `.github/scripts/reproducible-build.sh` | `hirzla-core`, `hirzla`, `hirzlad` identiques entre deux compilations dans deux répertoires ; aucun chemin de la machine dans les binaires |
