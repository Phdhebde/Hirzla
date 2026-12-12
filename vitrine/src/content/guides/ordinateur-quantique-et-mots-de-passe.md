---
title: Ordinateur quantique et mots de passe
h1: Qu’est-ce que l’ordinateur quantique change pour vos mots de passe ?
description: Shor, Grover, « enregistrer maintenant, déchiffrer plus tard », FIPS 203 et 204, hybridation selon l’ANSSI. Ce qui change pour un gestionnaire, ou pas.
answer: Un ordinateur quantique assez puissant casserait RSA et les courbes elliptiques, qui servent à échanger des clés et à signer, mais ne ferait qu’affaiblir le chiffrement symétrique comme AES-256. Pour un gestionnaire de mots de passe, le risque porte surtout sur le partage, la synchronisation et les signatures ; un mot de passe maître faible reste faible, ordinateur quantique ou pas.
datePublished: 2026-12-12
dateModified: 2026-12-12
order: 7
productLinks:
  - href: /post-quantique/
    label: Le chiffrement post-quantique hybride de Hirzla
  - href: /securite/
    label: Architecture et modèle de sécurité de Hirzla
  - href: /serveur/
    label: Partage et synchronisation avec le serveur aveugle
related:
  - creer-un-mot-de-passe-maitre
  - recommandations-anssi-cnil
  - totp-et-passkeys
sources:
  - label: NIST FIPS 203, Module-Lattice-Based Key-Encapsulation Mechanism Standard (ML-KEM, août 2024)
    href: https://csrc.nist.gov/pubs/fips/203/final
  - label: NIST FIPS 204, Module-Lattice-Based Digital Signature Standard (ML-DSA, août 2024)
    href: https://csrc.nist.gov/pubs/fips/204/final
  - label: NIST FIPS 205, Stateless Hash-Based Digital Signature Standard (SLH-DSA, août 2024)
    href: https://csrc.nist.gov/pubs/fips/205/final
  - label: ANSSI, Avis sur la migration vers la cryptographie post-quantique (suivi 2023, 21 décembre 2023)
    href: https://messervices.cyber.gouv.fr/documents-guides/Avis%20de%20l%27ANSSI%20sur%20la%20migration%20vers%20la%20cryptographie.pdf
  - label: NIST, projet Post-Quantum Cryptography
    href: https://csrc.nist.gov/projects/post-quantum-cryptography
  - label: RFC 9106, Argon2 Memory-Hard Function for Password Hashing
    href: https://www.rfc-editor.org/rfc/rfc9106
  - label: Hirzla, dossier cryptographique (docs/crypto.md)
    href: https://github.com/Phdhebde/Hirzla/blob/main/docs/crypto.md
---

L’ordinateur quantique revient souvent dans les discussions sur la sécurité, entre annonces spectaculaires et inquiétudes vagues. Pour vos mots de passe, la réalité est plus nuancée : certaines protections tomberaient, d’autres tiendraient très bien. Ce guide explique lesquelles, ce que les normes publiées en 2024 changent, et ce que cela implique concrètement pour un gestionnaire de mots de passe.

## Que casserait un ordinateur quantique ?

Un ordinateur quantique de grande taille casserait la cryptographie **à clé publique** utilisée aujourd’hui, mais pas la cryptographie **symétrique**. La distinction est essentielle.

- **L’algorithme de Shor** résout efficacement la factorisation et le logarithme discret. Ce sont les problèmes sur lesquels reposent RSA, Diffie-Hellman et les courbes elliptiques (ECDH, ECDSA, Ed25519). Avec une machine assez puissante, un attaquant retrouverait la clé privée à partir de la clé publique. Sont touchés l’**échange de clés** (comment deux appareils conviennent d’un secret commun) et les **signatures** (comment on prouve qui a écrit quoi).
- **L’algorithme de Grover** accélère la recherche exhaustive, mais seulement de façon quadratique. En théorie, il divise par deux le nombre de bits de sécurité d’une clé symétrique ou d’une fonction de hachage : une clé AES-256 garderait une marge de l’ordre de 128 bits, ce qui reste hors de portée. C’est pourquoi l’ANSSI encourage, par prudence, un niveau au moins équivalent à AES-256 pour le chiffrement par bloc et à SHA2-384 pour le hachage, dans son [avis de suivi de 2023](https://messervices.cyber.gouv.fr/documents-guides/Avis%20de%20l%27ANSSI%20sur%20la%20migration%20vers%20la%20cryptographie.pdf).

Aucune machine capable de casser RSA ou les courbes elliptiques n’existe publiquement aujourd’hui. Personne ne sait dire avec certitude quand elle existera. La question n’est donc pas « faut-il paniquer ? » mais « quelles données doivent rester secrètes assez longtemps pour que cela compte ? ».

## Pourquoi s’en soucier dès maintenant ?

Parce qu’un attaquant peut enregistrer aujourd’hui des données chiffrées et attendre de pouvoir les déchiffrer. Cette menace porte un nom : [enregistrer maintenant, déchiffrer plus tard](/glossaire/#enregistrer-maintenant-dechiffrer-plus-tard) (« harvest now, decrypt later »).

Elle ne demande aucun ordinateur quantique au moment de la collecte. Il suffit de copier un trafic réseau, une sauvegarde, ou les blocs chiffrés qui transitent par un serveur de synchronisation. Si la protection de ces données repose sur un échange de clés classique, elles deviendront lisibles le jour où une machine suffisante existera.

Or beaucoup de mots de passe vivent longtemps : l’accès à une messagerie, à une banque, à un serveur d’infrastructure, une clé Wi-Fi d’entreprise. Un secret qui a encore de la valeur dans dix ans doit être protégé contre ce qui existera dans dix ans. L’ANSSI recommande en particulier une protection hybride pour les produits destinés à protéger des informations au-delà de 2030, ou qui seront encore utilisés après 2030.

## Quelles normes post-quantiques existent ?

Le NIST a publié en août 2024 trois normes de cryptographie post-quantique, conçues pour résister aux algorithmes de Shor et de Grover.

| Norme | Algorithme | Rôle | Fondement |
| --- | --- | --- | --- |
| [FIPS 203](https://csrc.nist.gov/pubs/fips/203/final) | ML-KEM (ex-Kyber) | Établissement de clé | Réseaux euclidiens |
| [FIPS 204](https://csrc.nist.gov/pubs/fips/204/final) | ML-DSA (ex-Dilithium) | Signature | Réseaux euclidiens |
| [FIPS 205](https://csrc.nist.gov/pubs/fips/205/final) | SLH-DSA (ex-SPHINCS+) | Signature | Fonctions de hachage |

Ces algorithmes sont récents à l’échelle de la cryptographie. L’ANSSI rappelle que plusieurs candidats post-quantiques ont subi des attaques classiques ces dernières années, et en tire une conclusion nette : il faut les **combiner** avec des algorithmes classiques éprouvés.

## Que recommande l’ANSSI ?

L’ANSSI recommande l’**hybridation** : combiner un algorithme post-quantique avec un algorithme classique bien étudié, de sorte qu’il faille casser les deux. Dans son avis de suivi du 21 décembre 2023, elle « insiste toujours fortement sur la nécessité de l’hybridation partout où une protection post-quantique est nécessaire, à la fois à court et à moyen terme ».

Les points clés de cet avis :

- **Hybridation** de tout algorithme post-quantique asymétrique, sauf les signatures fondées sur le hachage (SLH-DSA, XMSS, LMS), pour lesquelles elle peut être facultative.
- **Niveaux de sécurité élevés** : de préférence le niveau 5 du NIST (équivalent AES-256), à défaut le niveau 3, pour ML-KEM comme pour ML-DSA.
- **Symétrique dimensionné large** : au moins AES-256 et SHA2-384.
- **Transition progressive**, en priorité pour les produits qui protègent des informations sur la durée.

L’avis complet est publié par l’ANSSI : [Avis de l’ANSSI sur la migration vers la cryptographie post-quantique (suivi 2023)](https://messervices.cyber.gouv.fr/documents-guides/Avis%20de%20l%27ANSSI%20sur%20la%20migration%20vers%20la%20cryptographie.pdf).

## Qu’est-ce que cela change pour un gestionnaire de mots de passe ?

Pour un gestionnaire de mots de passe, le risque quantique porte sur tout ce qui utilise une clé publique, c’est-à-dire tout ce qui sort de votre poste. Le coffre local, lui, repose surtout sur du symétrique.

| Fonction du gestionnaire | Mécanisme en jeu | Exposition au quantique |
| --- | --- | --- |
| Chiffrement du coffre sur le disque | Symétrique (AES) et dérivation du mot de passe maître | Faible si AES-256 et mot de passe maître robuste |
| Partage d’un mot de passe avec un collègue | Échange de clé (chiffrer pour quelqu’un) | Forte avec un échange classique seul |
| Synchronisation entre appareils | Échange de clé, puis canal de transport | Forte si le contenu n’est protégé que par TLS classique |
| Preuve de l’auteur d’une modification, droits d’accès | Signature | Forte avec une signature classique seule |
| Mises à jour du logiciel | Signature de l’éditeur | Forte avec une signature classique seule |

Concrètement, les questions à poser à un gestionnaire sont : le partage et la synchronisation reposent-ils sur un échange de clé post-quantique, ou au moins hybride ? Les signatures qui protègent les droits et les mises à jour sont-elles hybrides ? Le chiffrement symétrique est-il en 256 bits ?

## Qu’est-ce que l’ordinateur quantique ne change pas ?

L’ordinateur quantique ne rend pas robuste un mot de passe faible, et ne rend pas fragile un mot de passe fort. La plupart des risques quotidiens n’ont rien de quantique.

- **Un mot de passe maître faible reste faible.** Si quelqu’un obtient une copie de votre coffre, il essaiera de deviner le mot de passe maître. Grover n’apporte en théorie qu’une accélération quadratique, difficile à exploiter contre une fonction comme Argon2id ([RFC 9106](https://www.rfc-editor.org/rfc/rfc9106)) qui exige beaucoup de mémoire à chaque essai. Mais un mot de passe tiré d’un dictionnaire tombe déjà avec un ordinateur ordinaire. Notre guide pour [créer un mot de passe maître](/guides/creer-un-mot-de-passe-maitre/) explique comment en choisir un qui tienne.
- **L’hameçonnage, les logiciels espions et la réutilisation** restent les causes les plus courantes de comptes volés.
- **La sécurité des sites eux-mêmes** ne dépend pas de votre gestionnaire. Si un site stocke mal ses mots de passe et subit une fuite, la seule parade est d’avoir un mot de passe unique pour ce site (voir [que faire après une fuite de mots de passe](/guides/apres-une-fuite-de-mots-de-passe/)).
- **Les codes TOTP et les clés d’accès (passkeys)** utilisent des algorithmes classiques choisis par le site, pas par votre gestionnaire. Leur évolution dépend des sites et des normes WebAuthn.

## Comment Hirzla applique-t-il ces principes ?

Hirzla combine, pour chaque opération à clé publique, un algorithme classique et un algorithme post-quantique normalisé : il faut casser les deux. Le chiffrement symétrique est en 256 bits partout. Les paramètres sont publiés dans le [dossier cryptographique](https://github.com/Phdhebde/Hirzla/blob/main/docs/crypto.md).

| Fonction | Mécanisme | Référence |
| --- | --- | --- |
| Établissement de clé | ECDH P-384 + ML-KEM-1024, combinés par HKDF-SHA-512 | FIPS 203 |
| Signature | ECDSA P-384 + ML-DSA-87, les deux doivent vérifier | FIPS 204 |
| Chiffrement authentifié | AES-256-GCM, une clé par version de secret | SP 800-38D |
| Enveloppe de clés | AES-256-KW avec remplissage | RFC 5649 |
| Hachage | SHA-384, SHA-512 ; SHA3-256 pour le journal d’audit | FIPS 180-4, FIPS 202 |
| Dérivation | HKDF-SHA-512 | RFC 5869 |
| Mot de passe maître | Argon2id, 64 Mio minimum, calibré par poste | RFC 9106 |

ML-KEM-1024 et ML-DSA-87 correspondent au niveau 5 du NIST, celui que l’ANSSI recommande de préférence. Le post-quantique s’applique au partage des casiers, à la signature de chaque modification, à l’attribution des rôles, au manifeste des exécutables et aux paquets de mise à jour. Le transport vers le serveur utilise TLS 1.3 avec un groupe hybride, mais le contenu est de toute façon chiffré de bout en bout avant de partir.

Ce que Hirzla ne fait pas, ou pas encore :

- **SLH-DSA (FIPS 205) n’est pas utilisé aujourd’hui** : la bibliothèque cryptographique retenue ne l’expose pas.
- **Les codes TOTP, les clés d’accès et l’agent SSH restent classiques** : ces mécanismes sont imposés par le site ou le serveur, et sont hors du périmètre post-quantique de Hirzla. Ils ne protègent aucune donnée de Hirzla (voir le guide [codes TOTP et clés d’accès](/guides/totp-et-passkeys/)).
- **Windows Hello et Touch ID reposent sur une cryptographie classique.** C’est pourquoi ces méthodes de déverrouillage sont désactivées par défaut, et ne s’activent qu’après un avertissement. Une clé de sécurité FIDO2 n’a pas ce risque, et le mot de passe maître reste toujours valable.
- **Aucune certification.** Hirzla est conçu selon les recommandations de l’ANSSI. Ni certifié ni qualifié à ce jour.

Le générateur de mots de passe de l’application affiche l’entropie face à une recherche classique et face à une recherche quantique, ce qui permet de voir concrètement la marge d’un mot de passe. Pour aller plus loin, la page [Hirzla et le post-quantique](/post-quantique/) et la [documentation sur le chiffrement post-quantique](https://phdhebde.github.io/Hirzla/decouvrir/post-quantique/) détaillent ces choix.
