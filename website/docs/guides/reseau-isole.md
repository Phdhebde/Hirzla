---
title: Déployer en réseau isolé
description: "Déployer Hirzla en réseau isolé sans Internet : aucun appel sortant, installation hors ligne, WebView2, vérification, mises à jour, hirzlad interne."
---

# Déployer en réseau isolé

Hirzla fonctionne sans accès à Internet : il n'envoie aucune télémétrie, ne charge rien depuis un
CDN, et la recherche des nouvelles versions de l'application est désactivée par défaut. Le seul
échange réseau possible est celui d'un poste en mode Serveur vers le serveur `hirzlad` que vous avez rattaché, et `hirzlad` lui-même
n'ouvre aucune connexion sortante. Ce guide décrit un déploiement complet sur un réseau isolé :
préparation des fichiers, installation des postes, serveur interne, mises à jour, et les limites
actuelles.

## Ce qui se connecte, et à quoi

| Composant | Connexions réseau |
| --- | --- |
| Noyau `hirzla-core` en mode Self | Aucune. |
| Noyau en mode Serveur | Uniquement vers le serveur rattaché, pendant une synchronisation ou une action de partage, et rien avant la confirmation de son empreinte. |
| Application de poste, CLI, hôte natif | Aucune : ils parlent au noyau par un canal local (socket Unix ou tube nommé), jamais en TCP. |
| Extension de navigateur | Aucune : elle parle à l'hôte natif du poste. |
| Serveur `hirzlad` | Il écoute sur deux ports (appareils et administration) et n'ouvre aucune connexion sortante. Un test du projet le vérifie sous `strace`. |

Il n'existe aucune vérification de licence, de révocation de certificat ni de version en ligne.

## 1. Préparer les fichiers sur un poste connecté

1. Sur un poste qui a accès à Internet, téléchargez depuis la
   [page de la dernière version](https://github.com/Phdhebde/Hirzla/releases/latest) les fichiers
   dont vous avez besoin, et toujours `SHA256SUMS` :

    | Fichier | Pour |
    | --- | --- |
    | `Hirzla_2.3.0_x64_fr-FR.msi` | postes Windows 10 et 11, x64 |
    | `Hirzla_2.3.0_aarch64.pkg` | postes macOS 11 et suivants, Apple Silicon |
    | `Hirzla_2.3.0_amd64.deb`, `Hirzla-2.3.0-1.x86_64.rpm` | postes Linux x86-64 |
    | `hirzla-cli-2.3.0-linux-x86_64.tar.gz` | CLI, noyau et hôte natif pour une autre distribution Linux, et modèles de manifeste de l'hôte natif |
    | `hirzla-extension-2.3.0.zip` | extension de navigateur |
    | `hirzlad-2.3.0-linux-x86_64.tar.gz` | serveur `hirzlad` et `hirzla-audit-verify` |

2. Vérifiez les empreintes, puis, tant que vous avez du réseau, la provenance (voir
   [Vérifier un téléchargement](../securite/verifier.md)) :

    ```sh
    sha256sum -c --ignore-missing SHA256SUMS
    gh attestation verify Hirzla_2.3.0_amd64.deb --repo Phdhebde/Hirzla
    ```

    `sha256sum` fonctionne hors ligne ; `gh attestation verify` demande un accès au réseau.

3. Récupérez aussi ce que Hirzla n'embarque pas :
    - pour Windows, le programme d'installation **autonome** du « WebView2 Runtime Evergreen »
      de Microsoft, si vos postes ne l'ont pas déjà ;
    - pour Linux, les paquets dont dépend Hirzla, depuis votre miroir interne :
      `libwebkit2gtk-4.1-0`, `libgtk-3-0`, `libayatana-appindicator3-1`, `libudev1` (noms
      Debian et Ubuntu).

4. Transférez le tout sur le réseau isolé par votre circuit habituel (support amovible
   contrôlé, sas), puis vérifiez de nouveau `SHA256SUMS` à l'arrivée.

!!! warning "Limite"
    `SHA256SUMS` n'est signé en GPG que pour la version 1.0.0, et la clé publique GPG n'est pas
    encore publiée. Pour une preuve d'origine vérifiable hors ligne, comparez le manifeste des
    clients à la clé d'éditeur avec `hirzla-signer`, à compiler vous-même depuis l'étiquette de
    la version : voir [Vérifier un téléchargement](../securite/verifier.md).

## 2. Installer les postes

=== "Windows"

    1. Si besoin, déployez d'abord le WebView2 Runtime hors ligne, par vos outils habituels.
       L'installeur de Hirzla ne l'embarque pas et ne le télécharge pas.
    2. Déployez le MSI. Il installe Hirzla dans `C:\Program Files\Hirzla\`.
    3. Le MSI n'est pas signé Authenticode : Windows peut afficher un avertissement
       SmartScreen. Voir [Installer sous Windows](../installer/windows.md).

=== "macOS"

    1. Installez le paquet en ligne de commande :
       `sudo installer -pkg Hirzla_2.3.0_aarch64.pkg -target /`.
    2. Le paquet n'est pas signé par Apple : Gatekeeper peut le bloquer s'il est ouvert depuis
       le Finder. Voir [Installer sous macOS](../installer/macos.md).
    3. Homebrew demande un accès au réseau : il ne convient pas à un réseau isolé.

=== "Linux"

    1. Rendez les dépendances disponibles par votre miroir interne.
    2. Installez le paquet local : `sudo apt install ./Hirzla_2.3.0_amd64.deb` ou
       `sudo dnf install ./Hirzla-2.3.0-1.x86_64.rpm`.
    3. Il faut glibc 2.34 ou plus récente (Ubuntu 22.04, Debian 12 ou plus récents) et
       WebKitGTK 4.1.

Pour l'extension, chargez le dossier décompressé de `hirzla-extension-2.3.0.zip` et posez le
manifeste de l'hôte natif à la main : aucun installeur ne le fait. Voir
[Installer l'extension](../installer/extension.md).

!!! warning "Limite"
    L'extension n'est publiée sur aucune boutique et aucun paquet signé par Mozilla n'existe.
    Sous Firefox, elle se charge comme module temporaire et disparaît au redémarrage du
    navigateur ; sous Chromium, elle demande le mode développeur.

## 3. Vérifier qu'aucun appel ne sort

- Bloquez tout trafic sortant des postes, sauf vers le serveur `hirzlad` si vous l'utilisez, et
  vérifiez que Hirzla fonctionne : création du coffre, ouverture, remplissage dans le
  navigateur, synchronisation.
- Observez les connexions d'un poste avec vos outils habituels (journal du pare-feu, `ss -tnp`
  sous Linux) : seul le noyau en mode Serveur doit apparaître, vers l'adresse du serveur.
- Le code est public : la règle « aucun appel réseau sortant non configuré » fait partie des
  règles non négociables du projet ([Contribuer](../contribuer/index.md#regles-non-negociables)).

## 4. Installer un serveur `hirzlad` interne

Le serveur est une archive Linux x86-64 sans dépendance réseau. Il convient à un réseau isolé
tel quel :

- `hirzlad` écoute sur deux adresses IP littérales, une pour les appareils et une pour
  l'administration, avec des certificats émis par **l'autorité de certification de votre
  site**. Il ne génère pas de certificat.
- Les postes s'y rattachent par un lien d'invitation `hirzla-invitation:…` ou par l'adresse
  `hirzla://HÔTE[:PORT]` (port 7443 par défaut côté poste), le certificat de l'autorité et
  l'empreinte du serveur. Le nom d'hôte est résolu par le DNS interne du poste.
- Le journal d'audit se vérifie et s'exporte hors ligne avec `hirzla-audit-verify`.

La procédure complète est dans [Installer et initialiser hirzlad](../administrer/installer.md).

!!! warning "Limite"
    `hirzlad` n'envoie pas lui-même son journal vers un SIEM : le transport syslog TLS n'est pas
    écrit. `hirzla-audit-verify --export syslog` produit les messages sur sa sortie standard, à
    acheminer par vos propres outils. Il n'y a ni réplication sur plusieurs nœuds, ni sceau par
    HSM : un seul nœud, scellé par un quorum de dépositaires.

## 5. Mettre à jour hors ligne

Rien ne change en réseau isolé : la recherche des nouvelles versions de l'application de bureau
reste désactivée tant que personne ne l'active. Pour l'interdire sur tout le parc, posez sur
chaque poste le fichier `mise-a-jour.conf` avec `source = aucune`, ou la règle correspondante de
la politique d'organisation ([Pour un administrateur](../installer/mise-a-jour.md#pour-un-administrateur)). La voie réelle aujourd'hui :

1. Lisez les notes de la nouvelle version. Quand elles disent « Mettez à jour le serveur »,
   mettez à jour `hirzlad` (et `hirzla-audit-verify`) avant les postes.
2. Préparez et vérifiez les nouveaux fichiers comme à l'étape 1.
3. Installez le nouvel installeur par-dessus l'ancien : MSI, `.pkg`, ou `apt`/`dnf` du nouveau
   paquet local.
4. Sur chaque poste, l'application, la CLI, l'hôte natif et le noyau doivent être de la même
   version. Si l'ancien noyau tourne encore, l'application affiche « Accès refusé : cette
   application n'est pas autorisée à parler au noyau… » : fermez la session ou redémarrez le
   poste. Le paquet macOS arrête lui-même l'ancien noyau.

!!! warning "Limite"
    Hirzla sait appliquer un paquet de mise à jour hors ligne signé par la clé d'éditeur
    (`.hirzla-maj`, en ligne de commande : `hirzla mise-a-jour verifier` puis `appliquer`), mais
    **aucun paquet de ce type n'a encore été publié**. Les installeurs MSI, deb, rpm et `.pkg`
    n'empêchent pas un retour à une version antérieure. Voir
    [Mise à jour hors ligne](../cli/mise-a-jour.md).

Depuis la version 2.3.0, l'application de bureau peut aussi rechercher les nouvelles versions
sur une source configurée (ADR 0094), par exemple un miroir interne en `https://`. Cette
recherche est désactivée par défaut ; sans miroir joignable depuis le réseau isolé, les voies
ci-dessus restent celles prévues. Voir
[Mettre à jour](../installer/mise-a-jour.md#mise-a-jour-depuis-une-source-configuree).

## Voir aussi

- [Systèmes pris en charge](../decouvrir/plateformes.md)
- [Mettre à jour](../installer/mise-a-jour.md)
- [Vue d'ensemble de l'administration](../administrer/index.md)
