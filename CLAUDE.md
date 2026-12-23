# Hirzla — consignes pour Claude

Hirzla est un coffre-fort de mots de passe post-quantique pour Windows, Linux et macOS.
Il fonctionne seul (mode Self) ou relié à un serveur `hirzlad` (mode Serveur) qui gère
la synchronisation, les casiers partagés et les droits par rôle. Il fait partie de la gamme
Hornn (bastion PAM) et vise une certification CSPN puis une qualification ANSSI.

Lis `docs/architecture.md` avant toute tâche, et l'ADR concerné dans `docs/adr/` avant de
toucher à un module.

## Règles non négociables

1. **Aucune cryptographie maison.** On assemble des primitives de bibliothèques auditées
   (voir `docs/crypto.md`). On n'implémente jamais un algorithme, un mode ou un encodage
   cryptographique à la main.
2. **Tout asymétrique est hybride** : classique + post-quantique, les deux doivent tenir.
   Jamais de ML-KEM ou ML-DSA seul, jamais de courbe seule.
3. **Le serveur est aveugle.** `hirzlad` ne reçoit, ne stocke et ne journalise aucun secret
   en clair ni aucune clé capable d'en déchiffrer un. Toute proposition qui contredit ce point
   est refusée, même « temporairement ».
4. **Les clés ne vivent que dans `hirzla-core`.** L'interface, l'extension et la CLI parlent
   au noyau par un canal local authentifié et ne voient que le secret demandé.
5. **Tout secret en mémoire est typé** (`secrecy`/`zeroize`), jamais dans un `String`, un
   `Vec<u8>` nu, un log, un message d'erreur, un `Debug` ou un test instantané.
6. **`unsafe` est interdit** hors de `hirzla-keystore` (accès au matériel). Chaque bloc y est
   justifié par un commentaire `// SAFETY:`. Seules exceptions, pour Android (ADR 0080,
   décisions 6 et 7) : le point d'entrée JNI de `apps/mobile/core` et le module `entry` de
   `apps/mobile/src-tauri` (glue JNI de Tauri) ; pour iOS (ADR 0090, décision 2) : le module
   `ffi` de `apps/ios/core` (ABI C de `hirzla.h`). Vérifiées par `hirzla-keystore/tests/unsafe_policy.rs`.
7. **Aucun appel réseau sortant** non configuré : pas de télémétrie, pas de CDN, pas de
   vérification en ligne. Le produit doit fonctionner en réseau isolé.
8. **Le format et le protocole sont spécifiés avant d'être codés** (`docs/format.md`,
   `docs/sync-protocol.md`). Un changement de format passe par un ADR et un numéro de version.

## Quand t'arrêter et demander

- Un choix qui touche à la suite cryptographique, au format du coffre, au protocole de
  synchronisation ou au modèle de rôles et qui n'est pas déjà tranché par un ADR.
- L'ajout d'une dépendance qui manipule des secrets, fait du réseau ou contient du `unsafe`.
- Une exigence qui semble impossible à tenir sans affaiblir une règle ci-dessus.

Dans ces cas : propose un ADR (copie `docs/adr/0000-modele.md`), n'implémente pas.

## Organisation du dépôt

| Chemin | Rôle |
| --- | --- |
| `crates/hirzla-crypto` | Suites hybrides, enveloppes, dérivation, partage de secret. Pur, sans E/S. |
| `crates/hirzla-vault` | Format du coffre `.hirzla`, casiers, secrets, historique. |
| `crates/hirzla-sync` | Opérations chiffrées, fusion déterministe, protocole de synchronisation. |
| `crates/hirzla-access` | Rôles, attributions signées, transparence des clés. |
| `crates/hirzla-keystore` | TPM, Secure Enclave, Windows Hello, FIDO2, HSM. |
| `crates/hirzla-audit` | Journal chaîné et signé, export. |
| `crates/hirzla-i18n` | Langues de l'interface : catalogues, pluriels, choix de la langue (ADR 0096). Aucun secret. |
| `crates/hirzla-screens` | Écran « Organisation » commun à tous les clients (ADR 0086) : lectures, formulaire, mots en cinq langues. Aucune clé. |
| `crates/hirzla-core` | Le noyau : assemble le tout, tourne en processus isolé. |
| `apps/cli` | `hirzla`, ligne de commande. |
| `apps/server` | `hirzlad`, serveur aveugle. |
| `apps/desktop` | Application Tauri 2. |
| `apps/mobile` | Application Android (ADR 0080) : `src-tauri` (interface Tauri 2 et couche Kotlin dans `gen/android`), `core` (bibliothèque du noyau pour le service `:core`). |
| `apps/ios` | Application iOS native (ADR 0090) : `core` (noyau sur un fil de l'application et pont C), `Hirzla` (SwiftUI), projet XcodeGen. |
| `apps/extension` | Extension navigateur. |
| `apps/native-host` | `hirzla-native-host`, hôte de messagerie native de l'extension (client du noyau, profil navigateur). |
| `apps/release-signer` | `hirzla-signer`, outil de l'éditeur : clé d'éditeur, manifeste des clients, paquets de mise à jour (jamais livré aux postes, ADR 0043). |
| `sdk/go` | Client pour l'agent gateway Hornn. |
| `docs/` | Spécifications, ADR, cible de sécurité. |
| `website/` | Site public (Zensical, GitHub Pages) : présentation, installation, utilisation. Pas de spécification. |
| `vitrine/` | Site vitrine hirzla.fr (Astro statique, OVHcloud) : présentation, sécurité, téléchargement, guides. Renvoie à `website/` pour les procédures. |
| `brand/` | Logo, couleurs, typographies. |

Sens des dépendances : `crypto` ← `vault` ← `access` ← `sync` ← `core` ← `apps/*` ; `crypto` ← `audit` ← `apps/server`
`hirzla-screens` se place entre `core` et `apps/*`.
(`access` réutilise le CBOR canonique et les structures de `vault`, ADR 0020).
`hirzla-crypto` ne dépend d'aucun autre module du dépôt. `hirzla-i18n` non plus ; seuls le noyau,
les applications et le binaire `hirzla-audit-verify` (fonctionnalité `verify-cli`) l'utilisent.

Tout texte d'interface existe dans les cinq langues (fr, en, es, it, de) avant la fusion :
catalogues et lexique dans l'ADR 0096 et `docs/lexique-traduction.md`.

## Commandes

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo deny check            # licences, avis de sécurité, sources
```

Une tâche n'est finie que si ces quatre commandes passent.

## Conventions

- **Langue** : code, identifiants, commentaires et messages de commit en anglais.
  Documentation de `docs/` et textes d'interface en français d'abord.
- **Commits** : Conventional Commits (`feat(crypto): …`, `fix(vault): …`, `docs(adr): …`).
- **Erreurs** : un type d'erreur par crate (`thiserror`), jamais de `unwrap`/`expect` hors tests.
  Un message d'erreur ne contient jamais de donnée secrète ni de détail utile à un attaquant.
- **Tests** : vecteurs officiels (NIST ACVP/KAT) pour toute primitive, tests par propriétés
  pour les formats et la fusion, tests négatifs pour chaque refus attendu.
- **Temps constant** : toute comparaison de secret passe par une fonction à temps constant
  auditée (`aws_lc_rs::constant_time::verify_slices_are_equal` ou `subtle`), jamais par `==`.
- **Dépendances** : versions figées dans `Cargo.lock`, toute nouvelle dépendance est justifiée
  dans la description du changement et passe `cargo deny`.
- **Interface** : suis `brand/README.md`. Vouvoiement, ton factuel, vocabulaire maison
  (scellé/descellé, verrouillé/ouvert, casier, bail).

## Gestion de projet (Linear)

Le suivi se fait dans Linear, espace `hirzla`, équipe `HIR`. Les issues GitHub ne servent pas.

- **Un ticket par travail.** Toute PR se rattache à au moins un ticket. Pas de ticket : en
  créer un avant de commencer.
- **Base** : toute branche part de `dev` et sa PR vise `dev`. Seule la PR de version va de
  `dev` à `main`.
- **Branche** : type Conventional Commits, puis identifiant du ticket, puis description courte :
  `feat/hir-12-coffre-lie-au-poste`. L'identifiant dans le nom suffit à lier la PR.
- **Corps de PR** : `Closes HIR-12` (le ticket passe à Done à la fusion) ou `Refs HIR-12`
  (lien sans fermeture).
- **Statuts** : Backlog → Todo → In Progress → In Review (PR ouverte) → Done (fusion dans `dev`).
- **Projets** : un projet par ADR ou par lot livrable. Un ADR au statut « proposé » a son
  ticket avec le libellé `ADR`, assigné au mainteneur qui le tranche.
- **Libellés** : un type (`Bug`, `Feature`, `Improvement`), les zones touchées (`crypto`,
  `vault`, `sync`, `access`, `keystore`, `audit`, `core`, `cli`, `server`, `desktop`,
  `mobile`, `extension`, `docs`, `ci`), et au besoin `ADR`, `Sécurité`, `Release`.
- **Cycles** de deux semaines, du lundi au dimanche. Un ticket commencé entre dans le cycle
  en cours.

## Vocabulaire

Voir `docs/glossaire.md`. Les termes y sont fixés en français et en anglais : utilise
exactement ces noms dans le code.
