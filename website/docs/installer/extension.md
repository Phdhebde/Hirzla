---
title: Installer l'extension de navigateur
description: Installer l'extension du gestionnaire de mots de passe Hirzla dans Firefox, Chrome, Edge ou Brave, et déclarer à la main l'hôte natif qui la relie au coffre.
---

# Installer l'extension de navigateur

L'extension Hirzla remplit vos identifiants et propose vos clés d'accès dans Firefox (128 et
plus) et dans les navigateurs Chromium (Chrome, Chromium, Edge, Brave, version 121 et plus).
Elle n'est publiée sur aucune boutique : vous la chargez depuis le fichier
`hirzla-extension-2.2.0.zip`, puis vous déclarez à la main l'**hôte natif**, le petit
programme `hirzla-native-host` qui la relie au noyau.

L'installation se fait en trois étapes : charger l'extension, déclarer l'hôte natif, vérifier.
Hirzla doit déjà être installé sur le poste ([Windows](windows.md), [macOS](macos.md) ou
[Linux](linux.md)).

!!! warning "Limite"
    Aucun installeur (MSI, `.pkg`, deb, rpm) ne déclare l'hôte natif, il n'existe pas de
    paquet Firefox signé par Mozilla, et l'extension n'est pas sur le Chrome Web Store ni sur
    addons.mozilla.org. Dans Firefox, l'extension est un module temporaire, à recharger après
    chaque redémarrage du navigateur.

## 1. Charger l'extension

Décompressez `hirzla-extension-2.2.0.zip` dans un dossier que vous garderez (par exemple
`~/hirzla-extension`). Le fichier `manifest.json` est à la racine de ce dossier.

=== "Firefox"

    1. Ouvrez `about:debugging`, puis **Ce Firefox**.
    2. Cliquez sur **Charger un module complémentaire temporaire…** et choisissez le fichier
       `manifest.json` du dossier.

    L'identifiant de l'extension est fixe : `extension@hirzla.invalid`. Le module disparaît
    à la fermeture de Firefox : refaites ces deux étapes à chaque redémarrage.

=== "Chrome, Chromium, Edge, Brave"

    1. Ouvrez `chrome://extensions` (`edge://extensions` dans Edge, `brave://extensions` dans
       Brave) et activez le **Mode développeur**.
    2. Cliquez sur **Charger l'extension non empaquetée** (**Charger l'extension décompressée**
       dans Edge) et choisissez le dossier.
    3. Notez l'**identifiant** affiché sous le nom de l'extension (32 lettres) : il sert à
       l'étape suivante.

    L'identifiant dépend de l'emplacement du dossier. Si vous déplacez le dossier, ou si
    vous l'installez sur un autre poste, l'identifiant change : refaites l'étape 2 avec le
    nouvel identifiant. Chrome signale une clé `browser_specific_settings` inconnue : elle
    est propre à Firefox et sans effet.

## 2. Déclarer l'hôte natif

Le navigateur lance `hirzla-native-host` d'après un petit fichier JSON, le **manifeste de
l'hôte**, qui doit s'appeler `hirzla.native_host.json`.

### Écrire le manifeste

Partez du modèle qui correspond à votre navigateur. Les modèles sont dans le dossier
`native-host-manifests/` de l'archive de la ligne de commande Linux, et dans le dépôt :
[`firefox.json`](https://github.com/Phdhebde/Hirzla/blob/main/apps/extension/native-host-manifests/firefox.json),
[`chromium.json`](https://github.com/Phdhebde/Hirzla/blob/main/apps/extension/native-host-manifests/chromium.json).

1. Remplacez `path` par le chemin absolu de l'hôte natif :

    | Installation | Chemin de `hirzla-native-host` |
    | --- | --- |
    | Windows (MSI) | `C:\\Program Files\\Hirzla\\hirzla-native-host.exe` (barres obliques inverses doublées dans le JSON) |
    | macOS (`.pkg` ou Homebrew) | `/Applications/Hirzla.app/Contents/MacOS/hirzla-native-host` |
    | Linux (deb, rpm) | `/usr/bin/hirzla-native-host` |
    | Linux (archive) | Le dossier où vous l'avez décompressée, par exemple `/opt/hirzla/hirzla-native-host` |

2. Pour un navigateur Chromium, remplacez `IDENTIFIANT_DE_L_EXTENSION` par l'identifiant noté
   à l'étape 1.
3. Ne changez pas le nom `hirzla.native_host` : c'est celui que l'extension appelle.

Exemple pour Chrome sous Linux :

```json
{
  "name": "hirzla.native_host",
  "description": "Hirzla : hôte de messagerie native de l'extension",
  "path": "/usr/bin/hirzla-native-host",
  "type": "stdio",
  "allowed_origins": ["chrome-extension://abcdefghijklmnopabcdefghijklmnop/"]
}
```

Exemple pour Firefox sous Windows :

```json
{
  "name": "hirzla.native_host",
  "description": "Hirzla : hôte de messagerie native de l'extension",
  "path": "C:\\Program Files\\Hirzla\\hirzla-native-host.exe",
  "type": "stdio",
  "allowed_extensions": ["extension@hirzla.invalid"]
}
```

L'hôte natif doit rester dans le même dossier que `hirzla-core` : le noyau ne l'accepte qu'à
côté de lui. Ne le copiez pas ailleurs.

### Placer le manifeste

=== "Linux"

    Copiez `hirzla.native_host.json` dans le dossier de votre navigateur. Le dossier « pour
    tout le poste » demande les droits d'administrateur.

    | Navigateur | Pour votre compte | Pour tout le poste |
    | --- | --- | --- |
    | Firefox | `~/.mozilla/native-messaging-hosts/` | `/usr/lib/mozilla/native-messaging-hosts/` ou `/usr/lib64/mozilla/native-messaging-hosts/` |
    | Chrome | `~/.config/google-chrome/NativeMessagingHosts/` | `/etc/opt/chrome/native-messaging-hosts/` |
    | Chromium | `~/.config/chromium/NativeMessagingHosts/` | `/etc/chromium/native-messaging-hosts/` |
    | Edge | `~/.config/microsoft-edge/NativeMessagingHosts/` | `/etc/opt/edge/native-messaging-hosts/` |
    | Brave | `~/.config/BraveSoftware/Brave-Browser/NativeMessagingHosts/` | |

    Par exemple, pour Firefox :

    ```sh
    mkdir -p ~/.mozilla/native-messaging-hosts
    cp hirzla.native_host.json ~/.mozilla/native-messaging-hosts/
    ```

    Un navigateur installé en **Snap** ou en **Flatpak** est isolé : Chromium ne peut pas y
    lancer l'hôte natif, et Firefox en Snap n'y parvient que selon les versions, par le
    portail du bureau. Préférez un navigateur installé par le paquet du système.

=== "macOS"

    Copiez `hirzla.native_host.json` dans le dossier de votre navigateur :

    | Navigateur | Pour votre compte | Pour tout le poste |
    | --- | --- | --- |
    | Firefox | `~/Library/Application Support/Mozilla/NativeMessagingHosts/` | `/Library/Application Support/Mozilla/NativeMessagingHosts/` |
    | Chrome | `~/Library/Application Support/Google/Chrome/NativeMessagingHosts/` | `/Library/Google/Chrome/NativeMessagingHosts/` |
    | Chromium | `~/Library/Application Support/Chromium/NativeMessagingHosts/` | `/Library/Application Support/Chromium/NativeMessagingHosts/` |
    | Edge | `~/Library/Application Support/Microsoft Edge/NativeMessagingHosts/` | `/Library/Microsoft/Edge/NativeMessagingHosts/` |
    | Brave | `~/Library/Application Support/BraveSoftware/Brave-Browser/NativeMessagingHosts/` | |

    Par exemple, pour Chrome :

    ```sh
    mkdir -p ~/Library/Application\ Support/Google/Chrome/NativeMessagingHosts
    cp hirzla.native_host.json ~/Library/Application\ Support/Google/Chrome/NativeMessagingHosts/
    ```

=== "Windows"

    Sous Windows, le navigateur trouve le manifeste par une clé de registre.

    1. Enregistrez `hirzla.native_host.json` dans un dossier qui vous appartient, par exemple
       `%LOCALAPPDATA%\Hirzla\`.
    2. Créez la clé de registre de votre navigateur. Sa **valeur par défaut** est le chemin
       complet du manifeste. Sous `HKEY_CURRENT_USER` (`HKCU`) pour votre compte, sous
       `HKEY_LOCAL_MACHINE` (`HKLM`) pour tout le poste.

    | Navigateur | Clé |
    | --- | --- |
    | Firefox | `HKCU\Software\Mozilla\NativeMessagingHosts\hirzla.native_host` |
    | Chrome | `HKCU\Software\Google\Chrome\NativeMessagingHosts\hirzla.native_host` |
    | Chromium | `HKCU\Software\Chromium\NativeMessagingHosts\hirzla.native_host` |
    | Edge | `HKCU\Software\Microsoft\Edge\NativeMessagingHosts\hirzla.native_host` |
    | Brave | `HKCU\Software\BraveSoftware\Brave-Browser\NativeMessagingHosts\hirzla.native_host` |

    Par exemple, pour Chrome, dans une invite de commandes :

    ```bat
    reg add "HKCU\Software\Google\Chrome\NativeMessagingHosts\hirzla.native_host" /ve /t REG_SZ /d "%LOCALAPPDATA%\Hirzla\hirzla.native_host.json" /f
    ```

    Une clé dans l'une des deux vues du registre (64 ou 32 bits) suffit.

Redémarrez le navigateur après avoir placé le manifeste. Dans Firefox, rechargez ensuite le
module temporaire (étape 1).

## 3. Vérifier

1. Ouvrez le coffre avec l'application (ou `hirzla unlock`). L'extension n'ouvre jamais le
   coffre elle-même.
2. Allez sur une page `https` dont l'identifiant est enregistré dans Hirzla avec son adresse
   exacte.
3. Cliquez sur l'icône Hirzla de la barre d'outils, ou appuyez sur ++alt+shift+h++. La fenêtre
   de l'extension indique « Ouvert » et propose un bouton **Remplir** pour chaque identifiant.

| Message | Cause et remède |
| --- | --- |
| « L'hôte Hirzla n'est pas installé pour ce navigateur… » | Le manifeste n'est pas trouvé, son nom n'est pas `hirzla.native_host.json`, ou l'identifiant de l'extension ne correspond pas (Chromium). Reprenez l'étape 2 |
| « Le noyau Hirzla n'est pas démarré… » | Ouvrez Hirzla ou lancez `hirzla unlock` |
| « Le coffre est verrouillé… » | Ouvrez le coffre dans l'application, puis rouvrez la fenêtre de l'extension |
| « Hirzla ne remplit que les pages servies en https. » | La page est en `http` : Hirzla refuse d'y remplir |
| « Aucun identifiant enregistré pour ce site exact. » | L'adresse enregistrée diffère de la page (sous-domaine, `www.`) : corrigez les adresses web du secret dans l'application |

L'utilisation est décrite dans [Remplir et enregistrer dans le navigateur](../utiliser/navigateur.md),
les clés d'accès dans [Clés d'accès](../utiliser/cles-d-acces.md).

## Mettre à jour l'extension

À chaque nouvelle version de Hirzla, téléchargez le nouveau zip, remplacez le contenu du
dossier de l'extension, puis rechargez-la (bouton de rechargement dans `chrome://extensions`,
ou nouveau chargement temporaire dans Firefox). Gardez le même dossier pour que l'identifiant
Chromium ne change pas. Le manifeste de l'hôte reste valable tant que le chemin de
`hirzla-native-host` ne change pas.

## Retirer l'extension

Retirez-la depuis la page des extensions du navigateur, puis supprimez le fichier
`hirzla.native_host.json` (ou la clé de registre sous Windows). La désinstallation de Hirzla
ne les retire pas.
