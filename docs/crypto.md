# Cryptographie

Chaque opération asymétrique combine un algorithme classique et un algorithme
post-quantique normalisé : il faut casser les deux. Le symétrique est en 256 bits partout.

> Ce document est le dossier cryptographique v0. Chaque ligne doit être revalidée contre les
> guides ANSSI en vigueur (sélection d'algorithmes, règles sur les mécanismes) avant le gel.

## Suite V1 (`SuiteId 0x0001`)

| Fonction | Mécanisme | Référence |
| --- | --- | --- |
| Établissement de clé | ECDH P-384 + ML-KEM-1024, combinés par KDF | FIPS 203 |
| Signature | ECDSA P-384 + ML-DSA-87, les deux doivent vérifier | FIPS 204 |
| Signature des racines et des versions | SLH-DSA-SHA2-256s, **en complément** d'une signature hybride, quand AWS-LC l'exposera ; absent d'`aws-lc-rs` 1.19 et non utilisé aujourd'hui (ADR 0043) | FIPS 205 |
| Chiffrement authentifié | AES-256-GCM, une clé par version de secret | SP 800-38D |
| Enveloppe de clés | AES-256-KW avec remplissage | RFC 5649 |
| Hachage | SHA-384, SHA-512 ; SHA3-256 pour le journal d'audit (`docs/evenements.md`) | FIPS 180-4, 202 |
| Dérivation | HKDF-SHA-512, contexte et destinataire liés | RFC 5869 |
| Mot de passe | Argon2id, 64 Mio minimum, calibré par poste | RFC 9106 |
| Partage de secret | Shamir sur GF(2^8), parts authentifiées | — |

### Combinaison hybride

```text
ss = HKDF-SHA-512(
  ikm  = ss_ecdh || ss_mlkem,
  salt = "hirzla/kem/v1",
  info = suite_id || ct_ecdh || ct_mlkem || pk_destinataire || contexte )
```

Les deux secrets, les deux chiffrés et l'identité du destinataire entrent dans la dérivation.

Format exact, figé par `hirzla-crypto` (module `kem`) et par le vecteur
`crates/hirzla-crypto/tests/vectors/hybrid-kem-v1.txt` :

| Élément | Valeur |
| --- | --- |
| `ss_ecdh` | Coordonnée x du point partagé P-384, 48 octets |
| `ss_mlkem` | Secret partagé ML-KEM-1024, 32 octets |
| `suite_id` | 2 octets, gros-boutiste (`00 01` pour V1) |
| `ct_ecdh` | Clé publique éphémère P-384, SEC 1 non compressée, 97 octets |
| `ct_mlkem` | Chiffré ML-KEM-1024, 1 568 octets |
| `pk_destinataire` | Clé publique encodée complète, 1 667 octets (ci-dessous) |
| `contexte` | Octets fournis par l'appelant, de 1 à 4 096 |
| Sortie | `L = 32` octets |

Encodages, tous préfixés par `suite_id`. Toute autre longueur, suite ou valeur est refusée :

| Objet | Composition | Longueur |
| --- | --- | --- |
| Clé publique | `suite_id` ‖ point P-384 SEC 1 non compressé (97) ‖ clé d'encapsulation ML-KEM-1024 (1 568) | 1 667 |
| Chiffré | `suite_id` ‖ point éphémère P-384 (97) ‖ chiffré ML-KEM-1024 (1 568) | 1 667 |
| Clé privée | `suite_id` ‖ scalaire P-384 gros-boutiste (48) ‖ clé de décapsulation ML-KEM-1024 développée (3 168) | 3 218 |

Contrôles à la lecture :

- point P-384 : préfixe `04`, point sur la courbe ;
- clé d'encapsulation ML-KEM : contrôle de module de FIPS 203 (§ 7.2), appliqué par AWS-LC ;
- clé privée : contrôle de cohérence de FIPS 203 (§ 7.3), `ek` inclus égal à la clé publique et
  `H(ek)` inclus égal à `SHA3-256(ek)` ; point P-384 recalculé égal à la clé publique.

Tests : vecteurs NIST ACVP ML-KEM-1024 (génération, encapsulation, décapsulation, contrôles de
clés) et CAVP ECDH P-384 ; tests croisés entre `aws-lc-rs` et RustCrypto (ADR 0009).

### Signature hybride

Module `sign` de `hirzla-crypto`. Une signature n'est valide que si **les deux** composantes
vérifient ; les deux sont toujours évaluées.

```text
M = étiquette de domaine (ASCII) ‖ 0x00 ‖ message
signature = suite_id ‖ ECDSA-P384-SHA384(M) en r ‖ s ‖ ML-DSA-87.Sign(M, ctx = "")
```

| Objet | Composition | Longueur |
| --- | --- | --- |
| Clé publique | `suite_id` ‖ point P-384 SEC 1 non compressé (97) ‖ clé publique ML-DSA-87 (2 592) | 2 691 |
| Signature | `suite_id` ‖ `r ‖ s` (96) ‖ signature ML-DSA-87 (4 627) | 4 725 |
| Clé privée | `suite_id` ‖ scalaire P-384 gros-boutiste (48) ‖ graine ML-DSA-87 `ξ` (32) | 82 |

- ML-DSA-87 : interface externe, pure (sans pré-hachage), contexte FIPS 204 vide, signature
  avec aléa (variante « hedged »). La séparation de domaine est dans `M`.
- Domaines typés, un rôle de clé par domaine (ADR 0011) :

| Rôle | Étiquettes |
| --- | --- |
| Membre | `hirzla/v1/device-cert`, `hirzla/v1/device-revoke`, `hirzla/v1/member-profile` (ADR 0069) |
| Appareil | `hirzla/v1/op`, `hirzla/v1/approval`, `hirzla/v1/device-auth`, `hirzla/v1/exchange-file`, `hirzla/v1/device-enrol`, `hirzla/v1/recovery-share`, `hirzla/v1/device-audit-checkpoint`, `hirzla/v1/quorum-mail` (ADR 0070) |
| Serveur | `hirzla/v1/server-auth`, `hirzla/v1/receipt`, `hirzla/v1/audit-checkpoint`, `hirzla/v1/keylog-head` |
| Plan de contrôle Hornn (vérifiée seulement) | `hirzla/v1/hornn-session-grant` (`integration-hornn.md` § 3.3, ADR 0031) |
| Éditeur (vérifiée seulement par les postes) | `hirzla/v1/client-manifest`, `hirzla/v1/update-package`, `hirzla/v1/release-notice` (`livraison.md` § 7, § 8 et § 8.1, ADR 0042, 0043, 0094) |

- Au chargement d'une clé privée, les deux clés publiques sont recalculées et comparées à la
  clé publique attendue, à temps constant.

Tests : NIST ACVP ML-DSA-87 (génération, vérification, signature déterministe), CAVP ECDSA
P-384/SHA-384 (vérification, paires de clés), tests croisés avec RustCrypto dans les deux sens.

### Sceau symétrique

Module `sym`. Chaque sceau tire une clé de donnée, un nonce et un identifiant de bloc :

```text
boîte = suite_id ‖ block_id (16) ‖ AES-256-KWP(KEK, DK) (40) ‖ nonce (12)
        ‖ AES-256-GCM(DK, nonce, clair, AAD = block_id ‖ aad) ‖ étiquette (16)
```

- `aad` est obligatoire, de 1 à 65 536 octets. Clair : au plus 1 Gio.
- Tout échec de descellement donne la même erreur, quelle qu'en soit la cause.

Tests : NIST CAVP AES-256-GCM (IV de 96 bits, étiquette de 128 bits) et AES-256-KWP, propriété
« sceller puis desceller redonne l'entrée », toute modification d'un octet refusée, tests
croisés avec RustCrypto `aes-gcm` et `aes-kw`.

### Enveloppe de clé

- Clé enveloppée sous une clé : AES-256-KWP d'une clé de 32 octets, 40 octets (RFC 5649).
- Clé enveloppée pour un destinataire (module `envelope`) : établissement hybride avec le
  contexte de l'appelant, puis AES-256-KWP de la clé sous le secret établi.
  `enveloppe = chiffré hybride (1 667) ‖ clé enveloppée (40)`, soit 1 707 octets.

### Dérivation

Module `kdf`. HKDF-SHA-512, sortie de 32 octets, `info` construit uniquement depuis une
étiquette typée. Chaque élément, le nom compris, est préfixé par sa longueur sur 2 octets
gros-boutistes :

```text
info = len(nom) ‖ nom ‖ len(p1) ‖ p1 ‖ len(p2) ‖ p2 ‖ …
```

| Étiquette | Nom | Paramètres | `info` (hexadécimal) |
| --- | --- | --- | --- |
| Déverrouillage | `hirzla/v1/unlock` | rang de la méthode (1 octet), type de méthode (1 octet) | `0010` ‖ nom ‖ `0001` ‖ rang ‖ `0001` ‖ type |
| Clé d'emballage locale | `hirzla/v1/device-wrap` | aucun | `0015` ‖ nom |
| Clé d'export de casier | `hirzla/v1/locker-export-key` | aucun ; sel = `export_id` (ADR 0077) | `001b` ‖ nom |
| Secret d'une méthode matérielle | `hirzla/v1/hardware-secret` | type de méthode (1 octet) ; ikm = matériau libéré (ADR 0075, `format.md` § 4.2.1) | `0019` ‖ nom ‖ `0001` ‖ type |
| Secret de la méthode liée au poste | `hirzla/v1/bound-secret` | type de méthode (1 octet) ; ikm = sortie Argon2id ‖ matériau du poste (ADR 0087, `format.md` § 4.2.2) | `0016` ‖ nom ‖ `0001` ‖ type |

Le sel est obligatoire. Tests : vecteurs Wycheproof HKDF-SHA-512 (le NIST n'en publie pas pour
HKDF seul), test croisé avec RustCrypto `hkdf`, vecteurs figés des étiquettes
(`crates/hirzla-crypto/tests/vectors/hirzla-kdf-v1.txt`, calculés par une troisième
implémentation indépendante).

### Mot de passe : Argon2id

Module `password`, bibliothèque RustCrypto `argon2` (ADR 0012). Argon2id, version 1.3, sortie
de 32 octets, sans secret ni données associées.

| Paramètre | Plancher | Plafond |
| --- | --- | --- |
| Mémoire `m` | 65 536 Kio (64 Mio) | 4 194 304 Kio (4 Gio) |
| Passes `t` | 3 | 64 |
| Parallélisme `p` | 1 | 16 |
| Sel | 32 octets d'aléa | — |

Les paramètres sont stockés à côté de ce que la clé protège, en 45 octets :
`0x13` ‖ `m` (4, gros-boutiste) ‖ `t` (4) ‖ `p` (4) ‖ sel (32). Aucune valeur hors bornes ne peut
être construite, décodée ni utilisée. Le calibrage part du plancher, double la mémoire jusqu'au
maximum choisi pour le poste, puis augmente `t` vers la durée visée. Le mot de passe et la clé
dérivée sont effacés après usage. Le mot de passe est normalisé (NFC) par l'appelant.

Tests : vecteur Argon2id de la RFC 9106 (§ 5.3) ; tests croisés avec l'implémentation C de
référence (`argon2-kdf`) sous Linux et macOS.

### Partage de secret : Shamir

Module `shamir`, arithmétique `vsss-rs` (`Gf256`, sans table, version figée `=6.0.1`, ADR 0012).
Les parts sont **authentifiées par Hirzla** :

| Morceau | Longueur | Contenu |
| --- | --- | --- |
| `suite_id` | 2 | |
| identifiant du partage | 16 | Aléa |
| seuil, nombre, rang | 1 + 1 + 1 | `2 ≤ t ≤ n ≤ 255`, `1 ≤ rang ≤ n` |
| empreinte du secret | 48 | SHA-384 du secret |
| empreinte du signataire | 48 | SHA-384 de la clé de vérification de l'appareil qui partage |
| longueur de la part | 2 | 33 pour un secret de 32 octets |
| part | 33 | identifiant ‖ valeur (`vsss-rs`) |
| signature | 4 725 | Signature hybride de tout ce qui précède, domaine `hirzla/v1/recovery-share` |

- À la reconstitution, chaque part doit porter l'empreinte de la **clé épinglée** fournie par
  l'appelant, et sa signature est vérifiée avec cette clé. Une clé jointe aux parts n'est
  jamais utilisée.
- Toutes les parts doivent venir du même partage (identifiant, seuil, nombre, empreinte du
  secret), sans rang répété. Le secret reconstruit doit redonner l'empreinte signée.
- Pas de partage vérifiable de Feldman ou Pedersen : leurs engagements reposent sur le
  logarithme discret, cassé par un adversaire quantique.

Tests : tout sous-ensemble de `t` parts reconstruit le secret, `t − 1` parts sont refusées, une
part isolée d'un partage 2 sur `n` est uniforme (test du χ²), parts forgées ou resignées
refusées. Test de temps constant de type dudect (test t de Welch, deux classes de secrets),
lancé à la demande en mode release : |t| ≤ 2,4 sur trois passes de 50 000 mesures (seuil
d'alerte 4,5).

### Lecture des bases KeePass (KDBX 3.1 et 4)

Module `kdbx` (ADR 0025), utilisé **uniquement pour l'import**, jamais pour sceller un coffre
Hirzla. AES-256-CBC, AES-256-ECB (dérivation AES-KDF, bornée à 10⁹ tours), HMAC-SHA-256 et
SHA-256/512 viennent d'AWS-LC ; Argon2d/Argon2id de `argon2` ; ChaCha20 brut (RFC 8439) de
RustCrypto `chacha20` (version figée `=0.10.2`), faute d'un ChaCha20 sans authentification dans
AWS-LC ; Salsa20 (flux interne des bases KDBX 3.1) de RustCrypto `salsa20` (version figée
`=0.11.0`, sans `unsafe`), absent d'AWS-LC. Les secrets TOTP en base32 et les clés de
fichier clé en hexadécimal sont décodés par `data-encoding` (version figée `=2.11.1`, ADR 0025)
dans une mémoire effacée. Les HMAC d'en-tête et de blocs (KDBX 4) sont
comparés en temps constant avant tout déchiffrement ; en KDBX 3.1, qui n'a pas de HMAC, les
octets de départ, le SHA-256 de chaque bloc et l'empreinte d'en-tête du document le sont. Risque résiduel accepté par le mainteneur
(2026-11-15) : `chacha20` contient du code SIMD `unsafe` ; c'est la base auditée par NCC Group
en 2020 avec `chacha20poly1305`.

## Hiérarchie de clés

1. **Clé du poste** : gardée par la puce de sécurité ou une clé FIDO2, à défaut dérivée du
   mot de passe maître par Argon2id. Elle ouvre le coffre local.
2. **Clé du membre** : une paire hybride de signature, racine de l'identité du membre.
   Elle ne signe que des certificats et des révocations d'appareil. Clé privée sur les seuls
   appareils de certification. Clé publique au registre (ADR 0011).
3. **Paires de l'appareil** : une paire hybride d'échange, une paire hybride de signature,
   propres à chaque appareil et certifiées par la clé du membre. Clés privées scellées par la
   clé du poste. L'appareil signe avec elles tout ce qu'il émet.
4. **Clé de casier** : une par casier et par époque, enveloppée pour chaque appareil non
   révoqué de chaque membre autorisé à lire. Elle tourne quand un membre ou un appareil est retiré.
5. **Clé de donnée** : une par version de secret, enveloppée par la clé de casier.
6. **Clé racine du serveur** : AES-256 sous sceau (HSM, quorum, TPM). Elle chiffre le stockage
   du serveur une seconde fois et protège ses clés de signature. Elle n'ouvre aucun secret.

Les données associées de chaque chiffrement lient l'identifiant du casier, un identifiant de
bloc opaque, l'auteur, son rang et l'époque de la clé : un bloc déplacé ou rejoué ailleurs ne se
déchiffre pas. L'identifiant du secret est dans le chiffré, pour que le serveur n'apprenne pas
quel secret change (`docs/format.md` § 7.2).

## Transport

TLS 1.3 uniquement. Groupes : `SecP384r1MLKEM1024` (profil strict, en premier), `X25519MLKEM768`
(compatibilité, pour les postes livrés jusqu'à la 2.3.0, à retirer ensuite ; ADR 0028). Le TLS
n'est qu'une première couche : le contenu est déjà chiffré de bout en bout.

## Agilité

Tout objet chiffré ou signé porte son `SuiteId` sur deux octets. Une suite peut être interdite
en écriture tout en restant lisible, le temps d'un rechiffrement en tâche de fond.

## Avis de l'ANSSI du 18 décembre 2026

Avis « Courbes elliptiques et transition post-quantique » : la confiance dans le logarithme
discret sur courbes elliptiques est remise en question ; l'ANSSI demande d'accélérer la
transition post-quantique, des courbes d'au moins 384 bits et un RSA d'au moins 3 072 bits à
titre transitoire, l'hybridation, un inventaire cryptographique et la crypto-agilité. Position
de Hirzla :

| Exigence de l'avis | Hirzla |
| --- | --- |
| Hybrider classique et post-quantique, échange de clés hybride au plus tôt | Tenu : toute la suite V1 est hybride (règle 2 de `CLAUDE.md`) |
| Courbes d'au moins 384 bits | Tenu pour tout ce qui protège une donnée Hirzla : P-384 partout dans la suite V1 ; TLS en `SecP384r1MLKEM1024` depuis le 2026-12-18 |
| Signatures transitoires d'au moins 384 bits | Tenu : ECDSA P-384 + ML-DSA-87 (clés de membre, d'appareil, d'éditeur, manifestes). Clé GPG de livraison en P-384 ou RSA 4096 (`guide-signature.md` § 1.5) |
| Inventaire cryptographique | Ce document, listes exhaustives |
| Crypto-agilité | `SuiteId` sur chaque objet, suite interdite en écriture puis rechiffrée (§ Agilité) |

Écarts connus, tous hors de la protection cryptographique des données :

- **TLS `X25519MLKEM768`** encore accepté pour les postes livrés jusqu'à la 2.3.0 : hybride,
  mais X25519 fait 255 bits. Le contenu transporté est déjà chiffré en P-384 + ML-KEM-1024.
  À retirer quand plus aucune version supportée n'en dépend.
- **Déverrouillage par Windows Hello (RSA 2048) et Touch ID (P-256)** (ADR 0075) : imposés par
  le matériel, désactivés par défaut, ajoutés au mot de passe maître sans le remplacer. La clé publique
  de la méthode n'est jamais écrite dans le coffre, donc un fichier volé ne donne aucune prise
  à une attaque « stocker maintenant, déchiffrer plus tard ».
- **Attestations de construction GitHub** (Sigstore, ECDSA P-256) : en complément seulement de
  la signature hybride de la clé d'éditeur, jamais à sa place.
- **Mécanismes d'interopérabilité** (section suivante) : choisis par le tiers, ils ne protègent
  jamais une donnée Hirzla.

L'annexe de l'avis sur les protocoles (`ECC256_annexe.pdf`) reste à relire : elle n'a pas pu
être téléchargée depuis l'environnement de développement le 2026-12-18.

## Mécanismes d'interopérabilité

Certains secrets stockés imposent un mécanisme choisi par un tiers (ADR 0010). Ces mécanismes
sont **hors du périmètre post-quantique** : la règle « tout asymétrique est hybride » ne
s'applique pas à eux.

| Usage | Mécanismes admis | Référence |
| --- | --- | --- |
| Code TOTP | HMAC-SHA-1, HMAC-SHA-256, HMAC-SHA-512 | RFC 6238, RFC 2104 |
| Clé d'accès (WebAuthn) | ECDSA P-256 (ES256), Ed25519 (EdDSA) | W3C WebAuthn niveau 2 |
| Agent SSH, signature | Ed25519, ECDSA P-256 et P-384 | RFC 8709, RFC 5656 |
| Agent SSH, vérification d'une clé d'hôte | Ed25519, ECDSA P-256, P-384 et P-521, RSA de 2 048 à 8 192 bits avec SHA-256 ou SHA-512 | RFC 8709, RFC 5656, RFC 8332 |

Règles :

- La liste est exhaustive. Une clé RSA de l'utilisateur est stockée, jamais utilisée ; RSA ne sert qu'à
  vérifier la signature d'un hôte SSH.
- **TOTP** (ADR 0078) : `hirzla_crypto::totp` prend le HMAC d'AWS-LC
  (`HMAC_SHA1_FOR_LEGACY_USE_ONLY`, `HMAC_SHA256`, `HMAC_SHA512`) et n'ajoute que la
  troncature dynamique décimale de la RFC 4226 § 5.3, sans clé ni dérivation. Bornes : graine
  10 à 128 octets, 6 à 8 chiffres, période 15 à 300 s. Tests : les 18 vecteurs de la RFC 6238
  annexe B et les 10 de la RFC 4226 annexe D. Le code (`TotpCode`) est effacé à la libération
  et n'a pas de `Debug`. La clé TOTP saisie (`otpauth://` ou base32) est décodée par
  `data-encoding` dans une mémoire effacée (`hirzla_vault::totp`).
- **Clés d'accès** (ADR 0079) : `hirzla_crypto::webauthn` génère et signe par AWS-LC
  (`ECDSA_P256_SHA256_ASN1_SIGNING`, Ed25519), encode les COSE_Key et l'objet d'attestation
  `none` par `coset` (et le `ciborium` qu'il fournit), et juxtapose les octets de
  `authenticatorData` dans l'ordre de la norme (WebAuthn niveau 3, § 6.1). La clé privée
  (COSE_Key) vit en mémoire effacée ; les valeurs CBOR qui la portent pendant l'encodage
  sont effacées avant d'être libérées. Tests : vecteur Ed25519 de la RFC 8032 § 7.1,
  signatures ES256 vérifiées par `p256` (RustCrypto, tests seulement), structure de
  `authenticatorData` et de l'objet d'attestation. AAGUID : `2fa85023-8b77-4fd4-8f96-909ee56f3895`.
- **Clés SSH** (ADR 0109) : `hirzla_crypto::ssh` lit et déchiffre le fichier `openssh-key-v1` par
  `ssh-key` 0.6.7 (RustCrypto, figé, `forbid(unsafe_code)`, sans audit public connu), compilé sans ses
  moteurs de signature, et signe par AWS-LC (Ed25519, `ECDSA_P256_SHA256_FIXED_SIGNING`,
  `ECDSA_P384_SHA384_FIXED_SIGNING`), qui vérifie que les deux moitiés de la clé correspondent.
  `ssh-key` et `ssh-encoding` encodent la signature. Aucune fonction ne signe des octets quelconques :
  la demande est d'abord décodée et comparée (`api-locale.md` § 33.3). Au plus 1 024 tours de
  `bcrypt-pbkdf`. `ssh-key` efface la clé privée et le texte déchiffré ; `bcrypt-pbkdf` 0.10.0 n'efface
  pas son tampon de travail sur la pile. Tests : signatures ECDSA vérifiées par `p256` et `p384`
  (RustCrypto, tests seulement), fichiers écrits par `ssh-keygen`, un refus par champ de la demande.
- **Clés d'hôte SSH** (ADR 0109 § 4) : `hirzla_crypto::ssh::HostKey` lit la clé par `ssh-key` et vérifie
  la signature de l'hôte sur l'identifiant de session par AWS-LC. C'est l'hôte qui choisit le mécanisme.
  Refusés : `ssh-rsa` (SHA-1), DSA, clés matérielles, certificats. Empreinte : SHA-256 de la clé publique,
  comme `ssh-keygen -l`. Clé publique et données publiques : aucun secret n'est en jeu.
- Ces mécanismes ne protègent jamais une donnée Hirzla. Ils ne s'appliquent qu'au secret
  stocké, pour le protocole du tiers.
- Ils tournent dans le noyau (sauf la vérification d'une clé d'hôte, faite par l'application), avec une bibliothèque auditée (ADR 0009). La clé ou la graine
  ne quitte jamais le noyau : l'interface reçoit le code ou la signature.

## Bibliothèques pressenties

`aws-lc-rs` (socle), `libcrux` ou RustCrypto (seconde implémentation pour tests croisés),
`rustls`, `zeroize`, `secrecy`, `subtle`. À confirmer à l'étape 2 de `docs/PROMPTS.md`.

## Règles d'implémentation

- Aucun algorithme implémenté par l'équipe.
- Vecteurs officiels pour chaque primitive, tests croisés entre deux implémentations.
- Aucun nonce choisi par l'appelant : l'API ne l'expose pas.
- Comparaisons à temps constant, secrets typés et effacés.
- Une erreur de déchiffrement ne dit jamais pourquoi elle a échoué.
