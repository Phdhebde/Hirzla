---
title: Dépannage
description: "Dépannage de Hirzla : SmartScreen, Gatekeeper, accès refusé par le noyau, hôte natif introuvable, Touch ID, FIDO2, serveur injoignable, registre suspect."
---

# Dépannage

Cette page aide à résoudre les problèmes courants de Hirzla 2.3.0, à partir du message exact
affiché. Cherchez le message avec ++ctrl+f++ dans votre navigateur. Les messages de la ligne de
commande sont les mêmes, avec une minuscule initiale et le préfixe `hirzla :`.

## Installation

### Windows : « Windows a protégé votre ordinateur »

Les installeurs ne sont pas signés Authenticode : Windows SmartScreen avertit au premier
lancement du MSI.

1. Vérifiez d'abord le fichier ([Vérifier un téléchargement](../securite/verifier.md)).
2. Cliquez sur **Informations complémentaires**, puis sur **Exécuter quand même**.

L'authenticité des exécutables installés est ensuite contrôlée par le noyau lui-même, avec le
manifeste des clients signé par la clé d'éditeur.

### macOS : le paquet est bloqué par Gatekeeper

Le paquet `.pkg` n'est pas signé par Apple. Si macOS refuse de l'ouvrir :

1. Cliquez sur **OK** dans l'avertissement.
2. Ouvrez Réglages Système › Confidentialité et sécurité, puis cliquez sur **Ouvrir quand même**
   en face du paquet Hirzla.
3. Relancez le paquet.

Vous pouvez aussi l'installer en ligne de commande :
`sudo installer -pkg Hirzla_2.3.0_aarch64.pkg -target /`. Selon la version de macOS, le clic
droit › **Ouvrir** peut ne plus suffire. Voir [Installer sous macOS](../installer/macos.md).

!!! warning "Limite"
    N'installez pas Hirzla en glissant `Hirzla.app` ailleurs : le paquet pose aussi le manifeste
    des clients dans `/Library/Application Support/Hirzla/`, sans lequel le noyau refuse de
    démarrer. Seuls les Mac à puce Apple sont pris en charge.

### Linux : dépendances manquantes

Le paquet deb demande `libudev1`, `libayatana-appindicator3-1`, `libwebkit2gtk-4.1-0` et
`libgtk-3-0` ; il faut glibc 2.34 ou plus récente. Installez le fichier avec
`sudo apt install ./Hirzla_2.3.0_amd64.deb` (ou `dnf install` pour le rpm), qui résout les
dépendances. Sur une distribution trop ancienne, utilisez l'archive de la ligne de commande.
Voir [Installer sous Linux](../installer/linux.md).

## Démarrage et noyau

| Message | Cause | Que faire |
| --- | --- | --- |
| « Accès refusé : ce programme n'est pas autorisé à parler au noyau. Si Hirzla vient d'être mis à jour, le noyau de la version précédente tourne encore : fermez votre session ou redémarrez l'appareil. Sinon, réinstallez Hirzla. » | Juste après une mise à jour, l'ancien noyau tourne encore ; ou un exécutable a été déplacé, remplacé ou mélangé avec une autre version | Fermez la session ou redémarrez. Si le message persiste, réinstallez Hirzla depuis un fichier vérifié. |
| « Le noyau Hirzla n'est pas démarré ou ne répond pas. Relancez Hirzla, puis réessayez. » (écran « Le noyau ne répond pas ») | `hirzla-core` absent ou refusé au démarrage | Cliquez sur **Réessayer**. Sinon, réinstallez : le noyau doit être dans le même dossier que l'application. |
| « Le processus à l'écoute n'est pas le noyau Hirzla attendu, ou son point de connexion n'est pas réservé à votre compte. Rien ne lui a été envoyé. » | Le noyau ne correspond pas au manifeste des clients, ou un autre processus occupe son point de connexion | Réinstallez depuis un fichier vérifié. Si le problème revient, traitez-le comme un incident de sécurité. |
| `hirzla : La signature du noyau n'est pas reconnue (éditeur différent ou manifeste des clients non conforme) : connexion refusée, rien n'a été envoyé.` | Le noyau voisin n'est pas signé par la même clé d'éditeur | Ne mélangez pas des exécutables de versions ou d'origines différentes. Réinstallez. |
| « Le noyau ne prend pas en charge cette version de Hirzla. » | Application et noyau de versions différentes | Réinstallez la même version de tous les composants. |
| « La connexion au noyau a été perdue. Redémarrez l'application pour la rétablir. » | Le noyau s'est arrêté | Relancez l'application. |
| « Le fichier de ce coffre est introuvable. » | Le fichier du coffre a été déplacé ou supprimé | Remettez le fichier à sa place, ou restaurez une sauvegarde. |

## Ouvrir le coffre

| Message | Que faire |
| --- | --- |
| « Déverrouillage refusé : mot de passe incorrect, ou coffre altéré. » | Vérifiez la disposition du clavier et l'avertissement « Verrouillage des majuscules activé. ». |
| « Trop d'essais. Réessayez dans N s. » | Après trois échecs, le noyau impose une attente croissante, jusqu'à 300 secondes. Le bouton **Ouvrir** affiche le décompte. |
| « Le coffre a été verrouillé : inactivité, mise en veille ou verrouillage de la session. » | Comportement normal ; réglez les délais dans Réglages › Sécurité › Coffre. |
| « Le coffre est corrompu ou a été modifié. » | Ne modifiez pas le fichier ; restaurez une sauvegarde. |

Mot de passe oublié : seul le [kit de recouvrement](../utiliser/recouvrement.md) rouvre le coffre,
par le lien **Mot de passe perdu ? Ouvrir avec le kit de recouvrement**. Sans kit, personne ne peut
rouvrir le coffre.

## Windows Hello, Touch ID, clé FIDO2

| Message ou symptôme | Que faire |
| --- | --- |
| « Windows Hello et Touch ID sont désactivés par défaut. Lisez l'avertissement et acceptez-le d'abord (application de bureau : Réglages › Déverrouillage). » | Ouvrez Réglages › Sécurité › Déverrouillage, cochez **Autoriser Windows Hello / Touch ID**, lisez l'avertissement post-quantique et confirmez. |
| Touch ID toujours refusé, sans demande d'empreinte | Défaut de la version 1.1.0, corrigé en 1.1.1. Mettez à jour ; les méthodes déjà ajoutées restent valables. |
| Sous Windows 11, l'ajout d'une clé FIDO2 échoue avec « Un problème s'est produit lors de la connexion avec votre clé d'accès » | Défaut des versions 1.1.0 et 1.1.1, corrigé en 1.1.2. Mettez à jour. |
| « Cette méthode n'est pas disponible sur cet appareil : matériel absent, système trop ancien ou non pris en charge, ou aucune empreinte, aucun visage ni aucun code enregistré. » | Le matériel n'est pas détecté. Une clé FIDO2 doit gérer l'extension `hmac-secret`. |
| « La clé matérielle n'existe plus ou ne correspond plus (réinitialisée, empreintes ou visage modifiés, autre clé présentée). Ouvrez le coffre avec le mot de passe maître, retirez cette méthode puis ajoutez-la de nouveau. » | Suivez le message. Modifier vos empreintes Touch ID ou réinitialiser Windows Hello invalide la méthode. |
| « Code PIN de la clé de sécurité requis ou incorrect. » | Saisissez le PIN de la clé dans **Code PIN de la clé de sécurité**. |
| « La clé de sécurité est bloquée après trop de codes PIN erronés. Ouvrez le coffre avec le mot de passe maître. » | Ouvrez avec le mot de passe ; débloquez ou réinitialisez la clé avec l'outil de son fabricant, puis ajoutez-la de nouveau. |
| Une seule méthode matérielle est proposée à l'ouverture | L'écran propose la première méthode utilisable sur ce poste. Les autres restent valables. |
| Un coffre lié au poste s'affiche « Méthode inconnue » dans Réglages › Sécurité › Déverrouillage | Application 2.2.0 ou antérieure : mettez-la à jour. Depuis la 2.3.0, il s'affiche « Coffre lié au poste ». Le coffre lié se gère en ligne de commande (`hirzla methods`) et s'ouvre normalement avec le mot de passe maître. |

Dans tous les cas, le mot de passe maître ouvre toujours le coffre.

## Extension de navigateur

| Message | Que faire |
| --- | --- |
| « L'hôte Hirzla n'est pas installé pour ce navigateur. Voir la notice d'installation de l'extension. » | Le manifeste de l'hôte natif manque ou est faux. Voir ci-dessous. |
| « Le noyau Hirzla n'est pas démarré. Ouvrez le coffre avec l'application ou « hirzla unlock ». » | Ouvrez votre coffre. |
| « Le coffre est verrouillé. Ouvrez-le avec l'application ou « hirzla unlock », puis rouvrez Hirzla. » | L'extension n'ouvre jamais le coffre : ouvrez-le dans l'application, puis rouvrez l'extension. |
| « Ouvrez Hirzla sur ce poste. » | Le bouton **Ouvrir Hirzla** fait venir la fenêtre de l'application, mais ne la lance pas. Lancez l'application. |
| « Aucun identifiant enregistré pour ce site exact. » | L'adresse enregistrée doit avoir exactement le même nom d'hôte que la page : ni sous-domaine, ni domaine parent, ni « www. » en plus ou en moins. Corrigez les adresses du secret. |
| « Hirzla ne remplit que les pages servies en https. » | Comportement voulu : aucune page en `http` n'est remplie. |
| « Remplissage refusé : le champ de mot de passe est masqué ou recouvert. » | Le champ doit être visible ; faites défiler la page ou fermez la fenêtre qui le recouvre. |
| « Remplissage refusé : seul le document principal de la page est rempli. » | Le formulaire est dans un cadre intégré : Hirzla ne le remplit pas. Copiez le mot de passe depuis l'application. |
| « Le processus à l'écoute n'est pas le noyau Hirzla attendu : connexion refusée. » | Voir la section Démarrage et noyau. |
| « Un identifiant avec ce nom existe déjà pour ce site. Modifiez-le dans l'application. » | L'extension ne remplace jamais un identifiant existant. |
| L'extension a disparu au redémarrage de Firefox | Elle est chargée comme module temporaire : rechargez-la par `about:debugging`. Aucun paquet signé par Mozilla n'existe encore. |

### L'hôte natif est introuvable

Aucun installeur ne pose le manifeste de l'hôte natif : il faut le faire à la main. Vérifiez :

1. Le fichier s'appelle `hirzla.native_host.json` et se trouve dans le dossier du navigateur
   concerné (sous Windows : la clé de registre
   `HKCU\Software\…\NativeMessagingHosts\hirzla.native_host` pointe vers lui).
2. Son champ `path` est le chemin absolu de `hirzla-native-host` : `C:\Program Files\Hirzla\hirzla-native-host.exe`,
   `/usr/bin/hirzla-native-host` ou `/Applications/Hirzla.app/Contents/MacOS/hirzla-native-host`.
3. Pour Chromium, Chrome, Edge ou Brave, `allowed_origins` contient l'identifiant actuel de
   l'extension (`chrome://extensions`). Cet identifiant dépend du dossier d'où l'extension a été
   chargée : s'il a changé, mettez à jour le manifeste.
4. Pour Firefox, `allowed_extensions` contient `extension@hirzla.invalid`.
5. Un navigateur installé en Snap ou en Flatpak ne peut généralement pas lancer l'hôte natif :
   utilisez un paquet deb, rpm ou l'éditeur du navigateur.
6. `hirzla-native-host` doit rester dans le même dossier que `hirzla-core`.

Les dossiers exacts pour chaque navigateur sont dans [Installer l'extension](../installer/extension.md).

## Mode Serveur

| Message | Cause | Que faire |
| --- | --- | --- |
| « Serveur injoignable, ou connexion sécurisée impossible. Vérifiez l'adresse et le réseau, puis réessayez. Vos secrets restent disponibles sur cet appareil. » | Adresse ou port faux (7443 par défaut), pare-feu, certificat du serveur qui ne couvre pas le nom utilisé, mauvaise autorité de certification, ou serveur arrêté | Vérifiez l'adresse et le réseau. Un serveur redémarré reste scellé tant que ses dépositaires ne l'ont pas descellé : prévenez l'administrateur si cela dure. |
| « L'empreinte du serveur n'est pas encore confirmée : rien n'est envoyé au serveur avant. Comparez-la avec celle que vous a transmise l'administrateur, puis confirmez-la. » | Étape normale du rattachement | Recopiez l'empreinte transmise par l'administrateur, par un autre canal que le réseau. |
| « Empreinte inattendue : elle ne correspond pas à la clé présentée. Rien n'a été enregistré ni envoyé. Vérifiez l'empreinte auprès de son détenteur par un autre canal ; si elle est exacte, quelqu'un s'interpose peut-être entre vous et le serveur. » | Faute de frappe, ou interception | Revérifiez l'empreinte de vive voix. Si elle est exacte, ne poursuivez pas et prévenez votre équipe de sécurité. |
| « Lien d'invitation non valide ou altéré. Demandez-le à nouveau à l'administrateur du serveur, ou saisissez l'adresse, l'autorité et l'empreinte séparément. » | Lien tronqué ou modifié | Suivez le message. |
| « Le serveur refuse cet appareil. Si votre compte n'existe pas encore, transmettez votre identité à son administrateur, puis synchronisez. Si cet appareil a été révoqué depuis un autre de vos appareils, c'est définitif : il ne recevra plus rien. » | Compte pas encore créé, ou poste révoqué | Transmettez votre identité à l'administrateur, ou ajoutez ce poste comme nouvel appareil. |
| « Cet appareil a été révoqué depuis un autre de vos appareils. Les casiers partagés en ont été effacés ; votre casier personnel est gardé. Pour les retrouver, ajoutez-le à votre compte comme un nouvel appareil. » | Révocation reçue et vérifiée | Voir [Vos appareils](../equipe/appareils.md). |
| « Accès perdu : le serveur ne vous sert plus ce casier. Demandez l'accès à son propriétaire. » | Vous avez été retiré du casier | Demandez l'accès au propriétaire. |
| « Registre des clés suspect : la clé de ce membre n'est pas prouvée par le registre de transparence, ou le serveur présente un registre incohérent. Le partage est suspendu. Prévenez votre administrateur de sécurité. » (bandeau « Registre suspect : partage suspendu ») | Le registre de transparence présenté par le serveur est incohérent, ou une clé n'y est pas prouvée | Vos casiers restent lisibles et modifiables, mais aucun nouveau partage n'est possible. L'état ne redevient pas sain seul : prévenez votre administrateur de sécurité. |
| « Écritures gelées dans ce casier : une révocation annoncée par le registre des clés n'a pas été reçue depuis plus d'une heure. Synchronisez ; si le gel persiste, prévenez votre administrateur de sécurité. La lecture reste possible. » | Une révocation annoncée manque | Synchronisez. Le gel se lève seul quand la révocation arrive. |
| « Accès refusé : votre rôle dans ce casier ne permet pas cette action, ou elle exige l'accord de plusieurs propriétaires. » | Rôle insuffisant, ou quorum requis | Voir [Accords et quorum](../equipe/accords.md). |
| « Quota du serveur dépassé. Prévenez son administrateur. » | Limite de stockage du casier atteinte | Prévenez l'administrateur. |

Les alertes du registre de transparence sont détaillées dans
[Quarantaine, gel, registre suspect](../equipe/alertes.md).

## Linux

- **Le coffre ne se verrouille pas à la mise en veille** : sous Linux, la veille et le
  verrouillage de session sont détectés par l'application de poste. Elle doit tourner.
- **Fermer la fenêtre arrête Hirzla** : sans zone de notification (GNOME sans extension), fermer la
  fenêtre verrouille le coffre et quitte l'application. C'est voulu.
- **« Attention : la mémoire du noyau n'est pas verrouillée ; des secrets peuvent être écrits dans
  le fichier d'échange. »** (affiché par `hirzla status`) : démarrez le noyau avec une limite de
  mémoire verrouillée illimitée (`LimitMEMLOCK=infinity` dans une unité systemd) ou chiffrez le
  fichier d'échange.
- **`hirzla : presse-papiers indisponible. Utilisez --stdout pour écrire le secret sur la sortie
  standard.`** : la CLI ne gère pas le presse-papiers sous Wayland pur, seulement sous X11 ou
  XWayland.
- **Pas de bouton « Saisir dans une application… »** : la saisie automatique demande X11 ; elle
  n'existe pas sous Wayland pur, ni sous macOS.

## Import

Les messages d'import sont expliqués dans [Importer par CSV](../guides/migrer-csv.md#format-du-fichier)
et [Passer de KeePass à Hirzla](../guides/quitter-keepass.md#bases-acceptees).

## Signaler un problème

- Un défaut de fonctionnement : ouvrez un [ticket GitHub](https://github.com/Phdhebde/Hirzla/issues/new/choose)
  avec la version (`hirzla --version`, ou Réglages › Sécurité › Coffre), le système et le message
  exact, sans aucun secret.
- Une vulnérabilité : n'ouvrez **pas** de ticket public, voir
  [Signaler une vulnérabilité](../securite/signaler.md).
