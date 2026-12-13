---
title: Exporter un casier chiffré
description: Remettre une copie chiffrée d'un casier Hirzla à un collègue sans serveur, protégée par une phrase de passe, et importer un export de casier reçu.
---

# Exporter un casier chiffré

L'export chiffré produit une copie d'un casier de votre coffre dans un seul fichier, scellé
par le noyau sous un mot de passe d'export. Un collègue l'importe dans son propre coffre, sans
serveur. Disponible depuis la version 1.1.0 (ADR 0077), dans l'application et en ligne de
commande. Hirzla n'a pas d'export en clair.

## Exporter

1. Ouvrez **Réglages › Données › Export chiffré d'un casier**.
2. Choisissez le **Casier**.
3. Sous **Mot de passe de l'export**, gardez **Phrase de passe tirée par Hirzla (huit mots,
   recommandé)**, ou choisissez **Mot de passe choisi** et saisissez-le deux fois (16
   caractères au moins, dont 8 différents).
4. Cliquez sur **Exporter…** et choisissez où enregistrer le fichier `.hirzla-export`.
5. Le résultat affiche le chemin du fichier, le nombre de secrets et de pièces jointes, puis,
   pour une phrase tirée, « Phrase de passe de l'export, affichée une seule fois : ». Notez-la
   ou cliquez sur **Copier**.

La phrase tirée compte huit mots de la liste française du générateur, séparés par des tirets.
Elle n'est affichée qu'une fois : Hirzla ne la garde pas.

!!! warning "Transmettez le mot de passe par un autre canal"
    Quiconque détient le fichier et son mot de passe lit tout le casier. Envoyez le fichier
    d'un côté (clé USB, messagerie) et le mot de passe de l'autre (de vive voix, par téléphone).

### Ce que contient l'export

| Exporté | Non exporté |
| --- | --- |
| La valeur actuelle de chaque secret actif, avec tous ses champs : mots de passe, notes, TOTP, clés SSH, clés d'accès, champs personnalisés | Les secrets à la corbeille |
| Les fichiers joints | L'historique des versions |
| Les étiquettes, les adresses et le dossier de chaque secret | Les membres, les rôles et les règles d'un casier |
| Les liens entre secrets du même casier (clé SSH d'une connexion, rebond) | Les liens vers un secret d'un autre casier, retirés et comptés |
| Le nom, la description, la couleur et l'icône du casier | Toute clé, tout identifiant, le journal des opérations |

## Importer un export reçu

1. Ouvrez **Réglages › Données › Importer** et cliquez sur **Importer un export de casier…**.
2. Cliquez sur **Choisir le fichier…**.
3. Saisissez le **Mot de passe de l'export**. Donnez au besoin un **Nom du nouveau casier
   (facultatif)** ; sinon, le nom de l'export est repris.
4. Cliquez sur **Importer**. L'application annonce « Nouveau casier créé : N secret(s), N
   pièce(s) jointe(s). ».

Le noyau vérifie le fichier entier avant d'écrire quoi que ce soit : un fichier altéré ou un
mauvais mot de passe n'écrit rien. L'import crée toujours un **nouveau casier**, avec de
nouvelles clés, et recrée ses dossiers. Rien n'est fusionné avec vos casiers existants :
importer deux fois le même fichier donne deux casiers.

## En ligne de commande

```sh
hirzla casier exporter Famille famille.hirzla-export                  # phrase de passe tirée
hirzla casier exporter Famille famille.hirzla-export --mot-de-passe   # mot de passe choisi
hirzla casier importer famille.hirzla-export --nom "Famille (copie)"
```

Avec la phrase tirée, la CLI l'affiche une seule fois sur la sortie d'erreur. Voir
[Secrets en ligne de commande](../cli/secrets.md).

## Limites

!!! warning "Limite"
    - Un fichier remis ne se révoque pas : retirer plus tard l'accès à un collègue ne lui
      reprend pas sa copie. Elle ne se synchronise pas non plus : les changements faits
      ensuite n'y figurent pas.
    - Les **casiers partagés** d'un serveur ne s'exportent pas encore. La liste **Casier**
      les propose, mais le noyau refuse l'export. Seuls les casiers du coffre (casier
      personnel et casiers importés) s'exportent.
    - Un casier importé est un casier du coffre, jamais un casier partagé du serveur.
