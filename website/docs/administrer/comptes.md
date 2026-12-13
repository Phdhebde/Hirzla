---
title: Comptes et invitations
description: Créer les comptes des membres sur hirzlad, le serveur auto-hébergé de Hirzla, vérifier leur empreinte et produire le lien d'invitation qui rattache leurs postes.
---

# Comptes et invitations

Cette page crée le compte d'un membre sur `hirzlad` et produit le lien d'invitation qui
rattache son poste au serveur.

Un **compte** est la clé publique de membre d'une personne, inscrite au registre de
transparence du serveur. L'administrateur ne voit jamais de mot de passe ni de clé privée :
il reçoit un fichier de clés publiques, vérifie son empreinte par un autre canal, puis
l'inscrit.

## Vue d'ensemble

| Étape | Qui | Comment |
| --- | --- | --- |
| 1. Exporter son identité | Le membre | **Serveur › Votre identité › Enregistrer votre clé publique…**, ou `hirzla serveur identite --sortie membre.pub` |
| 2. Transmettre le fichier et l'empreinte de sa clé | Le membre | Le fichier par n'importe quel moyen ; l'empreinte (20 caractères) par un **autre canal** (téléphone, en personne) |
| 3. Créer le compte | L'administrateur | `hirzlad admin creer-compte` |
| 4. Produire le lien d'invitation | L'administrateur | `hirzlad invitation` (une fois pour tous) |
| 5. Transmettre le lien et l'empreinte du serveur | L'administrateur | Le lien par messagerie interne, l'empreinte du serveur par un autre canal |
| 6. Rejoindre | Le membre | **Serveur › Rejoindre un serveur**, ou `hirzla serveur rejoindre LIEN` ([Rejoindre un serveur](../equipe/index.md)) |

L'ordre des étapes 3 et 6 peut s'inverser : un poste qui rejoint avant la création de son
compte est rattaché, mais le serveur ne le reconnaît qu'une fois le compte créé.

## Créer un compte

Le serveur doit être descellé ([Sceau](sceau.md)). Avec les options communes `$ADM` :

```sh
hirzlad admin creer-compte $ADM --membre membre.pub --empreinte "ABCDE FGHIJ KLMNO PQRS2"
```

```text
Compte créé.
Membre : 3f9c…
Empreinte de la clé de membre : ABCDE FGHIJ KLMNO PQRS2
Compte : 59eb…
Rang dans le journal des clés : 4
```

- `--membre` : le fichier produit par `hirzla serveur identite --sortie` (64 Kio au plus).
- `--empreinte` : l'empreinte de la clé du membre, lue par un autre canal. Elle s'écrit en
  20 caractères (lettres A à Z, chiffres 2 à 7) ; espaces, tirets et minuscules sont acceptés.
  L'option est facultative pour la commande, mais **donnez-la toujours** : `hirzlad` compare
  l'empreinte du fichier avant toute connexion, et refuse sans rien créer si elles diffèrent.

| Message | Cause |
| --- | --- |
| `empreinte différente : le fichier porte la clé … Aucun compte n'a été créé ; vérifiez le fichier avec le membre.` | Le fichier ne correspond pas à l'empreinte donnée : fichier remplacé ou erreur de saisie. |
| `compte refusé : clé de membre non valide ou déjà inscrite.` | Le membre a déjà un compte, ou la clé est invalide. |
| `fichier de clé de membre non valide (attendu : « hirzla serveur identite --sortie »).` | Ce n'est pas un fichier d'identité Hirzla. |

L'inscription est publique au sein du serveur : les postes vérifient chaque clé dans le
registre de transparence avant de partager un casier avec elle.

## Produire le lien d'invitation

Le lien d'invitation rassemble ce dont un poste a besoin pour rejoindre le serveur : l'adresse,
le certificat de l'autorité du site et l'empreinte du serveur. Il est **identique pour tous**
les membres et ne contient **aucun secret**.

```sh
/opt/hirzlad/hirzlad invitation --data /var/lib/hirzlad \
    --address hirzla://coffre.exemple.fr --ca ac-site.pem > invitation.txt
```

- Le lien (`hirzla-invitation:…`) est écrit sur la sortie standard.
- `--address` : `hirzla://HÔTE` ou `hirzla://HÔTE:PORT`, sans `/`, `@`, `?` ni `#`. L'hôte peut
  être un nom DNS (le poste le résout) ou une adresse IP ; il doit figurer dans le certificat
  du port des appareils. Sans port, le poste utilise 7443.
- `--ca` : le certificat PEM de l'autorité qui a émis le certificat du port des appareils
  (64 Kio au plus).
- La commande lit l'en-tête en clair du répertoire de données. Elle ne descelle rien, ne prend
  pas le verrou et fonctionne pendant que le serveur tourne. Lancez-la sous un compte qui peut
  lire `hirzlad.seal` (par exemple `sudo -u hirzlad`).

## Transmettre l'empreinte du serveur

Le lien contient déjà l'empreinte du serveur, et le poste la compare à la clé présentée avant
de s'authentifier. Donnez-la quand même par un autre canal, pour qu'un membre puisse vérifier
un lien reçu par messagerie, ou rejoindre sans lien (adresse, certificat de l'AC et empreinte
saisis séparément).

L'empreinte à transmettre est la ligne **`fingerprint`** affichée par `hirzlad init` :
20 caractères en base32, par exemple `QLIZV4AESMWUVWVR3JJ3`. C'est la seule forme que les
postes acceptent.

!!! warning "Ne transmettez pas `server_key_fingerprint`"
    `server_key_fingerprint` (96 caractères hexadécimaux) et l'« Empreinte de la clé du
    serveur » de `hirzlad admin etat` sont le SHA-384 complet de la même clé. Les postes ne
    l'acceptent pas.

Aucune commande ne réaffiche la ligne `fingerprint`. Si vous l'avez perdue, elle se déduit de
la forme longue, prise dans `hirzlad admin etat` : ce sont les 20 premiers caractères du base32
du même SHA-384.

```sh
printf %s "EMPREINTE_HEXADECIMALE_DE_96_CARACTERES" | tr a-f A-F \
    | basenc --base16 -d | base32 -w0 | cut -c1-20
```

## Quand un membre quitte l'organisation

`hirzlad admin` n'a **aucune commande pour lister, désactiver ou supprimer un compte**. Le
départ se gère depuis les postes :

1. Les propriétaires de chaque casier partagé retirent le membre ; la clé du casier tourne
   ([Casiers partagés et rôles](../equipe/casiers-partages.md)).
2. S'il coopère, le membre révoque ses appareils depuis son appareil de certification
   ([Vos appareils](../equipe/appareils.md)) : une révocation est signée par sa clé de
   membre, personne d'autre ne peut la faire. Le serveur refuse ensuite toute session d'un
   appareil révoqué.
3. Changez les mots de passe des secrets que le membre pouvait lire.

!!! warning "Limite"
    Le retrait d'un casier n'efface pas encore la copie que les appareils du membre en
    gardent (ADR 0089, point ouvert). Un appareil révoqué efface son coffre à sa prochaine
    connexion (version 2.1.0, serveur 2.1 ou plus récent), mais un appareil qui ne se
    reconnecte jamais garde ce qu'il avait déjà lu.

## Types de compte et casier de politique

!!! info "Prochaine version"
    Disponible sur la branche de développement, pas encore dans une version publiée (2.2.0).

La prochaine version introduit des types de compte (interne, prestataire, machine) et une
politique d'organisation, publiés par un propriétaire dans un **casier de politique**
(ADR 0086). L'administrateur ne choisit ni ne change le type d'un compte ; son rôle se limite à :

1. Enregistrer **une fois** le casier de politique, avec l'identifiant (32 caractères
   hexadécimaux) et l'empreinte que le propriétaire lui communique hors bande :

    ```sh
    hirzlad admin casier-de-politique $ADM --casier ID --empreinte EMPREINTE
    ```

    Un second enregistrement est refusé : changer de casier de politique revient à changer
    d'organisation.

2. Produire ensuite des liens d'invitation en **version 2**, qui portent ce casier. `hirzlad
   invitation` le fait d'office dès qu'il est enregistré. Un poste en version 2.2.0 ou
   antérieure refuse un lien version 2 : l'option `--v1` produit encore un lien version 1.

Dans cette version, le serveur refuse aussi la session d'un compte dont l'échéance est passée.
L'enregistrement du casier de politique fait passer le répertoire de données en version 6, sans
retour possible ([Mettre à jour `hirzlad`](mise-a-jour.md)). Voir aussi
[Types de compte et politique d'organisation](../equipe/organisation.md).
