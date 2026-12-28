---
title: Verrouiller et déverrouiller le coffre
description: Ouvrir le coffre Hirzla avec le mot de passe maître, Windows Hello, Touch ID ou une clé FIDO2, et régler le verrouillage automatique et la veille.
---

# Verrouiller et déverrouiller

Le coffre Hirzla est soit **verrouillé**, soit **ouvert**. Il s'ouvre toujours avec le mot de
passe maître ; vous pouvez y ajouter Windows Hello, Touch ID ou une clé de sécurité FIDO2. Il se
verrouille seul après 5 minutes d'inactivité, à la mise en veille et au verrouillage de votre
session, sauf réglage contraire.

## Ouvrir avec le mot de passe maître

L'écran « Ouvrir le coffre » affiche « Le coffre est verrouillé. ».

1. Tapez votre mot de passe dans « Mot de passe maître ». Le bouton en forme d'œil affiche ou
   masque la saisie ; « Verrouillage des majuscules activé. » vous prévient si la touche est
   enfoncée.
2. Cliquez sur **Ouvrir**.

Après plusieurs échecs, le noyau impose une attente : le bouton affiche alors « Ouvrir (N s) ».
Après un verrouillage automatique, l'écran l'indique : « Le coffre a été verrouillé : inactivité,
mise en veille ou verrouillage de la session. ».

![Écran Ouvrir le coffre, avec le message de refus après un mot de passe incorrect](../assets/captures/deverrouillage-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Écran Ouvrir le coffre, avec le message de refus après un mot de passe incorrect](../assets/captures/deverrouillage-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

### Mot de passe oublié

Si un kit de recouvrement existe, le lien **Mot de passe perdu ? Ouvrir avec le kit de
recouvrement** apparaît sous le bouton. Réunissez le nombre de parts requis, choisissez un nouveau
mot de passe maître, puis cliquez sur **Ouvrir le coffre**. Voir
[Kit de recouvrement et mot de passe maître](recouvrement.md).

### Changer le mot de passe maître

Dans **Réglages › Sécurité › Mot de passe maître**, saisissez le mot de passe actuel, puis le
nouveau (12 caractères au moins) et sa confirmation, et cliquez sur **Changer le mot de passe**.
Le noyau rescelle la clé du coffre sous le nouveau mot de passe ; vos secrets ne sont pas
rechiffrés. L'ancien mot de passe n'ouvre plus le coffre.

## Ouvrir d'un geste : Windows Hello, Touch ID, clé FIDO2

Disponible depuis la version 1.1.0.

| Méthode | Système | Ce qui est demandé | Par défaut |
| --- | --- | --- | --- |
| Clé de sécurité FIDO2 | Windows, macOS, Linux | La clé branchée, son code PIN si elle en a un, un contact | Proposée |
| Windows Hello | Windows 10 et 11 | Visage, empreinte ou code PIN Windows Hello | Désactivée |
| Touch ID | Mac doté de Touch ID | Empreinte | Désactivée |

**Le mot de passe maître reste toujours valable.** Il est redemandé pour ajouter une méthode, et il
ouvre le coffre si la méthode échoue (appareil absent, empreintes modifiées, clé réinitialisée).
Un coffre compte au plus huit méthodes, mot de passe compris.

### Pourquoi Windows Hello et Touch ID sont désactivés par défaut

Le fichier du coffre reste aussi solide que votre mot de passe maître, quelle que soit la méthode
ajoutée. Mais Windows Hello et Touch ID reposent sur une cryptographie classique (RSA et courbe
P-256) : quelqu'un qui aurait lu la clé publique de la méthode dans votre session ouverte, et qui
disposerait plus tard d'un ordinateur quantique, pourrait retrouver le secret de cette méthode et
ouvrir une copie du coffre prise ce jour-là, sans le mot de passe maître. Les clés FIDO2, qui
utilisent un secret symétrique (`hmac-secret`), n'ont pas ce risque.

Pour les autoriser sur ce poste :

1. Ouvrez **Réglages › Sécurité**, carte **Déverrouillage**.
2. Cochez **Autoriser Windows Hello / Touch ID**.
3. Lisez l'avertissement « Autoriser Windows Hello et Touch ID ? », cochez « J'ai compris ce
   risque et j'autorise ces méthodes sur ce poste. », puis cliquez sur **Autoriser**.

Ce choix est gardé sur ce poste. Décocher la case ne retire pas une méthode déjà ajoutée : elle
ouvre toujours le coffre jusqu'à ce que vous la retiriez.

![Dialogue « Autoriser Windows Hello et Touch ID ? » et sa case de confirmation](../assets/captures/autoriser-windows-hello-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Dialogue « Autoriser Windows Hello et Touch ID ? » et sa case de confirmation](../assets/captures/autoriser-windows-hello-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

### Ajouter une méthode

1. Coffre ouvert, allez dans **Réglages › Sécurité › Déverrouillage**.
2. Cliquez sur **Ajouter Clé de sécurité FIDO2…**, **Ajouter Windows Hello…** ou **Ajouter Touch
   ID…**. Seules les méthodes possibles sur ce poste sont proposées, et Windows Hello ou Touch ID
   seulement une fois autorisés.
3. Saisissez votre « Mot de passe maître » (et le « Code PIN de la clé de sécurité » si elle en
   demande un), cliquez sur **Ajouter**, puis suivez la demande du système. Pour une clé FIDO2 :
   branchez-la, puis touchez-la quand elle clignote.

La clé de sécurité doit gérer l'extension `hmac-secret` ; une clé qui ne la gère pas est refusée.
Une même clé ouvre le coffre sur tous les systèmes, et ouvre aussi une copie du fichier sur un
autre poste : c'est voulu. Enregistrez-en une seconde comme clé de secours si vous le souhaitez.

La liste indique l'état de chaque méthode : « Toujours valable » (mot de passe maître),
« Active », « Prête sur ce poste », « Prête sur ce poste, avec son code PIN » ou « Indisponible
sur ce poste ». Sans méthode matérielle, elle résume : « Seul le mot de passe maître ouvre ce
coffre sur ce poste. ».

![Réglages, carte Déverrouillage : mot de passe maître, case Autoriser Windows Hello / Touch ID, ajout d'une clé FIDO2](../assets/captures/reglages-deverrouillage-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Réglages, carte Déverrouillage : mot de passe maître, case Autoriser Windows Hello / Touch ID, ajout d'une clé FIDO2](../assets/captures/reglages-deverrouillage-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

### Ouvrir avec la méthode

L'écran de déverrouillage propose la méthode au-dessus du mot de passe : **Ouvrir avec Windows
Hello**, **Ouvrir avec Touch ID** ou **Ouvrir avec la clé de sécurité**, puis « ou avec le mot de
passe maître ». Seule la première méthode utilisable sur ce poste est proposée.

Hirzla ne lance jamais la demande de lui-même : rien n'apparaît tant que vous n'avez pas cliqué.
Pendant le geste, le bouton affiche « Suivez la demande du système… ». En cas d'échec, le message
rappelle que le mot de passe maître ouvre toujours le coffre.

### Retirer une méthode

Dans **Réglages › Sécurité › Déverrouillage**, cliquez sur **Retirer** à côté de la dernière
méthode de la liste. Seule la dernière peut être retirée : pour en retirer une autre, retirez
d'abord celles qui la suivent. Une clé Windows Hello retirée est aussi supprimée de Windows.

### Quand la méthode n'ouvre plus le coffre

Le message « La clé matérielle n'existe plus ou ne correspond plus » apparaît après une
réinitialisation de Windows Hello, l'ajout ou le retrait d'une empreinte Touch ID, ou la
réinitialisation de la clé de sécurité. Ouvrez le coffre avec le mot de passe maître, retirez la
méthode, puis ajoutez-la de nouveau. Après trop de codes PIN erronés, la clé de sécurité se
bloque : ouvrez alors le coffre avec le mot de passe maître.

!!! warning "Limite"
    Le déverrouillage matériel n'a pas encore été essayé sur tous les matériels réels, et il
    reste hors de la configuration visée pour l'évaluation CSPN. Le TPM n'est pas proposé : il
    existe à l'état de prototype, hors des fichiers publiés.

## Coffre lié au poste (macOS, ligne de commande)

Un coffre **lié au poste** ne s'ouvre qu'avec votre mot de passe maître **et** une clé gardée par
la Secure Enclave de ce Mac : une copie du fichier emportée ailleurs ne s'ouvre plus avec le seul
mot de passe. Ce mode existe depuis la version 2.1.0, sous macOS seulement, et **en ligne de
commande seulement** :

```sh
hirzla methods bind            # lie le coffre à ce Mac (mot de passe maître demandé)
hirzla methods bind --sans-kit # accepte de perdre le coffre avec le Mac s'il n'y a pas de kit
hirzla methods unbind          # délie le coffre
```

Une fois le coffre lié, vous l'ouvrez dans l'application avec le mot de passe maître, comme
avant ; aucun geste n'est demandé. Si le Mac est perdu ou remplacé, seul le kit de recouvrement
rouvre le coffre. Voir [Coffres, déverrouillage, recouvrement](../cli/coffre.md).

!!! warning "Limite"
    L'application n'a pas d'écran pour lier ou délier un coffre. Dans **Réglages › Sécurité ›
    Déverrouillage**, un coffre lié apparaît sous le nom « Coffre lié au poste » (« Méthode
    inconnue » en 2.2.0 et avant). Ni Windows ni Linux ne proposent ce mode.

## Verrouillage automatique

Les règles se trouvent dans **Réglages › Sécurité**, carte **Coffre** :

| Réglage | Choix | Par défaut |
| --- | --- | --- |
| Verrouillage automatique après inactivité | 1, 2, 5, 10, 15 ou 30 minutes, 1, 4 ou 8 heures | 5 minutes |
| Verrouiller aussi le coffre « à la mise en veille du poste » | Coché ou non | Coché |
| Verrouiller aussi le coffre « au verrouillage de votre session » | Coché ou non | Coché |

Cliquez sur **Enregistrer les réglages**. Ces réglages sont enregistrés dans le coffre. Le coffre
est aussi verrouillé quand vous quittez Hirzla, et le presse-papiers est alors effacé s'il
contient encore un secret copié. Afficher un code TOTP ne retarde pas le verrouillage
automatique.

!!! info "Depuis la version 2.6.0"

    Chaque choix est enregistré aussitôt ; le bouton **Enregistrer les réglages** disparaît.

En haut de la fenêtre, l'état « Ouvert » rappelle que le coffre est ouvert. Le bouton
**Verrouiller**, ou ++ctrl+l++ (++cmd+l++ sous macOS), le verrouille aussitôt.

En ligne de commande, `hirzla settings --verrouillage S` accepte de 30 secondes à 24 heures ;
une valeur fixée ainsi apparaît telle quelle dans la liste de l'application.

!!! warning "Limite"
    Sous Linux, la veille et le verrouillage de session sont détectés par l'application de poste :
    elle doit tourner (même fenêtre fermée, dans la zone de notification). Sous Windows et macOS,
    ces notifications n'ont pas encore été essayées sur des postes réels. Le délai d'inactivité,
    lui, est appliqué par le noyau.

## Zone de notification

Par défaut, fermer la fenêtre de Hirzla la **masque sans verrouiller** le coffre : il reste ouvert
jusqu'au délai d'inactivité, à la veille, au verrouillage de votre session ou à **Verrouiller**.

Le menu de l'icône ne contient que **Ouvrir Hirzla**, **Verrouiller** et **Quitter** ; aucun titre
de secret n'y apparaît. Avec plusieurs coffres, il liste chaque coffre et son état, et
**Verrouiller** devient **Tout verrouiller**. L'infobulle indique « Hirzla : coffre ouvert » ou
« Hirzla : coffre verrouillé », et l'icône passe en gris quand aucun coffre n'est ouvert.

**Quitter** verrouille le coffre et arrête Hirzla. Pour que fermer la fenêtre fasse de même,
décochez **Garder Hirzla dans la zone de notification** dans **Réglages › Général › Sur ce
poste**. Sur un bureau sans zone de notification (GNOME sans extension, par exemple), fermer la
fenêtre verrouille le coffre et arrête toujours Hirzla.

!!! info "Depuis la version 2.6.0"

    Avec la [recherche rapide](raccourcis.md#depuis-une-autre-application), masquer la petite
    fenêtre garde le mot de passe copié jusqu'à son délai, pour que vous puissiez le coller.
    Fermer la grande fenêtre l'efface toujours aussitôt.
    Sous macOS, une fois ce raccourci activé, Hirzla quitte le Dock quand sa fenêtre est fermée :
    son icône reste dans la barre des menus.

## Fenêtre de déverrouillage

Le coffre s'ouvre dans la fenêtre principale de Hirzla, sur l'écran « Ouvrir le coffre ». Avec
plusieurs coffres, une barre d'onglets en haut de la fenêtre vous laisse choisir lequel ouvrir :
changer d'onglet n'ouvre ni ne verrouille rien. Voir [Plusieurs coffres](plusieurs-coffres.md).

Quand l'extension de navigateur trouve le coffre verrouillé, son bouton **Ouvrir Hirzla** fait
venir cette fenêtre au premier plan si l'application tourne. L'extension n'ouvre jamais le coffre
elle-même.

!!! warning "Pas encore disponible"
    Spécifié (ADR 0071) mais pas encore codé : une fenêtre de déverrouillage en taille réduite.

## En ligne de commande

```sh
hirzla unlock                      # ouvre avec le mot de passe maître
hirzla unlock --materiel           # avec la première méthode utilisable sur ce poste
hirzla unlock --materiel 2         # avec la méthode du rang 2
hirzla lock                        # verrouille
hirzla methods                     # méthodes du coffre et méthodes ajoutables
hirzla methods add fido2           # coffre ouvert
hirzla methods add hello --accepter-risque-classique   # ou touchid
hirzla methods remove 2            # la dernière méthode seulement
hirzla settings --verrouillage 600 --veille oui --session oui
```

Le détail des commandes est dans [Coffres, déverrouillage, recouvrement](../cli/coffre.md). La
conception du déverrouillage matériel est décrite dans
l'[ADR 0075](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0075-deverrouillage-par-windows-hello-touch-id-et-fido2.md).
