---
title: Installer et initialiser hirzlad
description: "Installer hirzlad, serveur auto-hébergé du gestionnaire de mots de passe Hirzla, sous Linux : utilisateur dédié, sceau à quorum, certificats TLS, systemd, pare-feu."
---

# Installer et initialiser `hirzlad`

Cette page installe le serveur `hirzlad` sur une machine Linux x86-64, de l'archive jusqu'au
premier démarrage. Vérifiez d'abord les [prérequis](index.md).

`hirzlad` ne crée ni utilisateur système, ni unité systemd, ni certificat : les étapes ci-dessous
les préparent avec les outils du système. Les chemins (`/opt/hirzlad`, `/var/lib/hirzlad`,
`/etc/hirzlad`) et les adresses sont des exemples.

## 1. Télécharger et vérifier l'archive

1. Téléchargez `hirzlad-<version>-linux-x86_64.tar.gz` et `SHA256SUMS` depuis la
   [page des versions](https://github.com/Phdhebde/Hirzla/releases/latest).
2. Vérifiez l'empreinte : `sha256sum -c --ignore-missing SHA256SUMS`. La provenance de
   compilation se contrôle depuis une machine reliée à Internet, comme indiqué dans
   [Vérifier un téléchargement](../securite/verifier.md). `hirzlad` ne figure pas dans le
   manifeste des clients : c'est `SHA256SUMS` qui fait foi.
3. Décompressez l'archive et installez les deux exécutables :

    ```sh
    tar xzf hirzlad-2.4.0-linux-x86_64.tar.gz
    sudo install -d -m 0755 /opt/hirzlad
    sudo install -m 0755 hirzlad-2.4.0-linux-x86_64/hirzlad \
        hirzlad-2.4.0-linux-x86_64/hirzla-audit-verify /opt/hirzlad/
    /opt/hirzlad/hirzlad --version
    ```

L'archive contient exactement `hirzlad`, `hirzla-audit-verify` (vérification du journal
d'audit), `LICENSE` et `NOTICE`. `hirzlad --version` écrit `hirzlad: 2.4.0` sur la sortie
d'erreur.

## 2. Créer l'utilisateur et le répertoire de données

```sh
sudo useradd --system --home-dir /var/lib/hirzlad --shell /usr/sbin/nologin hirzlad
sudo install -d -m 0700 -o hirzlad -g hirzlad /var/lib/hirzlad
```

Le répertoire de données (`--data`) contient tout l'état du serveur :

| Fichier | Contenu | En clair ? |
| --- | --- | --- |
| `hirzlad.seal` | En-tête : identifiant du serveur, type de sceau, clé de stockage enveloppée, clé publique de vérification du serveur, clé de signature scellée, version du répertoire | Oui (aucune clé privée lisible) |
| `records.log` | Enregistrements du serveur, scellés sous la clé de stockage | Non |
| `records.log.tmp` | Réécriture en cours du journal ; supprimé au démarrage s'il reste | Non |
| `audit/server.log` | Journal d'audit, créé au premier descellement | Oui : métadonnées (adresses IP, identifiants) |
| `hirzlad.lock` | Fichier vide qui empêche deux processus d'utiliser le même répertoire | Vide |

`hirzlad` crée ses fichiers avec le masque de droits courant : lancez-le avec un masque `077`
(voir l'unité systemd plus bas).

## 3. Initialiser le serveur et produire les parts

L'initialisation tire la clé racine du serveur et la partage entre des **dépositaires** : il en
faut `--threshold` parmi `--shares` pour desceller le serveur. Choisissez ces nombres avant
de commencer ([Sceau, dépositaires et descellement](sceau.md)). Elle ne se fait qu'une fois.

1. Créez un dossier en mémoire pour les parts, afin qu'elles ne touchent pas le disque :

    ```sh
    sudo install -d -m 0700 -o hirzlad -g hirzlad /run/hirzlad-parts
    ```

2. Initialisez, sous l'utilisateur `hirzlad` :

    ```sh
    sudo -u hirzlad sh -c 'umask 077; /opt/hirzlad/hirzlad init \
        --data /var/lib/hirzlad --threshold 3 --shares 5 \
        --shares-out /run/hirzlad-parts'
    ```

3. Relevez la sortie, qui ressemble à ceci :

    ```text
    hirzlad: server_id c5ef0db49dc1d6c92d0c09314c1c3577
    server_key_fingerprint 82d19af004932d4adab1da53b1f599e53a7a5be2d35516e6e5b0d6174fe639acd8c3035b38b77180d38fe599f8410e9c
    fingerprint QLIZV4AESMWUVWVR3JJ3
    shares 5, threshold 3: hand one to each custodian, then delete /run/hirzlad-parts
    ```

    - `fingerprint` (20 caractères) est l'**empreinte du serveur** que les membres comparent en
      le rejoignant. C'est celle-là que vous transmettez ([Comptes et invitations](comptes.md)).
    - `server_key_fingerprint` (96 caractères hexadécimaux) est le SHA-384 complet de la même
      clé. C'est la forme qu'affichent `hirzlad admin etat` et `hirzla-audit-verify`.

4. Copiez chaque fichier `share-1.bin` à `share-5.bin` sur un support distinct (clé USB, par
   exemple) et remettez-le à un dépositaire différent.
5. Effacez le dossier : `sudo rm -r /run/hirzlad-parts`.

`init` refuse un répertoire qui contient déjà un serveur. Un seuil inférieur à 2, ou supérieur
au nombre de parts, est refusé ; le nombre de parts va jusqu'à 255.

!!! warning "Les parts sont en clair"
    Un fichier `share-N.bin` n'est pas protégé par un mot de passe. Quiconque réunit le seuil
    de parts et une copie du répertoire de données peut desceller le serveur. Les parts
    n'ouvrent aucun secret d'utilisateur, mais elles exposent les métadonnées que le serveur
    garde scellées.

## 4. Préparer les certificats TLS

`hirzlad` lit des fichiers PEM ; il n'en produit pas. Il vous faut :

| Élément | Option | Rôle |
| --- | --- | --- |
| Autorité du site (AC) | `--ca` de `hirzlad invitation` | Émet le certificat du port des appareils. Son certificat est inclus dans le lien d'invitation : les postes s'y fient pour ce serveur. |
| Certificat et clé du port des appareils | `--cert`, `--key` | Son nom alternatif (SAN) doit couvrir l'hôte de l'adresse `hirzla://HÔTE` donnée aux membres (nom DNS ou adresse IP). |
| Certificat et clé du port d'administration | `--admin-cert`, `--admin-key` | Présenté à `hirzlad admin`. Son nom est celui que l'administrateur passe à `--nom`. |
| Autorité d'administration | `--admin-client-ca` | Émet les certificats clients des administrateurs. Sans certificat client émis par elle, le port d'administration refuse la connexion. |
| Certificats des administrateurs | `--certificat`, `--cle` de `hirzlad admin` | Un par administrateur, avec l'usage « authentification client ». |

Le canal est en TLS 1.3 seul, avec un échange de clés hybride (`SecP384r1MLKEM1024`). Les
certificats eux-mêmes restent classiques (ECDSA P-384 conseillé). Le certificat n'est pas
l'identité du serveur : les postes épinglent sa clé hybride, dont l'empreinte figure dans le
lien d'invitation.

??? example "Exemple avec OpenSSL 3 (à adapter à votre PKI)"
    Ces commandes créent une AC du site, une AC d'administration, et les trois certificats.
    Remplacez les noms et adresses par les vôtres, et gardez les clés des AC hors du serveur.

    ```sh
    # AC du site
    openssl req -x509 -new -newkey ec -pkeyopt ec_paramgen_curve:P-384 -nodes \
      -keyout ac-site.key -out ac-site.pem -days 3650 -subj "/CN=AC Hirzla du site" \
      -addext "basicConstraints=critical,CA:TRUE" -addext "keyUsage=critical,keyCertSign,cRLSign"

    # Certificat du port des appareils
    openssl req -new -newkey ec -pkeyopt ec_paramgen_curve:P-384 -nodes \
      -keyout serveur.key -out serveur.csr -subj "/CN=coffre.exemple.fr"
    printf '%s\n' "basicConstraints=critical,CA:FALSE" "keyUsage=critical,digitalSignature" \
      "extendedKeyUsage=serverAuth" "subjectAltName=DNS:coffre.exemple.fr,IP:192.0.2.10" > serveur.ext
    openssl x509 -req -in serveur.csr -CA ac-site.pem -CAkey ac-site.key -CAcreateserial \
      -out serveur.pem -days 825 -extfile serveur.ext

    # AC d'administration
    openssl req -x509 -new -newkey ec -pkeyopt ec_paramgen_curve:P-384 -nodes \
      -keyout ac-admin.key -out ac-admin.pem -days 3650 -subj "/CN=AC administration Hirzla" \
      -addext "basicConstraints=critical,CA:TRUE" -addext "keyUsage=critical,keyCertSign,cRLSign"

    # Certificat du port d'administration
    openssl req -new -newkey ec -pkeyopt ec_paramgen_curve:P-384 -nodes \
      -keyout admin.key -out admin.csr -subj "/CN=hirzlad-admin.exemple.fr"
    printf '%s\n' "basicConstraints=critical,CA:FALSE" "keyUsage=critical,digitalSignature" \
      "extendedKeyUsage=serverAuth" "subjectAltName=DNS:hirzlad-admin.exemple.fr" > admin.ext
    openssl x509 -req -in admin.csr -CA ac-admin.pem -CAkey ac-admin.key -CAcreateserial \
      -out admin.pem -days 825 -extfile admin.ext

    # Certificat client d'un administrateur
    openssl req -new -newkey ec -pkeyopt ec_paramgen_curve:P-384 -nodes \
      -keyout administrateur.key -out administrateur.csr -subj "/CN=Administrateur 1"
    printf '%s\n' "basicConstraints=critical,CA:FALSE" "keyUsage=critical,digitalSignature" \
      "extendedKeyUsage=clientAuth" > client.ext
    openssl x509 -req -in administrateur.csr -CA ac-admin.pem -CAkey ac-admin.key -CAcreateserial \
      -out administrateur.pem -days 365 -extfile client.ext
    ```

    Avec ce découpage, `hirzlad admin` reçoit `--ac ac-admin.pem` (l'AC qui a émis le
    certificat du port d'administration) et `--nom hirzlad-admin.exemple.fr`.

Installez les fichiers du serveur, lisibles par `hirzlad` seulement :

```sh
sudo install -d -m 0750 -o root -g hirzlad /etc/hirzlad/tls
sudo install -m 0640 -o root -g hirzlad serveur.pem serveur.key admin.pem admin.key \
    ac-admin.pem /etc/hirzlad/tls/
```

## 5. Démarrer le serveur

`serve` exige deux adresses d'écoute distinctes, données en adresses IP littérales
(`IP:PORT`, jamais un nom) :

```sh
sudo -u hirzlad sh -c 'umask 077; /opt/hirzlad/hirzlad serve \
    --data /var/lib/hirzlad \
    --listen 192.0.2.10:7443 \
    --cert /etc/hirzlad/tls/serveur.pem --key /etc/hirzlad/tls/serveur.key \
    --admin-listen 10.0.0.10:7444 \
    --admin-cert /etc/hirzlad/tls/admin.pem --admin-key /etc/hirzlad/tls/admin.key \
    --admin-client-ca /etc/hirzlad/tls/ac-admin.pem'
```

Au démarrage, `hirzlad` écrit deux lignes sur la sortie d'erreur :

```text
hirzlad: listening 192.0.2.10:7443 admin 10.0.0.10:7444 (sealed), late operations kept 30 days
hirzlad: bounds: devices 1024 connections, 32 per source, authentication within 60 s; administration 16 connections, 4 per source
```

Le serveur est alors **scellé** : il refuse tout aux postes jusqu'au descellement par les
dépositaires ([Sceau](sceau.md)). Les options de bornes facultatives sont décrites dans
[Limites, quotas et rétention](limites.md) et la [Référence](reference.md).

Une option inconnue, répétée ou hors bornes arrête `hirzlad` avant qu'il lise les clés ou
ouvre un port, avec le code de sortie 2. Si un autre `hirzlad` utilise déjà le répertoire, le
démarrage échoue avec `the data directory is in use by another hirzlad process`.

## 6. Exemple d'unité systemd

!!! note "Exemple, non livré"
    Aucune unité systemd n'est fournie par le projet. Celle-ci est un exemple à adapter et à
    contrôler sur votre système (`systemd-analyze security hirzlad.service`). Sa syntaxe est
    vérifiée par `systemd-analyze verify` ; elle n'a pas été éprouvée en production.

```ini
# /etc/systemd/system/hirzlad.service (exemple)
[Unit]
Description=Hirzla server (hirzlad)
After=network-online.target
Wants=network-online.target

[Service]
Type=simple
User=hirzlad
Group=hirzlad
ExecStart=/opt/hirzlad/hirzlad serve \
    --data /var/lib/hirzlad \
    --listen 192.0.2.10:7443 \
    --cert /etc/hirzlad/tls/serveur.pem \
    --key /etc/hirzlad/tls/serveur.key \
    --admin-listen 10.0.0.10:7444 \
    --admin-cert /etc/hirzlad/tls/admin.pem \
    --admin-key /etc/hirzlad/tls/admin.key \
    --admin-client-ca /etc/hirzlad/tls/ac-admin.pem
Restart=on-failure
RestartSec=10s
UMask=0077
# Un fil d'exécution et un descripteur par connexion : au-dessus de --max-connections.
LimitNOFILE=8192
TasksMax=4096

NoNewPrivileges=yes
CapabilityBoundingSet=
AmbientCapabilities=
ProtectSystem=strict
ReadWritePaths=/var/lib/hirzlad
ProtectHome=yes
PrivateTmp=yes
PrivateDevices=yes
ProtectKernelTunables=yes
ProtectKernelModules=yes
ProtectKernelLogs=yes
ProtectControlGroups=yes
ProtectClock=yes
ProtectHostname=yes
ProtectProc=invisible
ProcSubset=pid
RestrictAddressFamilies=AF_INET AF_INET6
RestrictNamespaces=yes
RestrictRealtime=yes
RestrictSUIDSGID=yes
LockPersonality=yes
MemoryDenyWriteExecute=yes
RemoveIPC=yes
SystemCallArchitectures=native
SystemCallFilter=@system-service
SystemCallFilter=~@privileged
SystemCallErrorNumber=EPERM

[Install]
WantedBy=multi-user.target
```

Points à connaître avec systemd :

- Les adresses doivent exister sur la machine au démarrage : `network-online.target` ne le
  garantit pas sur tous les systèmes.
- `systemctl stop` envoie `SIGTERM`. `hirzlad` n'intercepte pas ce signal : il s'arrête aussitôt,
  sans perdre d'écriture déjà acquittée, et sans événement d'arrêt au journal d'audit.
  `hirzlad admin arreter` arrête proprement en laissant finir les connexions.
- Après tout redémarrage, y compris automatique (`Restart=on-failure`), le serveur est scellé
  et attend les dépositaires.
- Les deux lignes de démarrage vont dans le journal du système (`journalctl -u hirzlad`).

```sh
sudo systemctl daemon-reload
sudo systemctl enable --now hirzlad
```

## 7. Pare-feu et réseau

- Ouvrez le port des appareils aux réseaux des postes seulement, et le port d'administration
  au réseau d'administration seulement.
- `hirzlad` n'ouvre **aucune connexion sortante** (vérifié par un test sous `strace` dans le
  dépôt) : vous pouvez interdire toute sortie à l'utilisateur `hirzlad`.
- Les bornes de connexion internes ne remplacent pas un filtrage et une limitation de débit en
  amont.

??? example "Exemple nftables (à adapter)"
    ```text
    table inet hirzlad {
        chain entree {
            type filter hook input priority 0; policy accept;
            tcp dport 7443 ip saddr 192.0.2.0/24 accept
            tcp dport 7443 drop
            tcp dport 7444 ip saddr 10.0.0.0/24 accept
            tcp dport 7444 drop
        }
        chain sortie {
            type filter hook output priority 0; policy accept;
            meta skuid "hirzlad" ct state established,related accept
            meta skuid "hirzlad" drop
        }
    }
    ```

    L'utilisateur `hirzlad` doit exister avant le chargement des règles. Ajoutez les règles
    `ip6 saddr` équivalentes si vos postes passent par IPv6.

## Étapes suivantes

1. [Desceller le serveur](sceau.md#desceller-le-serveur).
2. [Créer les comptes et produire le lien d'invitation](comptes.md).
3. [Mettre en place la vérification du journal d'audit](audit.md) et la
   [sauvegarde](sauvegarde.md).
