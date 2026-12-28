# ADR 0072 — Saisie automatique dans les applications du poste

- Statut : accepté (2026-11-17, décision de Max)
- Date : 2026-11-16

## Contexte

Hirzla remplit un formulaire web sur clic dans la fenêtre de l'extension (ADR 0026). Hors du
navigateur, la seule voie est le presse-papiers. Un client lourd, un terminal, une fenêtre de
connexion RDP ou une invite d'élévation ne reçoivent donc un secret que par copier-coller,
ce qui l'expose à tout processus qui lit le presse-papiers pendant le délai d'effacement.

Décision de produit du 2026-11-16 : la saisie automatique dans les applications est retenue
**pour tout type d'élément**, avec un message d'avertissement et une case « Ne plus
m'avertir », tenue **par application**.

Ce qui force un ADR :

- injecter des frappes demande des appels système (`SendInput`, `CGEventPost`, XTEST), donc
  de l'`unsafe`, permis seulement dans `hirzla-keystore` (règle 6) ;
- un secret quitte le produit vers une fenêtre que Hirzla ne contrôle pas ;
- la case « Ne plus m'avertir » supprime un contrôle : il faut dire où elle est gardée et ce
  qui identifie une application.

## Décision

**Le processus Rust de l'application de poste tape le champ demandé dans la fenêtre qui avait
le premier plan, par une fonction de `hirzla-keystore`, après un avertissement qui nomme
l'application cible. La vue web ne voit jamais la valeur.**

### 1. Qui tape

- Le noyau n'a pas toujours de session graphique (ADR 0033) : c'est `hirzla-desktop` qui tape.
  Il lit le champ par `Read`, comme pour la copie (ADR 0024, décision 2), dans un type
  `secrecy`, et le remet à `hirzla_keystore::platform::type_text`. Le tampon UTF-16 ou UCS-4
  intermédiaire est effacé (`zeroize`) dès la dernière frappe envoyée.
- Chaque bloc `unsafe` est dans `hirzla-keystore` avec son commentaire `// SAFETY:`.
- Aucune crate nouvelle si possible : `windows-sys` (fonctionnalité
  `Win32_UI_Input_KeyboardAndMouse` à ajouter), les cadres CoreGraphics déjà liés sous macOS,
  et `libX11`/`libXtst` chargées à l'exécution sous Linux. Toute crate qui s'avérerait
  nécessaire est justifiée dans la description du changement.

### 2. Plates-formes

| Système | Frappe | Fenêtre cible | Limites |
| --- | --- | --- | --- |
| Windows | `SendInput`, `KEYEVENTF_UNICODE` | `GetForegroundWindow`, chemin de l'exécutable | Une fenêtre élevée refuse l'entrée d'un processus non élevé : échec annoncé, pas de contournement |
| macOS (remplacé par le § 9) | `CGEventPost` avec chaîne Unicode | `CGWindowListCopyWindowInfo` (PID, nom du propriétaire) | Demande l'autorisation « Accessibilité » ; la saisie sécurisée d'une autre application bloque l'envoi |
| Linux X11 | XTEST | `_NET_ACTIVE_WINDOW`, `_NET_WM_PID` | Le PID est déclaré par l'application, donc indicatif |
| Linux Wayland | non pris en charge | | Pas d'interface portable ; l'entrée du menu est masquée, la copie reste |

### 3. Parcours

1. Dans Hirzla, sur un secret : « Saisir dans une application », puis le champ (identifiant,
   mot de passe, identifiant puis Tab puis mot de passe, code à usage unique, note).
2. Hirzla se masque ; la fenêtre précédente reprend le premier plan. Hirzla relève son
   identité (chemin de l'exécutable et titre).
3. Avertissement, dans une petite fenêtre de Hirzla : « Hirzla va saisir *le mot de passe* de
   *Titre* dans *Nom de l'application*. » avec « Saisir », « Annuler » et la case « Ne plus
   m'avertir pour cette application ».
4. Juste avant la première frappe, Hirzla relit la fenêtre au premier plan. **Si ce n'est plus
   la même, rien n'est tapé** et l'utilisateur en est informé.
5. Frappe à cadence fixe. **Jamais de touche Entrée** : l'utilisateur valide lui-même.

Pas de raccourci clavier global dans ce lot : le parcours part toujours de Hirzla.

### 4. Types de secret

Tous les champs lisibles par `Read` : identifiant, mot de passe, note, mot de passe d'une
connexion SSH ou RDP. Le code à usage unique dépend d'une opération du noyau qui n'existe pas
encore (lot séparé). **La clé privée SSH n'est jamais tapée** : son champ n'est lisible par
aucune opération (ADR 0067).

### 5. « Ne plus m'avertir »

- La case vaut pour **une application sur ce poste**, identifiée par le chemin canonique de
  son exécutable (sous macOS, l'identifiant du paquet quand il existe).
- Elle ne supprime que l'étape 3. La vérification de l'étape 4 reste, toujours.
- La liste est gardée dans le fichier de préférences local de l'application (ADR 0071), hors
  du coffre : un chemin d'exécutable n'a de sens que sur un poste, et le coffre ne change pas
  de format. Les réglages affichent la liste et permettent d'en retirer une application ou de
  tout réinitialiser.
- Les terminaux et consoles gardent toujours l'avertissement, case indisponible : un secret
  tapé dans un terminal peut finir dans un historique de commandes.

### 6. Journal

La lecture du champ est journalisée par `Read` comme aujourd'hui. L'application ajoute un
événement `auto_type` par une opération `Note` de l'API locale (version 8, code 132, plage de
l'ADR 0071 ; 130 et 131 sont pris par `ShowApp` et `AppPoll`) qui porte l'identifiant du secret, le champ et le nom de l'exécutable cible,
jamais la valeur.

### 7. Hors périmètre

- Ouvrir la session SSH ou RDP (lancer le client, agent SSH tenu par le noyau) : ADR suivant.
- Raccourci global, saisie depuis l'extension, saisie sous Wayland.

### 8. Précisions apportées au codage (2026-11-17)

Le premier lot de code s'écarte du texte ci-dessus sur ces points, qui font foi :

- **macOS n'est pas pris en charge dans ce lot** : `CGEventPost` et l'autorisation
  « Accessibilité » n'ont pu être ni compilés ni essayés. L'entrée du menu y est masquée,
  comme sous Wayland.
- **Linux X11 passe par la crate `x11rb`** (0.13.2, déjà dans le graphe par le
  presse-papiers), en Rust sûr, au lieu de `libX11`/`libXtst` chargées à l'exécution : aucun
  `unsafe` pour ce système. Un caractère est lié à un code de touche libre le temps de sa
  frappe, puis délié ; il transite donc par la table de clavier du serveur X, visible des
  autres clients X, comme toute frappe sous X11.
- **Le journal du noyau ne reçoit que des mots fixes** : son catalogue est fermé et interdit
  identifiant de secret et texte venu d'un client (`docs/api-locale.md` § 8). L'opération
  s'appelle `AutoTyped` (132) et porte la nature du champ et « terminal ou application ».
  La ligne est `event=auto_type what=… target=…`. Ni l'identifiant du secret ni le nom de
  l'exécutable n'y figurent, contrairement au § 6.
- **L'avertissement s'affiche dans la fenêtre principale**, pas dans une petite fenêtre à
  part, et Hirzla se met en retrait en **réduisant** sa fenêtre plutôt qu'en la masquant :
  elle reste accessible sans zone de notification.
- **Un champ qui contient un retour à la ligne est refusé en entier** (une note de plusieurs
  lignes) : le taper enverrait Entrée.
- **Le titre de la fenêtre cible n'entre pas dans l'identité** retenue pour « Ne plus
  m'avertir » : seul le chemin de l'exécutable compte. Une application dont le chemin est
  inconnu est toujours annoncée.

### 9. macOS, navigateurs et recherche rapide (HIR-95, 2026-12-25)

Demandé par Hadrien le 2026-12-25, **à accorder par Max avant la fusion**. Ces points remplacent
le premier du § 8 et complètent les § 3, § 5 et § 7.

- **macOS est pris en charge, en écrivant dans les champs** par le service d'accessibilité
  (`AXValue`), pas en envoyant des touches. Une valeur va donc à un champ désigné : ni une autre
  fenêtre ni ce qui observe le clavier ne la reçoit. L'application cible, elle, la voit.
- **Un mot de passe ne va que dans un champ de mot de passe** (`AXSecureTextField`). Seul, il va
  dans le champ qui a le curseur. Avec l'identifiant, il va dans le premier champ de mot de passe
  qui suit ; si le curseur est déjà dans le mot de passe, l'identifiant va dans le champ juste
  avant. Les champs sont cherchés dans la même page ou le même cadre, et tous trouvés avant la
  première écriture. S'il en manque un, rien n'est écrit et le refus le dit.
- **Firefox et ses dérivés (Zen) disent seulement que le curseur est dans la page**, pas dans quel
  champ. Hirzla n'écrit alors que sans doute possible : un seul champ de mot de passe dans la
  page, et l'identifiant dans le champ juste avant. Une page d'inscription ou de changement de
  mot de passe est donc refusée.
- Après l'écriture, Hirzla compare le **nombre** de caractères du champ, jamais son texte.
- Un navigateur ne décrit ses pages que s'il croit une aide technique présente
  (`AXEnhancedUserInterface`). Hirzla le lui signale le temps de l'écriture, puis revient à
  l'état d'avant.
- **Des touches (événements Quartz) seulement sans champ à remplir.** Un terminal les reçoit
  toutes. Une autre application ne reçoit un mot de passe par touches que seul, et si le curseur
  est dans un champ de mot de passe reconnu ; sinon rien n'est saisi. Une application qui
  dessine tout elle-même (bureau à distance) demande donc de copier le mot de passe.
- **Les touches sont livrées à la seule application visée** (`CGEventPostToPid`), pas à celle qui
  a le clavier. Hirzla s'arrête aussi si la fenêtre change, si le système nomme une autre
  application comme ayant le clavier ou, pour un champ de mot de passe, si le curseur l'a quitté
  (vérifié à chaque caractère). Dans un terminal, Hirzla ne sait pas quelle commande lit la
  saisie. macOS peut refuser les touches : Hirzla le demande avant
  (`CGPreflightPostEventAccess`) et dit que rien n'a été saisi.
- **La cible est connue sans autorisation** : l'application active (`NSWorkspace`) et sa fenêtre de
  devant. Le titre de la fenêtre ne s'affiche qu'une fois l'autorisation donnée.
- **L'autorisation se demande pour une application à la fois** à partir de macOS 27.3
  (`kAXTrustedCheckOptionTargetBundleIdentifier`, cherchée à l'exécution). Avant, ou pour un
  programme sans identifiant, elle vaut pour toutes. L'utilisateur peut aussi l'étendre lui-même
  dans les réglages. Elle est large : macOS laisse alors Hirzla commander ces applications, pas
  seulement y écrire. Hirzla ne s'en sert que pour ce qui est décrit ici.
- La vue web gagne une commande, `auto_type_permission`, qui fait poser la question du système
  pour l'application trouvée et ouvre la page des réglages où l'accord se donne, à une adresse
  écrite dans le code. Elle ne peut pas y répondre.
- **La question seule ne suffit pas** (essai du 2026-12-26, journal de macOS 27.3). macOS se tait
  après un refus récent. Il a aussi écarté la demande limitée à une application (« notEntitled »),
  sans doute parce que la version d'essai n'a pas de signature de développeur. L'accord vaut alors
  pour toutes les applications, et le parcours le dit. Depuis la 27.3, la rubrique s'appelle
  « Ignorer les protections du système et des apps », avant « Accessibilité ».
- macOS lie l'accord à la signature. Une version d'essai, signée sans certificat, le perd donc à
  chaque installation.
- Sous macOS, Hirzla se met en retrait en se **masquant** : réduire sa fenêtre ne rend pas le
  clavier à l'application précédente.
- **Un navigateur est toujours annoncé**, sur tous les systèmes, case « Ne plus m'avertir »
  indisponible, comme un terminal. Hirzla connaît l'application, pas le site : une fausse page
  recevrait le mot de passe. L'avertissement demande de vérifier l'adresse. Un navigateur déjà
  dans la liste « Ne plus m'avertir » n'y compte plus.
- Les navigateurs et les terminaux sont reconnus à leur nom, dans une liste du code. **Un
  programme absent de cette liste est traité comme une application ordinaire.**
- **La recherche rapide propose « Remplir »** (ADR 0105 § 3) : la cible est la fenêtre qui avait
  le clavier au moment du raccourci. L'avertissement y permet aussi de choisir ce qui est tapé.

**Essayé sur un Mac le 2026-12-25** (macOS 27.3, programme d'essai qui appelle ce code, valeurs
jetables) :

- Chrome et Zen (dérivé de Firefox) : identifiant et mot de passe dans leurs champs, sans aucune
  touche, en 2 à 3 secondes ;
- Chrome, page sans champ de mot de passe : refus, rien d'écrit ;
- Terminal : texte reçu à l'identique ;
- écran verrouillé : rien d'écrit, la cible était la fenêtre de verrouillage.

**Restent à essayer** : le parcours complet dans Hirzla, Safari, une application ordinaire, un Mac où
l'autorisation n'est pas encore donnée, un macOS antérieur à 27.3, Windows et Linux.

## Conséquences

- Un secret tapé est visible de tout ce qui observe le clavier ou la fenêtre cible, comme une
  frappe manuelle ; il n'est plus dans le presse-papiers. La cible de sécurité doit dire que
  Hirzla ne protège pas le secret après sa remise à une autre application.
- L'identité de la cible est un indice, pas une preuve : un programme peut porter le nom d'un
  autre. L'avertissement affiche le chemin complet au survol et les réglages aussi.
- **Configuration évaluée CSPN (ADR 0050)** : proposition, la fonction est désactivable par un
  réglage et reste hors de la configuration évaluée.
- Sous macOS, l'autorisation d'agir sur une autre application est accordée à `hirzla-desktop` :
  le parcours explique pourquoi avant que le système la demande.
- Surface `unsafe` de `hirzla-keystore` plus large : une fonction par système, testée par des
  essais manuels documentés (aucun bureau en CI) et des tests unitaires de l'encodage.
- Tests négatifs : cible changée entre l'accord et la frappe ; cible inconnue ; Wayland ;
  champ illisible ; liste « Ne plus m'avertir » corrompue (alors ignorée, on avertit).

## Alternatives écartées

- **Le noyau tape** : il n'a pas toujours de session graphique, et il recevrait des droits
  d'entrée qu'il n'a pas aujourd'hui.
- **La vue web lit le secret et l'application tape** : chaîne JavaScript ineffaçable.
- **Crates `enigo` ou `rdev`** : dépendances larges, avec `unsafe`, pour trois appels ; l'une
  installe aussi des écoutes clavier dont nous ne voulons pas.
- **« Ne plus m'avertir » global** : une seule case supprimerait le contrôle pour toute
  application, y compris celle qu'on n'a jamais vue.
- **Liste gardée dans le coffre** : changement de format pour des chemins propres à un poste.
  À reprendre si l'on veut que la liste soit protégée en intégrité.
- **Entrée envoyée automatiquement** : valide un formulaire dans une fenêtre que
  l'utilisateur n'a pas regardée.
- **Coller par le presse-papiers puis Ctrl+V** : garde l'exposition que l'on veut éviter.
