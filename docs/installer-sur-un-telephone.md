# Installer Hirzla sur un iPhone ou un téléphone Android

Procédure de développement : Hirzla n'est ni sur l'App Store ni sur le Play Store. On
construit l'application sur un poste, puis on l'installe sur le téléphone branché en USB.
Les deux applications sont hors de la configuration évaluée CSPN (ADR 0080, ADR 0090).

| | iPhone (ADR 0090) | Android (ADR 0080) |
| --- | --- | --- |
| Poste | Mac avec Xcode | Mac ou Linux |
| Téléphone | iOS 18 ou plus | Android 14 ou plus, arm64 |
| Commande | `apps/ios/scripts/install-iphone.sh` | `apps/mobile/scripts/install-android.sh` |
| Signature | Compte Apple gratuit : à refaire tous les 7 jours | Clé de débogage du poste |

Chaque script vérifie d'abord le poste et le téléphone, et dit ce qui manque.

## Préparer le poste (une fois)

Commun : Rust (https://rustup.rs) et le dépôt cloné.

**Pour un iPhone**

1. Xcode, depuis l'App Store, puis `sudo xcode-select -s /Applications/Xcode.app`.
2. `brew install xcodegen`.
3. Xcode › Réglages › Comptes : ajoutez votre identifiant Apple. Une « Personal Team »
   apparaît ; notez son identifiant (dix caractères, par exemple `ABCDE12345`).

**Pour Android**

1. Android Studio, ou les outils en ligne de commande (`brew install --cask
   android-commandlinetools`), avec le NDK 27.1.12297006 :
   `sdkmanager "ndk;27.1.12297006" "platform-tools" "platforms;android-34"`.
2. `cargo install cargo-ndk` et `cargo install tauri-cli --version '^2'`.
3. Ailleurs qu'aux emplacements par défaut : `ANDROID_HOME`, `NDK_HOME` et `JAVA_HOME`
   (JDK 17 ou plus).

## Préparer le téléphone (une fois)

**iPhone**

1. Branchez-le, déverrouillez-le, touchez « Faire confiance » sur l'iPhone.
2. Réglages › Confidentialité et sécurité › Mode développeur : activez-le. L'iPhone redémarre.

**Android**

1. Paramètres › À propos du téléphone › Numéro de build : touchez-le sept fois.
2. Paramètres › Système › Options pour les développeurs : activez « Débogage USB ».
3. Branchez-le et acceptez « Autoriser le débogage USB » pour ce poste.

## Installer

```sh
# iPhone
HIRZLA_TEAM=ABCDE12345 apps/ios/scripts/install-iphone.sh

# Android
apps/mobile/scripts/install-android.sh
```

Sans iPhone, la même construction (release) se répète sur un simulateur, sans compte Apple :
`HIRZLA_SIMULATOR="iPhone 17e" apps/ios/scripts/install-iphone.sh`. Les tests de bout en
bout la pilotent ensuite : `cd apps/ios/e2e && npm run test:e2e:release`.

Plusieurs téléphones branchés : nommez celui à viser avec `HIRZLA_DEVICE` (nom ou
identifiant pour l'iPhone, numéro de série d'`adb devices` pour Android).

**Après la première installation sur un iPhone** : Réglages › Général › VPN et gestion de
l'appareil, touchez votre compte Apple, puis « Faire confiance ». Sans cela, iOS refuse
d'ouvrir l'application.

**Après la première installation sur Android** : pour la saisie automatique, Hirzla ›
Réglages › « Choisir Hirzla dans les réglages d'Android ».

## Mettre à jour

Relancez la même commande : les coffres sont gardés.

- **iPhone** : avec un compte gratuit, la signature expire après 7 jours et l'application ne
  s'ouvre plus. Relancez le script avant ; le coffre est intact.
- **Android** : l'APK doit être signé par la même clé. Un APK construit sur un autre poste,
  ou une version de livraison (ADR 0083), ne remplace pas celui-ci.

## Ce qui supprime les coffres

Le coffre vit dans le stockage privé de l'application, exclu des sauvegardes. Il est
**supprimé** quand :

- on supprime l'application (iPhone) ou on la désinstalle (Android) ;
- on change d'identifiant d'application (`HIRZLA_BUNDLE_ID` sur iPhone) : c'est une autre
  application, avec un autre coffre ;
- on passe d'un APK de développement à un APK signé par une autre clé : Android exige de
  désinstaller d'abord.

Avant l'une de ces opérations, gardez un moyen de retrouver vos secrets : un autre appareil
rattaché au même compte (mode Serveur), un export de casier (ADR 0077) ou le kit de
recouvrement.

## En cas de problème

| Message ou symptôme | Cause et remède |
| --- | --- |
| « aucun iPhone trouvé » | iPhone verrouillé, « Faire confiance » non accepté, ou mode développeur désactivé. |
| La construction iPhone échoue à la signature | Compte Apple absent d'Xcode, ou identifiant `app.hirzla.ios` déjà pris : `HIRZLA_BUNDLE_ID=app.hirzla.ios.votrenom`. |
| L'application iPhone ne s'ouvre pas | Développeur non approuvé (voir plus haut), ou signature expirée après 7 jours. |
| « le téléphone attend votre accord » | Acceptez « Autoriser le débogage USB » sur le téléphone. |
| « installation refusée » (Android) | Un APK signé par une autre clé est installé. |
| Le coffre Android ne démarre pas | Journal du noyau : `adb shell run-as app.hirzla.mobile cat files/core/core-0.log`. |

Construire sans passer par les scripts : `apps/ios/README.md` et `apps/mobile/README.md`.
