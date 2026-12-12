---
title: Sauvegarde et restauration
description: Sauvegarder le serveur hirzlad du gestionnaire de mots de passe Hirzla et comprendre ce qu'une restauration implique pour le registre de transparence des clés.
---

# Sauvegarde et restauration

Cette page dit quoi sauvegarder sur le serveur `hirzlad`, comment obtenir une copie cohérente,
et surtout ce que provoque une restauration : les postes la détectent, et cette détection a
des conséquences durables.

## Quoi sauvegarder

| Élément | Où | Remarque |
| --- | --- | --- |
| Répertoire de données entier | `--data` : `hirzlad.seal`, `records.log`, `audit/` | Indispensable. `hirzlad.seal` et `audit/` sont en clair (métadonnées), `records.log` est scellé. |
| Certificats et clés TLS du serveur | Par exemple `/etc/hirzlad/tls/` | Les clés privées sont sensibles : chiffrez la sauvegarde. |
| Certificats des autorités | AC du site, AC d'administration | Leurs clés privées se gardent à part, hors du serveur. |
| Points de contrôle d'audit et clé de vérification | Poste d'administration | Ils servent à vérifier le journal restauré ([Journal d'audit](audit.md)). |
| Ligne `fingerprint` de `hirzlad init` | Votre documentation d'exploitation | Pour la transmettre aux membres ([Comptes](comptes.md)). |

`hirzlad.lock` est un fichier vide de verrouillage : inutile de le sauvegarder, `hirzlad` le
recrée. `records.log.tmp`, s'il existe, est une réécriture en cours : `hirzlad` le supprime au
démarrage.

**Les parts du sceau ne font pas partie de la sauvegarde.** Elles restent chez les
dépositaires. Sans le quorum de parts, une sauvegarde ne peut pas être descellée ; avec les
parts et la sauvegarde réunies, quiconque descelle le serveur. Ne les stockez jamais ensemble.

## Obtenir une copie cohérente

`hirzlad` réécrit `records.log` en entier au descellement et dès que 64 Mio sont à purger
(fichier temporaire, puis renommage), et écrit `hirzlad.seal` de la même façon. Une copie à
chaud peut donc saisir un état intermédiaire.

La méthode sûre est la copie **à froid** :

1. Arrêtez le serveur : `hirzlad admin arreter $ADM` (ou `systemctl stop hirzlad`).
2. Copiez le répertoire de données entier, par exemple avec `tar` ou `rsync -a`.
3. Redémarrez le serveur et faites-le desceller par les dépositaires ([Sceau](sceau.md)).

Chaque arrêt impose donc un descellement. Un instantané du système de fichiers (LVM, ZFS,
Btrfs) pris en une fois sur tout le répertoire de données donne une image équivalente à un
arrêt brutal, dont `hirzlad` sait repartir (un enregistrement incomplet est coupé au
démarrage) ; cette méthode n'est pas décrite par le projet, testez-la avant de vous y fier.

## Ce qu'implique une restauration

Les postes ne font pas confiance au serveur sur parole. Chacun réplique le **registre de
transparence des clés** et garde la dernière tête signée qu'il a vérifiée. Restaurer une
sauvegarde, c'est présenter un registre plus court que celui que ces postes ont déjà vu.

| Ce qui se passe | Détail |
| --- | --- |
| Détection | Tout poste qui a synchronisé après la date de la sauvegarde constate que le registre a raccourci et le marque **suspect**. |
| Effet sur ces postes | « Registre suspect : partage suspendu ». Plus de nouveau casier partagé, plus de nouvelle attribution de rôle ni de nouvelle enveloppe de clé. La lecture et l'écriture dans les casiers existants continuent. |
| Durée | **Définitive.** Un registre suspect ne redevient pas sain tout seul, et aucune commande ni aucun écran ne permet aujourd'hui d'en sortir. |
| Postes non concernés | Un poste qui n'a pas synchronisé depuis la sauvegarde, ou un poste neuf qui rejoint ensuite, ne détecte rien. |
| Données perdues | Les opérations reçues après la sauvegarde manquent sur le serveur. Selon le protocole, chaque poste renvoie ses propres opérations publiées que le serveur a perdues : la reprise dépend des postes encore en service, et le projet ne la décrit pas comme une procédure de restauration éprouvée. |

Même la sauvegarde la plus récente déclenche l'alerte dès qu'un poste a synchronisé après
elle. Par ailleurs, le serveur ne détecte pas lui-même qu'on a tronqué ou remplacé son
`records.log` par une version plus ancienne : seuls les postes le voient.

!!! warning "Limite"
    La sortie de l'état « registre suspect » n'est pas codée. La spécification prévoit une
    décision explicite de l'administrateur (changement de serveur, ou nouvelle clé de serveur
    épinglée) mais aucun outil ne la met en œuvre. Après une restauration, les postes
    concernés restent avec un partage suspendu.

## Recommandations

- **Évitez d'avoir à restaurer.** Placez le répertoire de données sur un stockage redondant
  (RAID, volume répliqué) et surveillez l'espace disque : c'est la protection principale, car
  `hirzlad` ne se réplique pas.
- **Sauvegardez quand même**, à froid, à intervalles réguliers et avant chaque mise à jour :
  une sauvegarde reste le seul recours en cas de perte totale du disque.
- **Avant de restaurer**, mesurez la conséquence : les postes qui ont synchronisé depuis
  marqueront le registre suspect, sans retour. Si le serveur d'origine est seulement
  indisponible, préférez le réparer.
- **Après une restauration**, prévenez tous les membres : expliquez l'alerte « Registre
  suspect », demandez-leur de synchroniser, et recensez les postes touchés. Consignez la
  restauration (date de la sauvegarde, date de remise en service) pour que l'alerte puisse
  être rapprochée d'un acte connu et non d'une attaque.
- **Vérifiez le journal d'audit restauré** avec vos points de contrôle conservés : il est
  lui aussi plus court, et un `--known-checkpoint` postérieur à la sauvegarde sera refusé, ce
  qui est attendu.
- Si l'état suspect bloque le travail en équipe, la seule issue aujourd'hui est d'installer
  un nouveau serveur. Un coffre déjà relié à un serveur ne peut pas en rejoindre un autre :
  chaque membre crée un nouveau coffre relié au nouveau serveur
  ([Plusieurs coffres](../utiliser/plusieurs-coffres.md)), puis les casiers partagés sont
  recréés, repartagés et leurs secrets ressaisis. L'export chiffré ne s'applique pas encore
  aux casiers partagés. Cette migration est lourde : elle justifie à elle seule d'éviter les
  restaurations.

Voir aussi [Quarantaine, gel, registre suspect](../equipe/alertes.md) pour ce que voient les
membres, et [Modèle de menace et limites](../securite/modele-de-menace.md).
