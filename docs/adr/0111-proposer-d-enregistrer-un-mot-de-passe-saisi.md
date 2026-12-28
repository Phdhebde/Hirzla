# ADR 0111 — Proposer d'enregistrer un mot de passe saisi dans une page

- Statut : accepté (2026-12-28, décisions du mainteneur)
- Date : 2026-12-28
- Ticket : HIR-117
- Amende : ADR 0026 § 1 et § 7 (enregistrement sur demande seulement) ; ADR 0104 § 6
  (un état de plus dans `storage`)

## Contexte

Quand on se connecte à un site que Hirzla ne connaît pas, rien ne propose d'enregistrer le mot de
passe. Il faut ouvrir l'extension **avant** de valider le formulaire, puis choisir « Enregistrer
l'identifiant saisi ». Une fois la page changée, le mot de passe n'est plus lisible et il faut le
retaper. Le mainteneur a demandé le 2026-12-28 que l'extension le propose d'elle-même.

Les ADR actuels l'excluent. L'ADR 0026 écarte la détection de l'envoi d'un formulaire. L'ADR 0104
admet un script dans les pages, mais ce script « ne lit jamais la valeur d'un champ ». Or, pour
proposer après l'envoi, il faut lire le mot de passe **au moment** de l'envoi et le garder le temps que
la page suivante s'affiche. C'est un changement de promesse, d'où cet ADR.

## Décision

**Dans un mode « Proposer d'enregistrer », désactivé par défaut, l'extension lit l'identifiant et le
mot de passe quand l'utilisateur envoie un formulaire de connexion. Si le coffre ne connaît pas cet
identifiant pour l'origine exacte, elle propose de l'enregistrer dans sa fenêtre. Rien n'est
enregistré sans un clic.**

### 1. Ce que lit le script de la page

- Un script séparé de celui du signal, qui garde sa règle : il ne lit aucune valeur.
- Monde isolé, cadre principal, `https`, champs visibles au sens de l'ADR 0026 § 3.
- Il lit **une fois**, à l'envoi du formulaire (événement `submit`), et seulement si l'utilisateur
  vient d'agir dans la page (`navigator.userActivation.isActive`). Il n'écoute pas les frappes.
- Il ne lit pas un formulaire à plusieurs mots de passe différents (changement de mot de passe).
- Il envoie les deux valeurs au script d'arrière-plan, qui prend l'origine dans ce que donne le
  navigateur, jamais dans le message.

Rien n'est lu en navigation privée. Un site qui se connecte sans événement `submit` n'est pas couvert. L'enregistrement sur demande
reste possible.

### 2. Ce que garde l'extension

- Le script d'arrière-plan demande `Match` au noyau pour cette origine. Identifiant déjà connu,
  coffre verrouillé ou noyau absent : les valeurs sont abandonnées aussitôt, sans rien afficher.
- Connexion en deux étapes, où l'identifiant n'est pas dans le formulaire du mot de passe : si un
  compte existe déjà pour ce site, l'extension ne peut pas savoir si c'est le même. Elle ne propose
  rien, plutôt que de le faire à chaque connexion.
- Avec plusieurs coffres, seuls les coffres ouverts sont interrogés : un compte rangé dans un coffre
  verrouillé peut donc être proposé.
- Sinon il les garde **en mémoire seulement**, une seule demande à la fois, **deux minutes au plus**.
  Jamais dans `storage`, ni dans un journal. Si le navigateur arrête le script d'arrière-plan avant,
  la proposition est perdue : c'est accepté.
- Elles sont abandonnées à l'enregistrement, au refus et à la fermeture de l'onglet.

En JavaScript, abandonner une valeur ne l'efface pas de la mémoire. C'est la limite déjà admise pour
le remplissage ; ici, elle vaut aussi pour des mots de passe que l'utilisateur ne veut pas confier à
Hirzla.

### 3. Ce que voit l'utilisateur

- Une fois la page suivante chargée, la fenêtre de l'extension s'ouvre sur le formulaire
  d'enregistrement actuel : site, identifiant, coffre, casier et dossier. « Enregistrer » ou « Pas
  maintenant ».
- Les règles de l'ADR 0104 § 5 s'appliquent : aucun focus, et 500 ms sans effet, pour qu'un clic
  destiné à la page n'enregistre rien.
- Une pastille « + » sur l'icône reste tant que la proposition attend. Elle suffit si le navigateur
  refuse d'ouvrir la fenêtre, ou si l'onglet n'est plus celui qu'on regarde. Cliquer sur l'icône
  montre alors la proposition.
- Une connexion refusée par le site déclenche aussi la proposition : Hirzla ne peut pas savoir si le
  mot de passe était bon. Le texte le dit : « Enregistrez-le si la connexion a réussi. »

### 4. Activation

Comme le signal : même permission optionnelle `https://*/*`, état propre, activation dans la fenêtre
après explication. Une quatrième valeur vrai ou faux entre dans `storage`. Le mode est hors de la
configuration évaluée (ADR 0050).

### 5. Hors de cet ADR

- **Mettre à jour un mot de passe changé.** Le profil navigateur ne permet pas `Update`. L'admettre
  donnerait à une extension compromise le moyen d'écraser un mot de passe : autre ADR.
- **« Jamais pour ce site ».** Il faudrait garder une liste de sites visités, ce que l'ADR 0104
  exclut.

## Conséquences

- Un nouveau compte se range sans avoir à y penser. Aucun changement du noyau, de l'hôte natif, du
  format ni de l'API locale : `Match` et la création existent déjà.
- **Une extension compromise verrait les mots de passe envoyés** sur tous les sites quand le mode est
  activé, y compris ceux qui ne sont pas dans Hirzla. Aujourd'hui, il lui faut nommer un site
  enregistré. C'est le coût principal de cette décision.
- Le site peut remarquer l'ouverture de la fenêtre (perte du focus) et en déduire que l'identifiant
  qu'il vient de recevoir n'est pas dans Hirzla. Il ne l'apprend que pour son propre hôte.
- Le noyau est interrogé à chaque envoi de formulaire de connexion, même sans ouvrir Hirzla.

### Tests attendus

- Mode désactivé : aucun script, aucune lecture. Identifiant connu, coffre verrouillé : rien ne
  s'affiche et rien n'est gardé.
- Envoi déclenché par la page sans geste, cadre, `http`, champ caché : rien n'est lu.
- Expiration, fermeture de l'onglet, refus : la valeur n'est plus accessible. `storage` ne contient
  que ses quatre valeurs vrai ou faux.
- Double clic et Entrée maintenu n'enregistrent rien.

### Documents à mettre à jour avec le code

`apps/extension/README.md`, `docs/modele-de-menace.md`, `docs/cible-de-securite.md`, pages
« Navigateur » du site.

## Décisions du mainteneur (2026-12-28)

1. **Lire le mot de passe à l'envoi** : oui, dans un mode désactivé par défaut. Sans cela, aucune
   proposition automatique n'est possible.
2. **Ouvrir la fenêtre d'elle-même** : oui. Une pastille seule, invisible pour le site, passe facilement
   inaperçue.

## Alternatives écartées

- **Rappeler sans lire** (une étiquette « Enregistrer dans Hirzla » pendant la saisie) : aucune lecture
  automatique, mais l'étiquette s'afficherait aussi pour les comptes connus, et le rappel arrive avant
  de savoir si la connexion marche. Repli non retenu, la décision 1 étant acceptée.
- **Un bandeau dans la page** : la page peut le recouvrir, l'imiter ou provoquer le clic.
- **Lire à chaque frappe** : couvre plus de sites, mais lit aussi ce qui n'est jamais envoyé.
- **Observer les requêtes réseau** (`webRequest`) : permission sur tout le trafic, et mot de passe à
  retrouver dans des formats propres à chaque site.
- **Garder la demande dans `storage.session`** : survit à l'arrêt du script d'arrière-plan, mais met le
  mot de passe dans un magasin du navigateur pour un gain faible.
