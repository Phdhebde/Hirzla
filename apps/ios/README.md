# Hirzla pour iOS

Application native (Swift, SwiftUI) autour du noyau Rust, décrite par l'ADR 0090. Le noyau
tourne sur un fil de l'application ; l'interface lui parle par deux fonctions C
(`core/include/hirzla.h`) et ne reçoit que le secret demandé.

| Chemin | Rôle |
| --- | --- |
| `core/` | Crate `hirzla-ios` : démarrage du noyau, pont JSON (`bridge.rs`), ABI C (`ffi.rs`) |
| `Hirzla/` | Application SwiftUI : client typé (`Core/`), état (`Model/`), écrans (`Views/`) |
| `HirzlaTests/` | Swift Testing : client et modèle contre un noyau simulé, vrai noyau embarqué |
| `HirzlaUITests/` | XCUITest : création, ajout, affichage, verrouillage, ouverture |
| `project.yml` | Projet XcodeGen (le `.xcodeproj` est généré, pas suivi) |

## Construire et tester

Prérequis : Xcode 26 ou plus récent, Rust (cibles ajoutées par le script), XcodeGen
(`brew install xcodegen`).

```sh
apps/ios/scripts/build-core.sh simulator   # HirzlaCore.xcframework (release)
cd apps/ios && xcodegen generate
xcodebuild test -project Hirzla.xcodeproj -scheme Hirzla \
  -destination 'platform=iOS Simulator,name=iPhone 17'
```

Le pont Rust se teste aussi sur le Mac, contre un vrai `hirzla-core` :
`cargo test -p hirzla-ios`.

### Tests de bout en bout (e2e)

`e2e/` pilote l'application sur un simulateur avec [e2e](https://e2e.com) (Apache-2.0),
en tests **scriptés seulement** : aucun modèle n'est configuré, rien ne sort du poste
(règle 7). Chaque lancement prend un coffre neuf (`-hirzla-ui-test`, build de débogage), sur
le simulateur dédié « Hirzla e2e » : jamais celui qu'on utilise à la main.

```sh
cd apps/ios/e2e
npm install
npm run simulator    # crée « Hirzla e2e » (iPhone 17) s'il n'existe pas
npm run build:app    # noyau, projet Xcode, Hirzla.app de débogage sous build/e2e
npx e2e doctor
npm run test:e2e     # traces et captures sous e2e/.e2e/results
```

Les simulateurs sont allégés par `simslim` (`simslim watch` sur le poste de développement,
`simslim on` en CI). Si un test a besoin d'un service coupé : `simslim enable <udid> <catégorie>`.

## Installer sur un iPhone

Premier lot : avec un compte Apple gratuit (ADR 0090, décision 4). Procédure complète, iPhone
branché : `docs/installer-sur-un-telephone.md`, en une commande :

```sh
HIRZLA_TEAM=ABCDE12345 apps/ios/scripts/install-iphone.sh
```

À la main, depuis Xcode :

1. `apps/ios/scripts/build-core.sh` (iPhone et simulateur), puis `xcodegen generate`.
2. Ouvrir `Hirzla.xcodeproj`, cible Hirzla › Signing & Capabilities : choisir votre équipe
   personnelle. Changer l'identifiant `app.hirzla.ios` s'il est refusé.
3. Brancher l'iPhone (mode développeur activé), lancer. Le profil expire après 7 jours.

Le coffre est dans `Library/Application Support/Hirzla` de l'application : exclu des
sauvegardes, il ne quitte pas l'iPhone. Supprimer l'application supprime le coffre.
