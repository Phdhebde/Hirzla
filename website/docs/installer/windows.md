---
title: Installer Hirzla sous Windows
description: "Installer le gestionnaire de mots de passe Hirzla sous Windows 10 et 11 (x64) avec le MSI : avertissement SmartScreen, WebView2 hors ligne, premier lancement."
---

# Installer Hirzla sous Windows

Hirzla s'installe sous Windows 10 et Windows 11, sur processeur x64, avec le fichier
`Hirzla_2.6.0_x64_fr-FR.msi`. L'installeur n'est pas signé par un certificat Authenticode :
Windows SmartScreen affiche donc un avertissement, que vous pouvez passer après avoir vérifié
le fichier.

## Avant de commencer

- Téléchargez le MSI et `SHA256SUMS`, puis vérifiez l'empreinte
  ([Télécharger](index.md#verifier-le-fichier-telecharge)).
- Il vous faut les droits d'administrateur du poste.
- Windows ARM64 n'est pas pris en charge.

## Installer

1. Double-cliquez sur `Hirzla_2.6.0_x64_fr-FR.msi`.
2. Windows affiche « Windows a protégé votre ordinateur ». Cliquez sur **Informations
   complémentaires**, vérifiez que le nom du fichier est celui dont vous avez contrôlé
   l'empreinte, puis cliquez sur **Exécuter quand même**.
3. Suivez l'assistant. Hirzla s'installe dans `C:\Program Files\Hirzla\` et apparaît dans le
   menu Démarrer.
4. Lancez **Hirzla** depuis le menu Démarrer.

!!! warning "Limite"
    Le MSI n'est pas signé en Authenticode : le projet n'a pas encore obtenu de certificat
    (ADR 0063). Hirzla vérifie lui-même ses exécutables : au démarrage, le noyau contrôle le
    manifeste signé par la clé d'éditeur, et chaque client contrôle le noyau. Un exécutable
    remplacé est refusé.

## WebView2

L'application utilise le moteur WebView2 de Microsoft. Il fait partie de Windows 11 et des
Windows 10 à jour. L'installeur ne le télécharge pas et ne l'embarque pas.

Sur un poste isolé qui ne l'a pas, déployez d'abord le **WebView2 Runtime** en version
autonome (hors ligne) par vos outils habituels, puis installez Hirzla. Sans WebView2,
l'application ne s'ouvre pas ; la ligne de commande `hirzla` fonctionne quand même.

## Premier lancement

L'application démarre le noyau, puis affiche l'écran **Bienvenue dans Hirzla**. Cliquez sur
**Créer mon coffre** et choisissez votre mot de passe maître. Le coffre est créé dans
`%APPDATA%\Hirzla\coffre.hirzla`.

![Écran « Un seul mot de passe à retenir » avec les boutons Créer mon coffre et J'ai déjà un coffre](../assets/captures/bienvenue-clair.webp){ .capture .clair width="1600" height="1000" loading="lazy" }
![Écran « Un seul mot de passe à retenir » avec les boutons Créer mon coffre et J'ai déjà un coffre](../assets/captures/bienvenue-sombre.webp){ .capture .sombre width="1600" height="1000" loading="lazy" }

La suite est décrite dans [Premiers pas](../utiliser/index.md).

## Windows Hello et clé de sécurité

Une fois le coffre créé, vous pouvez l'ouvrir par Windows Hello ou par une clé de sécurité
FIDO2 (**Réglages › Sécurité › Déverrouillage**). Windows Hello repose sur une cryptographie
classique : il est désactivé par défaut et s'autorise après un avertissement. La puce TPM
n'est pas utilisée. Voir [Verrouiller et déverrouiller](../utiliser/deverrouillage.md).

## Ligne de commande

`hirzla.exe` est installé dans `C:\Program Files\Hirzla\`. Rien dans la configuration de
l'installeur n'ajoute ce dossier au `PATH` : appelez la commande par son chemin complet, ou ajoutez le dossier vous-même. Voir
[Ligne de commande](../cli/index.md).

## Extension de navigateur

Le MSI n'enregistre pas l'hôte natif de l'extension : cette étape est manuelle, avec une clé
de registre. Voir [Extension de navigateur](extension.md).

## Désinstaller

Voir [Désinstaller Hirzla](desinstaller.md). Votre coffre n'est pas supprimé par la
désinstallation.
