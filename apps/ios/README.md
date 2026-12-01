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

Les simulateurs sont allégés par `simslim` (`simslim watch` sur le poste de développement,
`simslim on` en CI). Si un test a besoin d'un service coupé : `simslim enable <udid> <catégorie>`.

## Installer sur un iPhone

Premier lot : avec un compte Apple gratuit (ADR 0090, décision 4).

1. `apps/ios/scripts/build-core.sh` (iPhone et simulateur), puis `xcodegen generate`.
2. Ouvrir `Hirzla.xcodeproj`, cible Hirzla › Signing & Capabilities : choisir votre équipe
   personnelle. Changer l'identifiant `app.hirzla.ios` s'il est refusé.
3. Brancher l'iPhone (mode développeur activé), lancer. Le profil expire après 7 jours.

Le coffre est dans `Library/Application Support/Hirzla` de l'application : exclu des
sauvegardes, il ne quitte pas l'iPhone. Supprimer l'application supprime le coffre.
