---
title: Limites, quotas et rétention
description: Bornes de connexion, quotas par casier, rétention des opérations tardives et limites connues de hirzlad, le serveur auto-hébergé du gestionnaire de mots de passe Hirzla.
---

# Limites, quotas et rétention

Cette page rassemble les bornes que `hirzlad` applique, celles que vous pouvez régler, la
durée de rétention des données et les limites connues de la version 2.4.0.

## Bornes de connexion réglables

Ces options de `hirzlad serve` existent depuis la version 1.0.0 (ADR 0051). Une valeur nulle,
hors bornes, non entière, une borne par source supérieure au total, une option inconnue ou
répétée arrêtent le démarrage avec le code 2, avant toute lecture de clé.

| Option | Port | Par défaut | Valeurs admises |
| --- | --- | --- | --- |
| `--max-connections N` | Appareils, connexions simultanées | 1 024 | 1 à 65 536 |
| `--max-per-source N` | Appareils, par source (adresse IPv4 ou préfixe IPv6 /64) | 32 | 1 à 65 536, au plus le total |
| `--auth-timeout SECONDES` | Appareils, délai pour s'authentifier | 60 | 10 à 3 600 |
| `--admin-max-connections N` | Administration, connexions simultanées | 16 | 1 à 65 536 |
| `--admin-max-per-source N` | Administration, par source | 4 | 1 à 65 536, au plus le total |

Un site dont beaucoup de postes sortent par la même adresse (traduction d'adresses, NAT)
relève `--max-per-source`. `hirzlad` crée un fil d'exécution par connexion : relevez aussi les
limites de descripteurs et de tâches du système (`LimitNOFILE`, `TasksMax` sous systemd) si
vous augmentez `--max-connections`. Les bornes appliquées s'affichent au démarrage
(`bounds: …`).

## Bornes fixes

| Borne | Valeur | Depuis |
| --- | --- | --- |
| Poignée de main TLS | 10 secondes | 1.0.0 |
| Connexion inactive | Fermée après 15 minutes | 1.0.0 |
| Pause après un échec d'acceptation | Progressive, de 50 ms à 1 seconde | 1.0.0 |
| Trame avant authentification (port des appareils) | 64 Kio ; au-delà, la connexion est coupée avant lecture | 2.2.0 |
| Trame sur le port d'administration | 128 Kio | 2.2.0 |
| Trame après authentification | 16 Mio | 1.0.0 |
| Décodage d'une trame reçue d'un appareil | 2^19 éléments CBOR au plus | 2.2.0 |
| Part de sceau, fichier de clé de membre, certificat d'AC du lien | 64 Kio chacun | 1.0.0 |

## Quotas par casier

Non réglables. Au-delà, le poste reçoit le refus « quota dépassé » (code 8).

| Quota | Valeur | Depuis |
| --- | --- | --- |
| Opérations dans le journal d'un casier | 1 000 000 | 1.0.0 |
| Octets d'opérations dans le journal d'un casier | 4 Gio | 1.0.0 |
| Morceaux de fichiers joints, comptés à part | 1 Gio par casier et 4 Gio pour tout le serveur ; au-delà, l'envoi d'un fichier joint est refusé, les écritures de secrets continuent | 2.4.0 (4 Gio par casier, sans total, en 2.2.0 et 2.3.0) |
| Courrier des accords entre propriétaires | 256 paquets par appareil destinataire, gardés 30 jours au plus | 1.0.0 |

Tout l'état, y compris les morceaux de fichiers joints, est relu en mémoire au descellement :
la mémoire vive se dimensionne d'après le volume réellement stocké, borné par ces quotas.

## Rétention et purge

| Donnée | Durée | Réglage |
| --- | --- | --- |
| Opérations tardives (écrites par un membre ou un appareil déjà retiré) | Corps gardé 30 jours, puis plus servi et effacé à la réécriture suivante du journal | `--late-retention-days` : 8 à 365 jours, écrit en chiffres seulement (ADR 0047, ADR 0058) |
| Corps des opérations élaguées après une compaction stable | Effacés par la réécriture complète du journal, au descellement et dès que 64 Mio sont à purger | Aucun (ADR 0040) |
| Appareil inactif | Plus attendu par une compaction après 90 jours sans connexion | Aucun |
| Paquets d'enrôlement d'un nouvel appareil | 10 minutes ; 8 Kio par paquet, 256 au total | Aucun |

Choisissez `--late-retention-days` **plus long que le plus long délai de quarantaine** réglé
dans vos casiers (7 jours par défaut). Le serveur ne peut pas lire ce délai, scellé dans les
casiers. La durée appliquée s'affiche au démarrage (`late operations kept N days`), mais pas
dans `hirzlad admin etat`.

La réécriture du journal passe par un fichier temporaire : prévoyez environ deux fois la taille
de `records.log` sur le disque.

## Limites connues

!!! warning "Limite"
    **Arrêt sur `SIGTERM` sans événement.** `hirzlad` n'intercepte pas `SIGTERM` ni `SIGINT` :
    il s'arrête aussitôt. Les écritures déjà acquittées ne sont pas perdues, mais aucun
    événement d'arrêt n'est inscrit au journal d'audit (ADR 0093, point 5, à trancher).
    `hirzlad admin arreter` arrête proprement.

!!! warning "Limite"
    **Morceaux de fichiers joints jamais effacés.** Les morceaux d'un fichier joint retiré d'un
    secret restent sur le serveur ; seul le quota de 1 Gio par casier borne leur croissance
    (ADR 0093, point 4, à trancher). Surveillez la taille du répertoire de données.

!!! warning "Limite"
    **Ni réplication ni haute disponibilité.** `hirzlad` tourne sur un seul nœud. Une panne
    rend la synchronisation indisponible jusqu'au redémarrage et au descellement ; les postes
    continuent de travailler sur leur copie locale. La réplication sur trois nœuds est
    spécifiée (ADR 0029) mais pas codée.

!!! warning "Limite"
    **Sceau sur HSM ou TPM non codé.** Seul le sceau à quorum de dépositaires existe. Les
    variantes PKCS#11 et TPM n'existent qu'à l'état d'interface, sans option pour les
    choisir (ADR 0028).

!!! warning "Limite"
    **Aucune purge des journaux d'audit fermés.** Depuis la version 2.4.0, `audit/server.log`
    change de fichier au-delà de 64 Mio, mais le serveur ne supprime jamais un fichier fermé.
    Archivez-les hors du serveur et surveillez l'espace disque
    ([Journal d'audit](audit.md)). Ne tronquez jamais un journal à la main : la chaîne serait
    rompue.

!!! warning "Limite"
    **Pas de gestion des comptes après création.** Aucune commande ne liste, désactive ou
    supprime un compte ([Comptes et invitations](comptes.md)).

!!! warning "Limite"
    **Pas de supervision ni d'export continu.** Pas de métriques, pas de sonde de santé ; le
    journal d'audit s'exporte par lots avec `hirzla-audit-verify`, sans envoi syslog sur TLS
    ([Journal d'audit](audit.md)).

!!! warning "Limite"
    **Restauration détectée sans issue codée.** Restaurer une sauvegarde fait marquer le
    registre suspect par les postes qui ont vu un état plus récent, sans procédure de sortie
    ([Sauvegarde et restauration](sauvegarde.md)).

!!! warning "Limite"
    **Adresses IP seulement.** `--listen`, `--admin-listen` et `hirzlad admin --serveur`
    n'acceptent pas de nom d'hôte : `hirzlad` ne fait aucune résolution de nom.

## Voir aussi

- [ADR 0051, bornes de connexion](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0051-bornes-de-connexion-de-hirzlad.md)
- [ADR 0093, quotas, trames, verrou et arrêt](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0093-quotas-des-morceaux-trames-et-arret-de-hirzlad.md)
- [ADR 0058, rétention des opérations tardives](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0058-retention-des-operations-tardives-configurable.md)
