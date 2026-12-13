---
title: Hirzla sur un téléphone
description: "Applications Android et iOS du gestionnaire de mots de passe Hirzla : en développement, hors des versions publiées, et procédure de développeur."
---

# Hirzla sur un téléphone

Il n'existe pas encore d'application Hirzla publiée pour téléphone : ni sur l'App Store, ni sur
le Play Store, ni parmi les fichiers des versions. Les applications Android et iOS sont en
développement dans le dépôt. Un développeur peut les construire et les installer sur son
propre téléphone, selon la procédure résumée ci-dessous.

!!! note "En développement"
    Hors des fichiers publiés : les applications Android (ADR 0080) et iOS (ADR 0090) ne font
    partie d'aucune version publiée, y compris la 2.2.0. Elles sont hors de la configuration
    visée pour une évaluation CSPN.

## Ce que font les applications aujourd'hui

D'après les notes de version 2.0.0 à 2.2.0, les deux applications savent créer et ouvrir un
coffre, lister, révéler et copier les secrets, afficher les codes TOTP, modifier un secret,
tenir plusieurs coffres, rejoindre votre compte en mode Serveur et synchroniser. Android
propose aussi la saisie automatique dans les autres applications ; iOS s'ouvre par Face ID.

!!! warning "Limite"
    Une version de livraison du noyau Android refuse de démarrer tant que le contrôle du
    certificat de l'application n'est pas écrit, et la clé de signature de l'APK n'est pas
    encore choisie (ADR 0083, au statut « proposé »). Sur iPhone, avec un compte Apple
    gratuit, l'application cesse de s'ouvrir au bout de 7 jours si elle n'est pas
    réinstallée.

## Procédure de développeur, en résumé

Cette procédure s'adresse à des développeurs. Elle construit l'application depuis les
sources sur un poste, puis l'installe sur le téléphone branché en USB. La version complète est
dans [`docs/installer-sur-un-telephone.md`](https://github.com/Phdhebde/Hirzla/blob/main/docs/installer-sur-un-telephone.md).

| | iPhone | Android |
| --- | --- | --- |
| Poste | Mac avec Xcode | Mac ou Linux |
| Téléphone | iOS 18 ou plus | Android 14 ou plus, arm64 |
| Outils | Rust, dépôt cloné, Xcode, `xcodegen`, identifiant Apple (équipe personnelle gratuite) | Rust, dépôt cloné, SDK et NDK Android 27.1.12297006, `cargo-ndk`, `tauri-cli` 2, JDK 17 ou plus |
| Préparer le téléphone | « Faire confiance » au poste, puis Mode développeur | Options pour les développeurs, puis « Débogage USB » |
| Commande | `HIRZLA_TEAM=ABCDE12345 apps/ios/scripts/install-iphone.sh` | `apps/mobile/scripts/install-android.sh` |
| Signature | Compte Apple gratuit : à refaire tous les 7 jours | Clé de débogage du poste |

Chaque script vérifie d'abord le poste et le téléphone, et dit ce qui manque. Après la
première installation sur un iPhone, approuvez votre compte de développeur dans
**Réglages › Général › VPN et gestion de l'appareil**. Sur Android, activez la saisie
automatique depuis Hirzla › Réglages › **Choisir Hirzla dans les réglages d'Android**.

### Mettre à jour

Relancez la même commande : les coffres sont gardés. Sur Android, l'APK doit être signé par la
même clé que la version installée.

### Ce qui efface le coffre du téléphone

Le coffre vit dans le stockage privé de l'application, exclu des sauvegardes du téléphone. Il
est supprimé quand :

- vous supprimez ou désinstallez l'application ;
- vous changez l'identifiant de l'application iPhone (`HIRZLA_BUNDLE_ID`) ;
- vous passez d'un APK de développement à un APK signé par une autre clé : Android exige de
  désinstaller d'abord.

Avant l'une de ces opérations, gardez un moyen de retrouver vos secrets : un autre appareil
rattaché au même compte (mode Serveur), un [export de casier](../utiliser/exporter-un-casier.md)
ou le [kit de recouvrement](../utiliser/recouvrement.md).

## En attendant

Sur un téléphone, vous ne pouvez pas utiliser Hirzla avec une version publiée. Pour suivre
l'avancement, consultez [État des fonctions](../decouvrir/fonctions.md) et
[Le projet](../aide/projet.md).
