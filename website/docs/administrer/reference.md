---
title: Référence de hirzlad et hirzla-audit-verify
description: Référence complète des commandes et options de hirzlad, hirzlad admin et hirzla-audit-verify, outils du serveur auto-hébergé du gestionnaire de mots de passe Hirzla.
---

# Référence de `hirzlad` et `hirzla-audit-verify`

Cette page liste toutes les commandes et options du serveur `hirzlad`, de son outil
d'administration `hirzlad admin` et de l'outil de vérification `hirzla-audit-verify`, dans
la version 2.3.0.

Règles communes à `hirzlad` :

- Pas de fichier de configuration ni de variable d'environnement : tout passe par les options.
- Chaque option prend une valeur (`--option valeur`), sauf `--v1` de `invitation`.
- Une option inconnue ou répétée est refusée.
- Les adresses s'écrivent en IP littérale (`192.0.2.10:7443`, `[2001:db8::10]:7443`), jamais
  en nom d'hôte.

## `hirzlad`

| Commande | Rôle |
| --- | --- |
| `hirzlad init` | Crée le répertoire de données et les parts du sceau. Une seule fois. |
| `hirzlad invitation` | Écrit le lien d'invitation sur la sortie standard. |
| `hirzlad serve` | Démarre le serveur, scellé. |
| `hirzlad admin …` | Outil d'administration, voir plus bas. |
| `hirzlad --version` | Affiche `hirzlad: X.Y.Z` sur la sortie d'erreur. |

Sorties : les messages pour l'opérateur vont sur la **sortie d'erreur**, préfixés par
`hirzlad:` ; seule `invitation` écrit sur la sortie standard. Codes de sortie : 0 succès,
2 erreur (configuration, lecture, refus), suivie du rappel d'usage.

### `hirzlad init`

```text
hirzlad init --data DIR --threshold T --shares N --shares-out DIR
```

| Option | Obligatoire | Valeur |
| --- | --- | --- |
| `--data DIR` | oui | Répertoire de données à créer. Refusé s'il contient déjà un serveur ou s'il est utilisé par un autre `hirzlad`. |
| `--threshold T` | oui | Nombre de parts nécessaires au descellement, au moins 2. |
| `--shares N` | oui | Nombre de parts, de `T` à 255. |
| `--shares-out DIR` | oui | Dossier où écrire `share-1.bin` à `share-N.bin` (droits `0600`, jamais écrasés). |

Sortie : `server_id` (32 caractères hexadécimaux), `server_key_fingerprint` (SHA-384 de la clé
du serveur, 96 caractères hexadécimaux), `fingerprint` (empreinte à transmettre aux membres,
20 caractères base32), rappel du seuil.

### `hirzlad invitation`

```text
hirzlad invitation --data DIR --address hirzla://HOST[:PORT] --ca PEM [--v1]
```

| Option | Obligatoire | Valeur |
| --- | --- | --- |
| `--data DIR` | oui | Répertoire de données. Seul l'en-tête en clair est lu : ni descellement, ni verrou ; utilisable serveur en marche. |
| `--address hirzla://HOST[:PORT]` | oui | Adresse donnée aux postes. Nom DNS ou IP ; sans `/`, `@`, `?`, `#`. Sans port, le poste utilise 7443. |
| `--ca PEM` | oui | Certificat de l'autorité qui a émis le certificat du port des appareils, 64 Kio au plus. |
| `--v1` | non | Force un lien version 1, sans casier de politique, pour les postes 2.2.0 ou antérieurs. |

Depuis la version 2.3.0, le lien est en version 2 dès qu'un casier de politique est enregistré.

### `hirzlad serve`

```text
hirzlad serve --data DIR --listen IP:PORT --cert PEM --key PEM
              --admin-listen IP:PORT --admin-cert PEM --admin-key PEM --admin-client-ca PEM
              [--max-connections N] [--max-per-source N] [--auth-timeout SECONDES]
              [--admin-max-connections N] [--admin-max-per-source N]
              [--late-retention-days JOURS]
```

| Option | Obligatoire | Par défaut | Valeur |
| --- | --- | --- | --- |
| `--data DIR` | oui | | Répertoire de données créé par `init`. |
| `--listen IP:PORT` | oui | aucun | Écoute du port des appareils. |
| `--cert PEM` | oui | | Certificat (chaîne) du port des appareils. |
| `--key PEM` | oui | | Clé privée de ce certificat. |
| `--admin-listen IP:PORT` | oui | aucun | Écoute du port d'administration, distinct du port des appareils. |
| `--admin-cert PEM` | oui | | Certificat du port d'administration. |
| `--admin-key PEM` | oui | | Clé privée de ce certificat. |
| `--admin-client-ca PEM` | oui | | Autorité qui émet les certificats clients des administrateurs. |
| `--max-connections N` | non | 1 024 | 1 à 65 536. |
| `--max-per-source N` | non | 32 | 1 à 65 536, au plus `--max-connections`. |
| `--auth-timeout SECONDES` | non | 60 | 10 à 3 600. |
| `--admin-max-connections N` | non | 16 | 1 à 65 536. |
| `--admin-max-per-source N` | non | 4 | 1 à 65 536, au plus `--admin-max-connections`. |
| `--late-retention-days JOURS` | non | 30 | 8 à 365, en chiffres (1 à 3). |

!!! info "Prochaine version"

    `--audit-file-max-mib N` : taille au-delà de laquelle le journal d'audit change de fichier,
    en Mio. De 1 à 1 024, 64 par défaut ([Journal d'audit](audit.md)).

Les bornes sont contrôlées avant toute lecture de clé et toute ouverture de port. Au démarrage,
`hirzlad` affiche les adresses d'écoute, l'état scellé, la rétention des opérations tardives et
les bornes appliquées. Le processus tourne jusqu'à `hirzlad admin arreter` ou un signal.

## `hirzlad admin`

```text
hirzlad admin COMMANDE OPTIONS [options propres]
hirzlad admin aide
```

Client du port d'administration (ADR 0053). Ses commandes et options restent en français ; ses
messages suivent `HIRZLA_LANG`, puis les variables de langue du système, en français, anglais,
espagnol, italien ou allemand (ADR 0096). Les fichiers locaux sont lus et contrôlés **avant** la
connexion : une entrée invalide n'envoie rien. Sortie sur la sortie d'erreur ; code 0 en cas de
succès, 1 en cas de refus (`erreur : …` en français). `aide`, `--help`, `-h` ou
aucune commande affichent l'usage.

### Options communes, toutes obligatoires

| Option | Valeur |
| --- | --- |
| `--serveur IP:PORT` | Adresse du port d'administration, jamais un nom. |
| `--nom NOM` | Nom inscrit dans le certificat du port d'administration (jamais résolu). |
| `--ac PEM` | Autorité qui a émis le certificat du port d'administration. |
| `--certificat PEM` | Votre certificat d'administrateur, émis par `--admin-client-ca`. |
| `--cle PEM` | Clé privée de ce certificat. |

### Commandes

| Commande | Options propres | Serveur descellé requis | Effet |
| --- | --- | --- | --- |
| `etat` | aucune | non | Affiche l'état (scellé ou descellé), les parts reçues (« k sur T » après la première), l'identifiant du serveur et l'empreinte SHA-384 de sa clé. |
| `desceller` | `--part FICHIER` (64 Kio au plus) | non | Remet la part d'un dépositaire. Affiche l'état après la part. |
| `creer-compte` | `--membre FICHIER` (64 Kio au plus), `--empreinte E` (facultative, recommandée) | oui | Inscrit la clé de membre exportée par `hirzla serveur identite --sortie`. Avec `--empreinte`, compare d'abord l'empreinte (20 caractères base32, espaces et tirets ignorés) et refuse sans rien créer si elle diffère. |
| `point-de-controle` | `--sortie FICHIER` (jamais écrasé) | oui | Fait signer un point de contrôle du journal d'audit, l'inscrit au journal et l'écrit dans le fichier. |
| `arreter` | aucune | non | Arrêt propre : les écoutes cessent, les connexions finissent, le processus sort. |
| `casier-de-politique` | `--casier ID` (32 caractères hexadécimaux), `--empreinte E` | oui | Depuis la version 2.3.0. Enregistre une seule fois le casier de politique de l'organisation. |

### Messages de refus

| Message | Cause |
| --- | --- |
| `option manquante : --…` | Option obligatoire absente. |
| `option inconnue pour COMMANDE : --…` | Option non prévue pour cette commande. |
| `--serveur attend une adresse IP:PORT, jamais un nom.` | Nom d'hôte donné à `--serveur`. |
| `connexion impossible : serveur injoignable, certificat du serveur non reconnu ou certificat d'administrateur refusé.` | Réseau, `--nom`, `--ac` ou certificat client. |
| `le serveur est scellé ou indisponible : descellez-le d'abord.` | Commande qui demande un serveur descellé. |
| `part refusée : elle n'appartient pas à ce serveur, est altérée ou a déjà été remise.` | Part invalide ou déjà reçue. |
| `le serveur n'a pas pu se desceller (stockage indisponible).` | Quorum atteint mais répertoire de données illisible ; les parts sont à remettre. |
| `empreinte différente : le fichier porte la clé … Aucun compte n'a été créé ; vérifiez le fichier avec le membre.` | `--empreinte` ne correspond pas au fichier. |
| `compte refusé : clé de membre non valide ou déjà inscrite.` | Compte déjà existant ou clé invalide. |
| `écriture impossible (le fichier existe-t-il déjà ?) : …` | `--sortie` désigne un fichier existant ou un dossier non accessible. |

## `hirzla-audit-verify`

```text
hirzla-audit-verify --key FICHIER [options] JOURNAL
```

Vérifie un journal d'audit Hirzla hors ligne : chaîne SHA3-256 complète, points de contrôle
signés (ECDSA P-384 et ML-DSA-87) par la clé donnée, dernier événement couvert par un point de
contrôle. N'ouvre aucune connexion et n'écrit que sur ses sorties standard.

| Option | Obligatoire | Valeur |
| --- | --- | --- |
| `--key FICHIER` | oui | Clé de vérification du gardien : 2 691 octets bruts ou en hexadécimal. Son SHA-384 est affiché dans le résumé ([obtenir la clé du serveur](audit.md)). |
| `--keeper GARDIEN` | non | Gardien attendu : `server` (par défaut) ou `device`. |
| `--known-checkpoint FICHIER` | non, répétable | Point de contrôle conservé hors du journal (CBOR brut ou hexadécimal, ou champ `cbor` de l'export JSON). Accepte aussi tel quel le fichier écrit par `hirzlad admin point-de-controle` (depuis la version 2.3.0 ; voir [Journal d'audit](audit.md)). |
| `--known-head SEQ:HEX` | non, répétable | Tête connue d'une source de confiance (SIEM) : numéro de séquence et hachage de 32 octets en hexadécimal. |
| `--scope-locker HEX` | non, répétable | Ne garde que les événements de ce casier (16 octets en hexadécimal) ; les autres sont masqués, la chaîne reste vérifiable. |
| `--export FORMAT` | non | `json`, `cef`, `syslog` ou `native`. Après vérification, écrit le journal sur la sortie standard dans ce format ; le résumé passe sur la sortie d'erreur. |
| `--syslog-host NOM` | non | Champ HOSTNAME des messages syslog, `-` par défaut. |
| `-h`, `--help` | non | Affiche l'aide. |

!!! info "Prochaine version"

    Plusieurs journaux se donnent à la suite, du plus ancien au plus récent :
    `hirzla-audit-verify --key FICHIER [options] JOURNAL...`. `--known-checkpoint` s'applique au
    journal que le point de contrôle nomme, qui doit être parmi les fichiers donnés.
    `--known-head` et `--export native` n'admettent qu'un seul journal.

| Code de sortie | Sens |
| --- | --- |
| 0 | Journal valide (ou aide affichée). |
| 1 | Journal invalide : `Journal invalide : …` sur la sortie d'erreur, avec la séquence en cause. |
| 2 | Erreur d'usage ou de lecture : `Erreur : …` suivi de l'aide. |

Principaux motifs de refus : `chaîne rompue à la séquence N`, `point de contrôle non signé par
la clé épinglée`, `événements non couverts par un point de contrôle à partir de la séquence N`,
`la tête connue de la séquence N est absente : journal tronqué ou réécrit`, `fichier tronqué`,
`version ou type d'événement inconnu` (outil plus ancien que le serveur).

## Répertoire de données

| Fichier | Rôle |
| --- | --- |
| `hirzlad.seal` | En-tête en clair (identifiant, sceau, clé publique de vérification, clés scellées, version du répertoire). |
| `records.log` | Enregistrements scellés. |
| `records.log.tmp` | Réécriture en cours, supprimée au démarrage si elle reste. |
| `audit/server.log` | Journal d'audit, en clair. |
| `audit/server-*.log` | Journaux d'audit fermés par la rotation, en clair (prochaine version). |
| `hirzlad.lock` | Verrou exclusif ; ne pas supprimer pendant le service. |

Version du répertoire : 5 jusqu'à la version 2.2.0 ; 6 depuis la 2.3.0, dès l'enregistrement du
casier de politique (dès `init` pour un nouveau serveur), de façon irréversible
([Mettre à jour](mise-a-jour.md)).
