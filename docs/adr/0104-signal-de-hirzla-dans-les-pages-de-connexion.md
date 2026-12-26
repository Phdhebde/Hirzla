# ADR 0104 — Signal de Hirzla dans les pages de connexion

- Statut : accepté (2026-12-25, décisions du mainteneur)
- Date : 2026-12-25
- Amende : ADR 0026 § 1 (aucun script de contenu) et ADR 0079 § 6 (la
  permission d'hôte vaut activation du mode « Clés d'accès »)

## Contexte

Aujourd'hui, rien n'annonce Hirzla sur une page de connexion : il faut penser à cliquer sur
l'icône de l'extension, ou connaître `Alt+Maj+H`. Une personne non technique ne le fait pas,
et retape son mot de passe. Hirzla doit pouvoir être déployé dans n'importe quelle
entreprise : il faut qu'il se montre là où l'on se connecte.

L'ADR 0026 a écarté le script de contenu sur toutes les pages, pour trois raisons :
permission sur tous les sites, surface exposée à chaque page, clics falsifiables. La
troisième s'est vérifiée. En août 2025, une recherche présentée à DEF CON 33 a visé
11 gestionnaires de mots de passe qui affichent leurs comptes dans la page. Selon son auteur,
un seul clic détourné suffisait à voler des identifiants enregistrés sur 10 d'entre eux
([résumé](https://thehackernews.com/2025/08/dom-based-extension-clickjacking.html),
[CERT/CC VU#516608](https://kb.cert.org/vuls/id/516608)).

Deux choses ont changé depuis l'ADR 0026 :

- l'ADR 0079 a admis un script dans les pages, dans un mode désactivé par défaut ;
- une extension peut ouvrir elle-même sa fenêtre : `action.openPopup()` est ouvert à toutes
  les extensions depuis [Chrome 127](https://developer.chrome.com/docs/extensions/whats-new),
  et n'exige plus de geste dans
  [Firefox 149 sur ordinateur](https://blog.mozilla.org/addons/2026/04/23/webextensions-api-changes-firefox-149-152/).

Le mainteneur a comparé trois niveaux le 2026-12-25 : icône du navigateur seule, signal dans
la page avec confirmation dans le navigateur, tout dans la page. Il a retenu le deuxième.

**Essai du 2026-12-25** (extension jetable, Chromium 156 sans affichage, macOS) : un clic sur
un bouton injecté dans la page ouvre la fenêtre de l'extension, environ 0,3 s plus tard. La
page voit qu'un élément a été ajouté, mais pas ce qu'il contient (*shadow root* fermé). Non
essayés : Firefox, Edge, Brave, Windows, Linux.

## Décision

**Dans un mode « Signal dans les pages », désactivé par défaut, l'extension affiche une
étiquette près des champs de connexion. L'étiquette ne porte aucune donnée et ne remplit
rien : la cliquer ouvre la fenêtre de l'extension. Le choix du compte et la confirmation
restent dans cette fenêtre, que la page ne peut ni lire, ni recouvrir, ni cliquer.**

Ne changent pas : origine vérifiée à trois niveaux, `https` et hôte exact, cadre principal
seulement, champs visibles seulement (ADR 0026 § 2 à 6), noyau, hôte natif, API locale,
format et cryptographie.

### 1. Ce que montre le signal

- Le texte « Utiliser Hirzla », le symbole, le raccourci de l'extension et un bouton pour le
  masquer. Rien d'autre : ni compte, ni nombre de comptes, ni nom de coffre.
- **Il est le même que le site ait un compte ou non, et que le coffre soit ouvert ou
  verrouillé.** Sinon, une page apprendrait en regardant son propre document que la personne a
  un compte chez elle, ou que son coffre est ouvert.
- Il ne demande donc rien au noyau. Aucune adresse visitée ne quitte la page tant que la
  personne n'a pas cliqué, et rien n'est noté : ni site, ni usage.
- Pour la même raison, l'icône du navigateur ne porte pas de pastille avec un nombre : il
  faudrait interroger le noyau à chaque page ouverte.

### 2. Quand il apparaît

Quand le champ actif est, dans le document principal d'une page `https` :

- un champ de mot de passe ; ou
- un champ d'identifiant : `autocomplete` contient `username`, ou champ de texte, d'adresse ou
  de téléphone placé avant un mot de passe dans le même formulaire.

Le champ doit être visible au sens de l'ADR 0026 § 3. Le signal suit le champ, ne le recouvre
pas et disparaît quand le champ perd le focus, sauf au profit du signal. « Masquer » le retire
jusqu'au prochain chargement de la page ; ce choix n'est pas enregistré.

Une connexion en deux étapes sans `autocomplete` ne montre le signal qu'à l'étape du mot de
passe : c'est accepté, deviner davantage afficherait Hirzla sur des champs sans rapport.

### 3. Le script de la page

- Un seul script, dans le **monde isolé**, cadre principal seulement
  (`allFrames: false`). Rien dans le monde de la page.
- Il ne lit jamais la valeur d'un champ. Il n'écoute pas les frappes, n'intercepte aucune
  touche et n'écoute aucun message de la page.
- L'étiquette est dans un *shadow root* fermé, au premier plan par l'API Popover, avec ses
  propres styles.
- Il réagit seulement à un clic que le navigateur marque comme réel (`isTrusted`). Il envoie
  alors un message fixe, sans donnée, au script d'arrière-plan.
- Avant d'afficher l'étiquette, il demande au même script, par un autre message fixe, si le mode
  est toujours activé et quel raccourci afficher : une page n'a pas accès à ce raccourci. Ni
  l'hôte natif ni le noyau ne sont interrogés. (Précision du 2026-12-25, HIR-96.)

**Au clavier**, le chemin est le raccourci de l'extension (`Alt+Maj+H`, modifiable dans le
navigateur), affiché dans le signal. Il ouvre la même fenêtre sans passer par la page. Aucune
touche n'est donc prise au site.

### 4. L'ouverture de la fenêtre

Le script d'arrière-plan n'ouvre la fenêtre que si le mode est activé et si le message vient
du cadre 0 d'une page `https`, dans l'onglet actif. L'expéditeur est lu dans ce que donne le
navigateur, jamais dans le message.

La fenêtre fait ensuite ce qu'elle fait aujourd'hui : elle lit l'onglet, demande `Match` au
noyau, puis affiche les comptes, « Rien pour ce site » ou « Votre coffre est verrouillé ».

Si le navigateur refuse l'ouverture, le signal dit « Cliquez sur l'icône Hirzla ». Il
n'ouvre jamais une page de remplacement.

### 5. Un clic détourné ne doit pas confirmer

Une page peut provoquer le premier clic (étiquette rendue invisible, déplacée, recouverte).
Il n'ouvre que la fenêtre. Mais la fenêtre s'ouvre par-dessus la page et met aujourd'hui le
focus sur le premier compte : un second clic au même endroit, ou un second Entrée, pourrait
alors remplir. Quand la fenêtre a été ouverte par le signal :

1. aucun compte ni bouton n'a le focus à l'ouverture ;
2. remplir, enregistrer et utiliser un mot de passe généré restent sans effet pendant les
   500 premières millisecondes d'affichage ; les boutons le montrent ;
3. une touche ne confirme que si elle a été **enfoncée** après ce délai ; une répétition
   automatique ne compte pas.

La fenêtre demande au script d'arrière-plan comment elle a été ouverte. **Sans réponse
claire, elle applique ces règles.** Ouverte par l'icône ou le raccourci, elle garde son
comportement actuel.

Portée du risque restant : seul l'hôte exact de l'onglet peut recevoir un identifiant, et
seulement le sien. Un détournement ne sert donc qu'à un contenu hostile hébergé sur le site
légitime (faille du site, espace d'utilisateur sur le même hôte).

### 6. Activation, et séparation du mode « Clés d'accès »

- Le mode est **désactivé par défaut**. À sa première ouverture, la fenêtre le propose une
  fois : « Montrer Hirzla sur les pages de connexion », « Activer », « Plus tard ». Il reste
  ensuite accessible dans la fenêtre.
- L'activer demande la permission optionnelle `https://*/*`, déjà prévue par l'ADR 0079. Le
  texte dit avant ce que le navigateur va demander, et pourquoi.
- Les deux modes ont besoin de cette même permission. Or le code actuel tient le mode « Clés
  d'accès » pour activé dès qu'elle est accordée. **Chaque mode aura son propre état** :
  activer le signal n'active jamais les clés d'accès, et inversement. La permission n'est
  rendue que lorsque les deux modes sont désactivés.
- Cet état demande la permission `storage`. L'extension y écrit **trois valeurs et rien
  d'autre** : signal activé, clés d'accès activées, proposition déjà faite. Ni site, ni
  compte, ni coffre, ni date. Un test vérifie la liste des clés écrites.
- À la mise à jour, une extension dont le mode « Clés d'accès » est activé le garde, et le
  signal reste désactivé.
- Le mode n'est pas proposé avant Chrome 127 et Firefox 149. Les versions minimales de
  l'extension ne changent pas.

### 7. Hameçonnage : ce que Hirzla ne demande jamais dans une page

Habituer les gens à voir Hirzla dans une page aide aussi un site hostile à l'imiter. Le
signal ne contient donc jamais de champ de saisie, et l'extension ne demande jamais le mot de
passe maître (ADR 0026 § 5). La proposition d'activation le dit en une phrase : « Hirzla ne
vous demandera jamais votre mot de passe maître dans une page web. »

### 8. Certification

Comme le mode « Clés d'accès », le signal est **hors de la configuration évaluée** (ADR 0050)
et y est désactivé.

## Conséquences

- Une personne qui ne connaît pas l'extension la voit au moment où elle en a besoin. Il
  reste deux clics : le signal, puis le compte.
- **Une page peut savoir que Hirzla est installé** quand le mode est activé. Elle ne peut pas
  en déduire un compte ni l'état du coffre. C'est la même contrepartie que l'ADR 0079 § 6.
- Une page peut cacher, déplacer ou imiter le signal. Le cacher prive du service ; le
  déplacer ouvre au plus la fenêtre. **L'imitation n'est pas empêchée** : seules la règle du
  § 7 et la fenêtre du navigateur la limitent.
- Le signal apparaît aussi là où aucun compte n'est enregistré. C'est le prix de sa
  discrétion ; la fenêtre propose alors d'enregistrer ou de créer un mot de passe.
- Un script tourne dans toutes les pages `https` quand le mode est activé, avec la permission
  de les lire. L'extension reste la pièce la plus exposée : le script doit rester petit et
  sans dépendance.
- Rien ne change pour les sites en `http` ni pour les formulaires dans un cadre : ni signal,
  ni remplissage. Certaines entreprises en ont ; cela demanderait un autre ADR.
- Un administrateur ne peut pas encore imposer le réglage à tous les postes. À étudier
  séparément (`storage.managed`).

### Tests attendus

- Signal identique avec et sans compte, coffre ouvert et verrouillé ; aucun message à l'hôte
  natif avant le clic.
- Pas de signal en `http`, dans un cadre, sur un champ caché, ni quand le mode est désactivé.
- Un clic fabriqué par la page n'ouvre rien.
- Fenêtre ouverte par le signal : double clic, Entrée répété et Entrée maintenu ne
  remplissent pas ; un choix fait après le délai remplit. Sans réponse du script
  d'arrière-plan, le délai s'applique.
- Chaque mode s'active et se désactive sans toucher à l'autre, y compris après une mise à jour
  et un retrait de la permission dans le navigateur.
- Lecteur d'écran, contraste, zoom à 200 % et textes dans les cinq langues.
- Essai réel dans Chrome, Edge et Firefox, sous Windows, macOS et Linux, avant livraison.

### Documents à mettre à jour avec le code

`apps/extension/README.md` (permissions, règles, détection par la page),
`docs/modele-de-menace.md` (détournement de clic, imitation), `docs/cible-de-securite.md`
(mode désactivé), pages « Extension » du site.

## Décisions du mainteneur (2026-12-25)

1. **Activation** : désactivé, et proposé une fois avec une explication. Activé dès
   l'installation, il ferait demander l'accès à tous les sites avant toute explication.
2. **Signal partout**, même sans compte enregistré. Limité aux sites connus, il dérangerait
   moins, mais le site apprendrait qu'un compte existe et le noyau serait interrogé à chaque
   page de connexion.
3. **Permission `storage`** admise pour les trois réglages du § 6, afin de séparer les deux
   modes.

## Alternatives écartées

- **Tout dans la page** (comptes sous le champ, un clic remplit) : le geste le plus court,
  mais un clic détourné donne un identifiant, et la page peut observer la liste.
- **Icône du navigateur seule** : la plus sûre, c'est la situation actuelle ; elle ne répond
  pas au besoin. Elle reste le comportement quand le mode est désactivé.
- **Remplir dès le chargement de la page** : sans geste, contraire à l'ADR 0026.
- **Un cadre de l'extension dans la page** : la page n'en lit pas le contenu, mais peut
  toujours le recouvrir ou le rendre transparent. Le clic reste détournable.
- **Une fenêtre séparée** (`windows.create`, comme pour les clés d'accès) : elle marche avec
  des navigateurs plus anciens, mais fait perdre la page de vue et passe pour une publicité.
- **Prendre la flèche du bas dans le champ** pour entrer dans le signal : casse les champs
  qui ont leur propre liste, et oblige à écouter les frappes.
- **Un seul mode pour le signal et les clés d'accès** : plus simple à expliquer, mais il
  imposerait le remplacement de `navigator.credentials` à qui veut seulement le signal.
