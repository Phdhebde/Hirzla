---
title: Pourquoi le post-quantique maintenant
description: "Pourquoi un gestionnaire de mots de passe post-quantique dès aujourd'hui : « enregistrer aujourd'hui, déchiffrer demain », ML-KEM-1024, hybride."
---

# Pourquoi le post-quantique maintenant

Un ordinateur quantique suffisamment puissant casserait les algorithmes à clé publique utilisés
partout aujourd'hui (RSA, courbes elliptiques). Un attaquant peut **enregistrer aujourd'hui** des
données chiffrées pour les **déchiffrer demain**, quand il en aura les moyens. Hirzla combine
donc, pour chaque opération à clé publique qui protège vos secrets, un algorithme classique et un
algorithme post-quantique normalisé par le NIST : ML-KEM-1024 pour l'échange de clé, ML-DSA-87
pour la signature. Il faut casser les deux.

## « Enregistrer aujourd'hui, déchiffrer demain »

Personne ne sait dire quand un ordinateur quantique capable de casser RSA ou les courbes
elliptiques existera, ni s'il existera. Mais la question n'est pas seulement « quand » :

- des données chiffrées interceptées ou volées aujourd'hui peuvent être **conservées** des
  années ;
- un mot de passe d'administration, une clé d'infrastructure ou un secret d'entreprise reste
  souvent utile longtemps ;
- changer d'algorithme dans un produit déployé prend du temps : format des fichiers, protocole,
  parc à mettre à jour.

Un gestionnaire de mots de passe qui partage des secrets en équipe fait circuler des clés
chiffrées par clé publique. C'est précisément ce qu'un attaquant patient a intérêt à garder.

## Ce que fait Hirzla

### Chiffrement hybride

| Fonction | Classique | Post-quantique | Combinaison |
| --- | --- | --- | --- |
| Échange de clé (partage d'un casier, export, accords) | ECDH P-384 | **ML-KEM-1024** (FIPS 203) | Les deux secrets, les deux chiffrés et la clé du destinataire entrent dans une dérivation HKDF-SHA-512 : retrouver la clé demande de casser les deux. |
| Signature (opérations, rôles, appareils, registre, mises à jour) | ECDSA P-384 | **ML-DSA-87** (FIPS 204) | Les deux signatures sont toujours vérifiées et doivent toutes deux être valides. |

ML-KEM-1024 et ML-DSA-87 sont les variantes de plus haut niveau de sécurité des normes FIPS 203
et FIPS 204 du NIST. Les primitives viennent de la bibliothèque AWS-LC, par `aws-lc-rs`, et
sont testées contre les vecteurs officiels du NIST.

### Pourquoi hybride et pas seulement post-quantique

Les algorithmes post-quantiques sont récents. Une faiblesse peut encore y être découverte, dans
l'algorithme ou dans une implémentation. En gardant un algorithme classique éprouvé à côté,
Hirzla reste au moins aussi solide qu'un produit classique si l'algorithme post-quantique
tombait, et protégé contre l'ordinateur quantique si c'est le classique qui tombe. C'est
l'approche que l'ANSSI recommande pour la période de transition.

### Le chiffrement symétrique

Vos secrets eux-mêmes sont chiffrés en **AES-256-GCM**, et le coffre local est protégé par votre
mot de passe maître passé par **Argon2id**. Ces mécanismes symétriques ne sont pas menacés de la
même façon : l'algorithme de Grover réduit de moitié, en bits, la marge d'une clé symétrique, et
une clé de 256 bits garde une marge confortable. Le coffre et l'export d'un casier résistent donc
à un adversaire quantique parce qu'ils sont symétriques en 256 bits, pas grâce à l'hybride.

## Ce qui n'est pas post-quantique

Hirzla le dit plutôt que de le cacher :

| Élément | Algorithme | Pourquoi |
| --- | --- | --- |
| Windows Hello | RSA | Imposé par le système. Désactivé par défaut ; à autoriser explicitement après un avertissement. |
| Touch ID | ECDH P-256 avec la Secure Enclave | Imposé par le matériel Apple. Désactivé par défaut, même avertissement. |
| Clés d'accès (passkeys) | ES256 ou Ed25519 | Imposé par les sites et la norme WebAuthn. Désactivé par défaut dans l'extension. |
| Codes TOTP | HMAC-SHA-1, SHA-256 ou SHA-512 | Imposé par les sites (exception déclarée, ADR 0010). |
| Canal TLS vers `hirzlad` | P-384 + ML-KEM-1024 | Hybride. Depuis la version 2.4.0 ; avec un poste ou un serveur plus ancien, la connexion se fait en X25519 + ML-KEM-768. Le contenu est de toute façon déjà chiffré de bout en bout en ML-KEM-1024 hybride. |
| Certificat TLS du serveur | signature classique | Compensé : l'identité du serveur repose sur sa clé hybride, épinglée et liée à la session. |

!!! warning "Limite"
    Si vous autorisez Windows Hello ou Touch ID, un adversaire quantique qui aurait obtenu la clé
    publique correspondante et une copie du fichier du coffre pourrait l'ouvrir. Une clé FIDO2
    (`hmac-secret`, symétrique) n'a pas ce risque. Le mot de passe maître reste toujours valable.

L'algorithme SLH-DSA, prévu en complément pour certaines signatures racines, n'est pas utilisé :
il n'est pas disponible dans la bibliothèque retenue.

## Et en mode Self, sans serveur ?

En mode Self, rien ne circule sur le réseau : le risque « enregistrer aujourd'hui » porte surtout
sur une copie du fichier du coffre ou d'un export de casier, protégés par du chiffrement
symétrique en 256 bits et par votre mot de passe. La qualité du
[mot de passe maître](mot-de-passe-maitre.md) compte alors davantage que l'hybride.

## Ce que cela ne veut pas dire

- Hirzla n'est ni certifié ni qualifié, et aucun audit par un tiers n'a eu lieu. Il est conçu
  selon les recommandations de l'ANSSI.
- Le post-quantique protège le chiffrement, pas un poste compromis : un logiciel malveillant
  présent pendant que le coffre est ouvert lit ce que vous lisez.

Le détail des algorithmes, de la hiérarchie de clés et des tests est dans
[Cryptographie post-quantique](../securite/cryptographie.md).
