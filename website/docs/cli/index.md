---
title: Ligne de commande, prise en main
description: "Prendre en main hirzla, la ligne de commande du gestionnaire de mots de passe post-quantique : installation, choix du coffre, scripts, codes de sortie."
---

# Ligne de commande : prise en main

`hirzla` est la ligne de commande du coffre-fort de mots de passe Hirzla. Elle parle au même
noyau que l'application et ouvre le même coffre : vous pouvez lire, écrire et générer des
secrets depuis un terminal ou un script, sans réseau. Cette page dit où elle se trouve, comment
elle choisit le coffre et comment l'utiliser dans un script.

La CLI ne fait pas tout ce que fait l'application : pas d'import CSV, pas de clés d'accès
(passkeys), et elle ne lance pas les connexions SSH ou RDP (elle affiche la commande `ssh`).
Elle n'affiche pas non plus les fichiers joints. Voir [Secrets, TOTP, connexions](secrets.md#ce-que-la-cli-ne-fait-pas).

## Où se trouve `hirzla`

`hirzla` est installé avec l'application. Il a besoin de son noyau, `hirzla-core`, posé dans le
même dossier.

=== "Windows"

    L'installeur `.msi` pose `hirzla.exe` dans `C:\Program Files\Hirzla\`. Il n'ajoute pas ce
    dossier au `PATH` : appelez la CLI par son chemin complet, ou ajoutez le dossier à votre
    `PATH` utilisateur.

    ```powershell
    & "C:\Program Files\Hirzla\hirzla.exe" status
    ```

=== "macOS"

    La CLI est dans l'application : `/Applications/Hirzla.app/Contents/MacOS/hirzla`. Ce dossier
    n'est pas dans le `PATH`. Un lien symbolique fonctionne, car `hirzla` cherche son noyau à
    côté du vrai exécutable, liens résolus :

    ```sh
    sudo ln -s /Applications/Hirzla.app/Contents/MacOS/hirzla /usr/local/bin/hirzla
    ```

    Si vous avez installé Hirzla avec Homebrew, vérifiez avec `which hirzla` si un lien existe
    déjà.

=== "Linux"

    Les paquets `.deb` et `.rpm` posent `/usr/bin/hirzla`, déjà dans le `PATH`.

    Pour une autre distribution, la release contient une archive
    `hirzla-cli-<version>-linux-x86_64.tar.gz` (x86_64 seulement) : `hirzla`, `hirzla-core`,
    `hirzla-native-host`, `hirzla-clients.manifest`, les licences et les modèles de manifeste
    de l'hôte natif. Gardez `hirzla`, `hirzla-core`, `hirzla-native-host` et
    `hirzla-clients.manifest` ensemble dans un même dossier.

    ```sh
    tar -xzf hirzla-cli-2.3.0-linux-x86_64.tar.gz
    ```

Il n'existe pas d'archive CLI seule pour Windows ou macOS. Avant d'installer, vérifiez le
fichier téléchargé : [Vérifier un téléchargement](../securite/verifier.md).

Pour connaître la version :

```sh
hirzla --version
```

`hirzla` sans argument, `hirzla -h`, `hirzla --help` ou `hirzla help` affichent la liste
complète des commandes (sur la sortie d'erreur). Il n'y a pas d'aide par sous-commande.

## Comment la CLI trouve le noyau

Les clés du coffre ne vivent que dans le noyau, `hirzla-core`. La CLI lui envoie des demandes
par un canal local et ne reçoit que le secret demandé.

- Par défaut, `hirzla` lance le `hirzla-core` situé à côté de son propre exécutable (liens
  symboliques résolus). L'option globale `--core EXÉCUTABLE` désigne un autre exécutable.
- Avant d'envoyer quoi que ce soit, la CLI vérifie que le noyau tourne sous votre compte
  et, dans une version publiée, qu'il est bien signé (manifeste des clients signé par
  l'éditeur, ou signature du système). Le noyau vérifie la CLI de la même façon.
- Un noyau sert un seul coffre. La CLI vérifie que le noyau à l'écoute sert bien le coffre
  demandé, sinon elle refuse la connexion.

Seules ces commandes démarrent le noyau s'il ne tourne pas : `init`, `unlock`,
`unlock --materiel`, `gen`, `recovery unlock`, `coffres creer`, `coffres rejoindre`,
`coffres enroler` et `coffres supprimer`. Les autres répondent « Le noyau Hirzla n'est pas
démarré ou ne répond pas. Relancez Hirzla, puis réessayez. Commande : « hirzla unlock ». » `lock`, `status` et `stop` répondent sans erreur
quand le noyau est arrêté.

La CLI, l'application, l'hôte natif et le noyau d'un même poste doivent être de la même
version. Après une mise à jour, un ancien noyau encore lancé refuse les nouveaux clients
(« accès refusé ») : arrêtez-le avec `hirzla stop`, ou fermez votre session.

## Options globales

Les options globales se placent **avant** la commande ; les options d'une commande se placent
après elle.

```sh
hirzla --coffre travail ls
```

| Option | Variable d'environnement | Effet |
| --- | --- | --- |
| `--coffre ALIAS` | `HIRZLA_COFFRE` | Coffre inscrit auquel s'adresse la commande. L'option l'emporte sur la variable ; une variable vide ne choisit rien. Depuis 2.1.0. |
| `--socket POINT` | `HIRZLA_SOCKET` | Point de connexion d'un noyau hors de la liste des coffres. |
| `--vault FICHIER` | `HIRZLA_VAULT` | Fichier de coffre transmis au noyau quand `hirzla` le démarre, hors de la liste des coffres. |
| `--core EXÉCUTABLE` | aucune | Exécutable du noyau attendu. Défaut : `hirzla-core` à côté de `hirzla`. |
| `-V`, `--version` | aucune | Affiche `hirzla X.Y.Z` sans démarrer le noyau. |
| `-h`, `--help` | aucune | Affiche l'aide et sort avec le code 2. |

## Choisir le coffre

Depuis la version 2.1.0, un poste peut porter plusieurs coffres, chacun avec son noyau (voir
[Coffres, déverrouillage, recouvrement](coffre.md#plusieurs-coffres)). La commande vise :

1. le coffre nommé par `--coffre ALIAS` ;
2. sinon celui de `HIRZLA_COFFRE` ;
3. sinon le coffre par défaut, marqué `*` dans `hirzla coffres`.

S'il y a plusieurs coffres inscrits, aucun coffre par défaut et aucun choix, la commande est
refusée et la liste des alias est affichée. S'il n'y a pas de liste de coffres, la CLI utilise
le coffre unique, à son emplacement par défaut.

`--socket` et `--vault` (option ou variable) contournent la liste des coffres. Elles excluent
`--coffre` : la combinaison est refusée (code 2). `HIRZLA_COFFRE`, lui, s'efface simplement
devant elles.

| Système | Liste des coffres | Coffre par défaut |
| --- | --- | --- |
| Linux | `$XDG_CONFIG_HOME/hirzla/coffres` (ou `~/.config/hirzla/coffres`) | `$XDG_DATA_HOME/hirzla/coffre.hirzla` (ou `~/.local/share/hirzla/coffre.hirzla`) |
| macOS | `~/Library/Application Support/Hirzla/coffres` | `~/Library/Application Support/Hirzla/coffre.hirzla` |
| Windows | `%APPDATA%\Hirzla\coffres` | `%APPDATA%\Hirzla\coffre.hirzla` |

Le point de connexion du noyau est, sous Linux, `$XDG_RUNTIME_DIR/hirzla/core.sock` (un
`core-<id>.sock` par coffre inscrit) ; sous macOS, sous `$TMPDIR/hirzla/` ; sous Windows, le
tube nommé `\\.\pipe\hirzla-core-<SID>` suivi de l'identifiant du coffre. Vous n'avez besoin de
`--socket` que pour un noyau lancé à la main hors de cette liste.

## Mots de passe et secrets saisis

Aucun secret n'est accepté en argument : il apparaîtrait dans la liste des processus.

- Si l'entrée standard est un terminal, le mot de passe ou la valeur est saisi sans écho. Un
  nouveau mot de passe maître et une nouvelle valeur `set` sont demandés deux fois.
- Sinon, `hirzla` lit la **première ligne** de l'entrée standard. Exception : `set --note`
  lit toute l'entrée standard (1 Mio au plus).
- `coffres supprimer`, `coffres enroler` et `appareil ajouter` exigent un terminal.
  `dossier supprimer` et `appareil revoquer` hors terminal exigent `--oui`.

`passwd` et `recovery unlock` exigent un nouveau mot de passe maître de 12 caractères au moins,
comme `init` et `coffres creer` : le noyau refuse un mot de passe plus court, même lu sur
l'entrée standard. L'ouverture d'un coffre existant n'est pas concernée. Voir [Choisir un mot de passe maître](../guides/mot-de-passe-maitre.md).

## Presse-papiers

`get`, `totp`, `gen` et `history --version N --champ C` délivrent une valeur :

- si la sortie standard n'est pas un terminal (redirection, `$(…)`, tube), ou avec `--stdout`,
  la valeur est écrite sur la sortie standard, suivie d'un saut de ligne ;
- sinon, elle est copiée dans le presse-papiers et le message « Copié dans le presse-papiers.
  Effacement dans N s. » s'affiche.

La copie est confiée à un petit processus détaché qui exclut la valeur de l'historique du
presse-papiers (et, sous Windows, de la synchronisation dans le nuage), attend le délai, puis
efface le presse-papiers **seulement s'il contient encore ce secret**. Fermer le terminal ou
taper ++ctrl+c++ ne laisse pas le secret en place.

Le délai est le réglage du coffre `settings --presse-papiers` (5 à 600 secondes, 30 par
défaut). Voir [`settings`](coffre.md#settings).

!!! warning "Limite"
    Sous Linux, le presse-papiers passe par X11 ou XWayland. Une session Wayland sans XWayland
    n'est pas prise en charge : la CLI répond « presse-papiers indisponible. Utilisez --stdout… ».

## Codes de sortie

| Code | Sens |
| --- | --- |
| `0` | Succès. |
| `1` | Échec. Le message commence par `hirzla : ` sur la sortie d'erreur. |
| `2` | Erreur d'arguments, aide affichée, ou aucune commande. |

Il n'y a pas d'autre code. Les messages d'information (« Copié… », entropie, consignes) vont sur
la sortie d'erreur ; seules les valeurs demandées vont sur la sortie standard.

## Exemples de script

Lire un mot de passe dans une variable (le coffre doit être ouvert) :

```sh
motdepasse=$(hirzla get "Sauvegarde nocturne")
```

Lire un autre champ, ou viser un coffre précis :

```sh
utilisateur=$(hirzla --coffre travail get "Base clients" --champ identifiant)
```

Générer un mot de passe et le ranger directement dans un nouveau secret :

```sh
hirzla gen --profil compte-de-service | hirzla set "Compte de service CI" --identifiant ci-runner
```

Ouvrir le coffre sans terminal, depuis un fichier lisible par vous seul :

```sh
hirzla unlock < "$HOME/.config/hirzla-unlock"   # première ligne : le mot de passe maître
```

!!! warning "Limite"
    Un mot de passe maître écrit dans un fichier ou une variable d'environnement est exposé à
    quiconque lit ce fichier ou ce processus. Réservez cet usage à des comptes de service dont
    vous maîtrisez le poste, et préférez un coffre dédié avec les seuls secrets nécessaires.

Tester le résultat d'une commande :

```sh
if ! hirzla get "Jeton API" > /dev/null; then
  echo "Coffre verrouillé ou secret absent" >&2
fi
```
