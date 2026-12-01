# ADR 0090 — Application iOS

- Statut : accepté (2026-12-01, décisions du mainteneur sur les quatre points ouverts)
- Date : 2026-12-01

## Contexte

L'application Android (ADR 0080) est livrée en premier lot. Le pendant sur iPhone est
demandé : une application **native** (Swift, SwiftUI), qui garde le principe de Hirzla. Les
clés et les secrets en clair restent dans le noyau Rust ; l'interface ne voit que le secret
demandé.

Comme pour Android, plusieurs décisions du poste ne se transposent pas :

| ADR | Hypothèse du poste ou d'Android | Ce qu'iOS change |
| --- | --- | --- |
| 0007, 0080 § 2 | Noyau dans un processus à part (exécutable du poste, service `:core` d'Android) | Une application iOS **ne peut pas lancer de second processus** ; une extension (saisie automatique) est un processus lancé par le système, pas un service |
| 0015 | Socket Unix dans un répertoire privé | Le chemin d'un socket est limité à 104 octets ; le conteneur d'une application iOS (et plus encore celui du simulateur) le dépasse |
| 0075, 0080 § 4 | Touch ID par une clé P-256 de l'enclave (`kind` 3, classique), StrongBox (`kind` 7) | Le trousseau iOS est accessible à toute application **sans droit payant** : un élément protégé par la biométrie est un oracle **symétrique**, celui qu'annonçait la fin du § 4 de l'ADR 0075 |
| 0063 | Aucune signature payante | Au-delà du simulateur, installer sur un iPhone pour plus de 7 jours, TestFlight ou l'App Store exigent le programme Apple Developer (99 € par an) |
| 0006 | `unsafe` seulement dans `hirzla-keystore` (règle 6), deux exceptions Android | Swift appelle Rust par une ABI C : exporter un symbole et lire le tampon de l'appelant est `unsafe` |

Règles de `CLAUDE.md` concernées : 2 (hybride), 4 (clés dans le noyau), 5 (secrets typés),
6 (`unsafe`), 7 (aucun appel sortant), 8 (format spécifié avant d'être codé).

## Décision

### 1. Périmètre du premier lot

- iOS 18 et suivants, iPhone, `arm64`. Le simulateur sur Mac à puce Apple pour la CI et les
  tests.
- Un coffre **Self** local par iPhone : créer, ouvrir (mot de passe, Face ID ou Touch ID),
  verrouiller, chercher, afficher, copier, codes TOTP, créer, modifier et mettre à la corbeille
  des identifiants, générateur.
- Reportés à un second lot : synchronisation (Self en réseau local et Serveur), enrôlement de
  l'iPhone comme appareil d'un membre (ADR 0081), plusieurs coffres (ADR 0085), saisie
  automatique (extension `AuthenticationServices`), clés d'accès.
- **Hors de la configuration évaluée CSPN**, comme Android (cible de sécurité § 3.2).

### 2. Le noyau dans le processus de l'application (décision 1)

Le noyau Rust tourne **sur un fil de l'application** (`hirzla_core::daemon::run_ios`), dans le
répertoire privé `Library/Application Support/Hirzla` (exclu des sauvegardes,
`NSFileProtectionComplete`). Il garde tout ce qu'il fait ailleurs : l'API locale
(`api-locale.md`), le frein, le journal, le verrouillage automatique. Un pont Rust
(`apps/ios/core`, `hirzla_ios::bridge`) est son client, comme les commandes Tauri sur Android ;
l'interface Swift lui envoie des commandes JSON.

**Transport** : la limite de 104 octets empêche un socket nommé dans le conteneur. Sur iOS, un
point de connexion est un nom dans une table du processus, et une connexion est une **paire de
sockets** (`socketpair`) dont le noyau reçoit une extrémité (`hirzla_core::transport`, module
`in_process`). Aucun fichier, aucun autre processus ne peut s'y connecter ; le pair est
toujours lu du noyau (`getpeereid`). La politique des clients est celle d'Android,
`ClientPolicy::SameApp`.

Ce que cela perd par rapport à l'ADR 0007 : **une faille de l'interface (SwiftUI, moteur de
texte, bibliothèques du système) donne la mémoire du noyau**, donc les clés du coffre ouvert.
C'est la perte déclarée de ce document, et la raison de « hors périmètre ». Ce qui reste :

- aucun moteur web, aucune bibliothèque tierce dans l'application, aucun accès réseau ;
- l'interface ne reçoit que des données d'index et le champ demandé : l'API reste la frontière
  du code, même sans frontière de processus ;
- iOS refuse d'exécuter du code non signé pour l'application, et refuse tout débogueur à une
  application signée pour la distribution ;
- le coffre est verrouillé au retour après le délai du coffre (§ 6).

Une version de livraison démarre (contrairement à Android, ADR 0080 décision 6) : le client
est le processus du noyau lui-même, et la signature est vérifiée par le système à chaque
lancement.

### 3. Le pont Swift ↔ Rust (décision 2)

Une **ABI C écrite à la main**, sans générateur : `include/hirzla.h` déclare deux fonctions,
`hirzla_call(requête, longueur)`, qui rend une réponse JSON, et `hirzla_buffer_free(réponse)`,
qui l'**efface** puis la libère. La première commande est `{"cmd":"start","dir":…}` ; les
autres sont celles de `bridge::Command`, désérialisées strictement (champ inconnu refusé) et
vérifiées avant d'atteindre le noyau. `Shutdown` n'existe pas dans le pont : il arrêterait
l'application.

**Troisième exception à la règle 6** : la racine de `apps/ios/core` refuse `unsafe_code` et
l'autorise sur le seul module `ffi`, précédé d'un `// SAFETY:` ; chaque bloc `unsafe` y suit son
propre `// SAFETY:`, qui cite le contrat de `hirzla.h` ; seules les deux fonctions de l'en-tête
sont exportées. `hirzla-keystore/tests/unsafe_policy.rs` le vérifie. Aucune dépendance
nouvelle (UniFFI écarté).

### 4. Face ID et Touch ID : le trousseau iOS, `kind = 9` (décision 3)

Méthode de confort de plein droit, sur le modèle de l'ADR 0075 § 1 : le mot de passe reste au
rang 0, ajouter la méthode exige le mot de passe retapé, une méthode au plus, remplacée sur place.

| | Trousseau iOS (`kind` 9) |
| --- | --- |
| Élément | Mot de passe générique, service `app.hirzla.unlock`, compte `hirzla-<vault_id en hexadécimal>`, trousseau de protection des données, non synchronisé |
| Contrôle d'accès | `BiometryCurrentSet`, `WhenPasscodeSetThisDeviceOnly` |
| Valeur | 32 octets d'aléa tirés par le noyau (AWS-LC, octets 32 à 63 du `Gesture`) |
| Matériau | La valeur, lue après Face ID ou Touch ID (feuille du système) |
| `keystore_blob` | `{1: 1 (version), 2: compte tstr(1..128)}`, sans clé 3 |
| Liée à | Cet iPhone, cette biométrie, un code d'appareil défini |
| Invalidée par | Ajout ou retrait d'un visage ou d'une empreinte, retrait du code de l'appareil |

À l'enrôlement, le noyau écrit l'élément puis le **relit par le geste** et compare la valeur à
temps constant : la méthode n'est inscrite que si le contrôle d'accès tient. Sans biométrie
enrôlée, la relecture échoue et rien n'est inscrit.

**Pas d'acceptation du risque classique** : l'élément est chiffré par le trousseau avec des
clés AES tenues par la Secure Enclave ; aucune clé publique n'existe. `kind = 9` n'entre pas
dans les `CLASSICAL_KINDS`. C'est le remplacement annoncé par l'ADR 0075 § 4, ici sans
certificat payant (le droit `keychain-access-groups` n'est pas nécessaire pour le groupe par
défaut de l'application).

**Numéro** : 8 est pris par le mot de passe lié au poste (ADR 0087). **Changement de format** :
la borne de `kind` passe de 8 à 9 (`format.md` § 4.2, § 4.2.1). Comme pour le `kind` 7 (ADR 0080
§ 4), un lecteur antérieur **refuse** l'en-tête d'un coffre qui porte cette méthode ; c'est sans
conséquence pratique, le coffre d'un iPhone ne quittant pas l'iPhone. Retirer la méthode rend le
coffre de nouveau lisible.

Le facteur (`hirzla_keystore::unlock::ios_keychain`) n'utilise que l'interface sûre de
`security-framework`, déjà dépendance du dépôt sous macOS : aucun `unsafe`.

### 5. Distribution (décision 4)

Premier lot : **simulateur** pour la CI et les tests, **compte Apple gratuit** pour installer
sur l'iPhone du mainteneur (profil de 7 jours, à refaire). Aucune signature payante, l'ADR 0063
reste entier. La distribution (TestFlight, App Store, ou distribution alternative de l'Union
européenne) sera tranchée par un ADR ultérieur : elle met en jeu le programme Apple Developer,
la re-signature des binaires par Apple et l'abandon du mécanisme de mise à jour de l'ADR 0043
sur iOS.

### 6. Protections du système

- Écran de confidentialité (logo) dès que l'application n'est plus active : l'aperçu du
  sélecteur d'applications ne montre aucun secret.
- Verrouillage au retour quand l'application est restée en arrière-plan au-delà du délai de
  verrouillage automatique du coffre (ADR 0033). Le système peut suspendre le noyau avec elle.
- Presse-papiers : `localOnly` (pas de presse-papiers universel) et `expirationDate` au délai du
  coffre (ADR 0016).
- Fichiers : `NSFileProtectionComplete`, exclus des sauvegardes iCloud et iTunes ; répertoire du
  noyau en 0700 (le `umask` d'une application iOS est 022).
- Mémoire : pas de `mlockall` ni de fichier d'échange sur iOS (statut « non pris en charge »).
- Aucune connexion sortante, aucune exception à App Transport Security, aucune bibliothèque
  d'analyse.

**Limite déclarée** : un secret affiché ou copié traverse une `String` Swift et le tampon JSON du
pont, que le langage ne permet pas d'effacer de façon garantie. Les tampons de requête (`Data`)
et de réponse (côté Rust) sont effacés ; la limite ne concerne que le champ demandé, comme la
vue web sur Android (ADR 0080, décision 7).

### 7. Interface et tests

`apps/ios` : SwiftUI, Swift 6 (concurrence stricte), sans dépendance tierce ; projet décrit par
`project.yml` (XcodeGen), la bibliothèque Rust en `HirzlaCore.xcframework`
(`scripts/build-core.sh`). Charte `brand/README.md` : Space Grotesk et JetBrains Mono embarquées,
surfaces plates, pilules.

- Rust, sur le poste : les commandes du pont contre un vrai `hirzla-core`
  (`apps/ios/core/src/tests.rs`), l'ABI C, la méthode `kind` 9 avec le facteur simulé
  (`hirzla-core`, `hirzla-vault`).
- Swift, dans le simulateur : le client typé et le modèle contre un noyau simulé, puis le
  **vrai noyau sur son fil** par le pont (transport en processus, Argon2id, trousseau), et des
  tests d'interface XCUITest.
- CI : tâche « iOS (simulateur) », simulateur allégé par `simslim`.
- À la main : test I1 de `keystore-prototypes.md` (Face ID sur un iPhone).

### 8. Second lot : plusieurs coffres, enrôlement, mode Serveur (2026-12-01)

Ce que l'ADR 0085 (étape 5) et l'ADR 0081 décident pour Android s'applique à l'iPhone, avec
ces adaptations :

- **Un fil par emplacement de noyau** au lieu d'un processus : `run_ios(répertoire,
  emplacement, démarrage)` accepte les trois démarrages de `api-locale.md` § 25.13 (`first`,
  coffre inscrit, provisoire). Un emplacement dont le fil tourne ignore un nouveau démarrage,
  comme un service Android déjà lancé.
- **Arrêt d'un noyau** (`Shutdown`, noyau provisoire quitté par son client) : sur iOS, le
  noyau verrouille, libère son point de connexion et son fil se termine ; le processus, qui est
  celui de l'application, continue (`process::exit` est réservé aux autres systèmes). Le fil
  du verrouillage automatique ne garde plus le noyau en vie.
- **Code partagé** : le registre, les emplacements, la création d'un coffre de plus et
  l'enrôlement d'Android (`vaults.rs`, `link.rs`, `error.rs`) sont extraits dans la crate
  `apps/mobile/vaults` (`hirzla-mobile-vaults`, sans `unsafe`, sans Tauri), utilisée par les
  deux applications. Aucun changement de comportement pour Android.
- **Mode Serveur** : le client du noyau (TLS 1.3 hybride, en Rust) joint le serveur
  configuré ; aucune connexion d'URLSession, aucune exception à App Transport Security.
  `NSLocalNetworkUsageDescription` couvre un serveur sur le réseau local. Synchronisation au
  premier plan et au retour dans l'application, pas en arrière-plan (comme Android, ADR 0080
  § 5).
- **Interface** : sélecteur de coffres (nom du coffre actif, forme et couleur de son état),
  nouveau coffre, enrôlement en quatre étapes (lien, code, empreinte comparée, mot de passe),
  section Serveur des réglages (code de l'appareil pour le retrouver et le révoquer).

Restent hors de ce lot : la saisie automatique (extension d'authentification, processus du
système, à trancher par un ADR) et les clés d'accès.

## Conséquences

- Un membre de plus dans l'espace de travail (`apps/ios/core`), compilé aussi sur le poste pour
  ses tests ; `hirzla-core` gagne `run_ios` et le transport en processus ; `hirzla-keystore` un
  module `platform::ios` et le facteur du trousseau.
- Le registre des `kind` gagne la valeur 9 ; le journal d'audit la méthode `ios_keychain`.
- La CI gagne une tâche macOS d'environ 20 minutes.
- À surveiller : les évolutions de la politique d'Apple sur le trousseau biométrique et sur
  l'arrière-plan ; la mémoire disponible pour Argon2id sur les iPhone anciens.

## Alternatives écartées

- **Noyau dans une extension de l'application** : une extension est lancée par le système pour
  un usage précis (saisie automatique, partage), avec un plafond de mémoire bas ; ce n'est pas
  un service que l'interface peut joindre.
- **Appels directs de Swift vers le noyau, sans l'API locale** : plus simple, mais une seconde
  surface d'API à spécifier et à tester ; le pont garde l'API existante et ses tests.
- **Socket nommé dans `tmp/` ou après `chdir`** : la longueur du chemin reste hors de contrôle
  (simulateur), et `chdir` change l'état de tout le processus.
- **UniFFI** : confortable, mais une dépendance dont le code généré contient beaucoup
  d'`unsafe`, pour deux fonctions.
- **Secure Enclave P-256 (`kind` 3)** : sans changement de format, mais classique (ADR 0075 § 4),
  désactivée par défaut, alors qu'un oracle symétrique est disponible sans frais.
- **Tauri 2 pour iOS** : une vue web de plus et la même impossibilité d'un second processus ;
  le mainteneur demande une application native.
- **Programme Apple Developer dès le premier lot** : contraire à l'ADR 0063 tant que la
  distribution n'est pas décidée.

## Décisions de validation (2026-12-01)

1. Noyau dans le processus de l'application, client par l'API locale : **accepté**.
2. ABI C écrite à la main, troisième exception à la règle 6, sans UniFFI : **accepté**.
3. Face ID / Touch ID par le trousseau, oracle symétrique, nouveau `kind` : **accepté**
   (numéroté 9, 8 étant pris par l'ADR 0087).
4. Simulateur et compte gratuit au premier lot, distribution par un ADR ultérieur : **accepté**.
