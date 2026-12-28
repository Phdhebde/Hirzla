# ADR 0106 — Téléphone : ajouter un code TOTP en lisant un code QR

- Statut : accepté pour Android (§ 1 à 3 le 2026-12-25, § 4 le 2026-12-26) ; iOS attend son essai
- Date : 2026-12-25
- Ticket : HIR-97. Complète les ADR 0078 (§ 3), 0080, 0090 et 0098.

## Contexte

Un TOTP est un champ d'un secret (`format.md` § 8.3) : dans un casier synchronisé, il arrive
sur tous les appareils du compte. Dans le casier personnel, il reste sur le poste (ADR 0081).

Les sites donnent le TOTP par un code QR. Aujourd'hui l'utilisateur doit coller l'adresse ou la
clé dans Hirzla. L'ADR 0078 a laissé la lecture du code de côté : une dépendance de traitement
d'image verrait la graine. L'ADR 0081 a écarté ZXing et ML Kit sur Android pour la même raison.

Un utilisateur demande deux choses (2026-12-25) :

1. sur le téléphone, scanner un code QR pour poser le TOTP sur une entrée existante ;
2. reprendre ses codes de son application d'authentification.

Google Authenticator exporte ses comptes en codes QR `otpauth-migration://offline?data=…` : du
base64 d'un message protobuf, plusieurs comptes par code. Ce format n'est pas documenté par
Google. L'existence d'un export dans Microsoft Authenticator n'a pas été vérifiée.

Microsoft Authenticator sert aussi à **approuver une connexion par notification**. Ce n'est pas un
TOTP : la clé est propre à cette application et au service de Microsoft. Hirzla ne la reprend pas
et ne remplace pas cet usage. Seuls les comptes à code de six à huit chiffres sont concernés ici.

## Décision

**L'appareil photo du système lit le code et ouvre Hirzla, qui demande sur quel secret poser le
TOTP. Hirzla n'a ni permission de caméra, ni dépendance de lecture d'image.**

### 1. Entrée

- **Android** : filtre d'intention `VIEW` pour les schémas `otpauth` et `otpauth-migration`, aux
  conditions de l'ADR 0098 § 1 et § 2 : sans `BROWSABLE`, `dataString` seul, aucun extra.
- **Une activité à part, pas `MainActivity`.** Le système garde l'intention qui a ouvert une
  tâche, adresse et graine comprises, tant que la tâche est dans les applications récentes, et
  peut l'enregistrer pour la retrouver après un redémarrage. `TotpActivity` n'a pas d'écran : elle
  prend l'adresse, ouvre Hirzla sans elle et se termine. Elle est exclue des applications
  récentes, sans historique, et `persistNever`.
- **iOS** : même chemin, par le schéma `otpauth` déclaré par l'application. Si iOS réserve ce
  schéma aux Mots de passe, le lecteur de codes du système (VisionKit) dans Hirzla, qui demande
  la caméra. À trancher après essai.
- **Partout** : coller l'adresse ou la clé reste possible (ADR 0078 § 3).
- Le texte reçu fait au plus 4 096 octets (borne de l'ADR 0078), 16 Kio pour un export.

### 2. La graine passe hors du noyau : par où, et combien de temps

L'adresse contient la graine : c'est un secret, contrairement au lien de l'ADR 0098.

- La couche native la garde dans une seule case en mémoire, la transmet au noyau, puis l'efface.
  Une chaîne de Java ou de Swift ne s'efface pas à coup sûr : une copie peut rester dans la
  mémoire du processus jusqu'à sa fin. C'est déjà le cas d'une adresse collée.
- **Elle ne va jamais dans la vue web** : l'écran ne reçoit que l'émetteur et le compte.
- Hirzla ne l'écrit pas sur disque et ne la journalise pas. Elle est oubliée une fois posée, au
  verrouillage demandé dans Hirzla, à l'annulation et après deux minutes, téléphone en veille
  compris. Un verrouillage décidé par le noyau (délai) ne l'efface pas : les deux minutes
  s'en chargent.
- Un numéro désigne l'adresse affichée : un choix fait pour un code ne va jamais à celui qui l'a
  remplacé.

### 3. Parcours

1. L'utilisateur lit le code avec l'appareil photo et choisit Hirzla.
2. Hirzla demande de déverrouiller le coffre s'il ne l'est pas.
3. « Ajouter le code de *émetteur* (*compte*) » propose les secrets dont le titre ou le site
   ressemble à l'émetteur, une recherche, et « Créer un nouveau secret ».
4. Sur un secret qui a déjà un TOTP, l'écran le dit et demande de confirmer le remplacement :
   l'ancien code ne marcherait plus.
5. Hirzla affiche le premier code, à saisir sur le site pour terminer.

Rien n'est écrit sans un choix de l'utilisateur. Depuis la fiche d'un secret, « Ajouter un code
TOTP » explique d'ouvrir l'appareil photo ; ce secret est alors proposé en premier.

### 4. Export de Google Authenticator

- Décodé dans `hirzla-vault`, à côté de `totp::parse`, avec les mêmes bornes. Un compte HOTP ou
  hors bornes est refusé et nommé ; les autres sont gardés. Versions 1 et 2 du message ; une
  autre version, un message tronqué ou un champ du mauvais type refuse le code entier.
- L'écran liste les comptes. Chacun reçoit un secret existant, un nouveau secret, ou rien. Une
  ligne en tête crée un secret pour chaque compte restant, dans un casier choisi.
- Un export en plusieurs codes se lit code après code ; l'écran dit combien il en reste. Un code
  lu deux fois n'ajoute rien.
- Les comptes attendent **dix minutes après le dernier geste**, au lieu de deux : il peut y en
  avoir beaucoup. La graine d'un compte posé est effacée aussitôt.
- L'export s'affiche sur le téléphone qui porte Google Authenticator. **Ce même téléphone ne
  peut pas photographier son propre écran** : il faut un autre écran ou un autre appareil. Une
  capture affichée sur un ordinateur convient, mais **elle contient toutes les graines** : ni
  messagerie, ni photothèque en ligne, et on l'efface ensuite, corbeille comprise.
- L'interface conseille de garder l'ancienne application jusqu'à ce que chaque code ait servi.

### 5. Noyau

`TotpSet` et `TotpCreate` (ADR 0078) suffisent, pour un export aussi. La couche Rust de
l'application, qui garde déjà l'adresse reçue, décode l'export et récrit chaque compte en adresse
`otpauth://totp/`, que le noyau juge comme une autre. **Aucune opération nouvelle** : les codes 174
et 175, d'abord prévus, restent réservés. La graine ne passe pas dans un processus de plus, et la
vue web ne reçoit toujours que l'émetteur, le compte et un numéro.

## Points à vérifier sur un téléphone réel, avant de coder

Un essai se fait **avec Google Authenticator et Microsoft Authenticator installés** : les deux
peuvent se proposer pour le même code.

1. L'appareil photo du Pixel propose-t-il Hirzla pour `otpauth:` et `otpauth-migration:`, sans
   `BROWSABLE` ? C'est aussi l'essai en attente de l'ADR 0098 (HIR-78).
2. Que fait iOS de `otpauth:` quand Hirzla et Mots de passe sont installés ?
3. L'appareil photo garde-t-il un historique des codes lus ?

### Résultat de l'essai (2026-12-25, Pixel 10a, Android 17)

- **1, `otpauth:`** : avec Google Authenticator et Microsoft Authenticator installés, l'appareil
  photo du Pixel propose Hirzla **sans `BROWSABLE`**. Confirmé par le mainteneur. Le repli
  ci-dessous n'est pas retenu.
- **Trouvé pendant l'essai** : la version d'essai recevait l'adresse dans `MainActivity`. L'état
  du système (`dumpsys activity recents`) montrait ensuite l'adresse entière, graine comprise.
  D'où l'activité à part du § 1.
- `otpauth-migration:`, iOS (2) et l'historique de l'appareil photo (3) : pas encore vérifiés.

### Repli non retenu : un bouton « Scanner » dans Hirzla

Demandé par le mainteneur le 2026-12-25 : une autre application d'authentification ne doit pas
prendre la main. Android laisse choisir l'application, mais un choix « Toujours » fait autrefois,
ou l'appareil photo lui-même, peut désigner une autre. **Si l'essai 1 ne laisse pas choisir Hirzla
simplement, Hirzla lit le code elle-même**, depuis la fiche du secret : aucune autre application
ne reçoit alors la graine. Il faut la permission de caméra et une bibliothèque de lecture de QR,
qui voit la graine. Le choix de cette bibliothèque complétera cet ADR avant tout code.

## Conséquences

- Aucune permission ni dépendance nouvelle sur Android. L'extension de l'interface est la même
  que celle du lien d'invitation.
- **L'application appareil photo voit la graine**, comme pour toute application d'authentification
  ouverte de cette façon. Une autre application installée peut déclarer le même schéma : si
  l'utilisateur la choisit, elle reçoit la graine.
- Une application installée peut envoyer un faux code à Hirzla. Elle n'obtient qu'une
  proposition à l'écran ; le remplacement d'un TOTP existant est confirmé.
- Mot de passe et second facteur se trouvent dans le même coffre : qui l'ouvre a les deux. Un
  casier séparé pour les codes reste possible. L'interface le dit une fois, sans l'imposer.
- Le format de Google peut changer sans prévenir : un export inconnu est refusé, jamais deviné.
- Tests négatifs : schéma inconnu, adresse trop longue, HOTP, export tronqué ou de version
  inconnue, coffre verrouillé, remplacement refusé, délai dépassé.

## Alternatives écartées

- **ZXing ou ML Kit dans Hirzla** : dépendance d'image qui verrait la graine et permission de
  caméra ; ML Kit dépend des services Google (ADR 0080 § 7, ADR 0081). Retenu
  seulement comme repli, avec une bibliothèque sans service de Google.
- **Lire une capture d'écran** : la capture reste dans la photothèque, souvent sauvegardée en
  ligne.
- **Passer par une page web qui convertit l'export** : la graine partirait chez un tiers.
