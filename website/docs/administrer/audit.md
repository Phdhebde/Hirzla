---
title: Journal d'audit et SIEM
description: Vérifier le journal d'audit chaîné et signé de hirzlad, serveur du gestionnaire de mots de passe Hirzla, et l'exporter en CEF, JSON ou syslog vers votre SIEM.
---

# Journal d'audit et SIEM

Cette page explique ce que contient le journal d'audit de `hirzlad`, comment le vérifier avec
`hirzla-audit-verify` et comment en transmettre le contenu à un SIEM.

## Le journal

| Propriété | Valeur |
| --- | --- |
| Fichier | `DATA/audit/server.log` (sous le répertoire `--data`), créé au premier descellement |
| Chaînage | Chaque entrée porte le hachage SHA3-256 de la précédente : une entrée retirée, insérée, déplacée ou modifiée rompt la chaîne |
| Signature | Un point de contrôle signé par la clé du serveur (signature hybride ECDSA P-384 et ML-DSA-87) toutes les 64 entrées, et à la demande (`hirzlad admin point-de-controle`) |
| Écriture | Chaque entrée est écrite sur disque avant la réponse au poste |
| Lisibilité | En clair, sans clé : il ne contient aucun secret, mais des métadonnées (adresses IP, identifiants de membres, d'appareils, de casiers et d'opérations) |
| Disponibilité | Depuis la version 1.0.0 |

Le journal est lisible même serveur scellé. Protégez-le comme une donnée personnelle : il dit
qui s'est connecté, d'où et quand.

## Événements principaux

| Code | Événement | Quand |
| --- | --- | --- |
| 1 | `session_opened` | Un appareil s'authentifie (membre, appareil, adresse IP). |
| 2 | `session_closed` | Sa session se termine. |
| 3 | `authentication_failed` | Une authentification échoue. Raison : `bad_signature`, `unknown_device`, `revoked`, `bad_certificate` ou `protocol`. |
| 10 | `operation_accepted` | Le serveur accepte une opération dans un casier. Le type d'une opération de données reste scellé ; seul celui d'une opération de contrôle est visible. |
| 12 | `operation_quarantined` | Une opération concurrente d'un retrait part en quarantaine. |
| 14 | `locker_pulled` | Un appareil télécharge un casier. |
| 20, 21 | `role_granted`, `role_revoked` | Un rôle est attribué ou retiré dans un casier. |
| 22 | `locker_key_rotated` | La clé d'un casier tourne. |
| 23, 24 | `device_added`, `device_revoked` | Un appareil est inscrit ou révoqué. |
| 25 | `quorum_changed` | Le quorum d'un casier change. |
| 40, 41 | `admin_login`, `admin_login_failed` | Connexion au port d'administration, réussie (identifiant dérivé du certificat client, adresse) ou refusée. |
| 42 | `account_created` | `hirzlad admin creer-compte` crée un compte. |
| 45 | `admin_events_dropped` | Des connexions d'administration vues serveur scellé n'ont pas pu être gardées (version 2.2.0). |
| 50 | `log_started` | Première entrée du journal. |
| 51 | `log_resumed` | Reprise après un redémarrage ; indique si un enregistrement incomplet a été coupé. |

La version 2.3.0 ajoute `account_kind_set` (26), `org_policy_changed` (27) et la raison
d'échec `expired`. Le catalogue complet est dans
[`docs/evenements.md`](https://github.com/Phdhebde/Hirzla/blob/main/docs/evenements.md).

À surveiller en priorité : `admin_login_failed`, `admin_events_dropped`, les rafales
d'`authentication_failed` et tout `admin_login` inattendu.

!!! info "Prochaine version"

    **Rotation** (ADR 0102). Au-delà de 64 Mio (option `--audit-file-max-mib`), le serveur ferme
    `server.log`, le renomme `audit/server-<date>-<identifiant>.log` et commence un nouveau
    `server.log`, dont la première entrée nomme le précédent et sa dernière tête. Les séquences
    repartent à 0. **Le serveur ne supprime jamais un fichier fermé** : copiez-les hors du
    serveur, puis supprimez-les selon votre durée de conservation.

    **Échecs regroupés.** Au-delà de 8 échecs en 10 minutes pour une même source ou un même
    appareil, les suivants sont comptés dans un seul événement :

    | Code | Événement | Que faire |
    | --- | --- | --- |
    | 4 | `authentication_failures_grouped` | Avec `ip` : limitez ou bloquez la source au pare-feu, ou corrigez le poste. Avec `device` : retrouvez cet appareil, révoqué ou expiré. Sans l'un ni l'autre : attaque depuis plus de 256 sources, filtrez en amont. |
    | 46 | `admin_login_failures_grouped` | Toujours anormal : le port d'administration ne doit être joignable que des postes d'administration. |

    Surveillez aussi l'espace disque du répertoire de données.

!!! warning "Limite"
    Certains types du catalogue ne sont jamais émis par le serveur : `operation_rejected` (11),
    `quarantine_resolved` (13), `decoy_triggered` (35), `account_disabled` (43),
    `policy_changed` (44), `audit_viewed` (52), `audit_exported` (53), `device_log_ingested` (54).
    Aucun événement ne marque l'arrêt du serveur.

## Obtenir la clé de vérification du serveur

`hirzla-audit-verify` vérifie les signatures avec la clé publique de vérification du serveur
(2 691 octets), passée à `--key`. Aucune commande ne l'exporte : elle se trouve en clair dans
l'en-tête `hirzlad.seal`, sous la clé 6 de la structure CBOR. Le court script Python suivant
l'extrait ; il ne fait que copier des octets.

```python
# extraire-cle.py : copie la clé de vérification du serveur depuis hirzlad.seal
import sys
entete = open(sys.argv[1], "rb").read()
marque = b"\x06\x59\x0a\x83"  # clé 6, chaîne d'octets de 2 691 octets
i = entete.find(marque)
if i < 0 or entete.find(marque, i + 1) >= 0:
    sys.exit("clé introuvable ou ambiguë")
open(sys.argv[2], "wb").write(entete[i + 4:i + 4 + 2691])
```

1. Copiez `hirzlad.seal` hors du serveur, puis extrayez la clé :

    ```sh
    python3 -I extraire-cle.py hirzlad.seal cle-serveur.bin
    sha384sum cle-serveur.bin
    ```

2. Comparez le résultat de `sha384sum` à `server_key_fingerprint`, relevé à l'initialisation,
   ou à l'« Empreinte de la clé du serveur » de `hirzlad admin etat`. Ils doivent être
   identiques. `hirzla-audit-verify` affiche aussi cette empreinte à chaque vérification.
3. Gardez `cle-serveur.bin` hors du serveur, avec l'outil de vérification.

## Vérifier le journal

```sh
hirzla-audit-verify --key cle-serveur.bin server.log
```

```text
Journal valide.
Journal          : 6142d1285629a806e2e092a066d35754
Gardien          : server
Empreinte de clé : 82d19af0…8410e9c
Séquences        : 0 à 6
Événements       : 7 visibles, 0 masqués
Points de contrôle : 2 (dernier : 6)
…
```

Codes de sortie : 0 journal valide, 1 journal invalide, 2 erreur d'usage ou de lecture. Un refus
nomme la séquence en cause (`chaîne rompue à la séquence 12…`).

### Vérifier une copie prise serveur en marche

L'outil exige que le fichier se termine par un point de contrôle signé. Une copie du journal
d'un serveur actif se termine en général par des entrées pas encore signées, et elle est
refusée (`événements non couverts par un point de contrôle à partir de la séquence …`).
Procédez ainsi, depuis le poste d'administration :

1. Faites signer un point de contrôle et gardez-le hors du serveur :

    ```sh
    hirzlad admin point-de-controle $ADM --sortie point-20261212.bin
    ```

2. Copiez `audit/server.log` hors du serveur (par exemple `ssh hote sudo cat …`).
3. Coupez la copie juste après ce point de contrôle :

    ```python
    # couper.py : coupe une copie du journal après un point de contrôle connu
    import sys
    journal = open(sys.argv[1], "rb").read()
    point = open(sys.argv[2], "rb").read()
    i = journal.rfind(point)
    if i < 0:
        sys.exit("point de contrôle absent de cette copie")
    open(sys.argv[3], "wb").write(journal[:i + len(point)])
    ```

    ```sh
    python3 -I couper.py server.log point-20261212.bin extrait.log
    hirzla-audit-verify --key cle-serveur.bin --known-checkpoint point-20261212.bin extrait.log
    ```

Avec `--known-checkpoint`, l'outil vérifie en plus que le point de contrôle conservé hors du
serveur figure bien dans le journal : un journal tronqué ou réécrit depuis est refusé
(`la tête connue de la séquence … est absente`). Gardez les points de contrôle successifs : l'option est répétable, et chaque
point de contrôle passé doit se retrouver dans le journal.

!!! info "Prochaine version"

    `hirzla-audit-verify` accepte plusieurs journaux, du plus ancien au plus récent, et vérifie
    que chacun continue le précédent. Un fichier manquant au milieu de la suite est refusé.

    ```sh
    hirzla-audit-verify --key cle-serveur.bin server-*.log extrait.log
    ```

!!! note "Outil 2.2.0 ou antérieur"
    Depuis la version 2.3.0, `--known-checkpoint` accepte tel quel le fichier écrit par
    `hirzlad admin point-de-controle`. Un `hirzla-audit-verify` 2.2.0 ou antérieur refuse ses
    deux premiers octets d'enveloppe (`82 02`) avec
    `Journal invalide : fichier mal formé ou non canonique.` : mettez l'outil à jour, ou retirez
    ces deux octets (`tail -c +3`).

## Exporter vers un SIEM

`hirzla-audit-verify --export` écrit le journal **sur la sortie standard**, seulement après
une vérification réussie (le résumé passe alors sur la sortie d'erreur) :

| Format | Option | Contenu |
| --- | --- | --- |
| JSON | `--export json` | Un objet par ligne, avec `seq`, `time`, `event`, `code`, `severity`, `fields` ; les points de contrôle portent leur encodage complet (`cbor`), réutilisable avec `--known-checkpoint` |
| CEF | `--export cef` | Une ligne CEF (version 0, éditeur `Hirzla`) par entrée et par point de contrôle |
| syslog | `--export syslog` | Messages RFC 5424, cadrés selon RFC 5425 (longueur en tête), facilité 13 ; `--syslog-host` remplit le champ HOSTNAME (`-` par défaut) |
| Natif | `--export native` | Le journal lui-même, réencodé (utile avec `--scope-locker`) |

`--scope-locker ID` (répétable) ne garde que les événements d'un casier ; les autres sont
masqués, la chaîne reste vérifiable. Utile pour remettre à un auditeur la part qui le concerne.

`hirzlad` lui-même n'envoie rien : l'export est un traitement hors ligne, par lots.

!!! warning "Pas encore disponible"
    Spécifié (ADR 0022) mais pas encore codé : l'envoi continu du journal par syslog sur TLS.
    Ni `hirzlad` ni `hirzla-audit-verify` n'ouvrent de connexion. L'identifiant de données
    structurées des messages syslog (`hirzla@32473`) est provisoire.

??? example "Exemple : alimenter un SIEM par un fichier (à adapter)"
    Ce script tourne sur le poste d'administration, par exemple chaque heure par un minuteur
    systemd ou `cron`. Il vérifie le journal, n'ajoute que les entrées nouvelles à un fichier
    JSON par lignes, que l'agent de votre SIEM (rsyslog `imfile`, Filebeat, Fluent Bit…) lit et
    transmet par son propre canal chiffré. Il suppose `jq` installé.

    ```sh
    #!/bin/sh
    set -eu
    D=/srv/hirzla-audit
    A=/var/lib/hirzlad/audit
    T=$(date -u +%Y%m%dT%H%M%SZ)
    ADM="--serveur 10.0.0.10:7444 --nom hirzlad-admin.exemple.fr --ac $D/ac-admin.pem \
         --certificat $D/administrateur.pem --cle $D/administrateur.key"

    hirzlad admin point-de-controle $ADM --sortie "$D/points/$T.bin"
    ssh hirzlad-hote sudo cat "$A/server.log" > "$D/copies/$T.log"
    python3 -I "$D/couper.py" "$D/copies/$T.log" "$D/points/$T.bin" "$D/copies/$T.extrait"

    # Fichiers fermés par la rotation : copiés une seule fois.
    for F in $(ssh hirzlad-hote sudo ls "$A"); do
        case "$F" in server-*.log) ;; *) continue ;; esac
        [ -e "$D/fermes/$F" ] && continue
        ssh hirzlad-hote sudo cat "$A/$F" > "$D/copies/$F.part"
        mv "$D/copies/$F.part" "$D/fermes/$F"
    done
    set -- "$D"/fermes/server-*.log
    [ -e "$1" ] || shift

    hirzla-audit-verify --key "$D/cle-serveur.bin" --known-checkpoint "$D/points/$T.bin" \
        --export json "$@" "$D/copies/$T.extrait" > "$D/copies/$T.jsonl" 2> "$D/copies/$T.resume"

    # Dernière séquence déjà transmise, par journal.
    [ -e "$D/etat.json" ] || echo '{}' > "$D/etat.json"
    jq -c --slurpfile etat "$D/etat.json" \
        'select(.type == "entry" and .seq > ($etat[0][.log] // -1))' \
        "$D/copies/$T.jsonl" >> "$D/siem/hirzlad-audit.jsonl"
    jq -n --slurpfile etat "$D/etat.json" \
        'reduce (inputs | select(.type == "entry")) as $e ($etat[0]; .[$e.log] = $e.seq)' \
        "$D/copies/$T.jsonl" > "$D/etat.json.part"
    mv "$D/etat.json.part" "$D/etat.json"
    ```

    En cas de journal invalide, `hirzla-audit-verify` sort avec le code 1, n'écrit rien et le
    script s'arrête : traitez cet arrêt comme une alerte.

## Voir aussi

- [Référence de `hirzla-audit-verify`](reference.md)
- [Limites connues](limites.md) : export continu non codé
- [ADR 0022, transport syslog TLS](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0022-transport-syslog-tls.md)
