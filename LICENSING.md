# Licence de Hirzla

Hirzla est un logiciel libre distribué sous la **GNU Affero General Public License,
version 3 ou ultérieure** (`AGPL-3.0-or-later`). C'est sa seule licence, la même pour tous,
gratuitement : texte complet dans [LICENSE](LICENSE).

Titulaire des droits : Max, éditeur en nom propre (voir [NOTICE](NOTICE)). Questions sur la
licence : contact@hirzla.fr. La décision et ses
raisons sont dans l'ADR 0095 (`docs/adr/0095-licence-agpl-seule.md`), qui remplace l'ADR 0074.

> Cette page résume la licence pour vous aider. Elle n'est pas un avis juridique et ne
> remplace pas le texte de la licence. En cas de doute, consultez votre service juridique.

## Ce que l'AGPL 3.0 permet et demande

Vous pouvez utiliser Hirzla, l'étudier, le modifier et le redistribuer, à titre personnel ou
professionnel, sans rien payer. En échange :

- si vous **distribuez** Hirzla, modifié ou non (installeur, image, appliance), vous
  fournissez le code source correspondant sous la même licence, avec les mentions de
  `LICENSE` et `NOTICE` ;
- si vous **modifiez** Hirzla et que des utilisateurs interagissent avec la version modifiée
  **à travers un réseau**, vous leur proposez le code source de cette version (article 13 de
  l'AGPL). C'est ce qui distingue l'AGPL de la GPL.

## En pratique : déployer `hirzlad` dans votre organisation

Cas le plus fréquent : vous installez le serveur `hirzlad` et les postes Hirzla pour vos
équipes, sur votre propre infrastructure.

- **Version non modifiée** (binaires officiels ou compilés depuis ce dépôt sans changement) :
  vous pouvez l'utiliser sans formalité. L'article 13 ne s'applique qu'aux versions
  modifiées ; le code source reste disponible sur le dépôt public, il suffit de ne pas
  empêcher vos utilisateurs d'y accéder.
- **Version modifiée** utilisée par vos seuls salariés : l'usage interne ne vaut pas
  distribution, mais vos utilisateurs interagissent avec `hirzlad` par le réseau. Proposez-leur
  le code source de votre version (un dépôt interne suffit).
- **Version modifiée** proposée à des tiers (clients, filiales distinctes, public) : vous
  publiez le code source de votre version sous AGPL.
- **Configuration** (fichiers de réglage, rôles, politique de mots de passe) : ce n'est pas
  une modification du programme.

## Versions antérieures

- Les commits publiés avant le 2026-11-17 sous Apache 2.0 restent disponibles sous cette
  licence pour qui les a obtenus.
- Du 2026-11-17 au 2026-12-12 (versions 1.0.0 à 2.2.0), Hirzla était proposé sous AGPL avec,
  en option, une licence particulière accordée par l'auteur (ADR 0074). Cette option est
  retirée ; ces versions restent sous AGPL.

## Contribuer

Les contributions sont reçues après signature de l'accord de contribution ([CLA.md](CLA.md)) :
vous gardez vos droits d'auteur, et vous accordez à l'auteur une licence qui lui laisse le
choix de la licence du projet à l'avenir. Marche à suivre : [CONTRIBUTING.md](CONTRIBUTING.md).

## Marque

La licence ne concède aucun droit sur le nom « Hirzla », son logo ni la charte de `brand/`
(l'AGPL le permet, article 7 e). Une version dérivée distribuée par un tiers porte un autre
nom, sauf accord de l'éditeur.

---

## Summary (English)

Hirzla is free software under the **GNU AGPL v3 or later** (`AGPL-3.0-or-later`, see
[LICENSE](LICENSE)). This is its only licence, the same for everyone, at no cost. If you
distribute Hirzla, or let users interact over a network with a *modified* version
(section 13), you must offer the corresponding source code under the same licence.

Running an unmodified `hirzlad` inside your organisation requires no formality. Commits
published under Apache-2.0 before 2026-11-17 remain available under Apache-2.0 to those who
obtained them. Licensing questions: contact@hirzla.fr. Contributions require signing the contributor licence agreement
([CLA.md](CLA.md)). This summary is not legal advice.
