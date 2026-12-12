---
title: Troubleshooting
description: "Troubleshooting the Hirzla password manager: SmartScreen, Gatekeeper, core access denied, native host not found, Touch ID, FIDO2, server unreachable."
---

# Troubleshooting

This page helps you solve common problems with Hirzla 2.2.0, starting from the exact message
displayed. The application is in French, so messages are quoted in French, followed by an English
translation. Search for the message with ++ctrl+f++ in your browser. Command-line messages are the
same, with a lower-case first letter and the prefix `hirzla :`.

## Installation { #installation }

### Windows: “Windows protected your PC” { #windows-windows-a-protege-votre-ordinateur }

The installers are not Authenticode-signed: Windows SmartScreen shows a warning the first time
the MSI is run.

1. First check the file ([Verify a download](../securite/verifier.md)).
2. Click **More info**, then **Run anyway**.

The authenticity of the installed executables is then checked by the core itself, using the
client manifest signed with the publisher key.

### macOS: the package is blocked by Gatekeeper { #macos-le-paquet-est-bloque-par-gatekeeper }

The `.pkg` package is not signed by Apple. If macOS refuses to open it:

1. Click **OK** in the warning.
2. Open System Settings › Privacy & Security, then click **Open Anyway** next to the Hirzla
   package.
3. Run the package again.

You can also install it from the command line:
`sudo installer -pkg Hirzla_2.2.0_aarch64.pkg -target /`. Depending on the macOS version,
right-click › **Open** may no longer be enough. See [Install on macOS](../installer/macos.md).

!!! warning "Limitation"
    Do not install Hirzla by dragging `Hirzla.app` somewhere else: the package also places the
    client manifest in `/Library/Application Support/Hirzla/`, without which the core refuses to
    start. Only Apple silicon Macs are supported.

### Linux: missing dependencies { #linux-dependances-manquantes }

The deb package requires `libudev1`, `libayatana-appindicator3-1`, `libwebkit2gtk-4.1-0` and
`libgtk-3-0`; glibc 2.34 or later is needed. Install the file with
`sudo apt install ./Hirzla_2.2.0_amd64.deb` (or `dnf install` for the rpm), which resolves the
dependencies. On a distribution that is too old, use the command-line archive.
See [Install on Linux](../installer/linux.md).

## Start-up and core { #demarrage-et-noyau }

| Message | Cause | What to do |
| --- | --- | --- |
| « Accès refusé : cette application n'est pas autorisée à parler au noyau. Si Hirzla vient d'être mis à jour, le noyau de la version précédente tourne encore : fermez votre session ou redémarrez le poste. Sinon, réinstallez Hirzla. » (*Access denied: this application is not allowed to talk to the core. If Hirzla has just been updated, the core of the previous version is still running: log out or restart the computer. Otherwise, reinstall Hirzla.*) | Just after an update, the old core is still running; or an executable has been moved, replaced or mixed with another version | Log out or restart. If the message persists, reinstall Hirzla from a verified file. |
| « Le noyau Hirzla ne répond pas et n'a pas pu être démarré. » (*The Hirzla core is not responding and could not be started.*) (screen « Le noyau ne répond pas », *The core is not responding*) | `hirzla-core` missing or refused at start-up | Click **Réessayer** (*Retry*). Otherwise, reinstall: the core must be in the same folder as the application. |
| « Le processus à l'écoute n'est pas le noyau Hirzla attendu, ou son point de connexion n'est pas réservé à votre compte. Rien ne lui a été envoyé. » (*The listening process is not the expected Hirzla core, or its connection point is not reserved for your account. Nothing was sent to it.*) | The core does not match the client manifest, or another process is occupying its connection point | Reinstall from a verified file. If the problem comes back, treat it as a security incident. |
| `hirzla : la signature du noyau n'est pas reconnue (éditeur différent ou manifeste des clients non conforme) : connexion refusée, rien n'a été envoyé.` (*the core's signature is not recognised (different publisher or non-compliant client manifest): connection refused, nothing was sent.*) | The neighbouring core is not signed with the same publisher key | Do not mix executables from different versions or origins. Reinstall. |
| « Le noyau ne prend pas en charge cette version de l'application. » (*The core does not support this version of the application.*) | Application and core are different versions | Reinstall the same version of every component. |
| « La connexion au noyau a été perdue. Redémarrez l'application pour la rétablir. » (*The connection to the core was lost. Restart the application to restore it.*) | The core has stopped | Restart the application. |
| « Le fichier de ce coffre est introuvable à l'emplacement inscrit. » (*This vault's file cannot be found at the registered location.*) | The vault file has been moved or deleted | Put the file back in place, or restore a backup. |

## Opening the vault { #ouvrir-le-coffre }

| Message | What to do |
| --- | --- |
| « Déverrouillage refusé : mot de passe incorrect, ou coffre altéré. » (*Unlock refused: incorrect password, or vault tampered with.*) | Check the keyboard layout and the warning « Verrouillage des majuscules activé. » (*Caps Lock is on.*). |
| « Trop d'essais. Réessayez dans N s. » (*Too many attempts. Try again in N s.*) | After three failures, the core imposes an increasing wait, up to 300 seconds. The **Ouvrir** (*Open*) button shows the countdown. |
| « Le coffre a été verrouillé : inactivité, mise en veille ou verrouillage de la session. » (*The vault has been locked: inactivity, sleep or session lock.*) | Normal behaviour; set the delays in Réglages › Sécurité › Coffre (*Settings › Security › Vault*). |
| « Le coffre est corrompu ou a été modifié. » (*The vault is corrupted or has been modified.*) | Do not modify the file; restore a backup. |

Forgotten password: only the [recovery kit](../utiliser/recouvrement.md) can reopen the vault,
through the link **Mot de passe perdu ? Ouvrir avec le kit de recouvrement** (*Lost password? Open
with the recovery kit*). Without a kit, nobody can reopen the vault.

## Windows Hello, Touch ID, FIDO2 key { #windows-hello-touch-id-cle-fido2 }

| Message or symptom | What to do |
| --- | --- |
| « Windows Hello et Touch ID sont désactivés par défaut. Autorisez-les dans Réglages › Déverrouillage, après avoir lu l'avertissement. » (*Windows Hello and Touch ID are disabled by default. Allow them in Settings › Unlocking, after reading the warning.*) | Open Réglages › Sécurité › Déverrouillage (*Settings › Security › Unlocking*), tick **Autoriser Windows Hello / Touch ID** (*Allow Windows Hello / Touch ID*), read the post-quantum warning and confirm. |
| Touch ID always refused, with no fingerprint prompt | Bug in version 1.1.0, fixed in 1.1.1. Update; methods already added remain valid. |
| On Windows 11, adding a FIDO2 key fails with “Something went wrong when connecting with your passkey” | Bug in versions 1.1.0 and 1.1.1, fixed in 1.1.2. Update. |
| « Cette méthode n'est pas disponible sur ce poste : matériel absent, système trop ancien ou prise en charge non incluse. » (*This method is not available on this computer: hardware missing, system too old or support not included.*) | The hardware is not detected. A FIDO2 key must support the `hmac-secret` extension. |
| « La clé matérielle n'existe plus ou ne correspond plus (réinitialisée, empreintes modifiées, autre clé présentée). Ouvrez le coffre avec le mot de passe maître, retirez cette méthode puis ajoutez-la de nouveau. » (*The hardware key no longer exists or no longer matches (reset, fingerprints changed, another key presented). Open the vault with the master password, remove this method, then add it again.*) | Follow the message. Changing your Touch ID fingerprints or resetting Windows Hello invalidates the method. |
| « Code PIN de la clé de sécurité requis ou incorrect. » (*Security key PIN required or incorrect.*) | Enter the key's PIN in **Code PIN de la clé de sécurité** (*Security key PIN*). |
| « La clé de sécurité est bloquée après trop de codes PIN erronés. Ouvrez le coffre avec le mot de passe maître. » (*The security key is blocked after too many wrong PINs. Open the vault with the master password.*) | Open with the password; unblock or reset the key with its manufacturer's tool, then add it again. |
| Only one hardware method is offered when opening | The screen offers the first method usable on this computer. The others remain valid. |
| A device-bound vault shows « Méthode inconnue » (*Unknown method*) in Réglages › Sécurité › Déverrouillage | Limitation of application 2.2.0: the device-bound vault is managed from the command line (`hirzla methods`). It opens normally with the master password. Fixed in the next version. |

In every case, the master password always opens the vault.

## Browser extension { #extension-de-navigateur }

| Message | What to do |
| --- | --- |
| « L'hôte Hirzla n'est pas installé pour ce navigateur. Voir la notice d'installation de l'extension. » (*The Hirzla host is not installed for this browser. See the extension's installation instructions.*) | The native host manifest is missing or wrong. See below. |
| « Le noyau Hirzla n'est pas démarré. Ouvrez le coffre avec l'application ou « hirzla unlock ». » (*The Hirzla core is not running. Open the vault with the application or “hirzla unlock”.*) | Open your vault. |
| « Le coffre est verrouillé. Ouvrez-le avec l'application ou « hirzla unlock », puis rouvrez Hirzla. » (*The vault is locked. Open it with the application or “hirzla unlock”, then reopen Hirzla.*) | The extension never opens the vault: open it in the application, then reopen the extension. |
| « Ouvrez Hirzla sur ce poste. » (*Open Hirzla on this computer.*) | The **Ouvrir Hirzla** (*Open Hirzla*) button brings the application window to the front, but does not launch it. Launch the application. |
| « Aucun identifiant enregistré pour ce site exact. » (*No credential saved for this exact site.*) | The saved address must have exactly the same host name as the page: no subdomain, no parent domain, and no extra or missing “www.”. Correct the secret's addresses. |
| « Hirzla ne remplit que les pages servies en https. » (*Hirzla only fills pages served over https.*) | Intended behaviour: no `http` page is ever filled. |
| « Remplissage refusé : le champ de mot de passe est masqué ou recouvert. » (*Filling refused: the password field is hidden or covered.*) | The field must be visible; scroll the page or close the window covering it. |
| « Remplissage refusé : seul le document principal de la page est rempli. » (*Filling refused: only the page's main document is filled.*) | The form is in an embedded frame: Hirzla does not fill it. Copy the password from the application. |
| « Le processus à l'écoute n'est pas le noyau Hirzla attendu : connexion refusée. » (*The listening process is not the expected Hirzla core: connection refused.*) | See the Start-up and core section. |
| « Un identifiant avec ce nom existe déjà pour ce site. Modifiez-le dans l'application. » (*A credential with this name already exists for this site. Edit it in the application.*) | The extension never replaces an existing credential. |
| The extension disappeared when Firefox restarted | It is loaded as a temporary add-on: reload it through `about:debugging`. No package signed by Mozilla exists yet. |

### The native host cannot be found { #lhote-natif-est-introuvable }

No installer places the native host manifest: you have to do it by hand. Check that:

1. The file is called `hirzla.native_host.json` and is in the folder of the browser concerned
   (on Windows: the registry key
   `HKCU\Software\…\NativeMessagingHosts\hirzla.native_host` points to it).
2. Its `path` field is the absolute path of `hirzla-native-host`: `C:\Program Files\Hirzla\hirzla-native-host.exe`,
   `/usr/bin/hirzla-native-host` or `/Applications/Hirzla.app/Contents/MacOS/hirzla-native-host`.
3. For Chromium, Chrome, Edge or Brave, `allowed_origins` contains the extension's current ID
   (`chrome://extensions`). This ID depends on the folder the extension was loaded from: if it
   has changed, update the manifest.
4. For Firefox, `allowed_extensions` contains `extension@hirzla.invalid`.
5. A browser installed as a Snap or Flatpak generally cannot launch the native host: use a deb
   or rpm package, or the browser vendor's own package.
6. `hirzla-native-host` must stay in the same folder as `hirzla-core`.

The exact folders for each browser are given in [Install the extension](../installer/extension.md).

## Server mode { #mode-serveur }

| Message | Cause | What to do |
| --- | --- | --- |
| « Serveur injoignable, ou connexion sécurisée impossible. Vérifiez l'adresse et le réseau, puis réessayez. Vos secrets restent disponibles sur ce poste. » (*Server unreachable, or secure connection impossible. Check the address and the network, then try again. Your secrets remain available on this computer.*) | Wrong address or port (7443 by default), firewall, server certificate that does not cover the name used, wrong certificate authority, or server stopped | Check the address and the network. A restarted server remains sealed until its trustees have unsealed it: tell the administrator if this goes on. |
| « L'empreinte du serveur n'est pas encore confirmée : rien n'est envoyé au serveur avant. Comparez-la avec celle que vous a transmise l'administrateur, puis confirmez-la. » (*The server's fingerprint is not yet confirmed: nothing is sent to the server before that. Compare it with the one the administrator gave you, then confirm it.*) | Normal step when joining | Copy in the fingerprint given by the administrator, through a channel other than the network. |
| « Empreinte inattendue : elle ne correspond pas à la clé présentée. Rien n'a été enregistré ni envoyé. Vérifiez l'empreinte auprès de son détenteur par un autre canal ; si elle est exacte, quelqu'un s'interpose peut-être entre vous et le serveur. » (*Unexpected fingerprint: it does not match the key presented. Nothing was saved or sent. Check the fingerprint with its holder through another channel; if it is correct, someone may be intercepting traffic between you and the server.*) | Typing error, or interception | Check the fingerprint again by voice. If it is correct, do not continue and alert your security team. |
| « Lien d'invitation non valide ou altéré. Demandez-le à nouveau à l'administrateur du serveur, ou saisissez l'adresse, l'autorité et l'empreinte séparément. » (*Invalid or tampered invitation link. Ask the server administrator for it again, or enter the address, authority and fingerprint separately.*) | Truncated or modified link | Follow the message. |
| « Le serveur refuse ce poste. Si votre compte n'existe pas encore, transmettez votre identité à son administrateur, puis synchronisez. Si ce poste a été révoqué depuis un autre de vos appareils, c'est définitif : il ne recevra plus rien. » (*The server refuses this computer. If your account does not exist yet, send your identity to its administrator, then synchronise. If this computer has been revoked from another of your devices, this is permanent: it will receive nothing more.*) | Account not yet created, or computer revoked | Send your identity to the administrator, or add this computer as a new device. |
| « Ce poste a été révoqué depuis un autre de vos appareils. Les casiers partagés en ont été effacés ; votre casier personnel est gardé. Pour les retrouver, ajoutez ce poste à votre compte comme un nouvel appareil. » (*This computer has been revoked from another of your devices. Shared lockers have been erased from it; your personal locker is kept. To get them back, add this computer to your account as a new device.*) | Revocation received and verified | See [Your devices](../equipe/appareils.md). |
| « Accès perdu : le serveur ne vous sert plus ce casier. Demandez l'accès à son propriétaire. » (*Access lost: the server no longer serves you this locker. Ask its owner for access.*) | You have been removed from the locker | Ask the owner for access. |
| « Registre des clés suspect : la clé de ce membre n'est pas prouvée par le registre de transparence, ou le serveur présente un registre incohérent. Le partage est suspendu. Prévenez votre administrateur de sécurité. » (*Suspicious key log: this member's key is not proven by the transparency log, or the server is presenting an inconsistent log. Sharing is suspended. Alert your security administrator.*) (banner « Registre suspect : partage suspendu », *Suspicious log: sharing suspended*) | The transparency log presented by the server is inconsistent, or a key is not proven in it | Your lockers remain readable and editable, but no new sharing is possible. The state does not return to healthy by itself: alert your security administrator. |
| « Écritures gelées dans ce casier : une révocation annoncée par le registre des clés n'a pas été reçue depuis plus d'une heure. Synchronisez ; si le gel persiste, prévenez votre administrateur de sécurité. La lecture reste possible. » (*Writes frozen in this locker: a revocation announced by the key log has not been received for more than an hour. Synchronise; if the freeze persists, alert your security administrator. Reading remains possible.*) | An announced revocation is missing | Synchronise. The freeze lifts by itself when the revocation arrives. |
| « Accès refusé : votre rôle dans ce casier ne permet pas cette action, ou elle exige l'accord de plusieurs propriétaires. » (*Access denied: your role in this locker does not allow this action, or it requires the approval of several owners.*) | Insufficient role, or quorum required | See [Approvals and quorum](../equipe/accords.md). |
| « Quota du serveur dépassé. Prévenez son administrateur. » (*Server quota exceeded. Alert its administrator.*) | The locker's storage limit has been reached | Alert the administrator. |

Transparency log alerts are described in detail in
[Quarantine, freeze, suspicious log](../equipe/alertes.md).

## Linux { #linux }

- **The vault does not lock when the computer sleeps**: on Linux, sleep and session locking are
  detected by the desktop application. It must be running.
- **Closing the window stops Hirzla**: without a notification area (GNOME without an extension),
  closing the window locks the vault and quits the application. This is intended.
- **« Attention : la mémoire du noyau n'est pas verrouillée ; des secrets peuvent être écrits dans
  le fichier d'échange. »** (*Warning: the core's memory is not locked; secrets may be written to
  the swap file.*) (shown by `hirzla status`): start the core with an unlimited locked-memory
  limit (`LimitMEMLOCK=infinity` in a systemd unit) or encrypt the swap file.
- **`hirzla : presse-papiers indisponible. Utilisez --stdout pour écrire le secret sur la sortie
  standard.`** (*clipboard unavailable. Use --stdout to write the secret to standard output.*):
  the CLI does not handle the clipboard under pure Wayland, only under X11 or XWayland.
- **No « Saisir dans une application… » (*Type into an application…*) button**: autofill requires
  X11; it does not exist under pure Wayland, nor on macOS.

## Import { #import }

Import messages are explained in [Import from CSV](../guides/migrer-csv.md#format-du-fichier)
and [Switch from KeePass to Hirzla](../guides/quitter-keepass.md#bases-acceptees).

## Reporting a problem { #signaler-un-probleme }

- A malfunction: open a [GitHub issue](https://github.com/Phdhebde/Hirzla/issues/new/choose)
  with the version (`hirzla --version`, or Réglages › Sécurité › Coffre), the system and the exact
  message, without any secret.
- A vulnerability: do **not** open a public issue, see
  [Report a vulnerability](../securite/signaler.md).
