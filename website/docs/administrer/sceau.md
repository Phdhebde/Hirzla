---
title: Sceau, dépositaires et descellement
description: "Comment le sceau à quorum protège la clé racine de hirzlad, le serveur auto-hébergé de Hirzla : choisir les dépositaires, garder les parts, desceller au démarrage."
---

# Sceau, dépositaires et descellement

Cette page explique le sceau de `hirzlad` et la procédure de descellement que les dépositaires
suivent à chaque démarrage du serveur.

Le **sceau** protège la clé racine du serveur. Cette clé est partagée par le schéma de Shamir
entre `N` **dépositaires** : `T` parts parmi `N` suffisent à la reconstituer. Chaque part est
signée, et le serveur vérifie la signature contre une clé épinglée à l'initialisation. Le
sceau est en place depuis la version 1.0.0.

## Ce que le sceau protège, et ce qu'il ne protège pas

| La clé racine du serveur ouvre | Elle n'ouvre pas |
| --- | --- |
| La clé de stockage, qui scelle une seconde fois chaque enregistrement de `records.log` | Les secrets des membres : ils sont chiffrés de bout en bout sous des clés de casier que le serveur ne détient jamais |
| La clé de signature du serveur (têtes du registre de transparence, points de contrôle du journal d'audit) | Les clés des membres et de leurs appareils |

Sans quorum, une copie du répertoire de données ne montre que l'en-tête `hirzlad.seal` et le
journal d'audit, tous deux en clair, et des enregistrements scellés.

## Choisir les dépositaires et le seuil

- Le seuil `T` vaut au moins 2 ; le nombre de parts `N` va de `T` à 255.
- Choisissez `N` plus grand que `T` pour tolérer l'absence ou la perte de dépositaires : avec
  3 parmi 5, deux parts peuvent manquer.
- Prenez des personnes joignables rapidement : il faut `T` d'entre elles à **chaque**
  redémarrage, y compris après une panne ou une mise à jour.
- Un dépositaire n'a pas besoin d'être administrateur, mais il doit pouvoir remettre sa part
  par le port d'administration, ce qui demande un certificat d'administrateur
  (voir plus bas).

Le seuil et le nombre de parts sont fixés à l'initialisation. Aucune commande ne permet de
refaire les parts d'un serveur existant.

!!! warning "Limite"
    Une part perdue ne peut pas être remplacée, et une part compromise ne peut pas être
    révoquée. Si moins de `T` parts restent disponibles, le serveur ne peut plus être
    descellé : il faut en installer un nouveau, et chaque membre devra le rejoindre.

## Garder les parts

- Un fichier `share-N.bin` est une part **en clair**, sans mot de passe. Gardez-le hors ligne,
  sous la responsabilité de son dépositaire (coffre physique, support chiffré).
- Ne réunissez jamais `T` parts au même endroit en dehors d'un descellement.
- Ne stockez pas les parts avec les sauvegardes du répertoire de données.
- Après l'initialisation, effacez le dossier `--shares-out` du serveur.

## Desceller le serveur

`hirzlad serve` démarre toujours **scellé**. Tant qu'il l'est :

- le port des appareils répond « indisponible » à toute demande ;
- le port d'administration n'accepte utilement que `etat`, `desceller` et `arreter`.

Chaque dépositaire remet sa part depuis un poste qui détient un certificat d'administrateur
émis par l'autorité `--admin-client-ca`. Préparez les options communes une fois :

```sh
ADM="--serveur 10.0.0.10:7444 --nom hirzlad-admin.exemple.fr --ac ac-admin.pem \
     --certificat administrateur.pem --cle administrateur.key"
```

- `--serveur` : adresse IP et port d'administration, jamais un nom.
- `--nom` : nom inscrit dans le certificat du port d'administration (il n'est jamais résolu).
- `--ac` : autorité qui a émis le certificat du port d'administration.

1. Vérifiez l'état :

    ```sh
    hirzlad admin etat $ADM
    ```

    ```text
    État : scellé
    Parts reçues : 0
    Serveur : c5ef0db49dc1d6c92d0c09314c1c3577
    Empreinte de la clé du serveur : 82d19af0…8410e9c
    ```

    L'empreinte affichée est le SHA-384 complet en hexadécimal (`server_key_fingerprint` à
    l'initialisation). Comparez-la à celle que vous avez relevée.

2. Chaque dépositaire remet sa part :

    ```sh
    hirzlad admin desceller $ADM --part share-2.bin
    ```

    ```text
    Part acceptée.
    État : scellé
    Parts reçues : 1 sur 3
    ```

    Le seuil s'affiche après la première part acceptée.

3. À la `T`-ième part, le serveur se descelle :

    ```text
    Part acceptée.
    État : descellé
    Parts reçues : 0
    ```

    Il relit alors tout son état en mémoire, ouvre le journal d'audit (le crée au premier
    descellement), y inscrit les connexions d'administration vues pendant le scellement, puis
    sert les postes. Le temps de relecture dépend du volume stocké.

4. Le dépositaire efface sa part du poste d'administration si elle n'y était pas sur un
   support amovible.

### Refus possibles

| Message | Cause |
| --- | --- |
| `part refusée : elle n'appartient pas à ce serveur, est altérée ou a déjà été remise.` | Part d'un autre serveur, fichier modifié, ou part déjà reçue depuis le démarrage. |
| `le serveur n'a pas pu se desceller (stockage indisponible).` | Quorum atteint, mais le répertoire de données n'a pas pu être ouvert. Les parts reçues sont oubliées : il faut les remettre. |
| `connexion impossible : serveur injoignable, certificat du serveur non reconnu ou certificat d'administrateur refusé.` | Adresse, `--nom`, `--ac` ou certificat client incorrects, ou filtrage réseau. |
| `le serveur est scellé ou indisponible : descellez-le d'abord.` | Commande qui demande un serveur descellé (`creer-compte`, `point-de-controle`…). |

Une part remise pendant un démarrage ne compte que pour ce démarrage. Après un arrêt, le
décompte repart de zéro.

## Connexions d'administration pendant le scellement

Le journal d'audit n'est ouvert qu'au descellement. Les connexions au port d'administration
vues avant (réussies et échouées) sont gardées en file, au plus 256 échecs et 256 réussites, puis
inscrites au descellement. Au-delà, le journal reçoit l'événement `admin_events_dropped` avec
le nombre d'événements perdus (version 2.2.0). Relevez-le : c'est le signe d'essais répétés
sur le port d'administration.

## Arrêter le serveur

| Moyen | Effet |
| --- | --- |
| `hirzlad admin arreter $ADM` | Arrêt propre : les écoutes cessent, les connexions finissent leur demande, le processus sort. Fonctionne aussi serveur scellé. |
| `SIGTERM` ou `SIGINT` (`systemctl stop`, ++ctrl+c++) | Arrêt immédiat. Chaque écriture acquittée est déjà sur disque ; un enregistrement incomplet est coupé au démarrage suivant. |

Aucun événement d'arrêt n'est inscrit au journal d'audit ; le démarrage suivant inscrit
`log_resumed`. Dans les deux cas, le serveur redémarre scellé.

!!! warning "Pas encore disponible"
    Spécifié (ADR 0028) mais pas encore codé : sceau par module matériel (HSM PKCS#11) ou par
    TPM. Seul le sceau à quorum existe ; `init` le choisit toujours.

## Voir aussi

- [Installer et initialiser `hirzlad`](installer.md)
- [Référence de `hirzlad admin`](reference.md)
- [ADR 0028, serveur `hirzlad`](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0028-serveur-hirzlad.md)
