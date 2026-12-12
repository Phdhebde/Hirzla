# ADR 0095 — Licence : AGPL 3.0 ou ultérieure seule, fin de la licence commerciale

- Statut : accepté (2026-12-12, décision de l'éditeur) ; remplace l'ADR 0074
- Date : 2026-12-12

## Contexte

L'ADR 0074 a placé Hirzla sous double licence le 2026-11-17 : `AGPL-3.0-or-later` pour tous,
et une licence commerciale accordée par l'auteur à qui ne peut pas respecter l'AGPL. Il
comptait sur la SignPath Foundation pour signer gratuitement les exécutables Windows en
Authenticode (ADR 0063, ADR 0073), en notant seulement que l'AGPL est approuvée par l'OSI.

Les conditions de la SignPath Foundation, lues le 2026-12-12 sur <https://signpath.org/terms>,
demandent davantage : une licence approuvée par l'OSI **« without commercial dual-licensing »**
pour tous les composants. Un projet qui propose une licence commerciale à côté de sa licence
libre n'est pas admis, quelle que soit la licence libre. La double licence de l'ADR 0074 rend
donc la demande irrecevable.

Sans cette signature, chaque installation sous Windows affiche l'avertissement SmartScreen
(« Windows a protégé votre ordinateur »). Pour un coffre-fort de mots de passe, c'est le
premier contact de l'utilisateur avec le produit, et un certificat payant d'une autorité de
certification est écarté par l'ADR 0063.

Ce que la licence commerciale apportait, et ce qu'il en reste à ce jour :

- **Aucune licence commerciale n'a été proposée en pratique.** L'adresse de contact de
  `LICENSING.md` est restée « à compléter » de la 1.0.0 à la 2.2.0, et aucun contrat type
  n'a été rédigé (ADR 0074, point juridique 4).
- **Le projet commercial de l'éditeur a changé de forme.** Il porte sur des services
  (hébergement de serveurs `hirzlad` pour des clients, support), sans date fixée, et non
  sur la vente d'exemptions à l'AGPL.
- **Retirer une offre ne demande l'accord de personne.** Toutes les contributions sont déjà
  sous AGPL ; passer à l'AGPL seule restreint ce que l'auteur propose, sans accorder de
  droit nouveau sur le travail d'autrui. L'historique compte depuis le 2026-11-18 des commits
  d'un second auteur (Hadrien Briffaux) ; la couverture de ses contributions par l'accord de
  contribution, ou par un autre accord écrit, est à confirmer (point juridique 3 ci-dessous).
  Elle ne conditionne pas ce changement, mais elle conditionne tout changement de licence
  futur.

## Décision

1. **Hirzla est distribué sous `AGPL-3.0-or-later` seule.** L'offre de licence commerciale
   est retirée de tous les documents : `LICENSING.md`, `NOTICE`, `README.md`, `README.en.md`,
   `CONTRIBUTING.md`, `sdk/go/README.md`, notes de version, cible de sécurité, inventaire
   des dépendances et site public. `LICENSE` ne change pas. Les champs `license` des paquets
   (`Cargo.toml`, `package.json`, `fuzz/Cargo.toml`) valaient déjà `AGPL-3.0-or-later` et ne
   changent pas ; aucun en-tête `SPDX-License-Identifier` n'existe dans les sources.
2. **L'accord de contribution (CLA) est conservé**, toujours signé par CLA Assistant. Il
   garde à l'auteur le droit de distribuer les contributions sous d'autres licences, ce qui
   préserve la possibilité de changer de modèle plus tard sans rechercher l'accord de chaque
   contributeur. Son texte ne présente plus la double licence comme l'objet de l'accord ;
   il passe en version 1.1 (`CLA.md`). La ligne `Signed-off-by` reste demandée.
3. **Les activités commerciales de l'éditeur restent possibles sous AGPL seule** :
   héberger des serveurs `hirzlad` pour des clients, vendre du support, de l'intégration ou
   de la formation. L'AGPL n'interdit pas l'usage commercial ; elle impose de proposer le
   code source des versions modifiées aux utilisateurs, ce que le dépôt public fait déjà.
   Le titulaire des droits n'est de toute façon pas lié par sa propre licence.
4. **Réintroduire une licence commerciale ferait perdre l'admissibilité à la SignPath
   Foundation**, donc la signature Authenticode gratuite. Une telle décision passe par un
   nouvel ADR qui remplace celui-ci et qui traite la signature Windows en même temps
   (certificat payant, ou retour à des installeurs non signés).
5. **La marque** (nom, logo, `brand/`) n'est pas concédée par la licence (article 7 e de
   l'AGPL), comme dans les ADR 0062 et 0074.

## Conséquences

### Ce que cela rend facile

- La demande à la SignPath Foundation devient recevable sur le critère de licence. Les
  autres conditions (politique de signature de code publiée, réputation du projet,
  approbation de chaque version) restent à remplir et sont traitées à part.
- Un message plus simple : un logiciel libre, une seule licence, la même pour tous.
- Rien ne change pour les utilisateurs : l'usage personnel ou professionnel, le déploiement
  interne de `hirzlad` et la redistribution restent régis par l'AGPL comme avant.
- `cargo deny check` ne change pas : la licence des crates de l'espace de travail était déjà
  `AGPL-3.0-or-later`, et l'analyse de compatibilité des dépendances de l'ADR 0074 reste
  valable.

### Ce que cela rend difficile

- **Les organisations qui refusent l'AGPL par politique interne n'ont plus de voie de
  recours.** Elles n'utilisent pas Hirzla, ou font évoluer leur politique. C'est le prix
  accepté pour la signature Windows.
- **Plus de revenu par exemption** : un intégrateur ou un hébergeur qui voudrait garder ses
  modifications fermées ne peut pas acheter ce droit. Il publie ses modifications ou
  renonce.
- **Le SDK Go** (`sdk/go`) est fait pour être intégré dans des programmes tiers. Sous AGPL
  seule, un programme distribué qui l'intègre doit être publié sous une licence compatible.
  L'ADR 0074 renvoyait les intégrateurs fermés vers la licence commerciale ; cette voie
  disparaît. Une exception de liaison (article 7 de l'AGPL) ou une licence permissive pour
  le seul SDK restent des options ouvertes, à décider par un ADR. À vérifier alors : une
  exception de liaison ajoutée à une licence OSI reste, à première lecture, hors du cas
  « commercial dual-licensing », mais la question se pose à SignPath avant de trancher.
- L'intégration dans Hornn n'est pas gênée pour le code dont l'éditeur est titulaire, ni
  pour les contributions couvertes par l'accord de contribution (ADR 0074, point juridique 6,
  toujours valable).

### Versions déjà publiées

- Les versions 1.0.0 à 2.2.0 ont été publiées sous AGPL avec une **offre** de licence
  commerciale. Leurs exemplaires restent sous AGPL pour qui les a obtenus ; l'offre
  commerciale n'était pas une licence accordée et s'éteint avec ce changement.
- Les commits publiés sous Apache 2.0 avant le 2026-11-17 restent disponibles sous
  Apache 2.0 pour qui les a obtenus (ADR 0074).
- Le dépôt n'est pas réécrit : l'historique et ses fichiers successifs restent la preuve des
  conditions de chaque époque.

### À surveiller

- **Ne pas réintroduire la licence commerciale par un détail** : une phrase du site, une
  réponse à une demande, un fichier de licence particulier dans un sous-répertoire. Les
  conditions de SignPath valent pour tous les composants.
- `CLA.md` et le gist de CLA Assistant doivent rester identiques : le gist est à mettre à
  jour avec la version 1.1, et un texte modifié demande une nouvelle signature (aucun
  contributeur extérieur n'a signé à ce jour).
- Les conditions de SignPath peuvent changer : les relire avant chaque décision de licence.
- Chaque nouvelle dépendance reste compatible avec l'AGPL 3.0 (`deny.toml`).

## Points à faire valider par un juriste

Les points 1, 2, 3, 5, 6, 7 et 9 de l'ADR 0074 restent ouverts. Le point 4 (modèle de
licence commerciale) n'a plus d'objet. S'y ajoutent :

1. **Portée du droit de relicencier gardé dans le CLA** au regard de la condition de
   SignPath : l'accord donne une faculté à l'auteur, il n'est pas une offre de licence
   commerciale. Confirmer cette lecture.
2. **SDK Go** : choix entre AGPL seule, exception de liaison ou licence permissive
   (ci-dessus).
3. **Contributions d'un second auteur** (commits de Hadrien Briffaux depuis le 2026-11-18) :
   vérifier qu'elles sont couvertes par l'accord de contribution signé, ou par un autre accord
   écrit (contrat de travail, de prestation, cession). Sans cela, la faculté de relicencier
   gardée au point 2 de la décision ne vaut que pour le reste du code.

## Alternatives écartées

- **Garder la double licence et renoncer à SignPath** : laisse l'avertissement SmartScreen
  sur chaque installation Windows, pour une licence commerciale qui n'a jamais été proposée
  en pratique.
- **Garder la double licence et acheter un certificat de signature de code** : écarté par
  l'ADR 0063 (coût récurrent, dépendance à une autorité commerciale), et hors de proportion
  avec un revenu de licence inexistant.
- **Supprimer aussi le CLA** (ne garder que le DCO) : rendrait tout changement de licence
  futur dépendant de l'accord de chaque contributeur. L'éditeur veut garder cette faculté.
- **Revenir à Apache 2.0** (ADR 0062) : admissible chez SignPath, mais laisse un tiers
  proposer un `hirzlad` modifié en service hébergé sans publier ses modifications, ce que
  l'AGPL empêche et qui protège le projet de services de l'éditeur.
- **Licence commerciale pour une partie seulement** (extensions réservées, sur le modèle de
  Bitwarden) : les conditions de SignPath portent sur tous les composants.
