---
title: Cryptographie post-quantique
description: "Cryptographie de Hirzla 2.4.0 : ML-KEM-1024 et ML-DSA-87 hybrides avec P-384, AES-256-GCM, Argon2id, TLS SecP384r1MLKEM1024, et ce qui reste classique."
---

# Cryptographie post-quantique

Cette page décrit la cryptographie réellement utilisée par Hirzla 2.4.0 : chaque primitive, son
usage, sa bibliothèque et ses limites. En résumé : tout établissement de clé et toute signature
qui protègent des données Hirzla sont **hybrides**, une primitive classique (P-384) et une
primitive post-quantique normalisée (ML-KEM-1024, FIPS 203 ; ML-DSA-87, FIPS 204), et il faut
casser les deux pour attaquer. Quelques mécanismes imposés par des tiers restent classiques ; ils
sont listés plus bas.

Aucun algorithme n'est écrit par l'équipe : Hirzla assemble des primitives de bibliothèques
existantes. La spécification complète est dans
[`docs/crypto.md`](https://github.com/Phdhebde/Hirzla/blob/main/docs/crypto.md).

## Suite V1

Tous les objets chiffrés ou signés portent l'identifiant de suite `0x0001` (suite V1). Sauf
mention contraire, les primitives viennent d'**AWS-LC**, par la bibliothèque Rust `aws-lc-rs`
1.19.

| Fonction | Primitive | Usage dans Hirzla | Bibliothèque | Référence |
| --- | --- | --- | --- | --- |
| Établissement de clé | ECDH P-384 + ML-KEM-1024, combinés par HKDF-SHA-512 | Enveloppe des clés de casier pour chaque appareil, export de casier, courrier des accords | `aws-lc-rs` | FIPS 203, SP 800-56A |
| Signature | ECDSA P-384 (SHA-384) + ML-DSA-87 (variante pure, contexte vide, signature avec aléa) | Opérations, certificats d'appareil, attributions de rôle, têtes du registre, manifeste des clients, paquets de mise à jour, parts de recouvrement | `aws-lc-rs` | FIPS 204, FIPS 186-5 |
| Chiffrement authentifié | AES-256-GCM, nonce de 96 bits tiré par la bibliothèque, données associées obligatoires | Chaque version de secret, scellement du coffre local | `aws-lc-rs` | SP 800-38D |
| Enveloppe de clé | AES-256-KW avec remplissage | Clé de donnée sous la clé de casier, clé du poste sous chaque méthode de déverrouillage | `aws-lc-rs` | RFC 5649 |
| Dérivation | HKDF-SHA-512, sel obligatoire, contexte typé (`hirzla/v1/…`) | Toutes les clés dérivées | `aws-lc-rs` | RFC 5869 |
| Hachage | SHA-384, SHA-512 ; SHA3-256 | Registre de transparence et empreintes ; chaîne du journal d'audit | `aws-lc-rs` | FIPS 180-4, FIPS 202 |
| Mot de passe | Argon2id v1.3 | Mot de passe maître, mot de passe d'export de casier | RustCrypto `argon2` 0.6 | RFC 9106 |
| Partage de secret | Shamir sur GF(2^8), parts signées en hybride | Kit de recouvrement, sceau de `hirzlad` | `vsss-rs` 6.0.1 | (pas de norme) |
| Comparaison à temps constant | `verify_slices_are_equal` | Étiquettes, empreintes, valeurs secrètes | `aws-lc-rs` | |

Chaque signature est précédée d'une étiquette de domaine (une par rôle de clé) : une signature
produite pour un usage ne peut pas être rejouée pour un autre. L'appelant ne fournit jamais de
nonce. Une erreur de déchiffrement ne dit pas pourquoi elle a échoué.

!!! note "SLH-DSA"
    La spécification prévoit SLH-DSA-SHA2-256s (FIPS 205) **en complément** de la signature
    hybride pour les racines et les versions. `aws-lc-rs` 1.19 ne l'expose pas : il n'est pas
    utilisé aujourd'hui.

## Le combinateur hybride

Les deux secrets partagés sont combinés ainsi :

```text
ss = HKDF-SHA-512(
  ikm  = ss_ecdh || ss_mlkem,
  salt = "hirzla/kem/v1",
  info = suite_id || ct_ecdh || ct_mlkem || pk_destinataire || contexte )
```

La sortie fait 32 octets. Les deux secrets, les deux chiffrés et la clé publique du destinataire
entrent dans la dérivation : retrouver la clé suppose de casser à la fois ECDH P-384 et
ML-KEM-1024.

Côté signature, les deux composantes sont **toujours** vérifiées, et la signature n'est acceptée
que si les deux sont valides. Une signature ML-DSA-87 valide accompagnée d'une signature ECDSA
fausse est refusée, et inversement.

## Mot de passe maître : Argon2id

| Paramètre | Valeur |
| --- | --- |
| Bornes acceptées | Mémoire de 64 Mio à 4 Gio, 3 à 64 passes, parallélisme de 1 à 16, sel de 32 octets ; toute valeur hors bornes est refusée avant le calcul |
| Calibrage à la création du coffre | Durée visée d'environ 1 seconde sur le poste ; mémoire plafonnée à 1 Gio ; parallélisme égal au nombre de cœurs, borné entre 1 et 4. Le calibrage part du minimum, double la mémoire, puis ajoute des passes |
| Préparation du mot de passe | Normalisation Unicode NFC, effacement après usage |
| Frein aux essais | 3 échecs libres, puis une attente qui double à chaque échec, jusqu'à 300 s |
| Export de casier | Coût fixe : 256 Mio, 3 passes, parallélisme 4 |

Les paramètres choisis sont écrits dans l'en-tête du coffre et réutilisés à chaque ouverture.
Ils ne remplacent pas un mot de passe robuste (voir [Choisir un mot de passe maître](../guides/mot-de-passe-maitre.md)).

## Hiérarchie des clés

1. **Clé du poste** (`DeviceKey`) : 32 octets aléatoires, propres à un fichier de coffre. Elle
   est enveloppée séparément par chaque méthode de déverrouillage (mot de passe, kit de
   recouvrement, clé FIDO2, Windows Hello, Touch ID). Une clé dérivée d'elle scelle tout le
   contenu local du coffre.
2. **Clé de membre** : paire de signature hybride. Elle ne signe que les certificats et les
   révocations d'appareil, et le profil du membre.
3. **Paires de l'appareil** : une paire d'échange (ML-KEM-1024 + P-384) et une paire de
   signature (ML-DSA-87 + P-384), certifiées par la clé de membre et scellées dans le coffre.
4. **Clé de casier** : une par casier et par époque. Elle est enveloppée en hybride pour chaque
   appareil non révoqué de chaque lecteur. Elle change au retrait d'un membre ou d'un appareil.
5. **Clé de donnée** : une par version de secret, enveloppée en AES-KW sous la clé de casier.
6. **Côté serveur** : une clé racine AES-256, partagée par Shamir entre `t` dépositaires parmi
   `n`, protège une clé de stockage (second scellement de chaque enregistrement) et la clé de
   signature du serveur.

Les données associées de chaque chiffrement lient le casier, l'identifiant du bloc, l'auteur, son
rang et l'époque : un bloc déplacé ou rejoué ne se déchiffre pas.

!!! warning "Limite"
    Sans [coffre lié au poste](#coffre-lie-au-poste), la clé du poste n'est **pas** gardée par
    une puce : le mot de passe maître seul ouvre une copie du fichier, sur n'importe quelle
    machine. La protection d'un coffre copié repose alors sur Argon2id et sur la robustesse du
    mot de passe. Une clé FIDO2 inscrite ouvre aussi une copie ailleurs (c'est voulu), avec la clé
    physique et son code PIN.

### Coffre lié au poste

Depuis la 2.1.0, un coffre peut être lié au poste (méthode de type 8) : la clé de déverrouillage
dépend à la fois d'Argon2id et d'un matériau gardé par la Secure Enclave. Le mot de passe seul
n'ouvre plus une copie du fichier ailleurs, et le kit de recouvrement devient le seul recours si
le poste disparaît. Le coffre passe alors au format 4.

!!! warning "Limite"
    Le coffre lié au poste n'est disponible que sous macOS (Mac à puce Apple, seule architecture Mac publiée), et seulement
    en ligne de commande (`hirzla methods bind`). Ni Windows ni Linux.

## Le canal TLS entre le poste et le serveur

| Paramètre | Valeur |
| --- | --- |
| Bibliothèque | `rustls` 0.23 avec le fournisseur AWS-LC |
| Version | TLS 1.3 seul (pas de TLS 1.2) |
| Échange de clé | `SecP384r1MLKEM1024` (P-384 + ML-KEM-1024) en premier ; `X25519MLKEM768` (X25519 + ML-KEM-768) encore accepté ; aucun groupe classique seul |
| Certificat du serveur | Signature **classique**, émise par l'autorité de certification du site |
| Authentification réelle | Clé hybride du serveur, épinglée au rattachement ; signatures hybrides du serveur et de l'appareil liées à la session TLS par l'exportateur `EXPORTER-hirzla-v1-auth` |

**Depuis la version 2.4.0**, un poste et un serveur à jour négocient P-384 + ML-KEM-1024
(`SecP384r1MLKEM1024`), le profil de la suite de Hirzla. Le groupe `X25519MLKEM768`, seul
disponible jusqu'à la version 2.3.0, reste accepté pour les postes et les serveurs qui ne sont
pas encore à jour : une connexion avec l'un d'eux utilise ML-KEM-768 (catégorie 3 du NIST). Dans
les deux cas, le contenu qui traverse ce canal est déjà chiffré de bout en bout en ML-KEM-1024
hybride. Le canal ne protège que les métadonnées.

## Ce qui n'est pas post-quantique

| Mécanisme | Algorithme | Pourquoi | Conséquence |
| --- | --- | --- | --- |
| Déverrouillage par Windows Hello | Signature RSA 2048 | Seul mécanisme offert par le système | Un adversaire qui a lu la clé publique pendant une session ouverte, et qui disposera d'un ordinateur quantique, pourra ouvrir une copie du coffre prise ce jour-là. **Désactivé par défaut**, ajout refusé sans acceptation explicite du risque |
| Déverrouillage par Touch ID | ECDH P-256 avec la Secure Enclave | Seul mécanisme offert par le système | Même risque, même réglage par défaut |
| Clés d'accès (passkeys) | ES256 (ECDSA P-256) ou Ed25519 | Imposé par WebAuthn et le site | Un adversaire quantique obtiendrait l'accès au site, pas au coffre. Fonction désactivée par défaut dans l'extension |
| Codes TOTP | HMAC-SHA-1, SHA-256 ou SHA-512 | Imposé par le site (RFC 6238) | Symétrique : pas de risque quantique notable sur le coffre |
| Certificat TLS du serveur | Signature de l'autorité du site | Écosystème TLS | Compensé par les signatures hybrides liées à la session |
| Import KeePass | AES, ChaCha20, Salsa20, HMAC-SHA-256 | Format de KeePass | Sert seulement à lire une base KeePass, jamais à sceller un coffre Hirzla |

Le déverrouillage par clé FIDO2 (`hmac-secret`) est symétrique et n'a pas le risque de Windows
Hello et de Touch ID. Voir [Verrouiller et déverrouiller](../utiliser/deverrouillage.md).

!!! note "Coffre, export et sauvegardes : symétriques"
    Le fichier du coffre, un export de casier et une copie de sauvegarde ne contiennent aucune
    clé publique : ils sont protégés par AES-256 et Argon2id. Un algorithme symétrique à clé de
    256 bits est considéré comme robuste face à un ordinateur quantique. Leur résistance ne vient
    donc pas de l'hybride, mais de la longueur de clé et de la force du mot de passe.

## Bibliothèques et état de leur évaluation

| Bibliothèque | Rôle | État |
| --- | --- | --- |
| AWS-LC (`aws-lc-rs` 1.19) | Toutes les primitives sauf Argon2id et Shamir | Compilée **sans** son mode FIPS. AWS-LC dispose d'un module validé FIPS 140-3, mais Hirzla n'utilise pas cette variante : on ne peut pas se prévaloir de cette validation |
| RustCrypto `argon2` 0.6 | Argon2id | **Aucun audit publié**. Couvert par le vecteur de la RFC 9106 et un test croisé avec l'implémentation C de référence |
| `vsss-rs` 6.0.1 | Partage de Shamir | **Aucun audit publié** (ce n'est pas une bibliothèque RustCrypto). Couvert par des tests de propriétés, un test du χ² et un test de temps constant de type dudect ; parts authentifiées par signature hybride |
| `rustls` 0.23 | TLS 1.3 | Fournisseur AWS-LC |

Toutes les versions sont figées dans `Cargo.lock` et contrôlées par `cargo deny`.

## Agilité

Tout objet chiffré ou signé porte son identifiant de suite sur deux octets. Une suite peut être
interdite en écriture tout en restant lisible, le temps de rechiffrer les données en tâche de
fond. Si l'une des primitives de la suite V1 était cassée, l'autre moitié de l'hybride continue de
protéger les données pendant le passage à une nouvelle suite.

Pourquoi ce choix aujourd'hui : [Pourquoi le post-quantique maintenant](../guides/post-quantique.md).
