# Application de poste

Application Tauri 2 pour Windows, Linux et macOS, modes Self et Serveur (étape 7 de
`docs/PROMPTS.md`).
Décisions : ADR 0024 (coquille et interface), ADR 0025 (import KeePass), ADR 0033
(verrouillage à la mise en veille et au verrouillage de session), ADR 0034 (kit de
recouvrement), ADR 0041 (écrans du mode Serveur). Livraison : `docs/livraison.md`.

L'application est un **client du noyau**, comme la ligne de commande : elle ne détient
aucune clé. Son processus Rust parle à `hirzla-core` par le canal local authentifié
(`docs/api-locale.md`) ; la vue web ne parle qu'à ce processus, par les commandes de
`src-tauri/src/commands.rs` et `src-tauri/src/selfmode.rs`, sous une politique de contenu
stricte, sans réseau ni greffon.

Fonctions du mode Self (API locale version 5, `docs/api-locale.md` § 16) : réglages du
coffre (délais, verrouillage à la mise en veille et au verrouillage de session), changement
du mot de passe maître, historique des versions et restauration, sortie de corbeille, kit de
recouvrement à quorum (création, ouverture du coffre avec les parts, retrait) et import
KeePass KDBX 4 lu par le noyau. Les fichiers (base KeePass, parts) sont choisis par le
sélecteur du système, ouvert par le processus Rust : la vue web ne reçoit que des noms.

Fonctions du mode Serveur (API locale version 4, `docs/api-locale.md` § 15, ADR 0041),
dans `src-tauri/src/servermode.rs` et `ui/js/server.js` : rejoindre un serveur (adresse,
certificat de l'AC du site choisi par le sélecteur du système, empreinte de l'invitation),
confirmer son empreinte comparée hors bande, exporter sa clé publique de membre pour
l'administrateur, synchroniser, état de la connexion et de la dernière synchronisation,
casiers partagés (marqués « Partagé » dans la liste), création d'un casier partagé, membres
et rôles. Les droits affichés (boutons actifs ou désactivés, avec leur motif) sont ceux que
le noyau calcule : l'interface ne recopie pas les règles de `roles.md`. Un registre de
transparence suspect, une alerte sur vos clés, un accès perdu ou une empreinte à confirmer
s'affichent dans un bandeau du coffre ouvert.

Sous Linux, l'application écoute logind et l'économiseur d'écran sur D-Bus
(`src-tauri/src/events.rs`) et signale la mise en veille et le verrouillage de session au
noyau ; sous Windows et macOS, le noyau les reçoit lui-même du système.

| Chemin | Rôle |
| --- | --- |
| `ui/` | Interface : HTML, CSS, JavaScript modules, sans framework ni construction. Embarquée telle quelle. |
| `ui/fonts/` | Space Grotesk, Inter, JetBrains Mono (OFL 1.1), empreintes dans `SHA256SUMS`. |
| `ui/css/tokens.css`, `ui/img/` | Copies conformes de `brand/` (vérifiées par les tests). |
| `src-tauri/` | Processus Rust `hirzla-desktop` (membre de l'espace de travail Cargo). |
| `src-tauri/capabilities/main.json` | Ce que la fenêtre peut appeler : les commandes de l'application, rien d'autre. |
| `tests/mock-core.js`, `scripts/captures.mjs` | Faux noyau et captures d'écran (jamais embarqués). |

## Interface

La barre latérale mène à tous les lieux du coffre, la liste est au centre, la fiche ou le
formulaire à droite. L'emplacement de chaque fonction est dans `docs/interface/inventaire.md`,
les partis pris dans `docs/interface/decisions.md`.

## Construire et tester

Sous Linux, il faut WebKitGTK 4.1 et GTK 3 :

```sh
sudo apt-get install libwebkit2gtk-4.1-dev libgtk-3-dev libayatana-appindicator3-dev librsvg2-dev
```

Puis, depuis la racine du dépôt, les commandes habituelles couvrent l'application :

```sh
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace          # dont src-tauri/tests/core_e2e.rs, contre un vrai noyau
```

Lancer l'application en développement : `cargo run -p hirzla-desktop`. Le noyau doit être à
côté de l'exécutable (`cargo build -p hirzla-core` le place dans `target/debug/`) ;
l'application le démarre s'il ne tourne pas. `HIRZLA_SOCKET` et `HIRZLA_VAULT` sont transmis
comme pour la ligne de commande.

Interface :

```sh
cd apps/desktop
npm ci --ignore-scripts && npm run check           # vérification des types (JSDoc)
(cd ui/fonts && sha256sum -c SHA256SUMS)            # polices embarquées
NODE_PATH="$(npm root -g)" node scripts/captures.mjs /chemin/des/captures   # Playwright requis
# CHROME_PATH=/usr/bin/google-chrome : un Chrome installé au lieu de celui de Playwright
```

## Polices

Fichiers variables pris dans `google/fonts`, commit
`cc39c4c2c304bc368c9b7c311ea2bcc6013299fe` : `ofl/spacegrotesk/SpaceGrotesk[wght].ttf`,
`ofl/inter/Inter[opsz,wght].ttf`, `ofl/jetbrainsmono/JetBrainsMono[wght].ttf` et les `OFL.txt`
correspondants (aucun nom de fonte réservé). Pour les mettre à jour : télécharger les mêmes
chemins à un nouveau commit, renommer comme dans `ui/fonts/`, régénérer `SHA256SUMS` et mettre
à jour le commit ici et dans `ui/css/fonts.css`.

## Icônes

`src-tauri/icons/` est produit par `scripts/icones.sh` (rsvg-convert, Pillow) à partir de
`src-tauri/icons/source/`, elles-mêmes tirées de `brand/logo/`. Les fichiers produits sont
versionnés : la construction ne les régénère pas.

## Clavier

La recherche garde le clavier : on tape pour chercher, les flèches choisissent une ligne, Entrée
fait l'action principale de la fiche : copier le mot de passe, puis, sur une seconde
pression, le code TOTP s'il y en a un. Sur macOS, Cmd remplace Ctrl.

| Touche | Action |
| --- | --- |
| Entrée | Copier le mot de passe du secret choisi, ou ouvrir le casier ou le dossier |
| Flèche droite, flèche gauche | Entrer dans un dossier, remonter |
| Ctrl+K | Actions sur la ligne choisie, avec leurs raccourcis (aussi par un clic droit) |
| Ctrl+I, Ctrl+Maj+O, Ctrl+Maj+V | Copier l'identifiant, copier le code TOTP, révéler |
| Ctrl+E, Ctrl+Maj+M, Ctrl+D, Ctrl+Maj+H | Modifier, déplacer, favori, historique |
| Ctrl+Z, Ctrl+Maj+A | Sortir de la corbeille ce qui vient d'y être mis, choisir plusieurs secrets |
| Ctrl+N, Ctrl+Maj+N (ou Alt+D) | Nouveau secret, nouveau dossier (aussi depuis la fenêtre « Déplacer ») |
| Ctrl+Retour arrière (ou Ctrl+Suppr) | Mettre le secret choisi à la corbeille ; supprimer le dossier choisi, après confirmation |
| Alt+C, Alt+F, Alt+T, Alt+B | Casiers, favoris, tous les secrets, corbeille |
| Ctrl+G, Alt+S, Alt+O, Alt+I, Ctrl+virgule | Générateur, serveur, organisation, import, réglages |
| Alt+1 à Alt+9 | Passer à un autre coffre |
| Ctrl+L | Verrouiller |
| Ctrl+Maj+K | Tous les raccourcis, pour les voir et les changer |
| Échap | Fermer, vider la recherche, puis remonter ou revenir à la liste |

Les pages Serveur, Organisation, Import et Historique sont en rubriques (`ui/js/sections.js`) :
flèches haut et bas pour changer de rubrique, flèche droite pour y entrer, flèche
gauche pour revenir à son nom, Échap pour quitter la page. Dans un champ, Échap revient d'abord
au nom de la rubrique.

Chaque raccourci se change, et un dossier ou un secret peut recevoir le sien. Ces raccourcis sont
gardés sur le poste avec les préférences d'affichage : ils ne contiennent que des identifiants,
jamais un titre. La liste des commandes est dans `ui/js/commands.js`.

Tout le reste se fait à la tabulation ; le focus est toujours visible.
