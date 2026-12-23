# ADR 0098 — Android : ouvrir « Rejoindre mon compte » par le lien d'invitation lu en code QR

- Statut : accepté (2026-12-23, décision du mainteneur), **sous réserve des deux points à
  vérifier sur un téléphone réel** (plus bas) : ils n'ont pas été essayés avant l'acceptation.
- Date : 2026-12-22
- Ticket : HIR-19. Complète l'ADR 0081 (§ 1, étape 1) et l'ADR 0046.

## Contexte

Pour rejoindre son compte, le téléphone a besoin du lien d'invitation du serveur (ADR 0046,
ADR 0081 § 1). Le poste et la ligne de commande l'affichent déjà en code QR (`qrcodegen`,
« Afficher le lien d'invitation en code QR »). Sur le Pixel, l'appareil photo lit le code,
mais Hirzla ne reçoit rien : il faut copier le texte lu, ouvrir Hirzla, aller sur
« Rejoindre mon compte » et coller.

L'ADR 0081 a écarté la lecture du code par Hirzla elle-même : ZXing et ML Kit sont deux
dépendances, la seconde tirée des services Google (ADR 0080 § 7). Cela ne change pas.

Reste le chemin du système : l'appareil photo, ou Lens, lit le code et propose d'ouvrir
l'application qui a déclaré le schéma du lien. Le lien commence par `hirzla-invitation:`,
qui a la forme d'un schéma d'URI. La suite est du base64url, sans caractère à échapper.

Ce chemin ouvre une entrée nouvelle dans l'application : c'est ce qui demande un ADR.

## Décision

**`MainActivity` déclare un filtre d'intention pour le schéma `hirzla-invitation`. Un lien
reçu ainsi préremplit le champ « Lien d'invitation », et rien d'autre.**

### 1. Le filtre

```xml
<intent-filter>
    <action android:name="android.intent.action.VIEW" />
    <category android:name="android.intent.category.DEFAULT" />
    <data android:scheme="hirzla-invitation" />
</intent-filter>
```

- Sur `MainActivity`, déjà exportée (icône du lanceur) et `singleTask` : le lien arrive par
  `onCreate` ou par `onNewIntent`.
- **Sans `BROWSABLE` d'abord.** Avec cette catégorie, une page web ouverte dans un navigateur
  peut aussi lancer Hirzla avec un lien de son choix. Sans elle, seule une application
  installée le peut. On ne l'ajoute que si l'appareil photo du Pixel l'exige (point à
  vérifier n° 1).
- Les préfixes `hirzla-demande:` et `hirzla-accord:` (ADR 0046) ne sont pas déclarés : le
  téléphone n'a pas d'écran qui les prenne.
- Aucune permission nouvelle. Aucune dépendance nouvelle. Pas de Digital Asset Links : le
  schéma n'est pas `https`, Android ne vérifie rien et n'appelle aucun serveur.

### 2. Ce que la couche Kotlin fait du lien

- Elle ne lit que `intent.dataString`. Les extras et tout le reste de l'intention sont
  ignorés.
- Elle garde le lien si, et seulement si, l'action est `VIEW`, le texte commence par
  `hirzla-invitation:`, fait au plus 128 Kio (la borne d'`enrol_start`) et ne contient après
  le préfixe que l'alphabet base64url. Sinon il est jeté, sans message.
- Le lien gardé tient dans une case en mémoire, une seule. Un lien plus récent remplace le
  précédent. Il n'est ni écrit sur disque ni journalisé. Il est rendu une fois à la vue web
  par une commande de `HirzlaPlugin`, puis effacé de la case.
- Le lien n'est pas un secret (ADR 0046 : adresse, AC publique, empreinte publique). Il
  passe déjà par la vue web aujourd'hui, dans le champ de saisie.

### 3. Ce que l'écran en fait

Le lien **préremplit** le champ. L'utilisateur garde « Continuer ». Avant ce geste, rien ne
part vers le noyau ni vers le réseau : `enrol_start` reste la seule opération qui prend le
lien, et elle ne change pas. Le noyau le décode et le refuse s'il est mal formé
(`InvitationInvalid`), comme un lien collé.

L'écran dit d'où vient le lien, et ce qu'il désigne :

- une ligne « Lien reçu d'une autre application. Vérifiez qu'il vient de votre poste. » ;
- l'**adresse du serveur** portée par le lien (hôte et port), lue par le code Rust de
  l'application avec la fonction de décodage du noyau (`hirzla-sync`), affichée sous le
  champ. Elle s'affiche aussi pour un lien collé : c'est le seul élément que l'utilisateur
  peut reconnaître à l'œil. Le noyau reste seul juge du lien.

Selon l'état de l'application à l'arrivée du lien :

| État | Effet |
| --- | --- |
| Aucun coffre | « Rejoindre mon compte », étape 1, champ prérempli. |
| Un coffre au moins, ouvert ou non | « Ajouter un coffre » : l'utilisateur nomme le coffre, puis « Rejoindre un compte à la place » arrive sur le champ prérempli. Le coffre actif n'est ni ouvert ni touché. |
| Un enrôlement en cours (code affiché, attente du poste, comparaison d'empreinte, mot de passe) | Le lien est jeté. Annonce : « Un enrôlement est déjà en cours. » L'enrôlement en cours n'est jamais remplacé. |
| Une demande de saisie automatique en cours, ou l'écran de suppression d'un coffre | Le lien est jeté, avec la même forme d'annonce. |

Le lien ne choisit ni le nom du coffre, ni un mot de passe, ni un coffre existant. Il ne
fait franchir aucune étape.

### 4. Ce qu'un lien hostile obtient

N'importe quelle application installée peut envoyer un lien `hirzla-invitation:` à Hirzla
(et n'importe quelle page web si `BROWSABLE` est ajouté). C'est le même lien qu'un attaquant
peut déjà faire coller à l'utilisateur par un courriel. Ce qui change : il arrive sans
copier-coller, donc plus facilement.

- Sans « Continuer », il n'obtient rien : un champ prérempli.
- Avec « Continuer », le téléphone parle au serveur du lien, dont l'empreinte est dans le
  lien : un serveur de l'attaquant est donc accepté. Ce serveur ne reçoit que des clés
  publiques et l'adresse de rendez-vous (ADR 0081 § 3). L'enrôlement n'aboutit que si
  l'utilisateur saisit le code sur son poste et confirme l'empreinte du membre ; le paquet
  est scellé pour le téléphone.
- S'il relaie tout vers le vrai serveur, l'attaquant peut finir avec un téléphone rattaché
  à **son** serveur. Il y voit ce qu'un serveur voit (ADR 0003 : des opérations chiffrées,
  des métadonnées) et peut retenir des mises à jour. Il ne lit aucun secret.

L'affichage de l'adresse du serveur (§ 3) est la défense proposée contre ce dernier cas.
Elle ne vaut que si l'utilisateur la lit.

Une autre application peut déclarer le même schéma : Android demande alors laquelle ouvrir.
Elle recevrait un lien sans secret.

### 5. Repli si l'appareil photo n'ouvre pas le schéma

Si l'appareil photo du Pixel ne propose pas d'ouvrir un schéma qui n'est pas `https` (point
à vérifier n° 1), dans cet ordre :

1. un bouton « Coller » à côté du champ, qui lit le presse-papiers sur un geste de
   l'utilisateur. Un appui au lieu d'un appui long ; aucune entrée nouvelle ;
2. un filtre `ACTION_SEND` pour `text/plain` : « Partager » depuis l'appareil photo ou Lens
   vers Hirzla. Le texte reçu suit exactement les règles du § 2 et du § 3.

## Points à vérifier sur un téléphone réel

**État au 2026-12-23 : aucun des deux n'est vérifié.** Le mainteneur a décidé de coder sans
attendre ces essais et de les faire sur la version livrée. Le filtre codé est celui du § 1, sans
`BROWSABLE` ; aucun repli du § 5 n'est codé. Si un essai échoue, coller le lien reste possible
comme avant, et cet ADR est complété. Suivi : HIR-78 (version d'essai et codes de test).

1. **L'appareil photo propose-t-il d'ouvrir Hirzla ?** Avec une version d'essai qui porte le
   filtre du § 1 : lire le code QR affiché par le poste avec l'appareil photo, puis avec
   Lens. Si rien n'est proposé, refaire l'essai avec `BROWSABLE`. Sans appareil photo :
   `adb shell am start -a android.intent.action.VIEW -d "hirzla-invitation:…"` vérifie le
   filtre et l'écran, pas le lecteur.
2. **Le code se lit-il sur l'écran du poste ?** Un lien fait de 1 à 3 Kio selon l'AC (ADR
   0046). En mode octet et correction L, un code QR porte au plus 2 953 octets (version 40,
   177 modules de côté) ; au-delà, le poste refuse déjà de le dessiner
   (`invalid.link_too_long_qr`). Ordres de grandeur, à mesurer : une AC ECDSA donne un lien
   d'environ 1 Kio (version 22 à 25, 105 à 117 modules) ; une AC RSA 4096, près de 2,7 Kio
   (version 39 ou 40). À essayer avec le lien du serveur réel, fenêtre du poste à sa taille
   par défaut.

## Conséquences

- Rejoindre son compte depuis le Pixel : viser le code, « Ouvrir », nommer le coffre s'il y
  en a déjà un, « Continuer ».
- Une entrée de plus dans l'application, bornée à un texte qui préremplit un champ. À
  inscrire dans la cible de sécurité si les applications mobiles y entrent : elles sont
  aujourd'hui hors périmètre (`cible-de-securite.md` § 3.2).
- Travail : `AndroidManifest.xml`, `MainActivity` (`onCreate`, `onNewIntent`),
  `HirzlaPlugin` (une commande), `apps/mobile/src-tauri` (une commande, décodage de
  l'adresse), `apps/mobile/ui` (préremplissage, deux lignes, annonces), textes dans les cinq
  langues (ADR 0096). Tests : lien trop long, autre schéma, caractère hors alphabet, lien
  pendant un enrôlement, lien rendu une seule fois.
- Si le lien est trop dense pour une AC RSA, une version 2 du lien qui porterait l'AC en DER
  au lieu du PEM le raccourcirait d'un quart environ. C'est un changement de format du lien
  (ADR 0046 § 2) : un autre ADR.
- iOS : le même principe existe (schéma d'URL déclaré par l'application). Hors de ce lot.

## Alternatives écartées

- **Lire le code QR dans Hirzla** (ZXing, ML Kit, CameraX) : écarté par l'ADR 0081, et la
  permission `CAMERA` s'ajouterait à celles de l'ADR 0080 § 7.
- **Lien `https://hirzla.fr/…` vérifié (App Links)** : l'appareil photo l'ouvre à coup sûr,
  mais Android va chercher la preuve d'association sur hirzla.fr à l'installation, et le
  lien s'ouvre dans un navigateur quand Hirzla n'est pas installée. Le produit doit
  fonctionner en réseau isolé (règle 7), et un lien d'invitation n'a pas à passer par un
  site.
- **Lancer l'enrôlement dès l'arrivée du lien** : une application tierce ferait parler le
  téléphone à un serveur de son choix sans geste de l'utilisateur.
- **Garder le lien pour plus tard** (disque, ou tant que le coffre est verrouillé) : un lien
  ancien ressortirait hors de son contexte. Il vit en mémoire, le temps d'être montré.
