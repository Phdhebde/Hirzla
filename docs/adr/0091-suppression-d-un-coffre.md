# ADR 0091 — Supprimer un coffre de l'appareil

- Statut : **partie A acceptée** (2026-12-01, demande du mainteneur : tous les clients) ;
  **partie B proposée** (départ d'un appareil du serveur), non codée
- Date : 2026-12-01
- Amende : ADR 0085 § 4 (« retirer n'efface pas le fichier ») et étape 5 point 7 ;
  `api-locale.md` § 25.6, § 25.10, § 25.13 ; nouveau § 26 (version 17)

## Contexte

L'ADR 0085 permet de **retirer** un coffre du registre (`hirzla coffres retirer`) sans en
effacer le fichier. Aucun client ne sait **supprimer** un coffre : le fichier, son annexe du
mode Serveur (`<coffre>.serveur`, `format.md` § 15) et les clés matérielles de ses méthodes
de déverrouillage (Windows Hello, Secure Enclave, trousseau iOS, StrongBox, liaison au poste
de l'ADR 0087) restent sur l'appareil. L'étape 5 de l'ADR 0085 l'avait noté pour Android
(« retirer devra effacer le fichier, son annexe et la clé StrongBox du coffre »).

Le mainteneur demande, sur tous les clients :

1. une fonction « Supprimer le coffre » ;
2. pour un coffre **local** (Self), la suppression suffit ;
3. pour un coffre **relié à un serveur**, l'appareil doit aussi être **désinscrit** du
   serveur ;
4. avant toute suppression, une **double confirmation** : une première confirmation qui ne
   devient possible qu'après **5 secondes**, puis le **mot de passe maître ou une méthode de
   déverrouillage inscrite** (Face ID, Touch ID, empreinte, Windows Hello, clé FIDO2).

Le point 3 ne se fait pas avec le protocole actuel. `DeviceRevoke` (49, ADR 0059) refuse
l'appareil qui l'envoie (`NotFound`) et exige la **clé du membre**, qu'un appareil enrôlé
(ADR 0081) ne détient pas. Le serveur est aveugle et ne peut pas désinscrire un appareil à
sa demande (règle 3) : la révocation est un objet signé que les autres appareils et le
registre de transparence vérifient. Désinscrire un appareil depuis lui-même change donc le
protocole de synchronisation et le modèle d'accès : c'est la partie B, proposée ici et non
codée (`CLAUDE.md`, « quand t'arrêter et demander »).

## Décision

### Partie A — Supprimer un coffre de l'appareil (acceptée)

**Le noyau du coffre l'efface lui-même, sur une preuve fraîche de l'utilisateur ; le client
retire ensuite l'entrée du registre.**

1. **Opération `VaultErase` (17, version 17 de l'API locale, `api-locale.md` § 26).**
   Arguments : `{1: vault_id bstr(16)}`, l'identifiant du coffre que l'utilisateur a choisi.
   Profil complet seulement : le profil navigateur (hôte natif) ne peut pas l'envoyer.
2. **Preuve fraîche.** Le noyau n'efface que si le coffre est **ouvert depuis moins de
   60 secondes**, par le mot de passe maître (`Unlock`) ou par une méthode inscrite
   (`UnlockWithMethod`). Le client **verrouille** le coffre puis le fait **rouvrir**
   juste avant `VaultErase` : la seconde confirmation est ce déverrouillage, avec le frein
   des échecs habituel (`api-locale.md` § 6.4). Aucun chemin de preuve nouveau, aucun mot de
   passe de plus dans l'API. C'est la fenêtre de vérification déjà employée par les clés
   d'accès (ADR 0079 § 2).
3. **Ce que le noyau efface, dans cet ordre :**
   1. les clés matérielles des méthodes du coffre et la clé de liaison au poste (ADR 0087),
      par `forget` de chaque facteur (au mieux, comme `RemoveMethod`) ;
   2. le coffre est verrouillé : clés et index en mémoire effacés (`lock`) ;
   3. l'annexe du mode Serveur `<coffre>.serveur` et son fichier temporaire, s'ils existent ;
   4. le fichier du coffre.

   Puis il répond et **s'arrête**, comme après `Shutdown`. Un échec à l'étape 3.3 ou 3.4
   répond `Internal` ; le coffre reste verrouillé, et le noyau tourne toujours.
4. **Pas de réécriture du fichier avant suppression.** Le fichier est chiffré ; écrire des
   zéros par-dessus ne garantit rien sur un SSD ou un système de fichiers journalisé. La
   suppression retire l'accès par l'application, pas la copie que le disque garderait. Les
   interfaces ne promettent pas un effacement physique.
5. **Le client.** Il affiche le nom du coffre, ce qui sera perdu et, pour un coffre Serveur,
   le texte de la partie B (point 7). Le bouton « Supprimer » reste grisé 5 secondes, avec
   un décompte. Ensuite : `Lock`, le mot de passe maître ou une méthode inscrite (`Unlock` ou
   `UnlockWithMethod`), puis `VaultErase`. Il retire l'entrée du registre (`coffres
   retirer`) et choisit un autre coffre actif s'il en reste un.
6. **Ligne de commande** : `hirzla coffres supprimer ALIAS`. Elle affiche l'avertissement,
   attend 5 secondes, demande de **taper l'alias**, puis le mot de passe maître au terminal.
   Elle exige un terminal : aucune option `--oui`.
7. **Coffre relié à un serveur, en attendant la partie B.** La suppression efface la copie
   locale des casiers partagés et le rattachement, comme une révocation reçue (ADR 0089).
   L'appareil **reste inscrit** au serveur et dans les casiers. L'interface le dit avant la
   confirmation : « Cet appareil reste inscrit au serveur. Révoquez-le depuis un appareil de
   certification (Appareils, puis Révoquer) pour que les casiers partagés changent de
   clé. » La révocation depuis un autre appareil fait la rotation des clés (`DeviceRemove`,
   nouvelle époque).

### Partie B — Départ d'un appareil du serveur (proposée)

Objectif : que la suppression d'un coffre Serveur **désinscrive** l'appareil sans passer par
un autre appareil, avec les mêmes effets qu'une révocation (nouvelle époque dans chaque
casier qui le porte, inscription au registre de transparence).

Options :

- **B1. Auto-révocation par un appareil de certification.** `DeviceRevoke` accepte
  l'appareil courant quand il détient la clé du membre : il signe sa propre
  `DeviceRevocation` (`format.md` § 3.6), émet les `DeviceRemove` et la pousse avant
  l'effacement. Aucun objet nouveau. Couvre les postes de certification, **pas** un
  téléphone enrôlé.
- **B2. Départ signé par l'appareil.** Un objet `DeviceDeparture` signé par la **clé de
  l'appareil** (hybride, nouveau domaine de signature), publié comme `DeviceRemove` et au
  registre de transparence. Les autres appareils l'acceptent pour **cet** appareil
  seulement. Il couvre tous les appareils, mais il change `format.md`, `sync-protocol.md`
  § 9.7, `transparence.md` et les règles de `hirzla-access`. Un appareil volé ne peut que se
  retirer lui-même.
- **B3. Demande de départ.** L'appareil dépose une demande que le prochain appareil de
  certification signe, sur le modèle des demandes d'accord (ADR 0084). Il n'y a pas d'objet
  de signature nouveau, mais le départ dépend d'un autre appareil, ce qui est déjà le cas
  aujourd'hui.

Recommandation : **B1 puis B2**. B1 ne change que la règle de refus de `DeviceRevoke`. B2 se
spécifie dans un ADR de suite, avant tout code. Il faut d'abord trancher :

1. l'ordre entre départ et effacement : sans réseau, le coffre s'efface-t-il quand même,
   avec le texte du point A.7 ?
2. le dernier appareil de certification d'un membre (B1) : faut-il le refuser, comme le
   dernier `Owner` d'un casier (`sync-protocol.md` § 4) ?
3. le format de `DeviceDeparture` (B2) et son domaine de signature.

## Conséquences

- Une seule opération nouvelle. La preuve réutilise `Unlock` et `UnlockWithMethod`, et le
  frein des échecs s'applique.
- Un client authentifié qui ouvre le coffre peut le supprimer. Il pouvait déjà en purger
  chaque secret (`Delete`), donc la menace ne change pas. La fenêtre de 60 secondes et
  l'identifiant demandé évitent seulement une suppression par erreur ou par un client resté
  ouvert.
- La suppression est **irréversible** sur l'appareil. Pour un coffre Self, seule une copie
  (sauvegarde, export, autre appareil synchronisé) le rend. Les interfaces le disent.
- Journal : événement `vault_erased`, sans alias, chemin ni identifiant (§ 25.7).
- Partie B non faite : un coffre Serveur supprimé laisse un appareil inscrit. L'alerte
  « appareil inactif » et la révocation depuis un autre appareil restent la voie.

## Alternatives écartées

- **Le client efface les fichiers lui-même** : il ne connaît pas les clés matérielles des
  méthodes, qui sont dans l'en-tête et que seul le noyau sait oublier. Sur Android et iOS,
  il ne voit pas le chemin du coffre (ADR 0085, étape 5, point 3).
- **Mot de passe dans `VaultErase`** : la preuve par méthode matérielle devrait être refaite
  dans l'opération, avec son geste et son PIN. La fenêtre de vérification réutilise les
  deux chemins existants.
- **Garder « retirer sans effacer » comme seule fonction** : c'est le comportement de l'ADR
  0085. Il reste disponible (`coffres retirer`) pour déplacer un coffre ou le garder hors du
  registre.
