# ADR 0101 — Limite d'éléments du contenu scellé d'une opération

- Statut : **accepté** (2026-12-23, par Claude, à qui le mainteneur a délégué les décisions
  techniques ; ticket HIR-33)
- Date : 2026-12-23
- Ticket : HIR-33
- Amende : `format.md` § 7.2 ; complète l'ADR 0093, point 6 (constat R20)

## Contexte

Une opération se décode en au plus 2^19 éléments CBOR (ADR 0093, point 6), mais son contenu
scellé n'y compte que pour un élément. Une fois descellé, `SealedPayload` (4 Mio au plus)
était décodé sans budget par chaque appareil du casier. Un membre qui peut écrire dans un
casier partagé pouvait donc faire réserver beaucoup de mémoire à tous les autres.

La limite de 2^19 ne convient pas : le passé causal d'une `Compact` la dépasse. Les plus grands
contenus légitimes ont été mesurés avant de choisir.

| Contenu | Construction | Éléments |
| --- | --- | --- |
| `CompactPast` | 4 Mio remplis d'entrées les plus denses possible (une dépendance, plus petits entiers, `SecretPut`) : 16 070 entrées de 261 octets | 546 381 |
| `CompactPast` | Même chose, entrées `LockerMetaPut` : 17 403 entrées de 241 octets | 522 091 |
| `SecretBody` | Type 1, quatre ensembles pleins (4 096 ajouts et 4 096 retraits chacun), 64 champs personnalisés, 256 parents | 443 839 |

Les deux premières lignes majorent la réalité : la liste en clair de la `Compact`, son enveloppe
et sa signature partagent les mêmes 4 Mio. Un `LockerBody` (2 048 dossiers au plus) reste loin
en dessous.

## Décision

Le contenu scellé d'une opération se décode en au plus **2^20 = 1 048 576 éléments**
(`MAX_PAYLOAD_ITEMS`), comptés comme au § 7.1 de `format.md`. Le lecteur compte pendant la
lecture et refuse (`Limit`) dès que la limite est dépassée, avant de construire la valeur d'un
tableau ou d'une map trop longs. La règle vaut pour tous les genres de contenu et s'applique
dans `SealedPayload::decode`, donc au coffre local comme à la synchronisation. Une opération
refusée ainsi est rejetée (`sync-protocol.md` § 6, étape 6).

La marge est de 1,9 fois le plus grand contenu légitime.

`SealedPayload::decode` ne copie plus le contenu : il le sort de la valeur décodée. La copie
doublait la mémoire tenue.

**`FORMAT_VERSION` ne change pas** pour cette règle. Aucun appareil n'a pu écrire un contenu
au-delà de la limite : aucun coffre ni journal existant n'est refusé. Un contenu qui la dépasse
était déjà refusé par les règles de `SecretBody`, `LockerBody` ou `CompactPast`, après
décodage ; deux postes de versions différentes rejettent donc les mêmes opérations.

## Conséquences

Mémoire maximale du processus pendant `cbor::decode`, mesurée (construction optimisée, Linux
x86-64, entrée comprise, sans la copie supprimée) :

| Forme du contenu | 4 Mo, sans limite | Au plus 2^20 éléments |
| --- | --- | --- |
| Entiers d'un octet | 138 Mo | 38 Mo |
| Tableaux d'un élément | 171 Mo | 46 Mo |
| Maps d'une entrée | 160 Mo | 43 Mo |
| Une map de textes courts (la pire trouvée sous la limite) | 114 Mo | 114 Mo |

- Le pire cas passe d'environ 170 Mo à environ 115 Mo, et les formes les plus simples sont
  divisées par plus de trois. La suppression de la copie s'y ajoute.
- Le reste vient de la vérification canonique des grandes maps, qui encode chaque clé et chaque
  valeur dans son propre tampon (ADR 0093, point 6). La limite d'éléments ne peut pas le
  réduire sans refuser une `Compact` légitime ; il faudrait réécrire cette vérification en flux.
- Un futur contenu plus dense devra tenir sous 2^20 ou relever la limite par un ADR.
- Tests : `a_sealed_payload_over_the_item_budget_is_refused`,
  `the_largest_secret_body_fits_the_item_budget_of_a_payload` (`hirzla-vault`),
  `the_largest_compact_past_fits_the_item_budget_of_a_payload` (`hirzla-sync`).

## Alternatives écartées

- **2^19, comme pour l'opération** : refuserait une `Compact` légitime de plus de 15 400
  entrées environ.
- **Une limite par genre de contenu** : 2^19 pour une version de secret, 2^20 pour une
  `Compact`. Le genre n'est connu qu'après le décodage ; le gain ne vaut pas une règle de plus.
- **Abaisser la taille maximale d'une opération** : changerait ce que les postes peuvent
  écrire (grands secrets, grandes `Compact`).
- **Budget dans `cbor::decode`** : s'appliquerait à tous les fichiers locaux, écarté par
  l'ADR 0093.
