# Extension navigateur

Extension Firefox et Chromium (Chrome, Edge, Brave…), Manifest V3, reliée au noyau par
messagerie native. Elle remplit un identifiant **seulement** sur le domaine exact enregistré
avec lui, **seulement** dans le document principal de la page, **seulement** quand vous le
demandez. Elle ne stocke aucun secret et aucune clé. Décisions : ADR 0026 (architecture et
vérification de l'origine), ADR 0027 (encodage JSON de l'hôte), ADR 0079 (clés d'accès),
ADR 0104 (signal dans les pages), ADR 0110 (raccourcis clavier) et ADR 0111 (proposer
d'enregistrer).

```text
page web ─(rien, tant que les modes facultatifs sont désactivés)─ extension
                                                     │ clic dans la fenêtre Hirzla
                                                     │ (activeTab, scripting)
extension ─ messagerie native (JSON) ─ hirzla-native-host ─ API locale v2 (CBOR) ─ hirzla-core
                                        profil « navigateur »                       coffre, clés
```

| Élément | Chemin | Rôle | Ce qu'il voit |
| --- | --- | --- | --- |
| Extension | `apps/extension/src` | Fenêtre (popup), injection dans la page à la demande | L'origine de l'onglet ; la liste des identifiants de cette origine (titre, nom d'utilisateur, autres identifiants du même secret et leur étiquette) ; le mot de passe choisi, le temps de le remettre à la page |
| Hôte natif | `apps/native-host` (`hirzla-native-host`) | Traduit le JSON en requêtes de l'API locale | La même chose, le temps d'une requête ; aucune clé, aucun état, aucun journal |
| Noyau | `crates/hirzla-core` | Décide : origine `https` exacte, profil navigateur | Tout le coffre |

## Utilisation

1. Ouvrez le coffre avec l'application ou `hirzla unlock`. L'extension ne l'ouvre pas : le mot
   de passe maître ne passe jamais par le navigateur.
2. Sur la page de connexion, cliquez sur l'icône Hirzla (ou `Alt+Maj+H`). La fenêtre affiche
   l'origine exacte de la page et les identifiants enregistrés pour elle.
3. Cliquez sur un identifiant : il est rempli dans les champs visibles du document principal.
   Au clavier : flèches pour choisir, Entrée pour remplir ; tapez quelques lettres pour chercher
   dans les identifiants de ce site.
4. **Enregistrer l'identifiant saisi** (`Alt+E`) : après avoir tapé un identifiant dans la page, propose
   de l'enregistrer pour cette origine (titre et nom d'utilisateur modifiables, confirmation).
   Un identifiant existant n'est pas remplacé : modifiez-le dans l'application.
5. **Générer un mot de passe** (`Alt+G`) : mot de passe tiré par le noyau ; **Utiliser sur cette page** le place dans
   les champs « nouveau mot de passe » visibles (et leur confirmation), puis propose de
   l'enregistrer.
6. **Clés d'accès** (`Alt+K`) : active ou désactive ce mode ; le navigateur demande alors son
   autorisation.
7. **Signal dans les pages** (`Alt+S`) : active ou désactive l'étiquette « Utiliser Hirzla »
   près des champs de connexion (voir plus bas).
8. **Proposer d'enregistrer** (`Alt+P`) : active ou désactive la proposition après une connexion
   (voir plus bas).
9. **Verrouiller** (`Alt+L`) verrouille le coffre pour tous les clients.

Trois raccourcis marchent depuis la page, sans ouvrir la fenêtre d'abord (ADR 0110) :

| Raccourci | Effet |
| --- | --- |
| `Alt+Maj+H` | Ouvre la fenêtre |
| `Alt+Maj+F` | Remplit la page si un seul identifiant est enregistré pour ce site ; sinon ouvre la fenêtre pour choisir |
| `Alt+Maj+G` | Ouvre la fenêtre sur le générateur |

Ils se changent dans `chrome://extensions/shortcuts` (Chrome, Edge, Brave) ou `about:addons`, roue
dentée (Firefox). Les deux derniers demandent Chrome 127 ou plus récent.

## Règles de remplissage

Un remplissage n'a lieu que si **toutes** ces conditions tiennent ; sinon il est refusé et la
fenêtre dit pourquoi.

| Règle | Où elle est vérifiée |
| --- | --- |
| Geste de l'utilisateur : un clic dans la fenêtre de l'extension, interface du navigateur qu'aucune page ne peut dessiner ni cliquer, ou le raccourci « remplir », que seul le navigateur reçoit | Extension (le signal, s'il est activé, ouvre seulement cette fenêtre : voir plus bas) |
| La page est servie en `https` | Extension, hôte, noyau |
| L'hôte de la page est **exactement** un hôte enregistré avec le secret (ni sous-domaine, ni domaine parent, ni « www. », ni ressemblance ; forme ASCII IDNA) | Noyau (`Match`, `Fill`, `docs/api-locale.md` § 6.1) |
| L'origine est celle de l'onglet, lue dans le navigateur (`tabs`), jamais dans la page ; elle est relue juste avant chaque injection | Extension |
| Injection dans le cadre principal seulement (`frameIds: [0]`) ; la page confirme être le document de premier niveau de cette origine | Extension, puis la fonction injectée |
| Aucun cadre n'est rempli, même de la même origine | Extension (la fonction injectée ne parcourt que le document principal) |
| Le champ de mot de passe est visible : affiché, `visibility: visible`, opacité cumulée ≥ 0,5, au moins 8 × 8 px, dans la page, non rogné (`clip`, `clip-path`), au premier plan en son centre (seule son étiquette peut le recouvrir), actif et modifiable | Fonction injectée |
| Secret à plusieurs identifiants (ADR 0107) : à l'ouverture de la fenêtre, lecture du **type** du champ d'identifiant (mail, téléphone), sans lire sa valeur, l'écrire ni faire défiler la page. L'identifiant proposé est affiché avant le clic, et c'est lui qui est rempli, même si la page change ensuite | Fonction injectée, fenêtre |
| Le champ d'identifiant n'est rempli que s'il est visible, dans le même formulaire, avant le mot de passe | Fonction injectée |

**Pourquoi la vérification d'origine est faite à trois endroits.** Le noyau est le seul
composant de confiance, mais il ne voit pas l'onglet : il ne peut pas savoir quelle page est
affichée. L'extension le sait par le navigateur (hypothèse H7 de la cible de sécurité : le
navigateur ne falsifie pas l'origine de la page), mais elle vit à côté du contenu web et
reste la pièce la plus exposée. Donc :

- l'**extension** lie la demande à l'onglet réel (origine lue par le navigateur, cadre 0) ;
- l'**hôte** refuse toute origine qui n'est pas une origine `https` canonique ;
- le **noyau** ne rend un mot de passe au client navigateur que pour l'origine que celui-ci
  nomme, si elle est enregistrée exactement, et refuse à ce client tout le reste (`List`,
  `Read`, `Update`, `Delete`, `Init`, `Unlock`, `Shutdown`) d'après son exécutable. Une
  extension ou un hôte compromis ne peut donc pas vider le coffre : il doit nommer chaque
  origine, une à une, et ne reçoit rien pour une origine que le coffre ne connaît pas.

## Permissions

Le manifeste (`src/manifest.json`) demande quatre permissions, rien d'autre.

| Permission | Pourquoi | Sans elle |
| --- | --- | --- |
| `activeTab` | Donne, **seulement après votre clic** sur l'icône ou le raccourci, l'accès à l'onglet actif : son adresse (pour en tirer l'origine) et le droit d'y injecter du code. Le droit tombe quand l'onglet change d'origine ou se ferme. | Il faudrait `tabs` et des permissions d'hôte sur tous les sites (`<all_urls>`), actives en permanence. |
| `scripting` | Exécuter, dans le cadre principal de cet onglet, la fonction qui vérifie les champs, remplit ou lit l'identifiant saisi (`src/lib/page.js`). | Il faudrait un script de contenu injecté dans toutes les pages, en permanence. |
| `nativeMessaging` | Parler à `hirzla-native-host`, seul chemin vers le noyau. | L'extension ne peut rien faire. |
| `storage` | Garder **quatre valeurs vrai ou faux** : signal activé, clés d'accès activées, proposition d'enregistrer activée, proposition du signal déjà faite (`src/lib/modes.js`). Ni site, ni compte, ni coffre, ni date ; un test vérifie la liste. | Les trois modes, qui ont besoin de la même permission d'hôte, ne pourraient pas être activés séparément. |

Une permission **optionnelle**, `https://*/*` (`optional_host_permissions`), n'est demandée que
si vous activez un des trois modes ci-dessous, et rendue quand tous sont
désactivés.

Volontairement absents :

- **Permissions d'hôte permanentes** (`host_permissions`, `<all_urls>`) et **scripts de
  contenu déclarés** : les trois modes désactivés, aucune page ne voit l'extension, aucune ne
  peut lui parler ni déclencher un remplissage.
- **`tabs`** : `activeTab` suffit, et seulement pour l'onglet choisi.
- **`unlimitedStorage`** : hors les quatre valeurs de `storage`, rien n'est conservé par
  l'extension, pas même une liste de sites.
- **`clipboardWrite`** : pas de presse-papiers ; le mot de passe va directement dans le champ.
- **`webRequest`**, **`webNavigation`**, **`cookies`**, **`history`**, **`notifications`**,
  **`contextMenus`**, **`alarms`**, **`identity`** : sans usage.
- **État en arrière-plan** : le script d'arrière-plan (`background.js`) ne sert que les clés
  d'accès, le signal, la proposition d'enregistrer et les raccourcis ; les trois modes désactivés,
  aucune page ne peut l'atteindre. Il ne garde rien au-delà d'une demande en cours, de l'heure du
  dernier clic sur le signal, du dernier raccourci pressé (3 s au plus) et, si ce mode est activé,
  d'un identifiant à proposer (2 minutes au plus, en mémoire).
- **`externally_connectable`**, **`web_accessible_resources`** : aucun site ni autre
  extension ne peut lui envoyer de message ni charger ses fichiers (pas de détection de
  l'extension par une page).

`commands` (`Alt+Maj+H`, `Alt+Maj+F`, `Alt+Maj+G`, modifiables dans le navigateur) n'est pas une
permission : ces raccourcis ouvrent la même fenêtre que l'icône et donnent le même `activeTab`.

**Politique de sécurité du contenu** des pages de l'extension :
`default-src 'none'; script-src 'self'; style-src 'self'; font-src 'self'; img-src 'self'; object-src 'none'; base-uri 'none'; form-action 'none'`.
Aucune ressource distante, aucun script en ligne, aucun `eval`. `font-src 'self'` ne sert
qu'aux deux polices de la charte, embarquées dans `src/fonts/` (Space Grotesk et JetBrains
Mono, licence OFL 1.1) : ce sont les fichiers de l'application de poste, et la CI vérifie
leurs empreintes (`src/fonts/SHA256SUMS`). Les textes venant d'une page,
de l'hôte ou du coffre sont posés avec `textContent`, jamais interprétés comme du HTML.

## Protocole de l'hôte

Messagerie native : chaque message est une longueur sur 32 bits (ordre natif) suivie d'un
objet JSON en UTF-8. Le navigateur lance `hirzla-native-host` pour chaque message de
l'extension (`runtime.sendNativeMessage`). L'hôte accepte au plus 64 Kio par message et
répond au plus 1 Mio (limite des navigateurs). JSON accepté : un objet plat dont les membres
sont des chaînes, des booléens ou des entiers positifs ; clé inconnue, en double, ou valeur
d'un autre type : `bad_request` (ADR 0027).

| Requête | Réponse | Requête(s) au noyau |
| --- | --- | --- |
| `{"type":"status"}` | `{"ok":true,"state":"absent"\|"locked"\|"unlocked"}` | `Status` |
| `{"type":"match","origin":O}` | `{"ok":true,"entries":[{"locker","id","title","username"?,"logins"?:[{"value","label"?}]}],"truncated":bool}` | `Match`, avec les autres identifiants (v24, `api-locale.md` § 31) ; sans eux si le noyau est plus ancien |
| `{"type":"fill","origin":O,"locker":L,"id":I,"login"?}` | `{"ok":true,"username"?,"password"}` | `Fill` ; `login` nomme un des identifiants du secret, le principal sans lui ; `not_found` si le secret ne le contient pas |
| `{"type":"save","origin":O,"password":P,"username"?,"title"?,"locker"?,"folder"?}` | `{"ok":true}` | `Create` (type mot de passe, URL = `O`, casier personnel, titre par défaut : l'hôte) ; avec `locker` (et `folder`), `CreateIn` (v19, `api-locale.md` § 28) |
| `{"type":"targets"}` | `{"ok":true,"lockers":[{"locker","name","personal","folders":[{"folder","name","parent"?}]}]}` | `SaveTargets` (v19) : casiers où le poste écrit, et leurs dossiers |
| `{"type":"generate","length"?:8..128,"symbols"?:bool}` | `{"ok":true,"password"}` | `Generate` (20 caractères, toutes classes par défaut) |
| `{"type":"lock"}` | `{"ok":true}` | `Lock` |
| `{"type":"show"}` | `{"ok":true}`, ou `no_app` si aucune application n'écoute | `ShowApp` (ADR 0071) : l'hôte ne lance aucun exécutable |

`logins` prend la place qui reste dans la réponse : un secret aux identifiants trop longs est
donné sans eux, jamais retiré de la liste.

**Plusieurs coffres** (ADR 0085, `docs/api-locale.md` § 25.11). Quand le registre des
coffres du poste est utilisé :

- tout message accepte en plus `"vault":V`, l'identifiant d'un coffre (32 chiffres
  hexadécimaux minuscules) ; coffre inconnu : `unknown_vault` ;
- `status` répond en plus `"vaults":[{"vault":V,"alias":A,"state":"absent"|"locked"|"unlocked"|"unavailable","default"?:true,"target"?:true}]` ;
  `state` est alors l'état d'ensemble, et `target` marque le coffre où `save` et
  `passkey_create` écrivent quand le message ne nomme pas de coffre ;
- chaque élément de `entries` (`match`) et de `candidates` (`passkey_candidates`) porte
  `"vault":V,"alias":A` ; l'extension renvoie ce `vault` dans `fill` et `passkey_assert` ;
- sans `vault`, `match` et `passkey_candidates` interrogent chaque coffre ouvert, `lock`
  verrouille tous les coffres, et les autres messages vont au coffre de destination.

Un coffre verrouillé n'est jamais interrogé ni déverrouillé par l'hôte. L'alias vient du
registre du poste : il est lisible sans déverrouiller.

`O` est une origine `https` canonique (`https://hôte[:port]`) ; `L` et `I` sont 32 chiffres
hexadécimaux minuscules. Refus : `{"ok":false,"error":CODE}`, où `CODE` est un code de
l'hôte (`bad_request`, `invalid_origin`, `invalid_input`, `core_not_running`,
`untrusted_core`, `core_error`, `too_large`, `no_app`, `unknown_vault`) ou le nom d'une erreur du noyau
(`docs/api-locale.md` § 7 : `locked`, `no_vault`, `not_found`, `unauthorized`…). Un refus ne
contient jamais de détail.

Les chaînes écrites par l'hôte échappent aussi `<`, `>`, `&`, U+2028 et U+2029.

## Installation

Les exécutables `hirzla-core` et `hirzla-native-host` doivent être **dans le même
répertoire** : le noyau n'accepte l'hôte qu'à côté de lui, avec le profil navigateur, et
l'hôte ne parle qu'au noyau situé à côté de lui (`docs/api-locale.md` § 3).

### 1. L'extension

- **Chromium, Chrome, Edge, Brave** : `chrome://extensions` → mode développeur → « Charger
  l'extension non empaquetée » → `apps/extension/src`. Notez l'**identifiant** affiché
  (32 lettres) : il entre dans le manifeste de l'hôte. Une extension non empaquetée a un
  identifiant dérivé de son chemin ; la version publiée aura un identifiant fixe. Chrome
  signale la clé `browser_specific_settings` (propre à Firefox) comme inconnue : sans effet.
- **Firefox** (128 ou plus) : `about:debugging` → « Ce Firefox » → « Charger un module
  complémentaire temporaire » → `apps/extension/src/manifest.json`. L'identifiant est fixe :
  `extension@hirzla.invalid`. Une installation durable demande un paquet signé
  (livraison, étape 7).

### 2. Le manifeste de l'hôte

Partez de `native-host-manifests/chromium.json` (Chromium et dérivés) ou
`native-host-manifests/firefox.json` (Firefox). Remplacez `path` par le **chemin absolu** de
`hirzla-native-host` (`hirzla-native-host.exe` sous Windows) et, pour Chromium,
`IDENTIFIANT_DE_L_EXTENSION` par l'identifiant noté. Le fichier s'appelle
`hirzla.native_host.json`. Le nom `hirzla.native_host` ne doit pas changer : c'est celui que
l'extension appelle.

**Linux** — copiez le fichier dans le répertoire du navigateur (par utilisateur ; entre
parenthèses, pour tout le poste) :

| Navigateur | Répertoire |
| --- | --- |
| Chrome | `~/.config/google-chrome/NativeMessagingHosts/` (`/etc/opt/chrome/native-messaging-hosts/`) |
| Chromium | `~/.config/chromium/NativeMessagingHosts/` (`/etc/chromium/native-messaging-hosts/`) |
| Edge | `~/.config/microsoft-edge/NativeMessagingHosts/` (`/etc/opt/edge/native-messaging-hosts/`) |
| Brave | `~/.config/BraveSoftware/Brave-Browser/NativeMessagingHosts/` |
| Firefox | `~/.mozilla/native-messaging-hosts/` (`/usr/lib/mozilla/native-messaging-hosts/` ou `/usr/lib64/mozilla/native-messaging-hosts/`) |

Un navigateur lancé avec `--user-data-dir=REP` cherche aussi dans `REP/NativeMessagingHosts/`
(c'est ce qu'utilisent les tests). Les navigateurs en **Snap** ou **Flatpak** sont isolés :
Chromium en Snap ou Flatpak ne peut pas lancer d'hôte natif ; Firefox en Snap passe, selon
les versions, par le portail XDG (`webextensions`), qui demande votre accord au premier
lancement. Préférez un
navigateur installé par le paquet du système.

**macOS** :

| Navigateur | Répertoire (par utilisateur ; pour tout le poste) |
| --- | --- |
| Chrome | `~/Library/Application Support/Google/Chrome/NativeMessagingHosts/` ; `/Library/Google/Chrome/NativeMessagingHosts/` |
| Chromium | `~/Library/Application Support/Chromium/NativeMessagingHosts/` ; `/Library/Application Support/Chromium/NativeMessagingHosts/` |
| Edge | `~/Library/Application Support/Microsoft Edge/NativeMessagingHosts/` ; `/Library/Microsoft/Edge/NativeMessagingHosts/` |
| Brave | `~/Library/Application Support/BraveSoftware/Brave-Browser/NativeMessagingHosts/` |
| Firefox | `~/Library/Application Support/Mozilla/NativeMessagingHosts/` ; `/Library/Application Support/Mozilla/NativeMessagingHosts/` |

**Windows** — placez le fichier où vous voulez (par exemple à côté de
`hirzla-native-host.exe` ; `path` peut alors être relatif au manifeste), puis créez la clé de
registre dont la **valeur par défaut** est le chemin complet du manifeste. Par utilisateur
sous `HKEY_CURRENT_USER`, pour tout le poste sous `HKEY_LOCAL_MACHINE` :

| Navigateur | Clé |
| --- | --- |
| Chrome | `HKCU\Software\Google\Chrome\NativeMessagingHosts\hirzla.native_host` |
| Chromium | `HKCU\Software\Chromium\NativeMessagingHosts\hirzla.native_host` |
| Edge | `HKCU\Software\Microsoft\Edge\NativeMessagingHosts\hirzla.native_host` |
| Brave | `HKCU\Software\BraveSoftware\Brave-Browser\NativeMessagingHosts\hirzla.native_host` |
| Firefox | `HKCU\Software\Mozilla\NativeMessagingHosts\hirzla.native_host` |

```bat
reg add "HKCU\Software\Google\Chrome\NativeMessagingHosts\hirzla.native_host" /ve /t REG_SZ /d "C:\Program Files\Hirzla\hirzla.native_host.json" /f
```

Sous Windows 64 bits, les navigateurs consultent les deux vues du registre (64 et 32 bits,
`WOW6432Node`) : une clé dans l'une suffit. L'installateur de l'étape 7 écrira ces clés et fichiers ; d'ici là,
l'installation est manuelle.

### 3. Vérifier

Ouvrez le coffre (`hirzla unlock`), allez sur une page `https` dont l'identifiant est
enregistré avec son URL (`hirzla set NOM --url https://…`), cliquez sur l'icône Hirzla.
« L'hôte Hirzla n'est pas installé » : le manifeste n'est pas trouvé, ou l'identifiant de
l'extension ne correspond pas. « Le noyau n'est pas démarré » : `hirzla unlock` le démarre.
« Accès refusé » côté noyau (`unauthorized`) : l'hôte n'est pas à côté du noyau.

## Langues

L'extension parle la langue du navigateur (ADR 0096) : français, anglais, espagnol, italien ou
allemand ; l'anglais pour toute autre langue (`default_locale`). Les textes sont dans
`src/_locales/<langue>/messages.json` (format WebExtension, lu par `i18n.getMessage`), le
vocabulaire dans `docs/lexique-traduction.md`. Les pages posent leurs textes par les attributs
`data-i18n`, `data-i18n-aria-label` et `data-i18n-title` (`src/lib/i18n.js`), toujours comme
texte. Un nombre choisit entre `cle_one` et `cle_other` (`Intl.PluralRules`). Les codes d'erreur,
les messages de l'hôte et les origines ne changent pas. Les exceptions renvoyées au site par les
clés d'accès (`DOMException`) restent en anglais, comme celles du navigateur : le script tourne
dans la page, sans les catalogues.

`tests/unit/i18n.test.js` refuse une clé absente ou en trop dans une langue, des paramètres
différents du français, une clé utilisée mais absente, une clé jamais utilisée et un texte
français resté dans le code ou les pages.

## Tests

```sh
cd apps/extension
npm test                       # unités (node --test) : origine, décisions, catalogues
cargo build -p hirzla-core -p hirzla-cli -p hirzla-native-host
npm ci && npx playwright install chromium
npm run test:e2e               # Chromium réel (en français), hôte réel, noyau réel
```

Côté Rust : `cargo test -p hirzla-native-host` (JSON, traduction, refus ; bout en bout contre
un vrai noyau) et `cargo test -p hirzla-core` (`Match`, `Fill`, profil navigateur).

Les tests de bout en bout chargent l'extension dans Chromium (Playwright, nouveau mode sans
interface), installent le manifeste de l'hôte dans le profil de test, démarrent un vrai
`hirzla-core` avec un coffre créé par `hirzla`, et servent les pages de `tests/pages/` sous des
origines fictives `*.test`. Chacun de ces cas **refuse** le remplissage et laisse les champs
vides :

| Cas | Page | Refus |
| --- | --- | --- |
| Domaine ressemblant : trait d'union, lettre, homographe IDN (`bаnk.test` cyrillique), nom enregistré en sous-domaine d'un autre | `login.html` sous `bank-test.test`, `banq.test`, `xn--bnk-6cd.test`, `bank.test.evil.test` | Liste vide ; `Fill` forcé : `not_found` (noyau) |
| Sous-domaine, domaine parent | `login.bank.test`, `test` | Idem |
| `http` | `http://bank.test/login` | `unsupported_page` (extension), `invalid_origin` (hôte) |
| Cadre tiers : page tierce qui encadre la vraie page de connexion | `evil-embeds-bank.html` | Aucun identifiant pour l'origine ; rien dans le cadre |
| Cadre tiers : page enregistrée dont le champ est dans un cadre d'une autre origine | `bank-embeds-evil.html` | `no_field` ; rien dans le cadre |
| Champ caché : `display`, `visibility`, opacité nulle ou faible, hors page, 1 px, `clip-path`, parent masqué ou transparent, recouvert | `hidden.html` (10 variantes) | `hidden` |
| Leurres cachés autour d'un formulaire visible | `decoy.html` | Seuls les champs visibles sont remplis |

S'y ajoutent : remplissage réussi sur l'origine exacte, générateur puis proposition
d'enregistrement (une seule fois), refus des opérations hors profil, coffre verrouillé, et
l'absence de secret et de site visité dans le journal du noyau.

**Ce qui n'a pas pu tourner** : Firefox. Playwright ne charge pas d'extension dans Firefox et
aucun Firefox n'est installé dans l'environnement de test. Le code n'utilise que des API
communes aux deux (`activeTab`, `scripting.executeScript` avec `func` et `args`,
`runtime.sendNativeMessage`, `tabs.query`/`tabs.get`), via `browser` s'il existe, `chrome`
sinon ; à vérifier à la main avec `about:debugging` avant la livraison. Le geste de
l'utilisateur (clic sur l'icône, qui accorde `activeTab`) ne peut pas être simulé : les tests
donnent à la copie de test des permissions d'hôte et appellent les mêmes
fonctions que la fenêtre (`src/lib/actions.js`).

Le signal a ses propres cas : quels champs, champs cachés, `http`, cadres, clic fabriqué par la
page, double clic et Entrée maintenu, même étiquette avec et sans compte et coffre verrouillé.
Ils ouvrent la vraie fenêtre de Chromium. Les raccourcis aussi : un seul compte, plusieurs comptes,
générateur, demande déjà servie ou d'un autre onglet. L'appui sur la touche est simulé dans le script
d'arrière-plan, il reste à essayer à la main. Firefox n'est couvert par aucun test automatique.

## Limites connues

- Pas de remplissage dans un cadre, même de la même origine, ni dans un *shadow DOM*.
- Pas de remplissage d'un site en `http`, ni de distinction par port : l'index du coffre ne
  garde que l'hôte (`docs/api-locale.md` § 13).
- L'enregistrement ne se propose de lui-même que dans le mode « Proposer d'enregistrer », et
  seulement pour un formulaire envoyé avec l'événement `submit`.
- Pas de mise à jour d'un mot de passe existant depuis l'extension (application ou CLI).
- Le mot de passe rempli passe par le processus de la page, comme pour tout gestionnaire :
  une page de l'origine enregistrée peut le lire ; c'est le site auquel il appartient.
- En JavaScript, une chaîne ne peut pas être effacée : le mot de passe reçu de l'hôte reste
  en mémoire de la fenêtre de l'extension jusqu'à sa fermeture (qui suit le remplissage).

## Clés d'accès (ADR 0079)

Désactivées par défaut. **Activer** dans la fenêtre Hirzla (section « Clés d'accès ») :

1. le navigateur demande l'accès aux sites `https` (`https://*/*`) ;
2. l'extension enregistre deux scripts, dans le cadre principal seulement :
   `passkey-page.js` (monde de la page) remplace `navigator.credentials.create` et `get`
   pour les demandes `publicKey`, `passkey-relay.js` (monde isolé) relaie vers
   `background.js`. Les onglets `https` déjà ouverts les reçoivent aussi
   (`scripting.executeScript`), une seule fois par page. Si la demande du navigateur ferme
   la fenêtre Hirzla, `background.js` enregistre les scripts dès que l'accès est accordé
   (`permissions.onAdded`) ;
3. à chaque création ou connexion, une fenêtre de Hirzla (`passkey.html`) montre le site, tel
   que le navigateur le donne, et le ou les comptes ; rien n'est demandé au noyau avant un
   clic. « Utiliser un autre appareil » ferme cette fenêtre, attend que la page ait repris le
   focus (sans lui, le navigateur refuse la demande), puis rend la main à
   l'authentificateur du navigateur ;
   fermer la fenêtre refuse.

| Règle | Où elle est vérifiée |
| --- | --- |
| L'origine est celle de l'expéditeur, donnée par le navigateur, cadre 0, `https` ; jamais celle que dit la page | `background.js` (`senderOrigin`) |
| Le `rp_id` est le site ou un domaine parent, jamais un suffixe public | Noyau (`docs/api-locale.md` § 23.3) |
| Le `clientDataJSON` porte cette origine | Noyau (il le construit) |
| La clé privée ne sort pas du noyau ; la page reçoit ce que la norme lui destine | Noyau, hôte natif |
| Aucun site connu de Hirzla, coffre absent : l'authentificateur du navigateur, sans fenêtre | `background.js` |

**Désactiver** retire les scripts, et rend la permission si le signal est désactivé aussi.
Retirer la permission dans les réglages du navigateur désactive tous les modes ; la redonner
n'en réactive aucun.

## Signal dans les pages de connexion (ADR 0104)

Désactivé par défaut, proposé une fois dans la fenêtre. Activé, un script (`signal.js`, monde
isolé, cadre principal des pages `https`) affiche « Utiliser Hirzla » près du champ de
connexion actif. Un clic ouvre la fenêtre de l'extension ; l'étiquette ne remplit rien.

| Règle | Où elle est tenue |
| --- | --- |
| Champ de mot de passe, champ `autocomplete="username"`, ou champ de texte, d'adresse ou de téléphone placé avant un mot de passe visible du même formulaire ; toujours un champ visible | `signal.js` |
| Même étiquette avec ou sans compte, coffre ouvert ou verrouillé ; aucun message à l'hôte natif avant le clic | `signal.js`, `background.js` |
| Ne lit pas la valeur des champs, n'écoute ni les touches ni les messages de la page | `signal.js` |
| Seul un clic réel (`isTrusted`) compte ; *shadow root* fermé | `signal.js` |
| La fenêtre ne s'ouvre que pour le cadre 0 d'une page `https`, dans l'onglet actif, d'après le navigateur | `background.js` |
| Ouverte ainsi, la fenêtre ne donne le focus à aucun compte et ne confirme rien pendant 500 ms ; une touche ou un clic commencés avant ne comptent pas. Sans réponse claire du script d'arrière-plan, ces règles s'appliquent | `popup.js`, `lib/guard.js` |

À chaque apparition, `signal.js` envoie au script d'arrière-plan un message fixe, sans donnée,
pour savoir si le mode est toujours activé et quel raccourci afficher. Une fenêtre ouverte par
l'icône dans les 10 secondes après un clic sur le signal suit aussi la règle des 500 ms.

Une page peut savoir que Hirzla est installé, cacher l'étiquette ou l'imiter. Hirzla ne demande
jamais le mot de passe maître dans une page. Versions : Chrome, Edge et Brave 127, Firefox 149
au moins ; avant, le mode n'est pas proposé.

## Proposer d'enregistrer (ADR 0111)

Désactivé par défaut. Activé, un script (`capture.js`, monde isolé, cadre principal des pages
`https`) lit l'identifiant et le mot de passe quand vous envoyez un formulaire de connexion. Si le
coffre ne les connaît pas pour cette origine exacte, la fenêtre s'ouvre sur le formulaire
d'enregistrement, une fois la page suivante chargée. Rien n'est enregistré sans votre clic.

| Règle | Où elle est tenue |
| --- | --- |
| Une lecture, à l'envoi du formulaire, après un geste réel ; champs visibles seulement ; ni les touches, ni un formulaire à plusieurs mots de passe différents | `capture.js` |
| L'origine vient du navigateur, jamais du message ; rien en navigation privée | `background.js` |
| Identifiant connu (sans tenir compte de la casse), coffre verrouillé, liste incomplète, ou mot de passe seul pour un site déjà connu : valeurs abandonnées, rien ne s'affiche | `lib/capture.js` |
| Un identifiant à la fois, en mémoire seulement, 2 minutes au plus ; oublié à l'enregistrement, au refus, à la fermeture de l'onglet ou à la désactivation | `background.js` |
| Fenêtre ouverte d'elle-même : aucun focus, rien n'est confirmé pendant 500 ms | `popup.js`, `lib/guard.js` |

Une pastille « + » reste sur l'icône tant que la proposition attend. Si la connexion a échoué, Hirzla
ne le sait pas : la fenêtre demande de n'enregistrer qu'en cas de réussite. Avec plusieurs coffres, un
compte rangé dans un coffre verrouillé peut être proposé. Le site peut remarquer que la fenêtre
s'ouvre, et en déduire que cet identifiant n'était pas dans Hirzla.
