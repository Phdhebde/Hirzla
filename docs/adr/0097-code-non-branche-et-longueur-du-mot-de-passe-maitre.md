# ADR 0097 — Code spécifié mais non branché, preuve de cohérence et longueur du mot de passe maître

- Statut : point 4 **accepté** (2026-12-22, décision de Max) et implémenté (HIR-71) ; points 1 à 3 proposés
- Date : 2026-12-22

## Contexte

La revue de simplification du dépôt (projet Linear P-HIR-7, ticket HIR-65) relève du code
compilé dans les binaires ou dans les crates du noyau sans qu'aucun chemin de production ne
l'appelle, et une règle de sécurité dupliquée dans les clients au lieu d'être tenue par le
noyau. Ces points touchent des ADR acceptés (0014, 0019, 0020, 0052, 0077) ou le modèle de
rôles : `CLAUDE.md` impose de les trancher par un ADR avant d'écrire du code. Faits vérifiés
sur `dev` le 2026-12-22 :

1. **`hirzla-access`, code sans appelant de production.**
   - `recovery.rs` (350 lignes) : récupération d'accès par mandataires (`docs/roles.md`,
     ADR 0020). Seuls l'appellent `crates/hirzla-access/tests/recovery.rs` et la cible de
     fuzz `decode_recovery_share`. La récupération livrée est celle du coffre : le kit de
     recouvrement à quorum de l'ADR 0034 (`crates/hirzla-vault/src/vault/keys.rs`). Le mode
     Serveur porterait donc deux conceptions de récupération, dont une jamais exercée.
   - `revocation.rs` (113 lignes) : suites d'un retrait (nouvelle époque, secrets à
     renouveler, ordre du rescellement progressif). Aucun appelant, ni dans le dépôt ni dans
     les tests.
   - `group.rs` (106 lignes) : groupes de l'ADR 0020. Aucun appelant.
   - `approval::check_local_quorum` : contrôle local de l'action 4 (export d'un casier,
     `docs/roles.md` « Validation à plusieurs »). Seul l'appelle
     `crates/hirzla-access/tests/authz_rules.rs`. L'ADR 0077 (§ 6) prévoit de le brancher sur
     le courrier des accords quand l'export des casiers partagés sera ouvert.
2. **`hirzla-keystore`, prototypes compilés dans chaque build macOS et Windows.**
   `secure_enclave_prototype.rs` (218 lignes, `#[cfg(target_os = "macos")]`) est remplacé par
   `unlock/secure_enclave.rs` (ADR 0075) ; `dpapi_prototype.rs` (133 lignes,
   `#[cfg(windows)]`) n'a aucun appelant. Ils portent 10 blocs `unsafe` (5 chacun), tolérés
   parce que `hirzla-keystore` est le seul crate où `unsafe` est permis. L'ADR 0052 a sorti le
   prototype TPM des binaires livrés mais dit explicitement de garder ces deux-là compilés.
3. **Preuve de cohérence du registre de transparence.** `hirzlad` sert
   `GetKeyLogConsistency` (66) → `KeyLogConsistency` (67) (`apps/server/src/core.rs`, vers la
   ligne 1713 ; `docs/transparence.md` § 3.5 et § 4). Aucun client ne l'envoie : le client
   réseau de `hirzla-sync` n'a pas de méthode pour ce message, et
   `hirzla_access::keylog::merkle::verify_consistency` n'est appelé que par
   `crates/hirzla-access/tests/merkle.rs`. C'est conforme au § 2, point 4, de
   `transparence.md` : un poste réplique tout le registre et recalcule la racine
   (`KeyLogMonitor`), il n'a pas besoin de preuve de cohérence ; le point 5 réserve ces preuves
   « aux clients qui ne répliquent pas (outils d'audit, agent machine sans stockage) », qui
   n'existent pas encore.
4. **Longueur minimale du mot de passe maître.** La valeur 12 est définie quatre fois, dans les
   clients : `MIN_MASTER_CHARS` dans `apps/desktop/src-tauri/src/commands.rs`,
   `apps/mobile/src-tauri/src/commands.rs` et `apps/ios/core/src/bridge.rs`,
   `MIN_NEW_PASSWORD` dans `apps/cli/src/selfmode.rs` (plus les attributs `minlength="12"` de
   `apps/desktop/ui/index.html`). La CLI ne la contrôle qu'en mode interactif
   (`term::interactive()`), donc pas pour un mot de passe lu sur l'entrée standard. Le noyau,
   lui, ne refuse que le mot de passe vide (`hirzla-vault`, `nfc`). Un client modifié, ou la
   CLI dans un script, crée donc un coffre sous un mot de passe d'un caractère.

## Décision

Proposition, à trancher point par point par le mainteneur. Le point 4 est accepté ; les points
1 à 3 restent à trancher (HIR-65), et rien n'en est codé.

1. **Code non branché de `hirzla-access`.**
   - `recovery.rs`, `revocation.rs` et `group.rs` passent derrière une fonctionnalité Cargo
     `unwired` de `hirzla-access`, désactivée par défaut et activée par aucun crate de
     l'espace de travail. Leurs tests (`tests/recovery.rs`) et la cible de fuzz
     `decode_recovery_share` déclarent `required-features = ["unwired"]` ; un job de CI les
     construit et les teste avec la fonctionnalité, comme le job « TPM prototype (swtpm) » de
     l'ADR 0052. Le jour où l'un d'eux est branché, il sort de la fonctionnalité par le ticket
     qui le branche.
   - La récupération par mandataires de l'ADR 0020 est notée « reportée » dans
     `docs/roles.md` : la seule récupération du produit est le kit de l'ADR 0034. Le
     mainteneur choisit entre la garder derrière `unwired` (référence pour un mode Serveur
     futur) et la supprimer (elle reste dans l'historique git).
   - `approval::check_local_quorum` reste tel quel : l'ADR 0077 prévoit de le brancher ; il est
     petit, pur et testé.
2. **Prototypes de `hirzla-keystore`** (amende l'ADR 0052).
   - `secure_enclave_prototype.rs` est supprimé avec son test : `unlock/secure_enclave.rs`
     (ADR 0075) en reprend les appels (`SecKeyCreateWithData`, `SecKeyCopyAttributes`) et
     `docs/keystore-prototypes.md` garde le compte rendu des essais.
   - `dpapi_prototype.rs` passe derrière une fonctionnalité `dpapi-prototype`, désactivée par
     défaut, sur le modèle de `tpm2-prototype` ; le job Windows de la CI l'active pour ses
     trois tests. `docs/keystore-prototypes.md` cesse de dire que Windows « renforce » le mot
     de passe par DPAPI : rien de livré ne le fait.
   - Effet : 10 blocs `unsafe` de moins dans les binaires livrés sous macOS et Windows.
3. **Preuve de cohérence.** Deux options :
   - **A (recommandée)** : garder le message 66/67 côté serveur et `verify_consistency` dans
     `hirzla-access`, et le dire. `transparence.md` § 2, point 5, précise qu'aucun client
     livré ne l'emploie, que les postes s'appuient sur la réplication complète (point 4), et
     que `verify_consistency` est l'implémentation de référence, testée sur les vecteurs de la
     RFC 9162, du futur outil d'audit. Rien n'est retiré du protocole ; aucun changement de
     format.
   - **B** : brancher la vérification dans le client réseau (`hirzla-sync`), pour un poste qui
     reprendrait le registre depuis une tête déjà connue sans tout rejouer. Cela ajoute un
     chemin de code à la configuration évaluée sans gain de sécurité tant que les postes
     répliquent tout ; à ne faire qu'avec le premier client qui ne réplique pas.
4. **Mot de passe maître** (accepté). `hirzla-core` définit `MIN_MASTER_CHARS = 12` (caractères Unicode,
   comptés après la normalisation NFC de `hirzla-vault` : le même mot de passe compte pareil
   quel que soit le clavier qui compose ses accents) et refuse, par un code
   d'erreur de l'API locale, la création d'un coffre, l'inscription d'un appareil, le changement de mot
   de passe et le recouvrement sous un mot de passe plus court, quel que soit le client. Les quatre constantes des clients sont
   supprimées : les interfaces gardent un contrôle de confort (attribut `minlength`, message
   immédiat) mais lisent la valeur exposée par le noyau, et la CLI applique la même règle en
   mode non interactif. Le déverrouillage d'un coffre existant n'est pas concerné. Le refus est
   l'erreur 18 `PasswordTooShort`, version 20 de l'API locale (`docs/api-locale.md` § 7.1 et
   § 10) ; son message est le même pour tous les clients, dans les cinq langues (ADR 0096).

## Conséquences

- La configuration évaluée (ADR 0050) ne contient plus que du code appelé ; la cible de
  sécurité n'a plus à expliquer deux conceptions de récupération ni des prototypes `unsafe`.
- Environ 570 lignes de `hirzla-access` et 350 lignes de `hirzla-keystore` sortent des builds
  par défaut ; leurs tests restent exécutés par des jobs dédiés.
- Les fonctionnalités `unwired` et `dpapi-prototype` ne sont pas vérifiées par
  `cargo clippy --workspace` : comme pour `tpm2-prototype`, seul leur job les compile. Un oubli
  de mise à jour s'y verra.
- Le point 4 change le comportement de la CLI en mode non interactif (un mot de passe court y
  devient un refus) et ajoute un code d'erreur à l'API locale : c'est une évolution visible, à
  annoncer dans les notes de version.
- Le point 4 rend la règle tenue par le noyau : un client modifié ne peut plus créer de coffre
  sous un mot de passe court. Un mot de passe de 12 caractères reste faible s'il est mal
  choisi ; la dérivation Argon2id (`docs/crypto.md`) demeure la protection principale.

## Alternatives écartées

- **Tout supprimer** (`recovery.rs`, `revocation.rs`, `group.rs`, `check_local_quorum`, les
  deux prototypes) : perd des implémentations testées de mécanismes spécifiés (ADR 0020,
  0077) qu'un ticket futur devrait réécrire ; la fonctionnalité désactivée suffit à les sortir
  des binaires.
- **Ne rien changer** : laisse dans la configuration évaluée du code mort et 10 blocs
  `unsafe` sans fonction, et une règle de sécurité que seul un client honnête applique.
- **Fixer la longueur minimale dans `hirzla-vault`** plutôt que dans le noyau : le format du
  coffre n'en dépend pas, et le noyau est le point de passage de tous les clients (règle 4 de
  `CLAUDE.md`) ; `hirzla-vault` reste une bibliothèque de format, utilisable par les tests et
  les outils avec des mots de passe courts.
- **Retirer le message `GetKeyLogConsistency` du protocole** : changement de protocole (règle 8
  de `CLAUDE.md`) pour un gain nul, et il resservira à l'outil d'audit.
