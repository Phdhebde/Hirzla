# Notes de version

Toutes les évolutions notables de Hirzla sont consignées ici, de la plus récente à la plus
ancienne. Les versions suivent la gestion sémantique des versions (`MAJEUR.MINEUR.CORRECTIF`) ;
la version de l'espace de travail Cargo, de l'application, de l'extension et l'étiquette Git
`vX.Y.Z` sont toujours égales (le flux de livraison le vérifie, ADR 0064).

Le corps de la page de chaque version sur GitHub reprend la section correspondante
(`.github/release-notes.md`).

## [Non publié]

### Application de bureau

- **Ouvrir une connexion SSH ou SFTP** (HIR-124, ADR 0109, lot 1). La fiche a un bouton « Ouvrir » qui
  lance le client OpenSSH du système dans un terminal, sans mot de passe ni clé dans la commande.
- **Se connecter avec une clé du coffre** (HIR-124, ADR 0109, lot 3). « Ouvrir »
  autorise une connexion à la machine dont l'empreinte est enregistrée ; toute autre demande ouvre une
  fenêtre qui montre la clé, la connexion et l'empreinte. Une empreinte différente et un agent transféré
  sont refusés. La clé ne quitte pas le noyau. Sous Windows, un dossier utilisateur dont
  le nom contient un espace ou un accent garde le fichier de clé de l'utilisateur.
- La fiche d'une clé SSH donne son type et dit pourquoi elle est inutilisable, le cas échéant.

### Noyau

- **Signer une connexion SSH avec une clé du coffre** (HIR-124, ADR 0109, lot 2) : le noyau sait lister les
  clés SSH et signer une demande de connexion avec une clé Ed25519, ECDSA P-256 ou P-384.
  Le format du coffre ne change pas.

## [2.6.1] — 2026-12-29

### Ouverture plus rapide

- **Application de bureau, ligne de commande et mobiles** (HIR-121) : à l'ouverture d'un coffre qui a des
  casiers partagés, les signatures sont vérifiées sur plusieurs cœurs à la fois. Elles le sont toujours
  toutes. Le format du coffre ne change pas.
- **Android** (HIR-120) : le noyau a la priorité de l'application tant qu'elle est à l'écran. L'ouverture
  pouvait prendre une dizaine de secondes.

### Extension

- **Deux raccourcis clavier** (HIR-116, ADR 0110) : `Alt+Maj+F` remplit la page quand un seul
  identifiant est enregistré pour ce site, sinon ouvre la fenêtre pour choisir ; `Alt+Maj+G` ouvre le
  générateur. `Alt+Maj+H` ouvre toujours la fenêtre.
- **Proposer d'enregistrer un mot de passe saisi** (HIR-118, ADR 0111), désactivé par défaut. Après une
  connexion avec un identifiant que Hirzla ne connaît pas, sa fenêtre propose de l'enregistrer. Une
  fois activé, le mode lit l'identifiant et le mot de passe à l'envoi du formulaire et les garde deux
  minutes au plus, en mémoire.

## [2.6.0] — 2026-12-28

### À lire avant de mettre à jour

- **Mettez à jour tous vos appareils** (postes, téléphone, extension) avant d'ajouter un deuxième
  identifiant à un secret ou de créer un profil. L'un ou l'autre fait passer le coffre au format v7,
  **sans retour** : une version 2.5.0 ou antérieure n'ouvre plus ce fichier. Dans un casier
  synchronisé, elle ne reçoit plus les changements de ces secrets, mot de passe compris. Tant que
  vous ne vous en servez pas, rien ne change. Faites une sauvegarde avant la mise à jour.
- **Extension** : elle demande la permission `storage`, pour garder trois réglages (oui ou non).
- La recherche rapide, le remplissage qui en part et le signal dans les pages sont désactivés
  tant que vous ne les avez pas acceptés.

### Application de bureau

- **Nouvelle présentation** (HIR-88). Une barre latérale montre les casiers, leurs dossiers, la
  corbeille et les réglages. La fiche a un seul bouton principal : copier le mot de passe, puis le
  code TOTP. Le menu « … » ne garde que les actions courantes, Ctrl+K donne toujours la liste
  complète. Tous les raccourcis existants gardent leur touche.
- La barre latérale ne déplie que le dossier où vous êtes et ceux qu'il contient (HIR-102). Un chevron
  signale les dossiers qui en contiennent d'autres.
- **Premier lancement en deux étapes** : le mot de passe maître, puis la reprise de vos mots de
  passe. Le kit de recouvrement a sa propre page, rappelée dans la barre latérale tant qu'il n'est
  pas créé.
- **Déplacer un secret vers un autre casier** (HIR-87, ADR 0103), un ou plusieurs à la fois. La
  fenêtre dit qui pourra lire le secret et qui ne le pourra plus avant de valider. Si les membres
  du casier d'arrivée changent entre-temps, rien n'est déplacé et l'accord est redemandé (HIR-93).
- **Plusieurs identifiants pour un même mot de passe** (HIR-108, ADR 0107) : adresse mail,
  téléphone, numéro client… Chacun a son libellé et son bouton « Copier », et la recherche les
  trouve tous. Mettez à jour tous vos appareils avant d'en ajouter un : une version plus ancienne
  ne verra plus les changements de ce secret.
- **Connexions SSH et SFTP** (HIR-110). « Ajouter » nomme SSH, SFTP et RDP, et propose « Clé SSH ».
  Le formulaire demande avec quoi se connecter (mot de passe, clé SSH ou les deux) et ne montre que
  l'utile. La fiche copie l'hôte et les commandes `ssh` et `sftp` toutes prêtes, sans secret dedans.
- **Profils** (HIR-112, ADR 0108) : nom, mail, téléphone et adresse d'une personne, à copier ligne par
  ligne ou l'adresse postale en une fois. Le remplissage des formulaires d'inscription viendra
  plus tard. Mettez à jour tous vos appareils avant d'en créer un.
- **La destination se cherche** (HIR-101) : la fenêtre « Déplacer » montre tous les casiers et leurs
  dossiers dans un seul arbre, sous un champ de recherche. Quelques lettres et Entrée suffisent pour
  ranger. La même fenêtre déplace un dossier, et « Nouveau dossier » y crée celui qui manque.
- Ctrl+Maj+N (Cmd+Maj+N sur macOS) crée un dossier depuis n'importe quelle liste ; Alt+D reste
  possible. Pendant une recherche, Ctrl+Retour arrière ou Ctrl+Suppr met à la corbeille le
  résultat désigné avec les flèches ou la souris, au lieu d'effacer le texte. Supprimer un dossier
  demande toujours une confirmation.
- La mise à la corbeille s'annule, par le message affiché ou par Ctrl+Z. Ctrl+Maj+A permet de
  choisir plusieurs secrets.
- **Recherche rapide** (HIR-91, ADR 0105), désactivée par défaut et proposée une fois : depuis
  n'importe quelle application, Alt+Maj+Espace (⌥⇧Espace sous macOS) ouvre une petite fenêtre de
  recherche. Entrée copie le secret, la fenêtre disparaît et vous revenez à votre travail. Des
  boutons ouvrent aussi le site, ou copient l'identifiant ou le code TOTP (HIR-94). Une grande
  fenêtre ouverte ailleurs se ferme, sauf pendant une saisie. Les touches se changent dans
  Réglages, Général. Non disponible sous Wayland.
- **Remplir depuis la recherche rapide** (HIR-95, ADR 0072) : ⌘ Entrée (Ctrl+Entrée) saisit
  l'identifiant et le mot de passe dans la fenêtre où vous étiez, sans appuyer sur Entrée.
- **Saisie automatique sous macOS** (HIR-95). Hirzla écrit dans les champs sans passer par le
  clavier, et un mot de passe ne va que dans un champ de mot de passe. macOS vous demande votre
  accord, application par application à partir de macOS 27.3.
- **Un navigateur est toujours annoncé avant une saisie**, même si vous aviez coché « Ne plus
  m'avertir » : Hirzla ne voit pas l'adresse du site.
- Les réglages s'ouvrent sur l'essentiel ; « Tous les réglages » affiche le reste.

### Android

- **Codes TOTP** (HIR-98, ADR 0078). La fiche d'un secret montre le code à usage unique, le temps
  qui lui reste et un bouton pour le copier. « Ajouter un code TOTP » accepte la clé ou l'adresse
  `otpauth://` donnée par le site. Remplacer ou retirer un code se fait depuis un poste.
- **Lire le code QR d'un site** (HIR-99, ADR 0106). Visez-le avec l'appareil photo et choisissez
  Hirzla : il propose les identifiants proches, une recherche ou un nouveau secret, et demande
  avant de remplacer un code. La clé n'entre pas dans l'interface web et est oubliée après deux
  minutes.
- **Profils** (HIR-112) : la fiche les affiche et les copie. Ils se créent depuis un poste.
- **Reprendre Google Authenticator** (HIR-100, ADR 0106 § 4). Lisez les codes QR de son export :
  Hirzla liste les comptes, à poser un par un ou à créer tous ensemble. Les codes à compteur
  (HOTP) ne sont pas repris.
- Un message affiché pendant qu'une fiche est ouverte passe au-dessus d'elle : il restait caché.

### Coffre et ligne de commande

- **Plusieurs identifiants pour un même secret** (HIR-106, ADR 0107). Un secret de type mot de passe
  garde son identifiant principal et peut en porter huit autres : mail, téléphone, numéro client.
  `hirzla set NOM --autre-identifiant U` en ajoute un, `hirzla get NOM --champ identifiants` les
  donne tous. La recherche les trouve.
- **Profils** (HIR-112, ADR 0108), un nouveau type de secret : `hirzla profil ajouter`, `voir` et
  `modifier`, et `hirzla get NOM --champ mail`.
- **Mettez à jour tous vos appareils avant de vous en servir.** Le coffre passe au format v7 au
  premier identifiant ajouté ou au premier profil : une version plus ancienne n'ouvre plus ce
  fichier, et ne reçoit plus les changements de ce secret dans un casier synchronisé.

### Extension de navigateur

- **Le bon identifiant proposé** (HIR-109, ADR 0107). Pour un secret à plusieurs identifiants,
  l'extension propose le mail ou le téléphone si le champ le demande, sinon le principal, et l'affiche
  avant le clic. « +2 » ou la flèche droite montre les autres. Se connecter avec un autre identifiant
  du même secret ne propose plus de créer un doublon.
- **Signal « Utiliser Hirzla » dans les pages de connexion** (HIR-96, ADR 0104), désactivé par
  défaut et proposé une fois. L'étiquette, près du champ de connexion, ouvre la fenêtre de
  l'extension. Elle ne montre ni compte ni état du coffre, et ne remplit rien. Chrome, Edge ou
  Brave 127, Firefox 149 au moins.
- Le signal et les clés d'accès s'activent séparément. Une extension dont les clés d'accès sont
  activées les garde à la mise à jour.
- Nouvelle permission `storage`, pour trois réglages (oui ou non) : ni site, ni compte.

## [2.5.0] — 2026-12-24

La version 2.4.0 n'a pas été publiée séparément : la 2.5.0 contient aussi tout ce que décrit la
section [2.4.0] de `CHANGELOG.md` (fichiers joints, serveur, organisation, correctifs).

### À lire avant de mettre à jour

- **Mettez à jour tous les postes d'un casier partagé** avant d'y ajouter un fichier joint ou d'y
  enregistrer une application. Le format du coffre passe en version 5 à la première liaison
  d'application et en version 6 au premier fichier joint ajouté. Ce passage est **sans retour** :
  une version 2.3.0 ou antérieure n'ouvre plus ce coffre. Un coffre sans l'un ni l'autre garde
  sa version. Faites une sauvegarde avant la mise à jour.
- **Serveur** : mettez à jour `hirzla-audit-verify` en même temps que `hirzlad`, et prévoyez
  l'archivage des journaux d'audit fermés, que le serveur ne supprime jamais.
- **Scripts** : un nouveau mot de passe maître de moins de 12 caractères est refusé, et le texte
  de certains messages de `hirzla` a changé ; les codes de sortie restent les mêmes.
- Les écrans « Organisation » et l'ouverture par le code QR sur Android n'ont pas encore été
  essayés sur un téléphone réel.

### Application de bureau

- **Nouvel écran principal.** La recherche garde le clavier ; casiers, dossiers et secrets se
  parcourent dans une seule liste, avec la fiche ou le contenu du dossier à droite. La barre
  latérale et la page d'accueil disparaissent.
- **Raccourcis clavier.** Une page les montre tous et permet de les changer ; un dossier ou un
  secret peut recevoir le sien. **Ctrl+K** (Cmd+K) ouvre maintenant les actions sur la ligne
  choisie ; la recherche se fait dans la liste.
- Réglage « Animations » : discrètes, partout ou aucune. Boutons moins arrondis.
- **Serveur, Organisation, Import et Historique en rubriques.** Les noms des rubriques sont à
  gauche, une seule s'affiche à droite, et tout se parcourt aux flèches. Un repère signale la
  rubrique qui attend une action ; « Voir le détail », dans le bandeau d'alerte, y mène.
- **Organisation** a sa propre page (**Alt+O**) ; elle était dans la page Serveur. Une règle
  changée et pas encore proposée porte la mention « modifié ».
- **Import** a sa propre page (**Alt+I**), une rubrique par provenance ; il était dans les
  réglages. Quitter une rubrique efface le mot de passe saisi.
- **Historique** d'un secret et **quarantaine** d'un casier s'affichent dans la page, sans
  fenêtre par-dessus.

### Application Android

- **Casiers et dossiers.** La liste se parcourt par casier puis par dossier, avec le chemin et la
  recherche en bas de l'écran. On peut créer un dossier, ranger un nouvel identifiant dans le
  dossier affiché et déplacer un secret dans son casier.
- **Fiche d'un secret** dans un panneau qui se ferme d'un glissement ou par le geste retour. Une
  note, une clé SSH ou un certificat a ses propres champs. Boutons moins arrondis.
- Écran « Organisation » : les comptes sans type publié passent en tête, et le type de compte se
  choisit par boutons dans la politique.

### Extension navigateur

- **Recherche dans les identifiants du site**, et parcours au clavier : flèches pour choisir,
  Entrée pour remplir. **Alt+E** enregistre l'identifiant saisi, **Alt+G** génère un mot de passe,
  **Alt+K** ouvre les clés d'accès, **Alt+L** verrouille le coffre.
- Le générateur, l'enregistrement et les clés d'accès ont chacun leur écran. Les autorisations
  demandées au navigateur ne changent pas.
- Fenêtre des clés d'accès : les flèches choisissent le compte, et le premier est choisi à
  l'ouverture.
- Correctif : « Utiliser un autre appareil » échouait dans Firefox et ses dérivés (Zen), sans
  proposer la clé de sécurité. L'extension ferme maintenant sa fenêtre et rend le focus à la page
  avant de passer la main au navigateur.

## [2.4.0] — 2026-12-23

### À lire avant de mettre à jour

- **Mettez à jour tous les postes d'un casier partagé** avant d'y ajouter un fichier joint ou d'y
  enregistrer une application. Le format du coffre passe en version 5 à la première liaison
  d'application et en version 6 au premier fichier joint ajouté. Ce passage est **sans retour** :
  une version 2.3.0 ou antérieure n'ouvre plus ce coffre. Un coffre sans l'un ni l'autre garde
  sa version. Faites une sauvegarde avant la mise à jour.
- **Serveur** : mettez à jour `hirzla-audit-verify` en même temps que `hirzlad`, et prévoyez
  l'archivage des journaux d'audit fermés, que le serveur ne supprime jamais.
- **Scripts** : un nouveau mot de passe maître de moins de 12 caractères est refusé, et le texte
  de certains messages de `hirzla` a changé ; les codes de sortie restent les mêmes.
- Les écrans « Organisation » et l'ouverture par le code QR sur Android n'ont pas encore été
  essayés sur un téléphone réel.

### Fichiers joints et format du coffre (ADR 0093, 0100, 0101)

- La référence d'un **fichier joint** porte maintenant l'empreinte de son contenu : un contenu
  remplacé par une autre personne du casier est refusé à la lecture (HIR-27). C'est la
  **version 6** du format. Un coffre y passe au premier fichier joint ajouté (import KeePass ou
  import d'un casier) ; une version antérieure de Hirzla ne l'ouvre plus ensuite. Les coffres
  existants s'ouvrent sans changement.
- **Casiers partagés** : mettez à jour tous les postes. Un poste plus ancien ne voit pas les
  modifications d'un secret qui porte un tel fichier joint.
- Serveur : seuls les rôles qui écrivent peuvent déposer un fichier joint. Quota de 1 Gio par
  casier (4 Gio avant) et de 4 Gio pour tout le serveur (HIR-30).
- Le contenu d'une opération reçue est décodé dans une limite fixe : un membre d'un casier
  partagé ne peut plus faire réserver autant de mémoire aux postes des autres (HIR-33).

### Mot de passe maître : 12 caractères au moins, tenus par le noyau (ADR 0097)

- Le noyau refuse un **nouveau** mot de passe maître de moins de 12 caractères, à la création
  d'un coffre, à l'inscription d'un appareil, au changement de mot de passe et au recouvrement,
  quel que soit le client. Un coffre existant s'ouvre toujours avec son mot de passe (HIR-71).
- **Scripts** : `hirzla init`, `passwd`, `coffres creer`, `coffres rejoindre`,
  `coffres enroler` et `recovery unlock` refusent désormais un mot de passe plus court lu sur
  l'entrée standard.
- API locale version 20 : erreur 18 `PasswordTooShort`.

### Messages de refus

- Un même refus se dit maintenant **de la même façon** dans la ligne de commande, l'application
  de bureau, Android et iOS, dans les cinq langues. Un script qui lisait le texte des messages de
  `hirzla` doit être revu ; les codes de sortie ne changent pas (HIR-59).

### Organisation : écrans sur le poste, Android et iOS (ADR 0086, HIR-39)

- Écran **« Organisation »** en mode Serveur : type du compte, échéance, règles appliquées,
  empreinte du casier de politique et sa confirmation. Sur le poste, dans la page Serveur ; sur
  un téléphone, dans les réglages.
- Un réglage que l'organisation impose est **grisé**, avec « Imposé par l'organisation ». Votre
  propre réglage est gardé et reprend effet si la règle tombe.
- Un propriétaire du casier de politique fixe le type et l'échéance de chaque compte, retire
  un compte échu des casiers partagés et propose une politique depuis un formulaire. La ligne de
  commande reste possible.
- Avant d'approuver une politique, l'application et `hirzla` affichent **toutes les règles
  proposées**, type de compte par type de compte.
- API locale version 22 : `OrgRulesRead`, la politique en vigueur pour tous les types.

### Application de poste

- Passe d'interface (HIR-75) :
  - en mode Serveur, la **fenêtre entière ne défile plus** : seule la page Serveur défile ;
  - à la **taille minimale de la fenêtre**, la fiche d'un secret tient dans sa colonne :
    titre plus petit, libellé au-dessus de la valeur, boutons qui restent dans la fenêtre ;
  - en mode Serveur, la **barre du haut** garde un champ de recherche utilisable : ses
    boutons deviennent des icônes plus tôt, l'état du serveur est une vraie pastille, rouge
    quand l'empreinte reste à confirmer ;
  - dans un **dialogue long** (nouveau secret, modification), le titre et les boutons
    restent en place et le refus s'affiche juste au-dessus des boutons ;
  - les champs, leurs aides et leurs boutons sont **espacés régulièrement** dans la page
    Serveur, les réglages et plusieurs dialogues ;
  - un refus du lien d'invitation, de l'adresse ou de l'empreinte du serveur **disparaît dès
    que vous corrigez la saisie**.
- Une **annonce** (« Mot de passe de … copié », par exemple) ne reste plus à l'écran quand
  le coffre se verrouille : elle pouvait y laisser le titre d'un secret quelques secondes
  (HIR-81).
- Les **sites** affichés dans la fiche d'un secret sont cliquables : un clic ouvre, dans le
  navigateur du système, la première adresse `http` ou `https` du secret sur ce site (HIR-48).

### Extension

- La fenêtre de l'extension et celle des clés d'accès suivent la **charte** de l'application
  (HIR-75) : polices Space Grotesk et JetBrains Mono embarquées, boutons en pilule, action
  principale en Fonte et non plus en Braise, cartes à fond gris sans bordure, survol et focus
  en gris neutre, thème sombre sur fond Fonte avec le logo qui s'y lit.
- La fenêtre tient dans la **hauteur que le navigateur lui accorde** : l'en-tête, le site et
  le bouton du bas restent en place, le reste défile. Le formulaire d'enregistrement s'affiche
  seul, ses boutons toujours visibles.
- Un coffre verrouillé ou à créer s'annonce comme un **état**, plus comme une alerte ; avec
  plusieurs coffres, « Ouvrir Hirzla » vient après la phrase qui l'explique et n'est plus une
  seconde action principale.
- Sans l'hôte ou le noyau, le générateur n'est plus proposé ; le réglage des clés d'accès ne
  reste que si le mode est activé, pour pouvoir le désactiver.
- La politique de sécurité du contenu des pages de l'extension gagne `font-src 'self'`, pour
  ses seules polices embarquées. Aucune ressource distante n'est chargée.

### Application Android

- L'interface existe en **français, anglais, espagnol, italien et allemand** et suit la langue
  du téléphone (HIR-63), messages de refus et demandes d'empreinte compris (HIR-59).
- **Saisie automatique dans une application** (ADR 0092 § 3, HIR-32) : après un remplissage
  confirmé, la case « Enregistrer l'application *Nom* (*paquet*) pour ce secret » range
  l'application dans le secret, par son nom de paquet et l'empreinte de son certificat de
  signature. La fois suivante, le secret est proposé en tête et rempli sur un seul geste. La
  fiche du secret liste les applications enregistrées et permet de les retirer.
- Une application dont le formulaire peut être une page web (navigateur, vue web) n'est
  jamais enregistrée : l'avertissement reste à chaque remplissage.
- Le service de saisie automatique refuse un formulaire dont l'identifiant et le mot de
  passe n'appartiennent pas à la même page, et une réponse ne va plus à une demande qui a
  remplacé celle que vous aviez à l'écran.
- **Rejoindre un compte par le code QR** (ADR 0098, HIR-19) : Hirzla se déclare au système pour
  ouvrir les liens `hirzla-invitation:`. L'appareil photo qui lit le code affiché par le poste
  peut alors ouvrir « Rejoindre mon compte », lien prérempli ; rien ne part avant
  « Continuer ». Non vérifié sur un téléphone réel : si l'appareil photo ne propose pas Hirzla,
  copiez le texte lu et collez-le, comme avant.
- « Rejoindre mon compte » affiche l'adresse du serveur désigné par le lien, collé ou reçu.
- Passe d'interface (HIR-75) :
  - l'écran **« Supprimer ce coffre »** se lit depuis le haut, comme les autres formulaires ;
  - une **action destructrice** est une pilule à contour rouge, plus un simple texte ;
  - avec plusieurs coffres, le **nom du coffre** garde sa place dans la barre d'un petit
    téléphone, et sa pastille a la hauteur d'un doigt ;
  - une **recherche sans résultat** le dit (« Aucun secret ne correspond à cette
    recherche. ») au lieu d'inviter à ajouter un premier identifiant ;
  - un secret **sans identifiant** n'affiche plus de ligne « Identifiant » vide avec un
    bouton de copie.

### Serveur `hirzlad`

- **Rotation du journal d'audit** (ADR 0102, HIR-28) : au-delà de 64 Mio
  (`--audit-file-max-mib`, 1 à 1 024), `audit/server.log` est fermé sous le nom
  `server-<date>-<identifiant>.log` et un nouveau journal lui fait suite. Le serveur ne supprime
  jamais un fichier fermé : archivez-les hors du serveur. Un script qui ne lit que `server.log`
  doit aussi lire les fichiers fermés ; les séquences repartent à 0 dans chaque fichier.
- **Échecs d'authentification regroupés** : au-delà de 8 en 10 minutes pour une même source ou
  un même appareil, ils sont comptés dans un seul événement, `authentication_failures_grouped`
  (4) ou `admin_login_failures_grouped` (46). Un inconnu ne peut plus remplir le journal.
- `hirzla-audit-verify` accepte plusieurs journaux, du plus ancien au plus récent, et vérifie que
  chacun continue le précédent. **Mettez-le à jour avec le serveur** : une version antérieure
  refuse un journal qui contient les nouveaux événements.
- **TLS** : le canal des appareils négocie d'abord `SecP384r1MLKEM1024` (P-384 et ML-KEM-1024),
  conforme à l'avis de l'ANSSI du 18 décembre 2026 sur les courbes d'au moins 384 bits.
  `X25519MLKEM768` reste accepté pour les postes en version 2.3.0 ou antérieure.
- **Boîte aux lettres** (ADR 0099, HIR-26) : un pair non authentifié ne peut plus retirer le
  message destiné à un appareil. Les postes déjà installés n'ont rien à changer.
- `hirzlad` ne s'arrête plus quand le programme qui lit sa sortie d'erreur se ferme (HIR-80).
- Une connexion au port d'administration coupée aussitôt par le pair est maintenant inscrite au
  journal comme les autres échecs (HIR-80).

### Format du coffre version 5 et API locale version 21 (ADR 0092 § 3)

- Un secret peut porter des **liaisons d'application** (`apps`). Le fichier passe en
  version 5, **sans retour**, à la première liaison enregistrée ; un coffre sans liaison
  garde sa version.
- API locale version 21 : `MatchApp`, `FillApp`, `ReadApps`, et les liaisons à ajouter ou à
  retirer dans `Update`. Profil complet seulement.
- **Casiers partagés** : un noyau antérieur met de côté la version d'un secret qui porte une
  liaison, garde la dernière version qu'il sait lire, et n'applique pas les modifications
  suivantes de ce secret tant qu'il n'est pas mis à jour. Mettez à jour tous les postes d'un
  casier partagé avant d'y enregistrer une application.
- L'application de poste, iOS et la ligne de commande conservent les liaisons mais ne les
  affichent pas encore (HIR-72).

## [2.3.0] — 2026-12-13

### À lire avant de mettre à jour un serveur `hirzlad`

- **Sauvegardez le répertoire de données de `hirzlad` avant la mise à jour.** Le serveur 2.3.0
  le fait passer en version 6 dès qu'un casier de politique d'organisation est enregistré
  (dès `init` pour un nouveau serveur). Ce passage est **sans retour** : un `hirzlad` 2.2.0 ou
  antérieur refuse ensuite ce répertoire, et la seule façon de revenir en arrière est de
  restaurer la sauvegarde.
- Mettez à jour tous les postes avant de poser la règle 11 `update_source` dans une politique
  d'organisation : un noyau 2.2.0 ou antérieur refuse d'ouvrir un coffre dont la politique la
  porte (ci-dessous, « Mise à jour depuis l'application »).

### Interface en cinq langues (ADR 0096)

- L'application de bureau, l'extension, la ligne de commande `hirzla`, l'outil
  d'administration de `hirzlad`, l'hôte natif, les messages de démarrage du noyau et
  `hirzla-audit-verify` existent en **français, anglais, espagnol, italien et allemand**.
- Application de bureau : nouveau réglage **Langue** (`Système` par défaut). Extension : langue
  du navigateur. Lignes de commande : `HIRZLA_LANG`, puis les variables de langue POSIX
  (`LC_ALL`, `LC_MESSAGES`, `LANG`, `LANGUAGE`), puis la langue choisie dans l'application.
  **Quand aucune des cinq langues n'est trouvée, l'interface est en anglais** : sur un poste
  dont le système n'est pas en français, vérifiez ce réglage.
- Ne changent pas de langue : sous-commandes et options de `hirzla` et `hirzlad`, codes de
  sortie et d'erreur, sorties `--json`, journal d'audit, données du coffre, liste de mots du
  générateur (française). Les scripts existants continuent de fonctionner.
- Applications Android et iOS : toujours en français.

### Mise à jour depuis l'application (ADR 0094)

- L'application de bureau peut rechercher une nouvelle version, télécharger l'installeur et le
  lancer. **Désactivée par défaut** : rien ne part sur le réseau tant que l'interrupteur de
  Réglages n'est pas allumé. La source proposée est la page des versions GitHub de Hirzla ; un
  miroir interne `https://` peut la remplacer.
- L'application ne fait confiance qu'à un **avis de version signé par la clé d'éditeur**
  (`hirzla-avis-<plateforme>.avis`, joint à chaque version à partir de celle-ci) et compare
  l'empreinte SHA-384 de l'installeur téléchargé avant de le lancer. Windows : MSI lancé après
  verrouillage des coffres. macOS : le `.pkg` s'ouvre dans Installer. Linux : l'application
  signale la version, l'installation reste celle du gestionnaire de paquets.
- Un parc peut imposer ou interdire la source : règle 11 `update_source` de la politique
  d'organisation (mode Serveur) ou fichier d'administration `mise-a-jour.conf` (répertoire
  d'installation sous Windows, `/Library/Application Support/Hirzla/` sous macOS,
  `/etc/hirzla/` sous Linux).
- En réseau isolé, rien ne change : la mise à jour hors ligne signée (`.hirzla-maj`) et
  l'installeur restent les voies prévues.

### Application de poste

- Un **double-clic** sur un secret de la liste ouvre son site (première adresse `http` ou
  `https`) dans le navigateur du système.

### Types de compte et politique d'organisation (ADR 0086, lot A)

- Un compte peut être typé (interne, prestataire, machine) et une organisation peut
  imposer, par un **casier de politique** signé à quorum, des règles à ses postes : délai de
  verrouillage et durée du presse-papiers plafonnés, méthodes de déverrouillage interdites,
  export interdit, échéance d'un compte. Le serveur ne peut pas assouplir une politique : un
  refus de sa part ne rend pas au poste des règles plus lâches.
- Ligne de commande seulement : `hirzla organisation politique`, `creer-politique`,
  `confirmer`, `comptes`, `type`, `proposer FICHIER`. L'application de poste n'a pas encore
  d'écran pour ces fonctions.
- Un compte échu est refusé à l'authentification par le serveur ; à l'ouverture, le poste
  synchronise d'abord le casier de politique pour tenir compte d'une échéance prolongée.
- Serveur : `hirzlad admin casier-de-politique`, lien d'invitation version 2 (`invitation --v1`
  pour l'ancien format), événements d'audit 26 (`account_kind_set`) et 27
  (`org_policy_changed`).
- **Le répertoire de données du serveur passe en version 6** à l'enregistrement du casier de
  politique (dès `init` pour un nouveau serveur). Ce passage est sans retour : un `hirzlad`
  2.2.0 ou antérieur refuse ensuite ce répertoire. Sauvegardez-le avant la mise à jour.
- API locale version 18 (`docs/api-locale.md` § 27).

### Extension

- Enregistrer un identifiant ou créer une clé d'accès propose maintenant le **casier** et le
  **dossier** de destination : le casier personnel, ou un casier partagé où vous écrivez
  (API locale version 19 : `SaveTargets`, `CreateIn`). Un noyau plus ancien enregistre dans
  le casier personnel, comme avant.
- Un mot de passe généré dans l'extension est enregistré **avant** d'être rempli
  (« Enregistrer et remplir ») : un clic dans la page fermait la fenêtre et le mot de passe
  n'était gardé nulle part.
- Le mode clés d'accès s'active même quand l'invite d'autorisation du navigateur ferme la
  fenêtre de l'extension, et atteint les onglets `https` déjà ouverts.

### Corrections

- `hirzla-audit-verify --known-checkpoint` accepte le fichier écrit par
  `hirzlad admin point-de-controle`.
- Application : le coffre lié au poste (ADR 0087) s'affiche « Coffre lié au poste » dans
  Réglages › Déverrouillage, et non plus « Méthode inconnue ».
- Import KeePass : le message d'erreur décrit les bases réellement acceptées (KDBX 3.1 et 4,
  avec ou sans fichier clé).
- Ligne de commande : après `accord envoyer`, le conseil donné est `hirzla serveur sync`.

### Licence

- Hirzla est distribué sous GNU AGPL 3.0 ou ultérieure **seule** (`AGPL-3.0-or-later`). La
  licence particulière que l'auteur proposait en option est retirée (`LICENSING.md`,
  ADR 0095, qui remplace l'ADR 0074). Rien ne change pour l'usage, le déploiement ni la
  redistribution, déjà régis par l'AGPL.
- L'accord de contribution reste demandé ; son texte passe en version 1.1 (`CLA.md`).

### Documentation

- Nouveau site de documentation, <https://docs.hirzla.fr/>, réécrit à partir du code, avec un
  résumé en anglais. Les notes de version ne promettent plus de signature GPG de `SHA256SUMS`
  tant que la clé de livraison n'est pas publiée : seule la 1.0.0 en porte une.

### Dépendances

- `serde_json` 1.0.157 (RUSTSEC-2026-0649 et RUSTSEC-2026-0650).
- `ecdsa` 0.17.1 et `serde` 1.0.230, à la place de versions retirées de crates.io.
- Application de bureau seulement, pour la mise à jour en ligne : `ureq` 3.6 et
  `rustls-platform-verifier` 0.7.

## [2.2.0] — 2026-12-03

### Serveur `hirzlad` : limites de ressources (ADR 0093)

Correctifs issus d'une revue de sécurité interne du serveur (`docs/evaluation/revue-interne.md`,
R12 à R20). Aucun ne touche au chiffrement : ils bornent ce qu'un pair peut faire consommer
au serveur. **Mettez à jour le serveur.**

- **Morceaux de fichiers joints** : un casier garde au plus 4 Gio de morceaux, comptés à
  part de son journal. Au-delà, l'envoi d'un fichier joint est refusé (code 8) ; les
  écritures de secrets continuent. Ce compte n'existait pas.
- **Avant l'authentification** : une trame qui annonce plus de 64 Kio coupe la connexion
  avant que son corps soit lu (128 Kio sur le port d'administration). Une connexion non
  authentifiée pouvait jusque-là faire retenir 16 Mio au serveur.
- **Décodage borné** : une trame reçue d'un appareil se décode en 2^19 éléments CBOR au
  plus, et une opération aussi. La limite par opération est une règle de format
  (`format.md` § 7.1), appliquée par le serveur et par les appareils ; `FORMAT_VERSION` ne
  change pas. Les plus grandes opérations légitimes comptent moins de 80 000 éléments.
- **Un seul `hirzlad` par répertoire de données** : `serve` et `init` prennent un verrou
  exclusif sur le fichier vide `hirzlad.lock`. Un second processus sur le même répertoire
  est refusé au démarrage. Ne supprimez pas ce fichier pendant que le serveur tourne.
- **Serveur scellé** : la file des événements d'administration vus avant le descellement
  est bornée. Ce qui dépasse est compté, puis consigné au journal d'audit par le nouvel
  événement `admin_events_dropped` (code 45, `docs/evenements.md` § 4.5).
- **`hirzla-audit-verify`** : une version antérieure refuse un journal qui contient
  l'événement 45. Mettez l'outil à jour en même temps que le serveur.
- La version du protocole de synchronisation ne change pas.

### Supprimer un coffre de l'appareil (ADR 0091, partie A)

- L'application de poste, la ligne de commande (`hirzla coffres supprimer ALIAS`),
  l'application Android et l'application iOS suppriment un coffre de l'appareil : fichier
  du coffre, annexe du mode Serveur, clés matérielles de ses méthodes de déverrouillage.
- Le noyau n'efface que si le coffre vient d'être rouvert, depuis moins de 60 secondes, par
  le mot de passe maître ou une méthode inscrite. Un refus de cette preuve n'efface rien et
  laisse la confirmation ouverte.
- La suppression retire l'accès par l'application. Elle ne réécrit pas le fichier : elle ne
  garantit pas l'effacement physique sur un SSD ou un système de fichiers journalisé.
- **Coffre relié à un serveur** : l'appareil reste inscrit au serveur et dans les casiers.
  Révoquez-le depuis un autre appareil pour que les casiers partagés changent de clé.
- API locale : opération `VaultErase` (17), version 17 (`api-locale.md` § 26), profil
  complet seulement.

### Remplissage automatique (ADR 0092)

- **Casiers partagés** : un secret d'un casier partagé lisible, enregistré pour l'hôte
  exact, est maintenant proposé au remplissage. Seuls les casiers personnels l'étaient.
  Les règles restent les mêmes : hôte exact, origine `https`, secret actif.
- **Android** : la confirmation d'un remplissage propose, case cochée par défaut, d'ajouter
  l'origine `https` du formulaire aux adresses du secret choisi. Le remplissage suivant de
  cet hôte propose le secret directement. Aucun changement de format ni d'API.
- **Android** : l'écran « Remplir » permet de changer de coffre, de l'ouvrir et de revenir à
  la même demande.

### Application iOS (en développement, hors livraison, ADR 0090)

- Application native SwiftUI sur le noyau embarqué : création et ouverture d'un coffre,
  Face ID, liste, révélation, copie, codes TOTP, modification.
- Plusieurs coffres, enrôlement d'un appareil, mode Serveur et synchronisation, comme sur
  Android. Les coffres d'un téléphone sont gérés par une bibliothèque commune aux deux
  applications.
- Méthode de déverrouillage par le trousseau iOS (type 9).
- Elle ne fait pas partie des fichiers de cette version.

### Applications mobiles : installation

- `docs/installer-sur-un-telephone.md` décrit l'installation sur un iPhone ou un téléphone
  Android, avec un script pour chacun (`apps/ios/scripts/install-iphone.sh`,
  `apps/mobile/scripts/install-android.sh`). L'application Android reste hors livraison.

### Dépendances

- `pin-project-lite` 0.2.19. Les versions 0.2.14 à 0.2.18 ont été retirées de crates.io le
  2 décembre 2026 : la macro acceptait des déclarations que `pin-project` refuse.

### Limites connues

- Les morceaux d'un fichier joint retiré d'un secret ne sont pas encore effacés du serveur ;
  le quota de 4 Gio par casier borne leur croissance (ADR 0093, point 4, à trancher).
- Le contenu scellé d'une opération est encore décodé sans limite d'éléments par les
  appareils du casier : un membre qui peut y écrire peut leur faire consommer de la mémoire
  (revue interne, R20).
- `hirzlad` s'arrête aussitôt sur `SIGTERM`, sans événement d'arrêt au journal d'audit
  (ADR 0093, point 5, à trancher). Les écritures déjà acquittées ne sont pas perdues.
- Le départ d'un appareil du serveur à la suppression d'un coffre (ADR 0091, partie B) et
  l'association d'un secret à une application Android (ADR 0092, § 3) ne sont pas codés.
- Le numéro unique d'API locale par livraison (ADR 0088) n'est pas encore appliqué.

## [2.1.0] — 2026-12-01

### Appareil perdu ou volé

- **« Vos appareils »** (Réglages, partie Serveur de l'application ; `hirzla appareil liste`
  en ligne de commande) : chaque appareil de votre compte, avec sa date d'inscription, son
  code d'enrôlement, les casiers qu'il peut lire et s'il est révoqué. Un téléphone perdu se
  retrouve et se révoque depuis cette liste.
- **Secrets à changer** : après une révocation, l'application liste les secrets que
  l'appareil révoqué pouvait lire. La révocation empêche de lire ce qui est écrit ensuite ;
  elle ne retire pas ce qu'il a déjà lu.
- **Effacement à la révocation (ADR 0089)** : à sa prochaine connexion, un appareil révoqué
  reçoit sa révocation, la vérifie avec la clé de membre qu'il détient, puis efface ses
  casiers partagés et son rattachement au serveur. Son casier personnel et le coffre sont
  gardés. C'est une mesure coopérative : un appareil qui reste hors ligne, ou un client
  modifié, ne l'applique pas. Changez quand même les mots de passe sensibles. Un serveur ne
  peut pas déclencher cet effacement : sans révocation signée par la clé de membre, rien
  n'est effacé.
- Un appareil volé avec la clé de membre, et présent dans aucun casier, se révoque lui aussi
  (ADR 0066, `PostRevocation`).
- Un refus du serveur à la connexion nomme ses deux causes possibles (appareil révoqué ou
  inconnu) sans dire laquelle, comme le veut le protocole.

### Coffre lié au poste (ADR 0087)

- Mode facultatif où le mot de passe seul n'ouvre plus le coffre : il faut aussi une clé
  gardée par le matériel de l'appareil (Secure Enclave sur macOS, puce de sécurité Android).
  Une copie du fichier devient bien plus coûteuse à attaquer hors de l'appareil, même avec
  le mot de passe. En ligne de commande : `hirzla methods bind` et `unbind`. L'application
  ne le propose pas encore.
- Format du coffre version 4 pour un coffre lié seulement ; un nouveau coffre reste en
  version 3.

### Application de poste

- Nouvelle présentation : surfaces planes, boutons en pastille, pastilles de type, accueil
  et prise en main en quatre étapes.
- Réglages en trois catégories ; méthodes de déverrouillage avec un état lisible.
- Palette de commandes groupée ; générateur sous le champ du mot de passe.
- Les membres d'un casier s'affichent dans un panneau latéral, avec ce que chaque rôle
  permet. Le panneau se ferme d'un clic à côté, et la page ne défile plus sous un dialogue.

### Serveur `hirzlad`

- Message de protocole 70 (`DeviceRevokedNotice`) : remis seulement à un appareil révoqué qui
  prouve détenir sa clé ; tout autre reçoit le refus habituel. La version du protocole ne
  change pas. **Mettez à jour le serveur** pour que l'effacement à la révocation fonctionne :
  un serveur 2.0 continue de refuser l'appareil sans rien lui faire effacer.
- API locale, famille Serveur : opération `MemberDevices` (198), code `device_revoked` (94).

### Application Android (en développement, hors livraison)

- Écrans refaits sur le modèle de l'application de poste ; choix du casier dans une
  feuille du bas ; « Vos appareils » et code d'enrôlement dans les réglages.
- Une synchronisation qui échoue dit pourquoi (serveur injoignable, hors ligne).
- Bibliothèques natives alignées sur les pages de 16 Ko (Android 15 et suivants).
- Elle ne fait pas partie des fichiers de cette version.

### Limites connues

- Le retrait d'un membre d'un casier (départ d'un employé) n'efface pas encore le casier de
  ses appareils (ADR 0089, point ouvert).
- Le numéro unique d'API locale par livraison (ADR 0088) n'est pas encore appliqué.

## [2.0.0] — 2026-11-26

### Plusieurs coffres par appareil (ADR 0085)

- Un appareil tient jusqu'à 16 coffres côte à côte : le vôtre, celui d'une organisation,
  celui de chaque client. Chaque coffre garde son mot de passe maître, ses méthodes de
  déverrouillage, son serveur et ses règles. Chacun se verrouille et s'ouvre seul ; aucun
  coffre n'en ouvre un autre.
- **Un noyau par coffre.** Chaque coffre est servi par son propre processus `hirzla-core` :
  les clés d'un coffre ne partagent jamais la mémoire d'un autre. Trois coffres de trois
  serveurs sont trois identités sans lien, qu'aucun serveur ne peut recouper.
- **Registre des coffres** : une liste locale (alias, fichier, coffre par défaut), sans clé
  ni secret. L'alias est choisi par vous et reste lisible sans déverrouiller le coffre.
- **Ligne de commande** : `hirzla coffres` liste les coffres ; `coffres creer`, `rejoindre`
  et `enroler` en créent un de plus (coffre Self, nouveau compte sur un serveur, appareil de
  plus de votre compte) ; `ajouter`, `renommer`, `defaut` et `retirer` gèrent la liste.
  `--coffre ALIAS` (ou `HIRZLA_COFFRE`) choisit le coffre d'une commande.
- **Application** : dès que deux coffres sont inscrits, un onglet par coffre choisit le
  coffre affiché. La palette (Ctrl+K) cherche aussi dans les autres coffres ouverts et
  nomme le coffre de chaque résultat. La zone de notification montre l'état de chaque coffre
  et propose « Tout verrouiller ».
- **Extension** : pour un site, chaque coffre ouvert propose ses identifiants et ses clés
  d'accès, marqués du nom de leur coffre. Un nouvel identifiant s'enregistre dans le coffre
  que vous choisissez. Un coffre verrouillé n'est jamais ouvert d'office.
- **Rien à faire pour un poste à un seul coffre** : il est inscrit de lui-même sous l'alias
  `principal` et se comporte comme avant. Aucune migration.
- API locale version 16 (`docs/api-locale.md` § 25) : opération `VaultInfo`. Aucun
  changement du format du coffre, du protocole de synchronisation ni du serveur `hirzlad`.

### Pourquoi une version majeure

- Le noyau d'un coffre inscrit écoute à un point de connexion propre à ce coffre, et non
  plus au point par défaut. Un outil qui parlait au noyau par le point par défaut sans passer
  par `hirzla` doit suivre le registre, ou donner son point de connexion (`--socket`).
  `sdk/go` reçoit toujours son point de connexion de l'appelant : donnez-lui celui du coffre
  (`core-<identifiant>.sock`, § 25.2).
- Mettez à jour ensemble l'application, la ligne de commande et l'extension : ils sont
  livrés dans le même installeur.

### Application Android (en développement, hors livraison)

- L'application Android tient elle aussi plusieurs coffres, un processus par coffre. Elle
  ne fait pas partie des fichiers de cette version.

### Limites connues

- Un coffre de plus se crée, se renomme et se retire en ligne de commande ; l'application
  ne le fait pas encore.
- Aucune copie de secret d'un coffre à l'autre.
- L'agent gateway Hornn reste à un coffre.

## [1.2.0] — 2026-11-24

### Adresses web et étiquettes modifiables (ADR 0082)

- Application : le formulaire de modification d'un secret montre ses adresses web et ses
  étiquettes, et permet d'en ajouter, d'en corriger ou d'en retirer. Jusqu'ici, elles ne se
  saisissaient qu'à la création. Adresses : mots de passe et codes TOTP ; étiquettes : tous
  les secrets modifiables, connexions SSH et RDP comprises. Un code TOTP peut aussi recevoir
  des adresses dès sa création.
- Ligne de commande : sur un secret existant, `hirzla set NOM --url U --tag T` ajoute ces
  éléments, `--retirer-url U` et `--retirer-tag T` les retirent ; sans `--identifiant` ni
  `--generer`, la valeur du secret n'est plus redemandée.
- Seuls les éléments ajoutés et retirés sont transmis, jamais la liste entière : un ajout
  fait entre-temps sur un autre appareil est conservé.
- API locale version 15 (`docs/api-locale.md` § 24). Aucun changement du format du coffre
  ni du protocole de synchronisation.

### Clés d'accès (passkeys, ADR 0079)

- Hirzla crée et utilise des clés d'accès WebAuthn dans le navigateur. La clé privée est
  gardée dans le coffre, synchronisée comme les autres secrets, et ne quitte jamais le
  noyau : il signe lui-même les défis des sites (ES256 ou Ed25519).
- Extension : nouveau réglage **Clés d'accès**, désactivé par défaut. Activé, il demande
  l'accès aux sites `https` et intercepte `navigator.credentials` dans le cadre principal.
  Chaque création ou connexion se confirme dans une fenêtre de Hirzla. « Utiliser un autre
  appareil » rend la main à l'authentificateur du navigateur.
- Protection contre l'hameçonnage : le noyau ne signe que pour le site lui-même ou l'un de
  ses domaines parents, jamais pour un suffixe public (liste des suffixes publics compilée,
  sans réseau). Il construit lui-même le `clientDataJSON` à partir de l'origine donnée par
  le navigateur.
- Vérification de l'utilisateur annoncée au site seulement si le coffre a été ouvert il y a
  moins de 5 minutes. Compteur de signatures toujours à 0, clé déclarée sauvegardée, AAGUID
  propre à Hirzla.
- Application : fiche « Clé d'accès » (site, compte, nom affiché), sans jamais montrer la
  clé privée.
- API locale version 14 (`docs/api-locale.md` § 23) ; dépendances `coset` (COSE, CBOR) et
  `psl` (liste des suffixes publics). Hors de la configuration évaluée CSPN.

### Sécurité des dépendances

- `url` 2.5.9 (RUSTSEC-2026-0592 : dépassement de pile sur des adresses `blob:` imbriquées)
  et `cookie` 0.18.3 (RUSTSEC-2026-0594).

## [1.1.2] — 2026-11-19

### Corrections

- **Mise à jour sous macOS** : après une mise à jour, l'application et la ligne de commande
  étaient refusées (« Accès refusé : cette application n'est pas autorisée à parler au
  noyau ») tant que le noyau de la version précédente tournait encore. Le paquet `.pkg`, donc
  aussi `brew upgrade`, arrête maintenant le noyau, l'application et l'hôte natif avant de les
  remplacer. Le message d'accès refusé nomme aussi ce cas et dit quoi faire.
- **Barre latérale** : sous Windows, Linux et macOS, chaque clic dans les sections Coffre,
  Types et Casiers affichait « Erreur inattendue de l'application. ». Les six commandes des
  dossiers ajoutées en 1.1.0 n'étaient pas autorisées pour la fenêtre principale ; elles le
  sont, et un test vérifie maintenant que chaque commande appelée par l'interface est
  déclarée, autorisée et enregistrée.
- **Clé FIDO2 sous Windows** : l'ajout d'une clé de sécurité échouait sous Windows 11 avec
  « Un problème s'est produit lors de la connexion avec votre clé d'accès ». Cause probable :
  Windows pouvait enregistrer l'identifiant comme clé d'accès Windows Hello au lieu de la clé. Hirzla ne
  demande plus que des authentificateurs itinérants (clé USB, NFC, Bluetooth, ou téléphone)
  et indique à Windows où chercher l'identifiant.

## [1.1.1] — 2026-11-18

### Corrections

- **Touch ID** : le déverrouillage par Touch ID était toujours refusé, sans que l'empreinte
  soit demandée. Le noyau rechargeait mal la clé de la Secure Enclave et obtenait une autre
  clé. Il la recharge maintenant par son identifiant d'objet (`toid`). Les méthodes Touch ID
  ajoutées en 1.1.0 restent valables, sans nouvel ajout (#71). Nouveau test matériel M2 :
  `cargo test -p hirzla-keystore --test secure_enclave_unlock -- --ignored`.
- **Liens symboliques** : lancés par un lien (`/opt/homebrew/bin/hirzla`), la ligne de
  commande, l'hôte natif et l'application cherchent le noyau à côté de leur exécutable réel.
  La mise à jour hors ligne suit aussi le lien pour trouver le répertoire d'installation (#73).

### Installation

- **Homebrew** : `brew tap hirzla/hirzla`, `brew trust hirzla/hirzla`, puis
  `brew install --cask hirzla` installe le paquet macOS, et `brew upgrade` le met à jour. Le
  cask est mis à jour à chaque version publiée par le nouveau workflow `homebrew.yml`
  (#74, #75 ; `docs/installation.md` § 4).

### Maintenance

- Tests de bout en bout de la CLI : une entrée standard fermée n'est plus une erreur (#70).
- Deux expressions booléennes simplifiées pour clippy (#72).

## [1.1.0] — 2026-11-18

### Déverrouillage par Windows Hello, Touch ID et clé de sécurité FIDO2 (ADR 0075)

- Le coffre s'ouvre d'un geste : Windows Hello, Touch ID (clé de la Secure Enclave) ou une clé
  de sécurité FIDO2 avec `hmac-secret` (sémantique WebAuthn PRF). Le mot de passe maître reste
  toujours valable ; il est redemandé pour ajouter une méthode.
- Windows Hello et Touch ID, à cryptographie classique seulement, sont **désactivés par
  défaut** (décision du mainteneur du 2026-11-18, ADR 0075 § 4) : on les autorise après un
  avertissement sur le risque post-quantique résiduel. Le noyau refuse leur ajout sans
  acceptation explicite (`EnrollMethod`, clé 4 ; erreur 165 `ClassicalFactorNotAccepted`) ;
  une méthode déjà enrôlée ouvre toujours le coffre. FIDO2 et le mot de passe ne sont pas
  concernés.
- Application : Réglages › Déverrouillage (liste, ajout, retrait ; case « Autoriser Windows
  Hello / Touch ID », gardée dans `preferences.json`) ; l'écran de déverrouillage propose la
  méthode matérielle en premier, le mot de passe dessous.
- Ligne de commande : `hirzla methods`, `hirzla methods add hello|touchid|fido2`
  (`hello` et `touchid` avec `--accepter-risque-classique`), `hirzla methods remove RANG`,
  `hirzla unlock --materiel [RANG]`.
- API locale version 12 (`docs/api-locale.md` § 21) : `UnlockMethods`, `EnrollMethod`,
  `UnlockWithMethod`, `RemoveMethod` ; profil complet seulement ; le geste se fait hors du
  verrou du noyau.
- Format : contenu du `keystore_blob` des méthodes 3, 4 et 5 et étiquette
  `hirzla/v1/hardware-secret` (`docs/format.md` § 4.2.1). Pas de nouvelle version du format :
  un noyau 1.0.0 ouvre toujours le coffre avec le mot de passe.
- FIDO2 sous Linux et macOS : fonctionnalité Cargo `fido2-hid` (`ctap-hid-fido2`), activée dans
  le noyau livré sur ces deux systèmes (la ligne de commande, l'hôte natif et l'application ne
  l'embarquent pas). Sous Windows, FIDO2 passe par `webauthn.dll`. Le paquet Linux dépend de
  `libudev`.
- À vérifier sur du vrai matériel avant livraison : tests H1, H2, M2, F1 et F2 de
  `docs/keystore-prototypes.md`.

### Codes TOTP (ADR 0078)

- La fiche d'un mot de passe ou d'un code TOTP affiche le code de double authentification,
  groupé, avec un anneau et les secondes restantes ; « Copier le code TOTP » le copie avec
  effacement du presse-papiers. Les TOTP importés de KeePass deviennent utilisables.
- Ajout, remplacement et retrait d'un TOTP depuis le formulaire, par l'adresse
  `otpauth://totp/…` ou la clé base32 que donne le site ; nouveau type « Code TOTP ».
- Calcul RFC 6238 dans le noyau, sur le HMAC d'AWS-LC (SHA-1, SHA-256, SHA-512), vérifié par
  les vecteurs de la RFC. La clé du TOTP ne quitte jamais le noyau ; un code n'est jamais
  journalisé. Afficher un code ne retarde pas le verrouillage automatique.
- API locale version 13 (`docs/api-locale.md` § 22) : `TotpCode`, `TotpSet`, `TotpClear`,
  `TotpCreate` (opérations 170 à 173), profil complet seulement.
- Ligne de commande : `hirzla totp NOM [--suivant]`, `--definir`, `--retirer`, `--creer`.

### Export chiffré d'un casier (ADR 0077)

- Un casier du coffre s'exporte dans un fichier `.hirzla-export`, protégé par un mot de passe
  (Argon2id à 256 Mio, HKDF-SHA-512, sceau AES-256-GCM de la suite V1), et s'importe dans un
  autre coffre comme un nouveau casier, sous les clés de celui qui importe. Sans serveur.
- Par défaut, le noyau tire une phrase de passe de 8 mots (88 bits), montrée une seule fois ;
  un mot de passe choisi doit compter 16 caractères au moins.
- Exportés : secrets actifs, champs, fichiers joints, liens internes, description du casier,
  dossiers (ADR 0076 : l'import les recrée). Ni corbeille, ni historique, ni clés, ni identifiants. Les casiers partagés d'un serveur ne
  s'exportent pas encore.
- Format : `docs/format.md` § 16. API locale version 10 (`docs/api-locale.md` § 19) :
  `LockerExport` (140), `LockerImport` (141), profil complet seulement.
- Ligne de commande : `casier exporter`, `casier importer`. Application : réglages.
- Nouvelle cible de fuzzing `decode_locker_export`.

### Dossiers dans les casiers (ADR 0076)

- Chaque casier peut ranger ses secrets dans une arborescence de dossiers. Le casier reste
  l'unité de partage et de droits ; un dossier ne porte ni clé ni droit. Noms et rangement
  sont scellés : le serveur ne les voit jamais.
- Fusion déterministe des modifications concurrentes : deux déplacements croisés ne forment
  jamais de boucle à l'affichage, un secret rangé dans un dossier supprimé ailleurs reste
  visible dans le dossier parent.
- Format du coffre v3, sur-ensemble du v2 : un coffre v1 ou v2 s'ouvre sans changement et ne
  passe en v3 qu'à l'écriture de son premier dossier, dans la même transaction.
- API locale version 11 (`docs/api-locale.md` § 20) : `FolderTree`, `FolderCreate`,
  `FolderRename`, `FolderMove`, `FolderDelete`, `SecretMove`, profil complet seulement.
- Ligne de commande : `dossier liste|creer|renommer|deplacer|supprimer`, `mv`.
- Application de poste : arbre des dossiers sous chaque casier, actions sur un dossier,
  « Déplacer… » sur la fiche d'un secret.
- **Casiers partagés** : tous les postes d'un casier partagé qui utilise des dossiers doivent
  avoir un noyau 1.1.0 ou plus. Un noyau plus ancien met de côté les écritures qui portent des
  dossiers, puis les applique une fois mis à jour.

### Connexions SSH et RDP (ADR 0067)

- Deux types de secret : connexion SSH et connexion RDP (hôte, port, identifiant, domaine,
  mot de passe, clé SSH liée, rebond, empreinte de l'hôte). Le coffre les range et les
  montre ; il n'ouvre aucune session.
- Format du coffre v2, sur-ensemble du v1 : un coffre v1 s'ouvre sans changement et ne passe
  en v2 qu'à l'écriture de sa première connexion, dans la même transaction.
- API locale version 6 (`docs/api-locale.md` § 17) : `ConnectionCreate`, `ConnectionRead`,
  `ConnectionUpdate`, `SshKeyCreate`, profil complet seulement. La clé privée n'est jamais
  rendue.
- Ligne de commande : `connexion ssh|rdp|voir|modifier`, `cle-ssh ajouter`.

### Générateur

- Cinq modes : caractères, phrase de passe (liste française embarquée de 2 048 mots),
  prononçable, code PIN et modèle (ADR 0068).
- Réglages : minimum par famille, symboles et exclusions au choix, règles « sans ambigus »,
  « mêmes touches en AZERTY et en QWERTY », « sans répétition », « lettre en tête ».
- Entropie renvoyée avec chaque valeur, calculée après filtrage par les règles.
- Profils intégrés, dont « longue durée » à 256 bits.
- API locale version 7 : opération `GenerateWith` (14). `Generate` (10) ne change pas.
- Ligne de commande : `hirzla gen --mode …`, `--profil …` et les réglages correspondants.

## [1.0.0] — 2026-11-16

Première version publiée. Installeurs pour Windows (MSI), macOS (paquet d'installation
`.pkg`, Apple Silicon) et Linux (deb, rpm), ligne de commande et serveur `hirzlad`
pour Linux, extension Firefox et Chromium.

### Cryptographie

- Suite hybride partout : ECDH P-384 + ML-KEM-1024 pour l'établissement de clés,
  ECDSA P-384 + ML-DSA-87 pour les signatures ; les deux composantes doivent tenir (ADR 0002, 0009).
- Primitives des bibliothèques auditées seulement (AWS-LC par `aws-lc-rs`, RustCrypto) ;
  vecteurs officiels NIST dans les tests.
- Mot de passe maître dérivé par Argon2id (64 Mio au moins, calibré) ; partage de secret de
  Shamir pour le kit de recouvrement et le sceau du serveur (ADR 0012).
- Secrets typés en mémoire (`secrecy`, `zeroize`), comparaisons à temps constant, aucun
  secret dans un journal, une erreur ou un `Debug`.

### Mode Self (poste seul)

- Coffre local `.hirzla` au format spécifié (`docs/format.md`) : casiers, secrets,
  historique des versions et restauration.
- Noyau `hirzla-core` en processus isolé, seul détenteur des clés ; canal local authentifié
  vers ses clients (ADR 0007, 0015, 0032).
- Verrouillage automatique, à la veille et au verrouillage de session (ADR 0033) ;
  presse-papiers effacé après délai, exclu de l'historique et du nuage (ADR 0016).
- Changement du mot de passe maître et kit de recouvrement à quorum `t` parmi `n`
  (ADR 0034).
- Import KeePass (KDBX 4), déchiffré dans le noyau, et import CSV (ADR 0025).
- Générateur de mots de passe tiré par le noyau.
- Noyau durci : non traçable, mémoire verrouillée sous Linux quand la limite le permet
  (ADR 0054).

### Mode Serveur

- Serveur aveugle `hirzlad` : relais de synchronisation, annuaire de clés, journal d'audit ;
  il ne reçoit ni ne stocke aucun secret en clair ni aucune clé capable d'en déchiffrer un
  (ADR 0003, 0028).
- Synchronisation par opérations chiffrées et fusion déterministe, sans conflit, hors ligne
  d'abord (ADR 0005, 0017, 0018) ; Stable poussé aux sessions ouvertes (ADR 0057).
- Casiers partagés et rôles portés par des clés à trois niveaux, avec groupes (ADR 0004,
  0020) ; registre de transparence des clés (ADR 0008, 0019).
- Accords et quorum, quarantaine, gel des écritures et délais (ADR 0044, 0045) ; lien
  d'invitation (ADR 0046) ; purge et rétention configurable des opérations tardives
  (ADR 0047, 0058) ; révocation de son propre appareil depuis une alerte (ADR 0059).
- Nom affiché des membres : signé par la clé du membre, inscrit au registre de transparence
  (entrée de type 6, règle R7), recherche dans l'annuaire du serveur, vérification de toute
  la chaîne par le poste avant d'afficher un nom, drapeau « empreinte comparée » et alerte
  « nom affiché inconnu inscrit à votre nom » (ADR 0069 ; `hirzla serveur nom`,
  `serveur chercher`, `serveur verifier`).
- Demandes d'accord transportées par le serveur : scellées pour chaque appareil
  propriétaire et signées par l'appareil expéditeur, de taille fixe, avec un leurre pour la
  cible ; boîte « à examiner », refus et retraits ; le serveur les garde 30 jours au plus sans
  pouvoir les lire ni les signer, et l'échange par copie reste possible (ADR 0070 ;
  `hirzla accord envoyer`, `accord recues`, `accord repondre`).
- Sceau du serveur à quorum, descellement et administration par un port distinct à
  certificat client (`hirzlad admin`, ADR 0053) ; bornes de connexion réglables (ADR 0051).
- Journal d'audit chaîné et signé, export CEF, JSON et syslog par `hirzla-audit-verify`,
  vérification hors ligne (ADR 0021). Le transport syslog TLS vers un SIEM (ADR 0022) n'est
  pas encore codé.
- Membre machine et autorisations de session pour le bastion Hornn, client Go sans
  cryptographie (ADR 0031, `sdk/go`).

### Applications

- Application de poste Tauri 2, en français, modes Self et Serveur : coffre, casiers,
  membres et rôles, accords, réglages, historique, kit de recouvrement, import (ADR 0024,
  0041, 0048).
- Ligne de commande `hirzla` : coffre, casiers, serveur, accords, import, recouvrement,
  mises à jour hors ligne.
- Extension navigateur Manifest V3 (Firefox, Chromium) : remplissage à la demande,
  seulement sur l'origine `https` exacte, dans le document principal ; hôte de messagerie
  native `hirzla-native-host` (ADR 0026, 0027).

### Livraison et chaîne d'approvisionnement

- Clé d'éditeur hybride (`hirzla-signer`) : manifeste des clients signé, vérifié
  par le noyau et par chaque client sur les trois systèmes (ADR 0042, 0055, 0063).
- Mises à jour hors ligne signées, sans retour en arrière (ADR 0043).
- Compilation reproductible des exécutables Linux et nomenclatures CycloneDX des crates et
  des paquets npm (ADR 0056, 0061).
- Provenance de compilation Sigstore, empreintes `SHA256SUMS` signées en GPG ; flux de
  livraison en une exécution sur l'étiquette, manifestes des clients signés dans la CI après
  approbation de l'éditeur, clé d'éditeur en secret d'environnement protégé (ADR 0063, 0064,
  0073, risque accepté) ; signature Authenticode SignPath facultative.
- Aucun appel réseau sortant non configuré : ni télémétrie, ni vérification en ligne.

### Limites connues

- Pas de signature Apple : avertissement Gatekeeper à l'installation ; pas de signature
  Authenticode tant que la SignPath Foundation n'a pas admis le projet : avertissement
  SmartScreen (ADR 0063).
- macOS : paquet `.pkg` seulement, pas d'image disque ; il pose le manifeste des clients
  dans `/Library/Application Support/Hirzla/`, hors de `Hirzla.app` (ADR 0065).
- Prototypes de déverrouillage matériel hors des binaires livrés (ADR 0052).
- Produit ni certifié ni qualifié à ce jour ; dossier CSPN en préparation.

### Licence

- Double licence : GNU AGPL 3.0 ou ultérieure (`AGPL-3.0-or-later`), ou licence commerciale
  accordée par l'auteur (`LICENSING.md`, ADR 0074, qui remplace l'ADR 0062). Les commits
  publiés auparavant sous Apache 2.0 le restent pour qui les a obtenus.
- Contributions reçues après signature de l'accord de contribution (`CLA.md`) et avec une
  ligne `Signed-off-by` (`CONTRIBUTING.md`).

[1.0.0]: https://github.com/Phdhebde/Hirzla/releases/tag/v1.0.0
