---
title: Administrer hirzlad, vue d'ensemble
description: Ce que fait et ne fait pas hirzlad, le serveur auto-hébergé et aveugle du gestionnaire de mots de passe Hirzla, et les prérequis Linux pour l'installer.
---

# Administrer `hirzlad` : vue d'ensemble

`hirzlad` est le serveur du mode Serveur de Hirzla, un gestionnaire de mots de passe
post-quantique auto-hébergé. Il relaie et ordonne des opérations déjà chiffrées par les postes,
tient le registre des clés publiques et un journal d'audit signé. Il est **aveugle** : il ne
reçoit, ne stocke et ne journalise aucun secret en clair ni aucune clé capable d'en déchiffrer un.

Cette partie s'adresse à l'administrateur du serveur. Elle décrit la version publiée 2.4.0 ;
ce qui n'existe que sur la branche de développement est signalé.

## Ce que fait `hirzlad`

| Fonction | Détail |
| --- | --- |
| Synchronisation | Reçoit, ordonne et redistribue les opérations chiffrées et signées des casiers partagés. Le casier personnel de chaque poste n'est jamais synchronisé. |
| Annuaire et registre de transparence | Tient les clés publiques des membres et de leurs appareils dans un registre en ajout seul, dont les postes vérifient chaque tête signée. |
| Courrier entre postes | Transporte les demandes d'accord entre propriétaires et les paquets d'enrôlement d'un nouvel appareil, scellés de bout en bout. |
| Journal d'audit | Écrit un journal chaîné et signé des connexions, des opérations acceptées et des actes d'administration ([Journal d'audit](audit.md)). |
| Sceau à quorum | Protège sa propre clé racine par un partage entre dépositaires ; il démarre toujours scellé ([Sceau](sceau.md)). |
| Bornes et quotas | Limite les connexions, la taille des trames et le volume stocké par casier ([Limites](limites.md)). |

## Ce que `hirzlad` ne fait pas

| Ce qu'il ne fait pas | Conséquence pour vous |
| --- | --- |
| Lire un secret | Aucune clé de casier ne lui parvient. Un serveur entièrement compromis ne descelle rien. |
| Ouvrir une connexion sortante | Pas de télémétrie, pas de vérification en ligne, pas de résolution de nom. Il fonctionne en réseau isolé. |
| Lire un fichier de configuration | Tout passe par les options de la ligne de commande. Aucune variable d'environnement n'est lue. |
| Choisir un port par défaut | `--listen` et `--admin-listen` sont obligatoires. |
| Produire des certificats TLS | Vous fournissez les certificats et les autorités au format PEM ([Installer](installer.md)). |
| Créer son utilisateur système ou une unité systemd | Aucun script ni aucune unité n'est livré. La page [Installer](installer.md) donne un exemple. |
| Désactiver ou supprimer un compte | Aucune commande ne le permet ([Comptes](comptes.md)). |
| Exporter le journal vers un SIEM en continu | L'export se fait hors ligne par `hirzla-audit-verify` ([Journal d'audit](audit.md)). |
| Se répliquer | Un seul nœud, sans haute disponibilité ([Limites](limites.md)). |
| Se mettre à jour | Vous remplacez le binaire vous-même ([Mise à jour](mise-a-jour.md)). |

## Schéma de déploiement

`hirzlad` écoute sur deux ports TCP distincts, tous deux en TLS 1.3 avec un échange de clés
hybride (`SecP384r1MLKEM1024`, classique et post-quantique) :

| Qui se connecte | Port | Option | Authentification |
| --- | --- | --- | --- |
| Postes des membres (application, ligne de commande, extension par le noyau) | Port des appareils | `--listen IP:PORT` | Certificat serveur émis par l'autorité de votre site ; chaque appareil prouve ensuite sa clé |
| Administrateurs et dépositaires (`hirzlad admin`) | Port d'administration | `--admin-listen IP:PORT` | Certificat serveur, plus un **certificat client** obligatoire émis par `--admin-client-ca` |

```text
 Postes des membres                         Poste d'administration
 (Windows, macOS, Linux)                    (hirzlad admin)
        |                                          |
        | TLS 1.3 hybride                          | TLS 1.3 hybride
        |                                          | + certificat client
        v                                          v
 +--------------------------------------------------------------+
 |  port des appareils            port d'administration         |
 |  --listen 192.0.2.10:7443      --admin-listen 10.0.0.10:7444 |
 |                                                              |
 |                          hirzlad                             |
 |                                                              |
 |  répertoire de données (--data) :                            |
 |  hirzlad.seal, records.log, audit/server.log, hirzlad.lock   |
 +--------------------------------------------------------------+
                  aucune connexion sortante
```

Les adresses de ce schéma sont des exemples. Le poste utilise le port 7443 quand le lien
`hirzla://HÔTE` n'en précise pas ; choisir 7443 pour `--listen` évite donc de l'écrire dans
le lien d'invitation.

## Prérequis

| Élément | Exigence |
| --- | --- |
| Système | Linux x86-64 avec la bibliothèque C glibc. Le binaire est compilé sur Ubuntu 22.04 et lié dynamiquement à la glibc : prévoyez une distribution au moins aussi récente. La version minimale exacte n'est pas documentée. |
| Fichier | `hirzlad-<version>-linux-x86_64.tar.gz`, depuis la [page des versions](https://github.com/Phdhebde/Hirzla/releases/latest), [vérifié](../securite/verifier.md). |
| Mémoire vive | À dimensionner selon le volume stocké : au descellement, `hirzlad` relit tout son état en mémoire, y compris les morceaux de fichiers joints. Le quota est de 4 Gio d'opérations et 1 Gio de morceaux par casier ([Limites](limites.md)). |
| Disque | Le volume des données, plus autant pour la réécriture périodique du journal (`records.log.tmp`, puis renommage) : comptez environ deux fois la taille de `records.log`. |
| Réseau | Une adresse IP joignable par les postes, une autre (ou une interface dédiée) pour l'administration. Les options d'écoute n'acceptent que des **adresses IP littérales**. |
| Certificats | Une autorité de certification pour le port des appareils, une pour l'administration, au format PEM ([Installer](installer.md)). |
| Dépositaires | Plusieurs personnes de confiance pour garder les parts du sceau ([Sceau](sceau.md)). |
| Accès sortant | Aucun. |

!!! warning "Limite"
    Le serveur n'a pas de supervision dédiée : pas de métriques, pas de sonde de santé, pas de
    journal d'exploitation. Ses seules sorties sont deux lignes sur la sortie d'erreur au
    démarrage, `hirzlad admin etat` et le journal d'audit.

## Pages de cette partie

1. [Installer et initialiser `hirzlad`](installer.md)
2. [Sceau, dépositaires et descellement](sceau.md)
3. [Comptes et invitations](comptes.md)
4. [Journal d'audit et SIEM](audit.md)
5. [Sauvegarde et restauration](sauvegarde.md)
6. [Mettre à jour `hirzlad`](mise-a-jour.md)
7. [Limites, quotas et rétention](limites.md)
8. [Référence des commandes](reference.md)

Pour le fonctionnement côté membres, voir [Rejoindre un serveur](../equipe/index.md) et
[Serveur aveugle et transparence des clés](../securite/serveur-aveugle.md).
