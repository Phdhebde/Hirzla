---
title: Licence AGPL-3.0-or-later
description: "Licence de Hirzla : AGPL-3.0-or-later seule, ce qu'elle permet, déployer hirzlad en entreprise sans formalité, historique Apache-2.0 et accord (CLA)."
---

# Licence AGPL-3.0-or-later

Hirzla est un logiciel libre distribué sous la **GNU Affero General Public License, version 3
ou ultérieure** (`AGPL-3.0-or-later`). C'est sa seule licence depuis le 12 décembre 2026
([ADR 0095](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0095-licence-agpl-seule.md)),
la même pour tous, gratuitement. Vous pouvez l'utiliser, l'étudier, le modifier et le
redistribuer, à titre personnel ou professionnel.

!!! note "Pas un avis juridique"
    Cette page résume la licence pour vous aider. Elle ne remplace ni le texte de la
    [licence](https://github.com/Phdhebde/Hirzla/blob/main/LICENSE) ni
    [`LICENSING.md`](https://github.com/Phdhebde/Hirzla/blob/main/LICENSING.md). En cas de doute,
    consultez votre service juridique.

## Ce que l'AGPL permet et demande

| Vous faites | Ce que demande la licence |
| --- | --- |
| Utiliser Hirzla, seul ou en entreprise, sans le modifier | Rien. |
| Étudier le code, le compiler | Rien. |
| **Distribuer** Hirzla, modifié ou non (installeur, image, appliance) | Fournir le code source correspondant sous la même licence, avec les mentions de `LICENSE` et `NOTICE`. |
| **Modifier** Hirzla et laisser des utilisateurs s'en servir **à travers un réseau** | Leur proposer le code source de votre version modifiée (article 13 de l'AGPL). C'est ce qui distingue l'AGPL de la GPL. |

## Déployer `hirzlad` dans votre organisation

C'est le cas le plus fréquent : vous installez le serveur `hirzlad` et les postes Hirzla pour vos
équipes, sur votre propre infrastructure.

- **Version non modifiée** (fichiers publiés, ou compilés depuis le dépôt sans changement) :
  aucune formalité. L'article 13 ne vise que les versions modifiées, et le code source reste
  disponible sur le dépôt public.
- **Configuration** (options de `hirzlad`, rôles, politique d'organisation) : ce n'est pas une
  modification du programme.
- **Version modifiée utilisée par vos seuls salariés** : vos utilisateurs interagissent avec
  `hirzlad` par le réseau ; proposez-leur le code source de votre version (un dépôt interne
  suffit).
- **Version modifiée proposée à des tiers** (clients, filiales distinctes, public) : publiez le
  code source de votre version sous AGPL.

## Prix

Hirzla est gratuit, sans abonnement ni version payante. L'offre de licence commerciale qui
existait en option a été retirée ; aucune autre licence n'est proposée. L'éditeur peut
proposer des services (hébergement, support, intégration), qui ne changent rien à la licence du
logiciel.

## Marque

La licence ne donne aucun droit sur le nom « Hirzla », son logo ni la charte graphique du
dossier `brand/` (l'AGPL le permet, article 7 e). Une version dérivée distribuée par un tiers
porte un autre nom, sauf accord de l'éditeur.

## Historique

| Période | Licence | Ce qui en reste |
| --- | --- | --- |
| Jusqu'au 2026-11-15 | aucune licence publiée | Sans objet. |
| Du 2026-11-15 au 2026-11-17 | Apache-2.0 ([ADR 0062](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0062-licence-apache-2.md)) | Les commits publiés avant le 2026-11-17 restent disponibles sous Apache-2.0 pour qui les a obtenus. |
| Du 2026-11-17 au 2026-12-12 | AGPL, avec en option une licence commerciale de l'auteur ([ADR 0074](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0074-double-licence-agpl-et-commerciale.md)) | Les versions 1.0.0 à 2.2.0 restent sous AGPL. L'option commerciale est retirée. |
| Depuis le 2026-12-12 | AGPL-3.0-or-later seule ([ADR 0095](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0095-licence-agpl-seule.md)) | Licence actuelle. |

La raison du passage à l'AGPL seule : obtenir une signature Authenticode gratuite des
installeurs Windows auprès de la SignPath Foundation, qui l'exige d'un projet sans double
licence commerciale.

!!! warning "Limite"
    Les notes des versions 2.1.0 et 2.2.0 publiées sur GitHub mentionnent encore la double
    licence AGPL et commerciale. Elles datent d'avant l'ADR 0095 : la licence en vigueur est
    l'AGPL-3.0-or-later seule. La signature Authenticode n'est pas encore active.

## Composants tiers

Le logiciel embarque des composants sous d'autres licences compatibles, recensés dans
[`NOTICE`](https://github.com/Phdhebde/Hirzla/blob/main/NOTICE), par exemple la liste de mots
française du générateur de phrases de passe (licence MIT). Les licences des dépendances Rust sont
contrôlées à chaque changement par `cargo deny`.

## Contributions et accord de contribution

Les contributions sont reçues sous deux conditions : une ligne `Signed-off-by` dans chaque commit
(DCO) et la signature de l'accord de licence de contribution
([`CLA.md`](https://github.com/Phdhebde/Hirzla/blob/main/CLA.md), version 1.1). Vous gardez vos
droits d'auteur et accordez à l'auteur une licence qui lui laisse le choix de la licence du projet
à l'avenir, avec l'engagement de toujours proposer chaque contribution sous une licence libre.
Détails, et état actuel de l'accord : [Contribuer](../contribuer/index.md#accord-de-contribution-cla).

!!! warning "Limite"
    Le choix de licence du SDK Go (`sdk/go`) reste ouvert : sous AGPL, il contraint les
    programmes tiers qui l'intègrent. Une exception de liaison ou une licence permissive doit être
    décidée par un ADR.

## Contact

Questions sur la licence : contact@hirzla.fr. Titulaire des droits : Max, éditeur en nom propre
(voir `NOTICE`).
