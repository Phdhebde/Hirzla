# ADR 0102 — Journal d'audit du serveur : rotation et échecs regroupés

- Statut : accepté (2026-12-23)
- Date : 2026-12-23
- Complète : ADR 0021 (journal), ADR 0028 (point 11), ADR 0051 (bornes par source), ADR 0093 (point 7)

## Contexte

`hirzlad` écrit tout son journal dans un seul fichier, `audit/server.log`, qui grandit sans fin
et que le serveur relit et vérifie en entier à chaque descellement. `evenements.md` § 7.3
prévoyait la rotation, sans la coder.

Le test dynamique du 2026-12-02 (HIR-28) a montré qu'un pair **non authentifié** choisit la
vitesse de cette croissance : chaque échec d'authentification, et chaque poignée de main refusée
sur le port d'administration, écrit une entrée de plus, avec un `fsync`. Les bornes de
l'ADR 0051 limitent les connexions simultanées, pas les tentatives successives. Le disque se
remplit, et les événements utiles se noient.

## Décision

### 1. Rotation par taille

- Quand `server.log` atteint une taille, le serveur le ferme et en ouvre un autre avant
  l'événement suivant. Le fichier fermé devient `audit/server-<AAAAMMJJTHHMMSSZ>-<log_id>.log`
  (heure UTC de la fermeture) : l'ordre des noms est l'ordre du temps.
- Option `hirzlad serve --audit-file-max-mib N` : 1 à 1 024 Mio, **64 par défaut** (environ
  250 000 événements).
- Le fichier fermé se termine par un point de contrôle signé. Le nouveau journal a son propre
  `log_id`, repart à la séquence 0 et commence par `log_started`, qui porte le `log_id` et la
  dernière tête du précédent. Le format du fichier ne change pas.
- Le nouveau journal est complet et sur disque (`server.log.new`) avant le premier renommage. Un
  arrêt brutal entre les deux renommages est réparé à l'ouverture suivante.
- Une rotation qui échoue (plus de place) ne perd rien : l'écriture continue dans le fichier en
  cours, et la rotation est retentée après 1/16 de la taille en plus.
- **Le serveur ne supprime jamais un fichier fermé.** Le déplacer hors du serveur puis le
  supprimer est une décision du site, selon sa durée de conservation.

### 2. Échecs regroupés

Par origine et par fenêtre de 10 minutes à partir du premier échec : les **8 premiers** échecs
sont écrits un par un, les suivants sont comptés, et leur nombre est écrit en une entrée à la fin
de la fenêtre ou à l'arrêt propre.

| Échec | Origine | Événement de regroupement |
| --- | --- | --- |
| Authentification d'un appareil, clé non prouvée | Source : adresse IPv4 ou préfixe IPv6 /64 (comme l'ADR 0051) | 4 `authentication_failures_grouped`, champ `ip` |
| Appareil qui a prouvé sa clé mais est refusé (révoqué, expiré…) | L'appareil | 4 `authentication_failures_grouped`, champ `device` |
| Connexion refusée au port d'administration | Source | 46 `admin_login_failures_grouped`, champ `ip` |

- En IPv6, `ip` est l'adresse du préfixe /64 (64 derniers bits à zéro).
- Chaque table suit au plus **256 origines** à la fois. Au-delà, les échecs des autres origines
  partagent un groupe unique, écrit sans origine.
- Aucune connexion n'est refusée pour cette raison : le regroupement borne le journal, pas
  l'accès. Un inconnu ne peut pas bloquer un poste légitime qui partage son adresse (NAT).

Une table pleine écrit donc au plus 257 × 9 entrées par fenêtre, soit de l'ordre de 85 Mio par
jour, quel que soit le débit de l'attaque. Une seule source écrit au plus 9 entrées par
10 minutes.

### 3. Vérification de plusieurs fichiers

`hirzla-audit-verify` accepte plusieurs journaux, du plus ancien au plus récent. Il vérifie
chacun, puis que chacun continue le précédent (`log_id` et dernière tête). Un fichier manquant,
remplacé ou coupé au milieu de la suite est refusé.

- `--known-checkpoint` s'applique au journal que le point de contrôle nomme ; si ce journal
  n'est pas parmi les fichiers donnés, la vérification échoue.
- `--known-head` (un rang sans `log_id`) et `--export native` n'admettent qu'un seul journal.

## Conséquences

- Les fichiers fermés s'accumulent dans `audit/` : le guide (§ 5.3) demande de surveiller
  l'espace disque et de les archiver hors du serveur.
- Un ancien fichier supprimé n'empêche pas de vérifier les suivants : le premier fichier donné
  peut nommer un précédent absent, que l'outil affiche (« Fait suite à »).
- Couper la fin du **dernier** journal, ou retirer les derniers fichiers, reste indétectable
  sans point de contrôle gardé ailleurs, comme avant (`evenements.md` § 6.1).
- Un arrêt brutal (`SIGTERM` compris, ADR 0093 point 5) perd les **nombres** des fenêtres en
  cours, 10 minutes au plus. Les 8 premiers échecs de chaque origine sont déjà sur disque.
- Un `hirzla-audit-verify` antérieur refuse un journal qui contient l'événement 4 ou 46 : il se
  met à jour avec le serveur, comme pour les événements 26, 27 et 45.
- Les numéros de séquence repartent à 0 dans chaque fichier : un SIEM identifie une entrée par
  le couple (`log`, `seq`).

## Alternatives écartées

- **Bannir une source après N échecs** : un poste mal configuré ou un voisin malveillant derrière
  la même adresse couperait tout un site.
- **Ne limiter que le débit d'écriture, sans compter** : l'administrateur ne verrait plus
  l'ampleur d'une attaque.
- **Suppression automatique des vieux fichiers** : un attaquant qui fait tourner le journal
  effacerait ses propres traces.
- **Garder le même `log_id` d'un fichier à l'autre**, avec un point de contrôle d'ancrage : le
  début d'un fichier ne dirait plus s'il est un export partiel ou une suite, et
  `evenements.md` § 5 fixe déjà la règle retenue.
- **Rotation par durée** : ne borne pas la taille, et multiplie les fichiers d'un petit site.
