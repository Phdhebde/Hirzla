---
title: Saisie automatique dans les applications
description: Faire taper un identifiant ou un mot de passe par Hirzla dans une autre application, sous Windows, macOS ou Linux X11, sans jamais appuyer sur Entrée.
---

# Saisie automatique dans les applications

Hirzla peut taper au clavier, à votre place, l'identifiant ou le mot de passe d'un secret dans
une autre application : un client lourd, une console d'administration, une fenêtre de
connexion. La valeur ne passe pas par le presse-papiers. Hirzla vous nomme d'abord
l'application qui va la recevoir, et n'appuie jamais sur Entrée.

Fonction disponible depuis la version 1.0.0 (ADR 0072), sous **Windows** et sous **Linux en
session X11**, et sous **macOS** depuis la version 2.6.0.

## Systèmes pris en charge

| Système | Saisie automatique |
| --- | --- |
| Windows | Oui |
| Linux, session X11 | Oui, si le serveur X a l'extension XTEST |
| Linux, session Wayland | Non, même avec XWayland : une session Wayland cache ses fenêtres aux programmes X |
| macOS | Oui, depuis la version 2.6.0, avec votre accord, demandé par macOS |

Sur un système non pris en charge, le bouton **Saisir dans une application…** n'apparaît pas
sur la fiche du secret.

!!! info "Depuis la version 2.6.0"
    **macOS** : Hirzla écrit la valeur dans le champ, sans passer par le clavier. Un mot de passe
    ne va que dans un champ de mot de passe ; s'il n'y en a pas, rien n'est saisi. La première
    fois, macOS vous demande si Hirzla peut agir sur l'application : à partir de macOS 27.3 pour
    elle seule, avant pour toutes. Acceptez, puis recommencez. L'accord se retire dans
    **Réglages Système › Confidentialité et sécurité**. Un terminal ne reçoit que des touches,
    que macOS peut refuser : copiez alors la valeur.

    **Navigateurs** : l'avertissement s'affiche toujours et la case « Ne plus m'avertir » n'est
    pas proposée, car Hirzla voit le navigateur, pas l'adresse du site. Vérifiez-la avant de
    saisir. L'extension, elle, vérifie l'adresse : préférez-la pour un site web.

    **Recherche rapide** : **Remplir** (++ctrl+enter++, ++cmd+enter++ sous macOS) saisit
    l'identifiant et le mot de passe dans la fenêtre où vous étiez. Pour une page en deux
    étapes, choisissez **L'identifiant** dans l'avertissement, validez vous-même, puis
    recommencez avec **Le mot de passe**.

## Saisir dans une application

1. Dans l'autre application, placez le curseur dans le champ voulu.
2. Revenez dans Hirzla, ouvrez la fiche du secret et cliquez sur **Saisir dans une
   application…**.
3. Sous **Que saisir ?**, choisissez la valeur, puis cliquez sur **Continuer**.
4. La fenêtre de Hirzla se réduit. L'application qui reprend le clavier dans les 3 secondes
   est repérée, puis Hirzla revient et affiche « Hirzla va saisir … de « titre » dans : » suivi
   du nom de l'application, de son chemin et du titre de sa fenêtre.
5. Vérifiez que c'est bien l'application attendue, puis cliquez sur **Saisir**. Sinon,
   **Annuler**.
6. Hirzla tape la valeur et annonce « Saisi dans … Validez vous-même dans l'application. ».
   Validez dans l'application.

![Dialogue Saisir dans une application : choix de la valeur à saisir](../assets/captures/saisie-choix-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Dialogue Saisir dans une application : choix de la valeur à saisir](../assets/captures/saisie-choix-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

![Avertissement qui nomme l'application et la fenêtre qui recevront la saisie](../assets/captures/saisie-avertissement-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Avertissement qui nomme l'application et la fenêtre qui recevront la saisie](../assets/captures/saisie-avertissement-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

Juste avant la première touche, Hirzla vérifie encore que la fenêtre qui a le clavier est la
même que celle annoncée. Si elle a changé, rien n'est tapé.

## Ce qui peut être saisi

| Type de secret | Choix proposés sous « Que saisir ? » |
| --- | --- |
| Mot de passe | « L'identifiant, Tab, puis le mot de passe », « Le mot de passe », « L'identifiant », « Le contenu ou les notes (une seule ligne) » |
| Note | « Le contenu ou les notes (une seule ligne) » |
| Clé SSH | « La phrase de passe » |
| Code TOTP | « L'identifiant » (le code lui-même n'est pas proposé) |
| Connexion SSH, Connexion RDP, Clé d'accès | Aucun : le bouton n'apparaît pas |

Seuls les choix dont le champ est rempli sont proposés. Un secret à la corbeille ne se saisit
pas. La valeur saisie ne peut pas dépasser 4 096 caractères ni contenir de caractère de
contrôle : une note sur plusieurs lignes est refusée.

!!! warning "Pas encore disponible"
    Spécifié (ADR 0072) mais pas encore codé : la saisie du code TOTP à usage unique.
    Copiez le code depuis la fiche avec **Copier le code TOTP**.

## L'avertissement et les terminaux

- Dans l'avertissement, la case **Ne plus m'avertir pour cette application** saute cette étape
  la fois suivante : Hirzla tape dès que l'application est repérée. La liste de ces
  applications est propre au poste. Vous la gérez dans **Réglages › Général › Sur ce poste ›
  Applications sans avertissement de saisie** (**Avertir de nouveau**, **Avertir de nouveau
  pour toutes**). Voir [Réglages](reglages.md).
- Pour un terminal ou une console (PowerShell, `cmd`, GNOME Terminal, Konsole, kitty…),
  l'avertissement s'affiche toujours, avec la mention « C'est un terminal : ce qui y est saisi
  peut rester dans l'historique des commandes. ». La case n'y est pas proposée.

## Limites

!!! warning "Limite"
    Une fois saisie, la valeur est visible de l'application qui la reçoit et de tout programme
    qui observe le clavier, comme une frappe à la main. Le nom d'un programme est un indice,
    pas une preuve : un logiciel malveillant peut porter le nom d'un programme connu.
    Hirzla n'appuie jamais sur Entrée : un champ mal ciblé ne valide rien de lui-même.

En ligne de commande, la saisie automatique n'existe pas : la CLI copie dans le
presse-papiers. Voir [Secrets en ligne de commande](../cli/secrets.md).
