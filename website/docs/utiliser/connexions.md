---
title: Connexions SSH et RDP, clés SSH
description: "Ranger vos accès SSH et RDP dans Hirzla : hôte, port, identifiant, mot de passe, clé SSH, rebond et empreinte de l'hôte, scellés dans le coffre."
---

# Connexions SSH et RDP, clés SSH

Une **connexion** range tout ce qu'il faut pour joindre une machine : hôte, port, identifiant,
mot de passe, clé SSH, rebond (bastion) et empreinte de l'hôte. Une **clé SSH** range une clé
privée OpenSSH scellée. Hirzla les conserve et copie leurs valeurs. Pour SSH et SFTP, il lance le
client de votre système. Présent dans les fichiers publiés depuis la version 1.0.0 (les notes
de version l'annoncent avec la 1.1.0).

## Ranger une clé SSH

1. Cliquez sur **Ajouter**, puis **Clé SSH**.
2. Donnez un **Titre**.
3. « Fichier de la clé privée » : cliquez sur **Choisir…** et désignez votre clé (format OpenSSH,
   qui commence par `-----BEGIN OPENSSH PRIVATE KEY-----`).
4. Si la clé est protégée, saisissez sa « Phrase de passe de la clé (si elle en a une) ».
5. Ajoutez si besoin un **Identifiant** et des étiquettes, puis **Enregistrer**.

Si un fichier `.pub` se trouve à côté de la clé, la clé publique est rangée avec elle. Le fichier
d'origine n'est pas modifié.

![Formulaire Nouveau secret de type Clé SSH : fichier de la clé privée, phrase de passe, identifiant](../assets/captures/nouvelle-cle-ssh-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Formulaire Nouveau secret de type Clé SSH : fichier de la clé privée, phrase de passe, identifiant](../assets/captures/nouvelle-cle-ssh-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

La fiche d'une clé SSH montre la « Clé publique » (bouton **Copier la clé publique**) et la
« Phrase de passe », scellée. Elle indique aussi le type de la clé et, si Hirzla ne peut pas s'en
servir pour se connecter, pourquoi.

!!! warning "Limite"
    La clé privée reste scellée dans le coffre et **aucune commande ne la rend** : ni
    l'application, ni la ligne de commande. Hirzla signe avec elle quand
    vous ouvrez une connexion, et ne génère pas de clé. Conservez votre fichier de clé : le coffre
    n'en est pas une sauvegarde utilisable. Une
    clé SSH ne se modifie pas après sa création.

## Créer une connexion SSH

1. Cliquez sur **Ajouter**, puis **Connexion SSH, SFTP ou RDP**. SFTP passe par SSH : la même
   connexion sert aux deux.
2. Renseignez :

    | Champ | Contenu |
    | --- | --- |
    | Titre | Obligatoire |
    | Hôte (nom ou adresse) | Obligatoire : nom de la machine ou adresse IP |
    | Port | Facultatif, de 1 à 65535 ; 22 par défaut |
    | Identifiant | Le compte sur la machine |
    | Se connecter avec | Mot de passe, clé SSH ou les deux : seuls les champs utiles s'affichent |
    | Mot de passe | Facultatif ; **Générer** en tire un |
    | Clé SSH du coffre | Une clé SSH déjà rangée dans le coffre |
    | Rebond (connexion SSH par laquelle passer) | Une autre connexion SSH qui sert de bastion |
    | Empreinte de la clé de l'hôte | Facultative : `SHA256:` suivi de 43 caractères |

3. Ajoutez si besoin des étiquettes, des notes, cochez **Favori**, puis **Enregistrer**.

![Formulaire d'une connexion SSH : hôte, port, identifiant, clé SSH du coffre et rebond](../assets/captures/nouvelle-connexion-ssh-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Formulaire d'une connexion SSH : hôte, port, identifiant, clé SSH du coffre et rebond](../assets/captures/nouvelle-connexion-ssh-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

## Créer une connexion RDP

Même formulaire avec le type **Connexion RDP** : « Hôte », « Port » (3389 par défaut),
« Identifiant », **Domaine**, « Mot de passe », un rebond SSH si la machine n'est joignable que
par un bastion, et l'empreinte du certificat du serveur. Une connexion RDP ne prend pas de clé
SSH.

## La fiche d'une connexion

La fiche montre l'hôte et le port (« port 22 (par défaut) »), l'identifiant, le domaine (RDP), le
mot de passe scellé, la clé SSH liée, la chaîne complète des rebonds avec l'adresse de chacun, et
l'empreinte de l'hôte. Les actions **Copier le mot de passe**, **Copier l'identifiant** et
**Saisir dans une application…** (voir [Saisie automatique](saisie-automatique.md)) sont en tête.

Cliquez sur le nom de la clé SSH ou d'un rebond pour ouvrir sa fiche.

![Fiche d'une connexion SSH : hôte, identifiant, mot de passe scellé, clé SSH, rebond et empreinte](../assets/captures/connexion-ssh-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Fiche d'une connexion SSH : hôte, identifiant, mot de passe scellé, clé SSH, rebond et empreinte](../assets/captures/connexion-ssh-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

![Fiche d'une connexion RDP : hôte, port 3389, identifiant, domaine et rebond](../assets/captures/connexion-rdp-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Fiche d'une connexion RDP : hôte, port 3389, identifiant, domaine et rebond](../assets/captures/connexion-rdp-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

### Liens rompus

La clé et le rebond sont des **liens** vers d'autres secrets : ils ne donnent aucun droit. Si la
cible manque, la fiche le signale :

| Message | Cause |
| --- | --- |
| « Lien rompu : la cible est absente de ce poste » | Secret supprimé, ou dans un casier que vous ne lisez pas |
| « Cible à la corbeille » | Restaurez la cible, ou choisissez-en une autre |
| « Lien refusé : la cible n'est pas du type attendu » | Le lien ne vise pas une clé SSH ou une connexion SSH |
| « Chaîne de rebonds trop longue ou qui boucle » | Plus de 8 rebonds, ou A passe par B qui passe par A |

Dans un casier partagé, un lien vers votre casier personnel est permis, mais les autres membres le
voient rompu.

## Retrouver vos connexions

La pastille **Connexions**, au-dessus de la liste, réunit les connexions SSH et RDP ; la pastille
**Clés SSH** réunit les clés.

## Modifier une connexion

Cliquez sur **Modifier**. Laissez le mot de passe vide pour le garder, ou cochez **Effacer le mot
de passe actuel**. Les autres champs se changent directement.

## Ouvrir une connexion SSH ou SFTP { #le-coffre-nouvre-pas-de-session }

Sur la fiche d'une connexion SSH, **Ouvrir** à côté de « Terminal (SSH) » ou de « Fichiers (SFTP) »
lance le client OpenSSH de votre système dans un terminal. **Copier** donne la même commande, à
coller vous-même. Elle ne contient ni le mot de passe ni la clé.

1. Pour une connexion par mot de passe, copiez-le depuis la fiche et collez-le quand le client le
   demande.
2. Pour une connexion par clé, sous macOS et Linux, Hirzla signe avec la **clé rangée dans le
   coffre**. Le client ne reçoit que la signature, jamais la clé.
3. À la première connexion, comparez l'empreinte affichée par le client à celle de la fiche.

### Se connecter avec une clé du coffre { #cle-du-coffre }

- **L'empreinte de l'hôte est enregistrée** : cliquer sur **Ouvrir** vaut accord pour une connexion,
  dans la minute. Toute autre demande vous est posée.
- **Elle ne l'est pas** : Hirzla montre l'empreinte reçue. Comparez-la à celle du serveur, puis
  choisissez **Autoriser** ; une case permet de l'enregistrer dans la connexion.
- **La machine présente une autre empreinte** : Hirzla refuse et vous le dit. Rien n'est signé.

« Ne plus demander pour cette machine jusqu'au verrouillage » vaut pour cette clé et cette machine.
Sans réponse, la demande est refusée après une minute. Verrouiller le coffre retire tous les accords
et ferme l'accès aux clés ; une session SSH déjà ouverte continue.

La clé doit être de type Ed25519, ECDSA P-256 ou P-384, avec sa phrase de passe dans la fiche si elle en
a une. Il faut OpenSSH 8.9 ou plus récent. Hirzla refuse les demandes d'un agent transféré à une autre
machine (`ssh -A`) et les certificats d'hôte.

**Ouvrir** n'apparaît pas si un rebond est rompu, ou si l'hôte ou l'identifiant contient un espace ou
un caractère spécial. Le client OpenSSH doit être installé sur le poste.

En ligne de commande, `hirzla connexion voir NOM` affiche la commande `ssh` correspondante
(`ssh -p PORT -J REBOND identifiant@hôte`), à recopier.

!!! warning "Limite"
    La clé ne sert qu'aux connexions lancées avec **Ouvrir**, pas à un `ssh` tapé ailleurs. Sous Windows,
    si le nom de votre dossier utilisateur contient un espace ou un accent, le client utilise votre propre
    fichier de clé. Hirzla ne lance pas de client Bureau à distance et ne lui remet pas le mot de passe.

## En ligne de commande

```sh
hirzla cle-ssh ajouter "Clé d'administration" ~/.ssh/id_ed25519 --phrase
hirzla connexion ssh "Serveur de sauvegarde" --hote 10.20.0.14 --identifiant sauvegarde \
  --cle "Clé d'administration" --rebond "Bastion de l'atelier" --mot-de-passe
hirzla connexion rdp "Poste de comptabilité" --hote compta-01.atelier.lan --domaine ATELIER
hirzla connexion voir "Serveur de sauvegarde"
hirzla connexion modifier "Serveur de sauvegarde" --port 2222
```

Voir [Secrets, TOTP, connexions, générateur](../cli/secrets.md) et
l'[ADR 0067](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0067-connexions-ssh-et-rdp.md).
