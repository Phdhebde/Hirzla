# Faits vérifiés pour la vitrine (non publié)

Relevé dans le dépôt le 2026-12-12 (branche `dev`, release publiée v2.2.0 du 2026-12-03).
Chaque phrase du site doit pouvoir se ramener à une ligne de ce fichier ou du dépôt.
**Le dépôt fait foi** ; ce fichier n'est qu'un aide-mémoire.

## Produit

- Coffre-fort de mots de passe post-quantique, libre (AGPL-3.0-or-later, seule licence,
  ADR 0095, `LICENSING.md`) et gratuit, pour Windows 10/11 (x64), macOS 11+ (puce Apple
  seulement : seul `Hirzla_<v>_aarch64.pkg` est publié) et Linux x86-64 (deb, rpm). Rust,
  interface Tauri 2, primitives d'AWS-LC via `aws-lc-rs` ; Argon2id par RustCrypto `argon2`,
  Shamir par `vsss-rs` (ADR 0012). Aucun algorithme implémenté par l'équipe.
- Aucun compte, aucun abonnement, aucune télémétrie, aucun appel réseau non configuré.
  Fonctionne en réseau isolé. Mises à jour hors ligne par paquet signé `.hirzla-maj` (ADR 0043) ;
  aucune recherche de mise à jour en ligne.
- Secrets : mots de passe, notes, codes TOTP (ADR 0078), clés d'accès / passkeys (ADR 0079),
  connexions SSH et RDP (ADR 0067), fichiers joints. Casiers, dossiers (ADR 0076), recherche,
  favoris, historique, corbeille, générateur (ADR 0068).
- Déverrouillage : mot de passe maître (Argon2id, 64 Mio minimum, calibré par poste), Windows
  Hello, Touch ID, clé FIDO2 avec `hmac-secret` (depuis 1.1.0, ADR 0075). **Windows Hello et
  Touch ID sont désactivés par défaut** (cryptographie classique seulement, risque assumé et
  expliqué ; activation après avertissement). FIDO2 n'a pas ce risque. Le mot de passe maître
  reste toujours valable.
- Jusqu'à 16 coffres par appareil, un noyau isolé par coffre (ADR 0085).
- Kit de recouvrement à parts (Shamir sur GF(2^8), parts signées en hybride, seuil t sur n,
  ADR 0034).
- Coffre lié au poste (ADR 0087, 2.1.0) : facultatif, ligne de commande seulement
  (`hirzla methods bind`), Secure Enclave sur macOS. L'application ne le propose pas encore.
- Import : KeePass KDBX 3.1 et 4 (déchiffré dans le noyau), CSV (KeePass, KeePassXC,
  Bitwarden, Firefox, Chrome selon la FAQ du site de doc ; le CSV laisse un fichier en clair à
  supprimer). Export chiffré d'un casier (ADR 0077 ; pas les casiers partagés du serveur).
- Ligne de commande `hirzla` (mêmes fonctions que l'application).
- Extension Firefox 128+ et Chromium (Chrome, Edge, Brave) : remplissage **à la demande**
  (clic ou `Alt+Maj+H`), **sur l'origine exacte** (hôte exact, `https`), décidé par le noyau.
  Pas sur les boutiques : installation manuelle + déclaration de l'hôte natif.
- Noyau isolé : les clés ne vivent que dans `hirzla-core` ; l'application, l'extension et la
  CLI reçoivent seulement le secret demandé, par canal local authentifié ; le noyau vérifie la
  signature de chaque client (ADR 0042) et chaque client vérifie le noyau (ADR 0055).
- Verrouillage automatique après inactivité, à la veille, au verrouillage de session ;
  presse-papiers effacé après une copie.
- Applications mobiles : Android et iOS **en développement, hors livraison**. Aucun fichier
  publié, aucune boutique. Installation de développement : `docs/installer-sur-un-telephone.md`.

## Cryptographie (`docs/crypto.md`, suite V1, `SuiteId 0x0001`)

| Fonction | Mécanisme | Référence |
| --- | --- | --- |
| Établissement de clé | ECDH P-384 + ML-KEM-1024, combinés par HKDF-SHA-512 | FIPS 203 |
| Signature | ECDSA P-384 + ML-DSA-87, les deux doivent vérifier | FIPS 204 |
| Chiffrement authentifié | AES-256-GCM, une clé par version de secret | SP 800-38D |
| Enveloppe de clés | AES-256-KW avec remplissage | RFC 5649 |
| Hachage | SHA-384, SHA-512 ; SHA3-256 pour le journal d'audit | FIPS 180-4, 202 |
| Dérivation | HKDF-SHA-512 | RFC 5869 |
| Mot de passe | Argon2id, 64 Mio minimum, calibré par poste | RFC 9106 |
| Partage de secret | Shamir sur GF(2^8), parts authentifiées | — |

- « Il faut casser les deux. » Menace visée : enregistrer aujourd'hui, déchiffrer demain.
- Agilité : chaque objet porte son `SuiteId`.
- SLH-DSA (FIPS 205) : **non utilisé aujourd'hui** (absent d'aws-lc-rs 1.19). Ne pas l'annoncer.
- Transport : TLS 1.3, groupe `SecP384r1MLKEM1024` (strict) ou `X25519MLKEM768`
  (compatibilité) ; risque résiduel : TLS en ML-KEM-768 faute de groupe P-384 hybride publié.
  Le contenu est de toute façon chiffré de bout en bout en ML-KEM-1024 hybride.
- Tests : vecteurs NIST ACVP/CAVP, Wycheproof (HKDF), RFC 9106 (Argon2id), tests croisés
  avec RustCrypto, dix-sept cibles de fuzzing, test de temps constant de type dudect (Shamir).
- Exceptions déclarées (ADR 0010) : TOTP (HMAC), passkeys (ES256/Ed25519), agent SSH sont
  classiques, imposés par le tiers, hors périmètre post-quantique ; ils ne protègent aucune
  donnée Hirzla.

## Hiérarchie des clés

Clé du poste → clé du membre (signature hybride, racine d'identité) → paires de l'appareil
(échange + signature, hybrides) → clé de casier (une par casier et par époque, tourne au retrait
d'un membre ou d'un appareil) → clé de donnée (une par version de secret). Clé racine du serveur
sous sceau : chiffre le stockage du serveur, n'ouvre aucun secret.

## Mode Serveur (`hirzlad`)

- Auto-hébergé, Linux x86-64, port 7443 par défaut, port d'administration séparé avec
  certificat client, adresses IP seulement, **aucune connexion sortante**.
- Aveugle : ne reçoit, ne stocke et ne journalise aucun secret en clair ni aucune clé capable
  d'en déchiffrer un. Range et redistribue des blocs chiffrés et signés.
- Droits = clés : donner accès, c'est chiffrer la clé du casier pour la personne. Le serveur ne
  peut pas s'accorder un droit. L'administrateur gère les comptes, n'a accès à aucun casier.
- Rôles : Propriétaire (lire, écrire, partager, gérer les rôles), Gestionnaire (lire, écrire,
  partager), Éditeur (lire, écrire), Lecteur (lire), Auditeur (voit le journal, sans valeur).
- Gouvernance : seul un propriétaire plus ancien agit seul ; retirer un propriétaire plus
  ancien exige un quorum (2 par défaut) ; opérations concurrentes d'une révocation en
  quarantaine (rejetées par défaut après un délai, 7 jours par défaut dans les casiers) ;
  casier gelé ; accords signés à plusieurs (ADR 0044, 0045, 0070).
- Registre de transparence des clés, en ajout seul : substitution de clé, vues divergentes ou
  retour à une sauvegarde détectés (« registre suspect », partage arrêté). Alerte si un
  appareil inconnu est inscrit au nom d'un membre.
- Journal d'audit chaîné et signé (SHA3-256), exportable (syslog TLS vers un SIEM), sans
  aucune valeur de secret.
- Hors ligne d'abord, fusion déterministe sans conflit à résoudre à la main.
- Sceau du serveur partagé entre dépositaires (quorum de parts au démarrage).
- Révocation d'un appareil seul avec rotation des clés de casier ; depuis 2.1.0, effacement
  coopératif des casiers partagés par l'appareil révoqué (ADR 0089), liste « Vos appareils ».
- Métadonnées connues du serveur (assumé) : identifiants, tailles bourrées, heures de
  connexion, graphe des opérations. Aucun contenu, aucun nom de casier.
- Prérequis (`website/docs/administrer/index.md`) : Linux x86-64 ; fichier
  `hirzlad-<v>-linux-x86_64.tar.gz` ; IP joignable (7443) + interface d'administration
  séparée ; certificats TLS de l'autorité du site, certificat d'administration, AC des clients
  d'administration ; dépositaires des parts du sceau (par exemple 3) ; aucun accès sortant.

## Chaîne de livraison

- `SHA256SUMS` à chaque release ; `SHA256SUMS.asc` (GPG) **seulement sur v1.0.0** aujourd'hui.
  N'écrire « signées GPG » que si l'`.asc` est dans la release affichée.
- Attestation de provenance Sigstore : `gh attestation verify <fichier> --repo Phdhebde/Hirzla`.
- SBOM CycloneDX (`*.cdx.json`) par exécutable et plateforme, `hirzlad`, paquets npm.
- Compilation reproductible des **exécutables Linux** (ADR 0056 ; les paquets eux-mêmes ne le
  sont pas).
- Manifeste des clients (`hirzla-clients-<plateforme>.manifest`) signé en hybride par la clé
  d'éditeur ; le noyau refuse de démarrer s'il ne vérifie pas.
- Installeurs **non signés** Authenticode ni Apple (ADR 0063) : SmartScreen et Gatekeeper
  avertissent. Signature Authenticode SignPath prévue et câblée dans `livraison.yml`
  (facultative, active si `SIGNPATH_ORGANIZATION_ID` est défini). macOS : signé « ad hoc ».
- Homebrew : `brew tap hirzla/hirzla`, `brew trust hirzla/hirzla`, `brew install --cask hirzla`.

## Position réglementaire

« Conçu selon les recommandations de l'ANSSI. Ni certifié ni qualifié à ce jour. » Dossier
d'évaluation CSPN en préparation (visée, pas obtenue). Pas d'audit externe indépendant à ce jour.
Aucune conformité revendiquée à un référentiel.

## Ce que les autres font mieux (à reconnaître honnêtement)

Applications mobiles publiées, extensions sur les boutiques, interface web, ancienneté, audits
externes publiés, signature des installeurs, grande communauté.

## Incohérences relevées dans le dépôt (à signaler dans la PR, ne pas reproduire)

1. `docs/installation.md` § 3 et § 4 et `website/docs/aide/faq.md` disent que Windows Hello,
   Touch ID et FIDO2 ne sont pas disponibles en version 1 / prévus en 1.1 : c'est livré depuis
   1.1.0 (CHANGELOG, ADR 0075, `website/docs/utiliser/deverrouillage.md`).
2. `website/docs/aide/faq.md` et `docs/installation.md` citent l'AppImage : aucune AppImage dans
   la release 2.2.0.
3. `docs/modele-de-menace.md` (ligne chaîne d'approvisionnement) dit « compilation
   reproductible et SBOM à faire » : livrés (ADR 0056, `livraison.md`, assets `*.cdx.json`).
4. `README.md`, `docs/installation.md` et `website/docs/installer/index.md` annoncent des
   empreintes « signées GPG » : `SHA256SUMS.asc` absent des releases après v1.0.0.
5. `website/docs/aide/faq.md` : « Il n'y a pas d'application mobile à ce jour » : vrai pour les
   fichiers publiés, mais Android et iOS sont en développement.
6. `website/docs/aide/faq.md` indique « KDBX 3.1 et 4 » ; le prompt de la vitrine dit KDBX 4 :
   le dépôt (ADR 0025, `crypto.md`) confirme 3.1 et 4.
