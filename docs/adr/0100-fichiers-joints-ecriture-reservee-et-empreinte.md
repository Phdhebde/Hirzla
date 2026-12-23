# ADR 0100 — Fichiers joints : envoi réservé aux rôles qui écrivent, empreinte du contenu (format v6)

- Statut : **accepté** (2026-12-23, par Claude, à qui le mainteneur a délégué les décisions
  techniques ; ticket HIR-27)
- Date : 2026-12-23
- Ticket : HIR-27
- Amende : `format.md` § 5.3 et § 8.4 (format v6) ; `sync-protocol.md` § 11.5, § 11.8 et
  § 13.1 ; ADR 0093, alternative écartée « Réserver `PutChunk` aux rédacteurs »
- Ne change pas : la suite cryptographique, la table des rôles de `roles.md`

## Contexte

Le test dynamique du 2026-12-02 a montré qu'un lecteur d'un casier pouvait choisir le contenu
d'un fichier joint :

1. `PutChunk` acceptait tout rôle qui lit le casier, `Reader` compris.
2. Le serveur garde le premier morceau reçu pour un casier, un fichier joint et un rang. Un
   envoi ultérieur d'un autre contenu était ignoré sans erreur.
3. `AttachmentRef` ne portait que la clé, la taille et le nombre de morceaux. Un lecteur
   détient la clé, puisqu'elle est dans la version scellée du secret : il peut sceller un
   autre contenu, de même taille, que tous les postes acceptent.

Un `Reader` qui dépose un morceau avant le propriétaire fait donc lire son contenu à tout le
casier. Ce n'est pas exploitable aujourd'hui, car aucun client n'envoie encore de morceaux par le
serveur. La correction doit précéder ce transport : après, il faudrait vivre avec des
références sans empreinte.

Le serveur reste aveugle : il ne peut pas juger un contenu. Il peut refuser un auteur ; seul un
poste peut vérifier le contenu.

## Décision

### 1. `PutChunk` est réservé aux rôles qui écrivent

Le serveur n'accepte un morceau que d'un appareil actif dont le membre est `Owner`, `Manager`
ou `Editor` du casier (`Role::writes`), dans l'état qu'il calcule. Un autre rôle reçoit le
code 4. `GetChunk` ne change pas : tout lecteur lit les morceaux.

Ajouter un fichier joint, c'est écrire une version de secret : la règle suit la colonne
« Écrire » de `roles.md`, qui ne change pas.

### 2. Un morceau gardé n'est jamais remplacé, et le conflit se voit

Renvoyer le même morceau (mêmes octets scellés, même total) reste sans effet et sans erreur :
la reprise après coupure en dépend (`sync-protocol.md` § 11.6). Un autre contenu pour un rang
déjà gardé est refusé avec le code 1.

### 3. `AttachmentRef` porte l'empreinte du contenu (format v6)

| Clé | Nom | Type | Contraintes |
| --- | --- | --- | --- |
| 7 | `digest` | `bstr(48)` | SHA-384 du contenu en clair, entier. v6. Absente seulement d'une référence écrite avant la v6 |

- La référence est dans la version scellée et signée du secret : seul un auteur qui a le droit
  d'écrire peut la fixer. L'empreinte ne sort donc jamais en clair et le serveur ne l'apprend
  pas.
- **Rédacteur** : il écrit toujours l'empreinte d'un fichier joint qu'il ajoute. Une référence
  ancienne est reprise telle quelle, y compris quand une version antérieure est restaurée.
- **Lecteur** : après avoir descellé tous les morceaux et vérifié la taille, il compare
  l'empreinte à temps constant. Une différence refuse le fichier entier (`Corrupt`) ; aucun
  octet n'est rendu avant ce contrôle.
- L'empreinte couvre le contenu, pas les boîtes scellées : elle reste juste si les morceaux
  sont un jour rescellés.

**Version.** Une version de secret dont un élément d'`attachments`, même retiré, porte la
clé 7 est un objet v6. Le fichier monte en v6 dans la transaction qui l'écrit, comme pour les
montées précédentes (`format.md` § 5.3). Un coffre neuf reste créé en v3.

**Coffres existants.** Les fichiers v1 à v5 restent lisibles et ne sont pas réécrits à
l'ouverture. Une référence sans empreinte se lit comme avant. Elle garde la faiblesse décrite au
contexte pour un morceau que le serveur ne détient pas encore, mais le point 1 la ferme aux
lecteurs.

**Postes pas à jour.** Un noyau qui ne lit pas la v6 refuse un fichier v6. Dans un casier
partagé, il rejette la version de secret qui porte une empreinte et garde la dernière version
lisible, comme pour les dossiers (ADR 0076 § 7) et les liaisons d'application (ADR 0092). La
note de version le dit.

### 4. Les bornes de `PutChunk` sont celles du format

- Nombre de morceaux : 1 à **101**, soit ⌈104 857 600 / 1 048 572⌉ (avant : 2^20).
- Morceau scellé : 1 Mio de contenu bourré plus la surcharge de la boîte (avant : 4 Mio).
- La même borne de 101 vaut pour les `ChunkItem` d'un fichier d'échange (§ 13.1).

Un poste honnête n'a jamais pu dépasser ces valeurs. La version du protocole reste 1.

## Conséquences

- Un lecteur ne peut plus rien déposer dans le stockage des morceaux, ni remplir leur quota.
- Un `Editor` malveillant peut toujours déposer un mauvais morceau avant l'auteur du fichier.
  Les postes le refusent grâce à l'empreinte : il empêche la lecture du fichier, il n'en change
  pas le contenu. Il pouvait déjà retirer le fichier du secret.
- Un serveur malveillant ne gagne rien : il ne détient pas la clé, et il pouvait déjà retenir
  un morceau.
- Lire un fichier joint coûte un SHA-384 de plus, sur 100 Mio au plus.
- Un import KeePass ou un import de casier qui apporte des pièces jointes fait passer le coffre
  en v6.
- Restent à faire avec le transport des morceaux par les clients : leur retrait (ADR 0093,
  point 4).

## Alternatives écartées

- **Réserver `PutChunk` sans empreinte** : laisserait un `Editor`, ou un ancien `Editor` devenu
  lecteur qui avait déposé d'avance, choisir le contenu sans que personne le voie.
- **Empreinte sans réserver `PutChunk`** : un lecteur empêcherait encore la lecture de chaque
  nouveau fichier joint et remplirait le quota.
- **Une empreinte par morceau** : permettrait de refuser un morceau dès sa réception, mais
  ajouterait jusqu'à 101 × 48 octets par fichier joint à **chaque** version du secret.
- **Empreinte des boîtes scellées**, que le serveur pourrait vérifier : il faudrait la lui
  donner en clair, donc un changement du protocole qui lui apprendrait quelle version cite quel
  fichier joint.
- **Signer chaque morceau** avec la clé de l'appareil : plus lourd (une signature hybride de
  4 725 octets par morceau) et redondant avec la signature de la version qui porte l'empreinte.
- **Ajouter la clé 7 sans changer de version** : un lecteur antérieur refuse une clé inconnue ;
  le fichier passerait pour corrompu au lieu de « version non prise en charge ».
