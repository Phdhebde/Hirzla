# ADR 0105 — Recherche rapide par un raccourci clavier du système

- Statut : accepté (2026-12-25, décisions du mainteneur)
- Date : 2026-12-25
- Ticket : HIR-91
- Amende : ADR 0071 § 2 et § 3 (ce qui arrive quand la fenêtre se masque, taille réduite) ;
  ADR 0072 § 3 et § 7 (saisie depuis la petite fenêtre)
- Ne change pas : la suite cryptographique, le format du coffre, le protocole de
  synchronisation, l'API locale, le noyau, les rôles

## Contexte

Pour copier un mot de passe depuis une autre application, il faut aujourd'hui passer par
l'icône de la zone de notification, chercher, copier, puis revenir. Aucun raccourci du système
n'ouvre Hirzla ; la documentation le dit, et l'ADR 0072 § 7 l'avait laissé hors périmètre.

Le mainteneur a demandé le 2026-12-25 un raccourci « comme Raycast, mais pas le même », et a
choisi une **petite fenêtre de recherche** plutôt que l'application entière.

Ce qui force un ADR :

- écouter un raccourci du système demande une dépendance qui contient de l'`unsafe` ;
- l'ADR 0071 a écarté une deuxième vue web ;
- masquer la fenêtre efface aujourd'hui le presse-papiers (`AppState::forget`) : copier puis
  disparaître ne donnerait rien à coller ;
- une fenêtre qui surgit par-dessus tout et demande le mot de passe maître peut être imitée.

**Lu et essayé le 2026-12-25** :

- `global-hotkey` 0.11.0 appelle `RegisterEventHotKey` sous macOS, `RegisterHotKey` sous
  Windows et `XGrabKey` sous X11. Il ne contient rien pour Wayland.
- Sous macOS, il n'utilise un filtre d'événements clavier (`CGEventTap`) que pour les touches
  multimédias.
- Sur un Mac, l'enregistrement de ⌥ ⇧ Espace réussit. **Celui de ⌘ Espace aussi, alors que
  Raycast tournait et s'en servait** : un enregistrement réussi ne prouve donc pas que le
  raccourci est libre.
- Non essayés : l'appui réel sur le raccourci, un Mac où Hirzla n'a pas l'autorisation
  « Accessibilité » (le programme d'essai l'avait), Windows, Linux.

## Décision

**Un raccourci du système, modifiable et désactivable, affiche la fenêtre de Hirzla en petit
format, sur un champ de recherche. Choisir un secret le copie, masque la fenêtre et rend la
main à l'application précédente. Le raccourci n'ouvre aucun coffre et ne donne accès à rien de
plus que la fenêtre habituelle.**

### 1. Le raccourci

- **Désactivé par défaut**, et proposé une fois. Combinaison proposée : **⌥ ⇧ Espace** sous
  macOS, **Alt + Maj + Espace** sous Windows et X11.
- Modifiable dans les réglages. Il faut Alt, Ctrl ou ⌘, plus une autre touche de modification,
  et une lettre, un chiffre ou Espace. Sont refusés : une touche seule, les touches multimédias
  (elles demanderaient le filtre d'événements), et `Ctrl + Alt` sous Windows, qui équivaut à
  `AltGr` et sert à taper des caractères.
- Si le système refuse le raccourci, les réglages le disent et l'ancien reste en place. Comme
  un conflit peut passer inaperçu, **les réglages demandent d'appuyer sur le raccourci pour le
  vérifier** et n'affichent « Fonctionne » qu'après l'avoir reçu.
- Le réglage est une préférence locale non secrète, dans `preferences.json` (ADR 0071).
- Hirzla ne reçoit que ce raccourci : il n'écoute pas les autres frappes.
- Il fonctionne tant que Hirzla tourne, fenêtre masquée comprise. Il n'est plus enregistré
  après « Quitter ». Sans zone de notification, fermer la fenêtre arrête l'application
  (ADR 0071 § 2), donc aussi le raccourci.

### 2. La petite fenêtre

- C'est **la même fenêtre et la même vue web**, en petit format, au centre de l'écran où se
  trouve le pointeur. Il n'y a ni deuxième vue web, ni page nouvelle, ni droit de plus sur le
  système ou les fenêtres (voir « Précisions du code » pour les deux commandes ajoutées).
- Elle montre le champ, au plus cinq résultats, et un bouton « Ouvrir Hirzla » qui passe au
  grand format en gardant la recherche.
- **Rien ne s'affiche avant la première lettre** : ni favoris, ni secrets récents, ni nombre
  de secrets. La fenêtre surgit par-dessus le travail en cours, parfois pendant un partage
  d'écran.
- Un résultat montre le nom, l'identifiant et le casier, jamais une valeur secrète. Il n'y a
  pas de bouton pour afficher un mot de passe dans ce format.
- Elle s'ouvre et se ferme sans animation.
- Si la grande fenêtre est **au premier plan**, le raccourci ne change ni sa taille ni une
  saisie en cours. Il ne met le champ de recherche en focus que si aucun dialogue ni formulaire
  n'est ouvert.
- Si une **autre application est au premier plan**, le raccourci ouvre toujours la petite
  fenêtre, même quand la grande est ouverte derrière, sur un autre bureau ou en plein écran. La
  grande se ferme alors, comme par son bouton de fermeture. **Exception** : si une saisie, un
  dialogue, un import ou la création d'un coffre y est en cours, le raccourci ramène à elle, pour
  ne rien perdre (règle modifiée le 2026-12-25 après un premier essai, voir « Précisions du
  code »).

### 3. Copier et revenir

- Entrée, un double clic sur un résultat ou le bouton « Copier le mot de passe » copie le mot de
  passe par la commande existante (`copy_field`) : journal, exclusion des historiques et effacement différé de l'ADR 0016 sont
  inchangés.
- La fenêtre se masque ensuite et le système rend le focus à l'application précédente.
  **Entrée ne colle et ne tape rien** : « Remplir », ci-dessous, est un geste à part.
- **Ce masquage ne vide pas le presse-papiers.** Il garde la copie jusqu'à son délai, au
  verrouillage ou à « Quitter ». Tout le reste est oublié et la page est rechargée, comme à la
  fermeture : texte cherché, résultats, valeurs révélées.
- Le masquage n'a lieu qu'après une copie réussie. En cas d'échec, la fenêtre reste et le dit.
- **Autres actions** (HIR-94, demandé par le mainteneur le 2026-12-25) : sous les résultats, une
  barre propose pour le résultat choisi « Ouvrir le site », « Identifiant » et « Code TOTP »,
  avec leurs touches, qui sont celles de la grande fenêtre. Seules celles qui ont un sens pour ce
  secret sont montrées. Elles passent par les commandes existantes (`open_site`, `copy_field`,
  `totp_copy`) et masquent la fenêtre comme une copie. Un simple clic choisit un résultat sans
  rien copier. Le code TOTP n'est proposé que pour un secret du coffre actif, dont le noyau dit
  les champs.
- **Remplir** (HIR-95, demandé par le mainteneur le 2026-12-25), ⌘ Entrée sous macOS et Ctrl +
  Entrée ailleurs : Hirzla tape l'identifiant, Tab, puis le mot de passe dans la fenêtre qui avait
  le clavier quand le raccourci a été reçu. Les règles sont celles de l'ADR 0072 : un
  avertissement nomme l'application, la fenêtre est vérifiée de nouveau avant la première touche,
  et Entrée n'est jamais envoyée. L'avertissement permet de ne taper que l'identifiant ou que le
  mot de passe, pour une page en deux étapes. L'action est absente là où la saisie automatique
  n'existe pas.
- Échap, un second appui sur le raccourci ou un clic ailleurs masquent aussi la petite fenêtre.
  Un clic ailleurs ne la masque pas pendant une demande de Windows Hello, Touch ID ou FIDO2.
  Ces masquages ne vident pas non plus une copie encore dans son délai.

La fermeture de la grande fenêtre garde le comportement de l'ADR 0071 : elle efface la copie.

### 4. Coffre verrouillé

- La petite fenêtre montre l'écran de déverrouillage existant, avec les mêmes facteurs. Pas de
  code court, pas de déverrouillage propre à ce format. Une fois le coffre ouvert, elle passe
  au champ de recherche.
- Afficher la fenêtre ne compte pas comme une activité et ne repousse pas le verrouillage.
- Si le poste a plusieurs coffres, la recherche porte sur le coffre actif et sur les autres
  coffres ouverts (`search_vaults`) ; le nom du coffre s'ajoute alors à celui du casier.
  Copier un secret d'un autre coffre rend d'abord ce coffre actif (`select_vault`).

### 5. Dépendance

- `global-hotkey`, version figée, appelé depuis le processus Rust de l'application. **Sans
  greffon Tauri** : la règle de l'ADR 0024 est conservée, et la vue web ne peut pas
  enregistrer de raccourci elle-même. Elle passe par `set_preferences`, qui valide la
  combinaison en Rust.
- Licence Apache-2.0 ou MIT, publié par le projet Tauri. Il ajoute au graphe `xkeysym` et une
  version de plus de `windows-sys` ; ses autres dépendances y sont déjà.
- Il contient de l'`unsafe` (appels au système, sous macOS et Windows). Il reste dans
  l'application de poste, qui ne détient aucune clé, et n'entre jamais dans le graphe du
  noyau.

### 6. Linux

- X11 : pris en charge.
- Wayland : **non proposé dans ce lot**, le réglage est masqué avec une phrase d'explication.
  En attendant, un raccourci créé dans les réglages du bureau peut lancer `hirzla-desktop` : la
  deuxième instance appelle la première puis s'arrête (ADR 0071 § 4). Elle ouvre la fenêtre
  habituelle, pas la petite.
- Le portail `GlobalShortcuts` de XDG est une piste pour un lot suivant, par `gio`, déjà
  présent.

### 7. Certification

La fonction est **hors de la configuration évaluée** (ADR 0050) et y est désactivée.

## Conséquences

- Copier un secret prend un raccourci, quelques lettres et Entrée, sans perdre son travail de
  vue. Une personne qui ne veut pas du clavier garde l'icône et la fenêtre habituelle.
- **Une fausse fenêtre peut imiter la petite fenêtre verrouillée** et demander le mot de passe
  maître. Un logiciel du même compte peut déjà le faire avec la grande ; une fenêtre qui
  surgit rend l'imitation plus crédible. Ce n'est pas empêché. Un déverrouillage par le
  matériel évite de taper ce mot de passe.
- Un autre logiciel peut prendre le raccourci avant Hirzla, ou le recevoir aussi. La
  vérification du § 1 le montre au réglage, pas ensuite.
- Une copie survit au masquage de la petite fenêtre, jusqu'à son délai. C'est nécessaire pour
  coller, et c'est déjà le cas quand on passe à une autre application sans fermer Hirzla.
- Des titres de secrets peuvent être vus pendant un partage d'écran, dès la première lettre.
- Hirzla doit tourner. Le lancement à l'ouverture de session n'existe pas et demande une
  décision à part.
- Une version antérieure de l'application ne connaît pas le nouveau réglage : elle refuse le
  fichier de préférences et reprend les valeurs par défaut.

### Tests attendus

- Combinaisons refusées et acceptées ; fichier de préférences abîmé ou hors limites ;
  raccourci retiré à la désactivation et à « Quitter ».
- Copier depuis la petite fenêtre : la copie est encore là après le masquage, puis disparaît au
  délai et au verrouillage. Fermer la grande fenêtre l'efface toujours.
- Rien d'affiché avant la première lettre ; aucune valeur secrète dans la page ; texte cherché
  absent après masquage.
- Raccourci pendant une modification non enregistrée : rien n'est perdu.
- Verrouillé, déverrouillage matériel en cours, plusieurs coffres, noyau absent.
- `global-hotkey` absent du graphe de `hirzla-core` ; aucune permission de Tauri ajoutée à la
  vue web.
- Essais réels avant livraison : retour du focus à l'application précédente, application en
  plein écran, plusieurs écrans et bureaux, clavier français, Windows et macOS sans
  autorisation « Accessibilité », bascule de langue `Alt + Maj` de Windows.

### Documents à mettre à jour avec le code

`docs/modele-de-menace.md` (imitation de la fenêtre), `docs/cible-de-securite.md` (fonction
désactivée), `docs/api-locale.md` (ce que fait le masquage), pages « Raccourcis » et « Zone de
notification » du site.

## Décisions du mainteneur (2026-12-25)

1. **Activation** : désactivé, et proposé une fois à l'ouverture de Hirzla, avec la touche
   affichée et le moyen de l'essayer. Activé d'office, il prendrait sans prévenir une
   combinaison peut-être déjà utilisée par une autre application de l'entreprise.
2. **Dépendance `global-hotkey`** admise, avec son `unsafe`, dans l'application de poste
   seulement.
3. **La copie survit au masquage de la petite fenêtre**, jusqu'au délai habituel.

## Précisions du code (HIR-91, à accorder par les deux mainteneurs)

- **Deux commandes propres à Hirzla s'ajoutent à la capacité de la vue web.** `quick_watch` dit
  à la page que le raccourci est arrivé et quel format a la fenêtre. `quick_window` masque la
  petite fenêtre ou lui rend son grand format ; elle est sans effet sur la grande fenêtre. Sans
  elles, la page aurait eu besoin des permissions de fenêtre de Tauri, bien plus larges.
- Le petit format mesure 800 × 492. L'application le dit à la page, qui ne le devine pas à sa
  largeur : un texte agrandi par le système rend la grande fenêtre aussi étroite.
- Quand le raccourci est actif, la fenêtre prend ce format dès sa fermeture, et sa page est
  rechargée ainsi : la petite fenêtre n'a jamais contenu la liste des secrets.
- Une connexion sans mot de passe et une clé d'accès n'ont rien à copier ici : la fenêtre reste
  et le dit, plutôt que de copier un autre champ.
- Sans zone de notification, le raccourci ramène seulement la grande fenêtre au premier plan.
- **Grande fenêtre ouverte ailleurs** : la première version la ramenait au premier plan. Sur un
  Mac où elle était en plein écran sur un autre bureau, le raccourci changeait de bureau au lieu
  d'ouvrir la petite fenêtre. Le mainteneur a demandé le 2026-12-25 que la petite fenêtre
  s'ouvre toujours quand une autre application est au premier plan.
- Seule la page sait si une saisie est en cours : l'application le lui demande par `quick_watch`,
  et elle répond par `quick_window`. Sans réponse en 0,4 s, la grande fenêtre revient au premier
  plan. La réponse ne contient aucun texte saisi.
- Une fenêtre en plein écran le quitte avant d'être masquée ou réduite, ce qui prend environ une
  seconde sous macOS : le système arrête une application qui change le cadre de sa fenêtre avant
  la fin. Si elle ne le quitte pas, elle reste comme elle est.
- Sous macOS, quand le raccourci est actif, **Hirzla quitte le Dock dès que sa grande fenêtre est
  fermée** et y revient avec elle ; l'icône de la barre des menus reste. Sans cela, macOS quitte
  l'application en plein écran pour montrer la petite fenêtre sur un autre bureau.
- **Remplir** : l'application retient la fenêtre qui a le clavier au moment du raccourci, avant de
  montrer la sienne. Elle n'en garde que ce que l'avertissement affiche, et l'oublie au masquage.
  La page attend que les touches de modification soient relâchées, sans quoi les caractères tapés
  seraient des commandes dans l'autre application. En cas de refus, la petite fenêtre revient et le
  dit.
- « Fonctionne » reste affiché jusqu'à la fermeture de la page ; ce n'est pas enregistré.

**Essayé sur un Mac le 2026-12-25**, avec un coffre jetable et des touches simulées : ouverture
en moins de 0,2 s, déverrouillage, recherche, Échap, second appui et perte du focus ; le clavier
revient à l'application précédente, y compris en plein écran ; « Ouvrir Hirzla » rend à la
fenêtre sa place et sa taille. Grande fenêtre ouverte derrière une autre application, en plein
écran sur un autre bureau, ou fermée depuis le plein écran : la petite s'ouvre en 0,2 à 0,6 s sur
le bureau où l'on travaille. Le retour à la grande pendant une saisie est vérifié dans la page,
pas avec de vraies fenêtres. **Restent à essayer** : coller après une copie, plusieurs écrans,
Touch ID et clé de sécurité dans ce format, un Mac sans l'autorisation « Accessibilité », Windows
et Linux.

## Alternatives écartées

- **Ouvrir l'application entière** : plus simple, mais elle recouvre le travail en cours pour
  un seul mot de passe. Écarté par le mainteneur.
- **Une deuxième fenêtre dédiée** : une vue web de plus à enfermer et à évaluer, déjà écartée
  par l'ADR 0071.
- **Le greffon `global-shortcut` de Tauri** : même bibliothèque, avec en plus des commandes
  exposées à la vue web.
- **⌘ ⇧ Espace ou Ctrl + Maj + Espace** : raccourci par défaut de
  [1Password](https://1password.com/blog/navigate-1password-quick-access), que des personnes
  peuvent garder pendant leur migration.
- **⌥ Espace** : raccourci par défaut de Raycast.
- **`Alt + Maj + H`** : celui de l'extension. Pris au niveau du système, il ne parviendrait
  plus au navigateur.
- **Taper dès Entrée, à la place de la copie** : demande l'autorisation « Accessibilité » sous
  macOS et peut écrire dans la mauvaise fenêtre. La copie reste l'action principale ; « Remplir »
  suit l'ADR 0072.
- **Remplir sans avertissement dans un navigateur** : Hirzla connaît l'application, pas le site.
  L'extension, elle, vérifie l'adresse (ADR 0026) et reste la voie conseillée.
- **Montrer les favoris ou les secrets récents à l'ouverture** : affiche des titres avant tout
  geste ; les « récents » garderaient en plus une trace d'usage.
