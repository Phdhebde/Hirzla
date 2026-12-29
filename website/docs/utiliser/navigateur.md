---
title: Remplir et enregistrer dans le navigateur
description: Remplir un mot de passe à la demande dans Firefox, Chrome ou Edge avec l'extension Hirzla, seulement sur le site exact en https, et enregistrer un identifiant.
---

# Remplir et enregistrer dans le navigateur

L'extension Hirzla remplit un identifiant enregistré dans votre coffre quand vous le demandez,
et seulement sur le site exact, en `https`, pour lequel il a été enregistré. Elle permet aussi
d'enregistrer l'identifiant que vous venez de saisir dans une page, et de générer un mot de
passe. Elle ne garde aucun secret et n'ouvre jamais le coffre : c'est le noyau qui lit et écrit.

Pour installer l'extension et son hôte natif, voyez [Installer l'extension](../installer/extension.md).
Les clés d'accès (passkeys) ont leur propre page : [Clés d'accès](cles-d-acces.md).

## Avant de commencer

- Ouvrez le coffre avec l'application ou `hirzla unlock`. Coffre verrouillé, la fenêtre de
  l'extension affiche « Le coffre est verrouillé. Ouvrez-le avec l'application ou « hirzla
  unlock », puis rouvrez Hirzla. » et un bouton **Ouvrir Hirzla**.
- **Ouvrir Hirzla** fait venir la fenêtre de l'application au premier plan. Il ne lance pas
  l'application : si elle ne tourne pas, l'extension répond « Ouvrez Hirzla sur ce poste. ».
- Le bouton cadenas en haut de la fenêtre (**Verrouiller le coffre**) verrouille tous les
  coffres ouverts sur ce poste.

## Remplir un identifiant

1. Allez sur la page de connexion du site.
2. Cliquez sur l'icône Hirzla de la barre du navigateur, ou appuyez sur ++alt+shift+h++
   (raccourci modifiable dans les réglages du navigateur).
3. La fenêtre affiche l'origine exacte de la page et « Site vérifié : domaine exact, en
   https ». Sous **Identifiants pour ce site**, cliquez sur **Remplir** à côté du compte voulu.

L'extension remplit le mot de passe, et l'identifiant s'il est visible dans le même
formulaire, avant le champ du mot de passe. Elle ne valide pas le formulaire : vous cliquez
vous-même sur le bouton de connexion. Rien n'est jamais rempli sans votre clic.

Aucun identifiant pour cette adresse : « Aucun identifiant enregistré pour ce site exact. ».
Liste trop longue : « D'autres identifiants existent : utilisez l'application. ».

### Ce qui est proposé

- Les secrets du type **Mot de passe**, hors corbeille, qui portent une adresse web.
- Depuis la version 2.2.0, ceux des **casiers partagés** que vous pouvez lire (mode Serveur).
  Avant, seul le casier personnel était proposé.
- Avec plusieurs coffres ouverts (depuis la 2.1.0), les identifiants de chaque coffre ouvert,
  chacun marqué « Coffre : alias ». Un coffre verrouillé n'est jamais interrogé : l'extension
  le signale (« Coffre verrouillé : … ») et ne propose pas ses identifiants. Voir
  [Plusieurs coffres](plusieurs-coffres.md).

## Afficher Hirzla sur les pages de connexion

Le **signal dans les pages** affiche une étiquette « Utiliser Hirzla » près du champ de connexion où
vous êtes. Cliquer dessus ouvre la fenêtre de l'extension, où vous choisissez le compte. Le signal
est **désactivé par défaut** ; il existe depuis la version 2.6.0.

1. À sa première ouverture, la fenêtre propose « Montrer Hirzla sur les pages de connexion ».
   Cliquez sur **Activer**. Plus tard, passez par **Signal dans les pages** (++alt+s++).
2. Le navigateur vous demande d'autoriser l'extension sur tous les sites en `https` : acceptez.
   L'extension en a besoin pour reconnaître les champs de connexion.

- L'étiquette est la même que vous ayez un compte ou non, coffre ouvert ou verrouillé : le site ne
  peut rien en déduire. Rien n'est demandé au coffre avant votre clic. Le site peut en revanche
  savoir que Hirzla est installé.
- La croix la masque jusqu'au prochain chargement de la page. Au clavier, ++alt+shift+h++ ouvre la
  même fenêtre.
- Ouverte par l'étiquette, la fenêtre attend une demi-seconde avant d'accepter un choix : un double
  clic ou une touche restée enfoncée ne remplit rien.
- Si l'étiquette indique « Cliquez sur l'icône Hirzla », le navigateur a refusé d'ouvrir la
  fenêtre : utilisez l'icône de sa barre d'outils.
- Il faut Chrome, Edge ou Brave 127, ou Firefox 149, au moins.

Une page malveillante peut imiter cette étiquette. **Hirzla ne vous demandera jamais votre mot de
passe maître dans une page web.**

## Les règles de l'origine

Ces règles protègent contre l'hameçonnage : un faux site ne se voit proposer aucun mot de passe.

| Règle | Effet |
| --- | --- |
| `https` obligatoire | Une page en `http` est refusée : « Hirzla ne remplit que les pages servies en https. » |
| Hôte exact | L'hôte de la page doit être exactement l'un des hôtes enregistrés avec le secret. Ni sous-domaine, ni domaine parent, ni variante en `www.` : `compte.exemple.fr` ne remplit pas `exemple.fr`, et inversement. Un nom internationalisé est comparé sous sa forme ASCII. |
| Port | Le port n'est pas pris en compte : `https://exemple.fr:8443` et `https://exemple.fr` sont le même site. |
| Origine relue | L'origine lue à l'ouverture de la fenêtre est relue juste avant le remplissage. Si la page a changé entre-temps : « La page a changé entre-temps. Rouvrez Hirzla sur la page voulue. » |
| Document principal | Seul le document principal de la page est rempli, jamais un cadre (`iframe`) ni un composant fermé (shadow DOM) : « Remplissage refusé : seul le document principal de la page est rempli. » |
| Champ visible | Le champ du mot de passe doit être affiché, assez opaque, d'au moins 8 × 8 pixels et non recouvert : sinon « Remplissage refusé : le champ de mot de passe est masqué ou recouvert. » |

Pour qu'un secret soit proposé sur un site, ajoutez l'adresse exacte dans le champ
**Adresses web (une par ligne)** du secret, dans l'application. Voir [Gérer vos secrets](secrets.md).

## Enregistrer un identifiant

1. Saisissez votre identifiant et votre mot de passe dans la page, sans encore valider.
2. Ouvrez la fenêtre de l'extension et cliquez sur **Enregistrer l'identifiant saisi**.
3. Le formulaire **Nouvel identifiant** reprend la saisie de la page. Vérifiez le **Titre** et
   l'**Identifiant**. Avec plusieurs coffres ouverts, choisissez le **Coffre**. Choisissez au
   besoin le **Casier** et le **Dossier**.
4. Cliquez sur **Enregistrer**. L'extension annonce « Identifiant enregistré. ».

Le texte du formulaire rappelle que le mot de passe sera enregistré pour l'origine affichée
uniquement. Les listes **Casier** et **Dossier** (avec l'option « Racine du casier ») proposent
les casiers où vous pouvez écrire : le casier personnel, choisi par défaut, et en mode Serveur
les casiers partagés où votre rôle est Éditeur ou plus. Sans choix de coffre, l'identifiant va
dans le coffre par défaut s'il est ouvert, sinon dans le premier coffre ouvert. Avec un noyau
2.2.0 ou antérieur, les listes n'apparaissent pas et l'identifiant va dans le casier personnel,
à la racine.

- Un identifiant qui existe déjà pour ce site, avec le même nom d'utilisateur, n'est jamais
  remplacé : « Un identifiant avec ce nom existe déjà pour ce site. Modifiez-le dans
  l'application. ».
- Depuis la version 2.6.1, l'extension peut aussi le proposer d'elle-même : voir ci-dessous.

### Le proposer après une connexion

**Proposer d'enregistrer** (++alt+p++) est désactivé par défaut. Une fois activé, quand vous envoyez
un formulaire de connexion, Hirzla lit l'identifiant et le mot de passe. S'il ne les connaît pas pour
ce site, sa fenêtre s'ouvre : cliquez sur **Enregistrer** si la connexion a réussi, sinon sur **Pas
maintenant**.

- Rien n'est enregistré sans votre clic. Le mot de passe est oublié après deux minutes au plus.
- Une pastille « + » reste sur l'icône tant que la proposition attend.
- Rien n'est proposé si le coffre est verrouillé, en navigation privée, ou lors d'un changement de
  mot de passe. Certains sites ne sont pas reconnus : enregistrez alors comme ci-dessus.
- Le navigateur demande l'accès à tous les sites en `https`.

## Générer un mot de passe

La carte **Générateur** de la fenêtre tire un mot de passe par le noyau :

1. Réglez la **Longueur** (8 à 128, 20 par défaut) et la case **Symboles** (cochée par défaut).
2. Cliquez sur **Générer**.
3. Sur une page d'inscription ou de changement de mot de passe, cliquez sur **Utiliser sur
   cette page**. Le formulaire **Nouvel identifiant** s'ouvre (« Le mot de passe généré sera
   enregistré, puis rempli dans la page, pour … uniquement. »).
4. Cliquez sur **Enregistrer et remplir**. Le mot de passe est enregistré dans le coffre avant
   d'être rempli dans les champs de nouveau mot de passe de la page : il ne se perd pas si la
   page est fermée. L'extension annonce « Identifiant enregistré et rempli dans la page. ».

Ce générateur n'a ni modes ni profils. Pour une phrase de passe, un code PIN ou un profil,
utilisez le [générateur de l'application](generateur.md).

## Messages d'erreur

| Message | Que faire |
| --- | --- |
| « L'hôte Hirzla n'est pas installé pour ce navigateur… » | Le manifeste de l'hôte natif manque : voir [Installer l'extension](../installer/extension.md). |
| « Le noyau Hirzla n'est pas démarré… » | Ouvrez le coffre avec l'application ou `hirzla unlock`. |
| « Le processus à l'écoute n'est pas le noyau Hirzla attendu : connexion refusée. » | Un autre programme se fait passer pour le noyau. Arrêtez Hirzla et réinstallez-le depuis une source vérifiée. |
| « Aucun champ de mot de passe visible sur cette page. » | Ouvrez le formulaire de connexion du site, puis réessayez. |
| « Saisissez d'abord un mot de passe dans la page. » | Pour **Enregistrer l'identifiant saisi**, la page doit contenir le mot de passe tapé. |
| « Ce coffre n'est plus inscrit sur ce poste. Rouvrez Hirzla. » | Le coffre a été retiré ou supprimé entre-temps : fermez et rouvrez la fenêtre. |

## Limites

!!! warning "Limite"
    L'extension ne met pas à jour un mot de passe existant : modifiez-le dans l'application.
    Elle ne saisit pas de code TOTP, ne remplit ni cadre ni page en `http`, et ne mémorise
    pas une nouvelle adresse au moment du remplissage (ADR 0092). Elle n'est publiée sur
    aucune boutique (Firefox Add-ons, Chrome Web Store) : elle s'installe à la main.
