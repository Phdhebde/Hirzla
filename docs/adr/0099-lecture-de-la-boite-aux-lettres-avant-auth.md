# ADR 0099 — Lire la boîte aux lettres avant `Auth` sans la vider

- Statut : accepté (2026-12-23)
- Date : 2026-12-23
- Complète : ADR 0028 (point 8), ADR 0081 (§ 3)

## Contexte

Avant `Auth`, un pair peut lire la boîte aux lettres de l'appareil qu'il annonce dans `Hello`.
C'est voulu : un appareil en cours d'enrôlement n'a pas encore de certificat, il le reçoit dans
le paquet qu'il vient chercher (`sync-protocol.md` § 14). Mais rien ne prouve que le pair détient
la clé de cet appareil, et la lecture **retirait** le paquet.

Le test dynamique du 2026-12-02 l'a montré (HIR-26) : un pair non authentifié annonce
l'identifiant d'un appareil inscrit, envoie `MailboxGet` et reçoit le message ; l'appareil réel
reçoit ensuite le code 4. Le contenu reste scellé pour l'appareil, rien n'est lu en clair.
L'effet est un déni de remise, sans auteur dans le journal d'audit.

Les identifiants des appareils **inscrits** sont connus de tout membre (annuaire, registre des
clés). Celui d'un appareil **en cours d'enrôlement** est un aléa de 128 bits que seuls
connaissent cet appareil, l'appareil de certification et le serveur.

En relisant ce code, un second défaut est apparu : un paquet expiré n'était effacé que par une
requête vers **la même adresse**. Un pair non authentifié qui dépose à des adresses tirées au
hasard, jamais relues, faisait donc grossir la mémoire du serveur de 256 paquets de 8 Kio toutes
les 10 minutes (environ 290 Mio par jour), malgré la borne de 2 Mio annoncée par l'ADR 0081.

## Décision

**Avant `Auth`, une lecture ne retire rien, et la boîte d'un appareil inscrit est fermée.**

1. **Boîte d'un appareil inscrit** : `MailboxGet` avant `Auth` est refusé (code 4, le même que
   pour une boîte vide). Un appareil inscrit a un certificat : il s'authentifie, puis lit.
2. **Boîte d'un appareil non inscrit** (enrôlement) : `MailboxGet` avant `Auth` rend le premier
   paquet non expiré et le replace **en fin de file**. Il y reste jusqu'à son expiration
   (10 minutes). Chaque lecture avance donc d'un paquet : un paquet parasite déposé en tête ne
   cache jamais le bon, et 16 lectures au plus parcourent toute la boîte.
3. **Après `Auth`** : rien ne change. L'appareil lit sa propre boîte ou un rendez-vous
   (ADR 0081), et la lecture retire le paquet.
4. **Expiration** : tout paquet expiré quitte la mémoire au dépôt ou à la lecture suivante,
   quelle que soit l'adresse. La borne de 2 Mio de l'ADR 0081 est tenue.

Aucun message ne change, la version du protocole reste 1. Les postes et téléphones déjà livrés
fonctionnent sans mise à jour : ils ne lisent leur boîte avant `Auth` que pendant leur
enrôlement, et gardent le paquet dès qu'il est arrivé.

## Conséquences

- Un pair non authentifié ne peut plus retirer aucun message, ni voir ceux d'un appareil inscrit.
- Qui connaîtrait l'identifiant d'un appareil en cours d'enrôlement pourrait encore obtenir une
  copie du paquet scellé (illisible sans la clé privée) ou remplir la boîte de 16 paquets avant
  l'appareil de certification. Cet identifiant n'est jamais publié avant l'inscription.
- Un paquet d'enrôlement reste en mémoire 10 minutes au lieu de disparaître à la lecture. Il est
  scellé et borné comme avant.
- Tests : `apps/server/tests/e2e.rs` (`enrolment_of_a_second_device` : lectures répétées, second
  paquet atteint, boîte fermée après inscription ; `expired_mailbox_blobs_leave_memory`).

## Alternatives écartées

- **Preuve de possession** de la clé déposée au rendez-vous : le serveur devrait interpréter des
  requêtes qu'il achemine aujourd'hui sans les lire, relier un rendez-vous à une boîte, et un
  message signé s'ajouterait au protocole. Les appareils déjà livrés ne sauraient plus
  s'enrôler. Le gain se limite à un identifiant déjà secret.
- **Lecture sans retrait pour toutes les boîtes, sans fermer celles des appareils inscrits** :
  suffit contre le retrait, mais laisse un inconnu compter et copier les messages d'un appareil
  qui a de quoi s'authentifier.
- **Rendre toujours le premier paquet, sans le déplacer** : un paquet parasite en tête bloquerait
  l'enrôlement pendant 10 minutes.
- **Journaliser les lectures avant `Auth`** : ne rend pas le message, et donne à un inconnu un
  moyen de remplir le journal.
