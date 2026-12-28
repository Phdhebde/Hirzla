---
title: Comment Hirzla protège vos secrets
description: "Comment le gestionnaire de mots de passe Hirzla protège vos secrets : noyau isolé, chiffrement post-quantique local, serveur aveugle, sans télémétrie."
---

# Comment Hirzla protège vos secrets

Cette page résume les protections de Hirzla 2.4.0 et renvoie vers les pages détaillées. En bref :
vos secrets sont chiffrés et déchiffrés sur votre poste, par un processus séparé (le noyau) qui
seul détient les clés. Le serveur `hirzlad`, en mode Serveur, ne relaie que des données chiffrées
et ne détient aucune clé capable de les ouvrir.

Conçu selon les recommandations de l'ANSSI. Ni certifié ni qualifié à ce jour. Aucun audit tiers
n'a eu lieu (voir [Tests, revue et évaluation](evaluation.md)).

## Un noyau isolé détient les clés

Le noyau `hirzla-core` est un processus distinct de l'application, de l'extension et de la ligne
de commande. Depuis la 2.1.0, chaque coffre ouvert a son propre noyau (16 coffres au plus).

- Les clients lui parlent par un canal local : socket Unix dans un répertoire `0700` sous Linux et
  macOS, tube nommé sous Windows. Aucun port TCP n'est ouvert.
- Le noyau vérifie le compte du client, puis son exécutable : dans une version publiée, chaque
  client doit figurer au **manifeste des clients** signé par la clé d'éditeur. Chaque client
  vérifie de même le noyau avant de lui envoyer quoi que ce soit. Il ne s'agit pas d'une
  signature Authenticode ou Apple (voir [Vérifier un téléchargement](verifier.md)).
- L'extension du navigateur reçoit un profil restreint : elle ne peut pas lister le coffre, ne lit
  que les identifiants de l'origine exacte de la page et ne voit jamais le mot de passe maître.
- Le processus est durci selon le système :

| Système | Durcissement du noyau |
| --- | --- |
| Linux | Vidage mémoire interdit (`PR_SET_DUMPABLE` à 0, ce qui ferme aussi `ptrace` au même utilisateur), fichier `core` désactivé, mémoire verrouillée par `mlockall` **seulement si** la limite `RLIMIT_MEMLOCK` le permet |
| macOS | Débogage refusé (`PT_DENY_ATTACH`), fichier `core` désactivé, mémoire non verrouillée |
| Windows | Droits d'accès au processus restreints (lecture et écriture de sa mémoire refusées aux autres processus), protection partielle car le compte propriétaire peut modifier ces droits ; mémoire non verrouillée, vidage mémoire non interdit |

!!! warning "Limite"
    Sous macOS, sous Windows, et sous Linux sans `LimitMEMLOCK=infinity` (ou équivalent), la
    mémoire du noyau n'est pas verrouillée : un secret peut être écrit dans le fichier d'échange.
    Sous Linux, `hirzla status` le signale. Utilisez un fichier d'échange chiffré.

## Le chiffrement se fait sur le poste

Chaque version d'un secret est chiffrée en AES-256-GCM sous sa propre clé, elle-même enveloppée
par la clé de son casier. Les clés de casier sont transmises aux autres appareils par un
établissement de clé **hybride** : courbe elliptique P-384 et ML-KEM-1024 (FIPS 203), combinés de
sorte qu'il faille casser les deux. Toute signature est elle aussi hybride : ECDSA P-384 et
ML-DSA-87 (FIPS 204), les deux devant être valides.

Le coffre local est scellé par une clé que protège votre mot de passe maître, dérivé par Argon2id.
Détails, bibliothèques et exceptions classiques : [Cryptographie post-quantique](cryptographie.md).

## Le serveur est aveugle

En mode Serveur, `hirzlad` stocke et relaie des opérations chiffrées et signées. Il ne détient
aucune clé de casier : un serveur entièrement compromis ne descelle aucun secret et ne peut pas
s'attribuer un rôle. Il voit en revanche des métadonnées (identifiants, tailles, heures,
graphe des opérations). Voir [Serveur aveugle et transparence des clés](serveur-aveugle.md).

## Les droits sont portés par des clés

Lire un casier suppose de détenir une enveloppe de sa clé, chiffrée pour votre appareil. Écrire
suppose une signature d'appareil que les autres membres acceptent. Retirer un membre fait tourner
la clé du casier. Un **registre de transparence** permet à chaque poste de détecter une clé
publique substituée par le serveur.

## Hors ligne, sans télémétrie

- Le mode Self fonctionne sans aucun réseau. Le mode Serveur ne contacte que le serveur que vous
  avez configuré.
- Aucune télémétrie, aucun CDN, aucune vérification de certificat en ligne.
- La recherche des nouvelles versions de l'application de bureau (ADR 0094) est désactivée par
  défaut : rien ne part tant que l'utilisateur, la politique de l'organisation ou le fichier
  d'administration du poste ne l'active pas. L'avis de version est signé par la clé d'éditeur et
  l'empreinte SHA-384 de l'installeur est vérifiée avant son lancement. En réseau isolé, rien ne
  change : paquet de mise à jour hors ligne signé et installeur.
- `hirzlad` n'ouvre aucune connexion sortante : un test l'exécute sous `strace` pendant un cycle
  de vie complet et échoue au premier `connect`.
- Si vous désignez le serveur par un nom, le poste le résout par le DNS du système : la requête
  est visible sur le réseau. En réseau sensible, utilisez une adresse IP.

## Ce que l'utilisateur voit au quotidien

| Protection | Comportement par défaut |
| --- | --- |
| Verrouillage automatique | Après 300 s d'inactivité (réglable de 30 s à 24 h), à la mise en veille, au verrouillage de la session |
| Presse-papiers | Effacé après 30 s (réglable de 5 à 600 s), seulement si son contenu n'a pas changé entre-temps |
| Essais de mot de passe | 3 échecs libres, puis attente croissante jusqu'à 300 s |
| Remplissage | Sur l'origine exacte enregistrée, décidée par le noyau |

!!! warning "Limite"
    Sous Linux, le verrouillage à la veille et au verrouillage de session passe par l'application
    de poste : elle doit être lancée. Les notifications de veille de Windows et de macOS n'ont pas
    été essayées sur un parc de postes réels.

## Pour aller plus loin

| Page | Question |
| --- | --- |
| [Cryptographie post-quantique](cryptographie.md) | Quels algorithmes, quelles bibliothèques, qu'est-ce qui n'est pas post-quantique ? |
| [Modèle de menace et limites](modele-de-menace.md) | Contre qui Hirzla protège, et contre quoi il ne protège pas ? |
| [Serveur aveugle et transparence des clés](serveur-aveugle.md) | Que voit `hirzlad`, que détecte le registre ? |
| [Vérifier un téléchargement](verifier.md) | Comment vérifier qu'un fichier vient bien de l'éditeur ? |
| [Tests, revue et évaluation](evaluation.md) | Qu'est-ce qui a été testé, revu, évalué ? |
| [Signaler une vulnérabilité](signaler.md) | Comment signaler une faille ? |

Présentation générale du produit : [hirzla.fr](https://hirzla.fr).
