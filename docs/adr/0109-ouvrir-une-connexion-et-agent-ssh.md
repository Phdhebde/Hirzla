# ADR 0109 — Ouvrir une connexion depuis Hirzla, agent SSH adossé au noyau

- Statut : proposé
- Date : 2026-12-27
- Ticket : HIR-111
- Amende à l'acceptation : `api-locale.md` (nouvelle version), `crypto.md`, `cible-de-securite.md`,
  `modele-de-menace.md`
- Ne change pas : le format du coffre, le protocole de synchronisation, les rôles

## Contexte

L'ADR 0067 range des connexions SSH et RDP et des clés SSH. Il renvoie à plus tard l'ouverture de
session. Conséquences pour l'utilisateur :

- une clé SSH rangée dans le coffre **ne sert à rien** : aucune opération ne la rend, ce qui est
  voulu, et aucune ne signe avec elle. Il faut garder le fichier d'origine sur le disque, souvent
  sans phrase de passe, ce que le coffre devait justement éviter ;
- la fiche copie la commande `ssh` ou `sftp` (HIR-110), mais il faut encore ouvrir un terminal et
  la coller.

Ce qui est déjà tranché :

- l'ADR 0010 admet « signer pour un agent SSH » avec Ed25519 et ECDSA, la clé ne quittant jamais le
  noyau. RSA est stocké, jamais utilisé. `crypto.md` précise P-256 et P-384 ;
- l'ADR 0030 retient le client OpenSSH du système comme seule pile SSH acceptable.

Le risque principal est connu. Un agent signe pour tout programme qui sait lui parler, et un agent
transféré à une machine (`ssh -A`) y reste utilisable par qui la contrôle. OpenSSH le décrit
lui-même : une simple fenêtre de confirmation se laisse tromper, parce qu'elle ne sait pas nommer
la machine visée ([1]). Depuis OpenSSH 8.9, l'extension `session-bind@openssh.com` donne à l'agent
la clé d'hôte et l'identifiant de session, signés par l'hôte, et dit si l'agent est transféré.

## Décision

**Un bouton « Ouvrir » lance le client OpenSSH du système. L'application de bureau parle le
protocole d'agent SSH et demande chaque signature au noyau, qui ne signe qu'une ouverture de
session SSH, pour une machine identifiée et avec l'accord de l'utilisateur. La clé privée et sa
phrase de passe ne quittent pas le noyau.**

### 1. « Ouvrir » : lancer le client du système

- Programme : l'`ssh` ou le `sftp` d'OpenSSH fourni par le système, désigné par son chemin absolu.
  Hirzla n'embarque pas de client SSH et n'ouvre lui-même aucune connexion (règle 7) : c'est
  l'utilisateur qui lance un client vers une machine qu'il a saisie.
- Les arguments viennent de `hirzla_core::connections::command`, qui refuse déjà tout hôte, compte
  ou rebond contenant autre chose que `A-Z a-z 0-9 . - _ :` ou commençant par `-`. Pas de commande,
  pas de bouton.
- Lancement par la liste d'arguments quand le système le permet (Windows, Linux). Sous macOS, le
  terminal ne prend pas d'arguments : un fichier `.command` est écrit dans le dossier privé de
  l'application (mode 0700), puis ouvert et supprimé. Il ne contient que la commande affichée.
- Aucun secret dans un argument, une variable d'environnement ou un fichier.
- Clients graphiques (FileZilla, Cyberduck, WinSCP) : hors de ce lot.

### 2. Qui fait quoi

| Processus | Rôle |
| --- | --- |
| `ssh` | Client de l'agent |
| `hirzla-desktop` (partie Rust) | Écoute, lit le protocole d'agent, vérifie la liaison de session, demande l'accord. Ne voit aucune clé. La vue web ne reçoit que les textes à afficher |
| `hirzla-core` | Garde la clé, contrôle ce qui est signé, signe |

L'agent ne vit que pendant que l'application tourne et que le coffre est ouvert. Verrouiller le
coffre vide la liste des clés et retire tous les accords.

Le canal d'agent est **distinct** du canal local de `api-locale.md` : `ssh` n'y est pas un client
autorisé et n'y devient pas un. Socket Unix en mode 0600 dans un dossier 0700, avec contrôle du
compte du pair ; sous Windows, un tube au nom propre à Hirzla, réservé au compte courant. Hirzla ne
prend pas le tube `openssh-ssh-agent` du service Windows.

### 3. Ce que le noyau accepte de signer

Deux opérations nouvelles, profil complet seulement, API locale suivante :

| Nom | Rôle |
| --- | --- |
| `SshIdentities` | Clés publiques utilisables, avec le titre et le secret d'origine |
| `SshSign` | Signe une demande d'authentification avec une clé désignée |

`SshSign` ne prend pas des octets quelconques. Le noyau décode la demande et la refuse si elle
n'est pas exactement une `SSH_MSG_USERAUTH_REQUEST` par clé publique (RFC 4252, § 7), pour le
service `ssh-connection`, avec la clé demandée et l'identifiant de session annoncé. Il ne signe ni
fichier, ni commit Git (`SSHSIG`), ni certificat dans ce lot.

Protocole d'agent : seules la liste des clés, la signature et `session-bind@openssh.com` reçoivent
une réponse. Ajout, retrait, verrouillage et cartes à puce sont refusés. Taille des messages, durée
et nombre de connexions simultanées sont bornés.

### 4. Machine identifiée, agent non transféré

- `session-bind@openssh.com` est **obligatoire** : sans elle, aucune clé n'est annoncée et rien
  n'est signé. Il faut donc OpenSSH 8.9 ou plus récent côté client. L'application le dit au lieu
  d'échouer en silence.
- L'agent vérifie la signature de l'hôte sur l'identifiant de session. Cette vérification admet les
  clés d'hôte Ed25519, ECDSA et RSA (vérification seulement).
- `is_forwarding` vrai : refus. Pour passer par un bastion, la connexion utilise le rebond (`-J`),
  qui ne transfère pas l'agent.
- Si la connexion a une empreinte d'hôte et que celle de la session diffère : refus, avec un
  message qui le dit. Si elle n'en a pas, l'accord montre l'empreinte et propose de l'enregistrer.

### 5. L'accord

- **« Ouvrir » vaut accord** pour cette clé, cette machine et une session, pendant 60 secondes, et
  pour chaque rebond de la chaîne.
- Toute autre demande ouvre une fenêtre : la clé, le nom de la connexion, l'empreinte de la machine
  et le programme demandeur. Boutons « Refuser » (par défaut) et « Autoriser ». Une case
  « Ne plus demander pour cette machine jusqu'au verrouillage » porte sur la paire clé et empreinte,
  jamais sur le programme, dont le nom est indicatif.
- Sans réponse en 60 secondes : refus. Une seule demande à l'écran à la fois.
- Casier partagé : lire la clé suppose déjà le rôle de lecteur. L'agent n'ajoute aucun droit et
  n'en contourne aucun.

### 6. Réglage du poste

- « Ouvrir » passe l'agent par `-o IdentityAgent=…`, puis désigne la seule clé de la connexion :
  `-o IdentitiesOnly=yes` et `-i` vers un fichier de clé **publique**. Rien à régler, et un serveur
  ne se voit pas proposer toutes les clés du coffre.
- Servir aussi `ssh`, `git` ou `rsync` lancés à la main est une option, **désactivée par défaut**.
  L'application montre la ligne à ajouter dans `~/.ssh/config`. Elle ne modifie jamais ce fichier
  ni `SSH_AUTH_SOCK`.

### 7. Mots de passe et RDP

Le mot de passe n'est pas remis au client : la fiche garde « Copier » et la saisie automatique
(ADR 0072). « Ouvrir » sur une connexion par mot de passe ouvre le terminal, l'utilisateur colle.
Une remise par `SSH_ASKPASS` et l'ouverture d'une session RDP demandent leur propre décision.

### 8. Lire la clé : dépendance à accepter

Le noyau range le fichier `openssh-key-v1` sans l'analyser. Pour signer, il faut le lire et, s'il
est protégé, le déchiffrer (`bcrypt-pbkdf`, AES-256-CTR). L'écrire à la main est exclu (règle 1).

Proposition : `ssh-key` 0.6.7 (RustCrypto), limité à la lecture et au déchiffrement. La signature
reste à `aws-lc-rs`, déjà utilisé par le noyau.

| Point | Constat au 2026-12-27 |
| --- | --- |
| `unsafe` | `ssh-key` porte `#![forbid(unsafe_code)]` ; aucun `unsafe` dans les sources de `bcrypt-pbkdf` 0.10.0. Leurs dépendances restent à relire |
| Audit | Aucun audit public trouvé. À dire dans la cible de sécurité |
| Réseau | Aucun |
| Portée | Désactiver les fonctions `ed25519`, `p256`, `rsa` : pas de second moteur de signature |

## Lots

1. « Ouvrir » pour `ssh` et `sftp`, sans agent. Ne dépend pas du § 8.
2. `SshIdentities` et `SshSign` dans le noyau, avec leurs refus.
3. L'agent et l'accord, pour les sessions lancées par « Ouvrir ».
4. L'option pour les commandes lancées à la main.

Pas de changement de format du coffre. `api-locale.md`, `crypto.md` (vérification de clé d'hôte),
`cible-de-securite.md` et le journal local (demande accordée ou refusée, sans titre ni hôte) sont
mis à jour avant le code du lot concerné.

Chaque refus des § 3 à 5 a son test négatif : octets quelconques, autre service, autre clé, session
différente, agent transféré, liaison absente ou mal signée, empreinte différente, coffre verrouillé,
délai dépassé. Le lot 3 est essayé contre un vrai `sshd`.

## Conséquences

- La clé peut quitter le disque : c'est le gain principal. Il faudra proposer, sans le faire
  d'office, de supprimer le fichier d'origine, et rappeler que le coffre devient alors le seul
  exemplaire (kit de recouvrement).
- Un programme malveillant du même compte peut toujours demander une signature. Il doit obtenir un
  accord, et ce qu'il obtient ne vaut que pour une session vers une machine nommée. Il ne peut pas
  lire la clé par ce canal. Un poste entièrement compromis reste hors de portée de cette protection.
- Un accord mémorisé est utilisable par tout programme du compte jusqu'au verrouillage, vers la
  machine concernée seulement.
- Les bibliothèques et les clients qui n'envoient pas la liaison de session ne pourront pas utiliser
  l'agent.
- Les clés RSA restent inutilisables. Elles sont encore répandues : voir la question 1.
- La surface du noyau augmente : un lecteur de clés et un décodeur de demande SSH.

## À vérifier avant le code

- Sous Windows : version d'OpenSSH livrée, prise en charge d'un tube par `IdentityAgent` et envoi
  de la liaison de session.
- Sous macOS : comportement de l'OpenSSH d'Apple (10.6p1 sur macOS 27.3) avec un `IdentityAgent`
  situé dans le dossier de l'application.
- Sous Linux : le lanceur de terminal, qui varie selon le bureau.

## Questions aux mainteneurs

1. **RSA** : garder le refus de l'ADR 0010 (recommandé pour ce lot), ou admettre la signature
   RSA-SHA-2 avec une clé d'au moins 3 072 bits ?
2. **Dépendance** : accepter `ssh-key` 0.6.7 malgré l'absence d'audit public ?
3. **Accord mémorisé** jusqu'au verrouillage : l'accepter, ou demander à chaque fois ?
   → **Réponse de Hadrien, 2026-12-28 : accepté**, comme décrit au § 5 (case à cocher, par paire clé et
   machine, oublié au verrouillage). Reste à confirmer par le second mainteneur.

## Alternatives écartées

- **Écrire la clé dans un fichier temporaire, ou l'ajouter à l'agent du système** (`ssh-add`) : plus
  simple, mais la clé sort du noyau (règle 4).
- **L'agent dans `hirzla-core`** : le processus le plus sensible lirait un protocole ouvert à tout
  programme du compte, et il n'a pas toujours de session graphique pour demander l'accord.
- **Un exécutable d'agent séparé** : meilleure isolation, et l'agent survivrait à la fermeture de la
  fenêtre. Mais c'est un binaire de plus à signer et à livrer, qui devrait tout de même appeler
  l'application pour l'accord. À revoir si l'usage sans application ouverte est demandé.
- **Un client SSH intégré** (`russh`) : écarté par l'ADR 0030.
- **Rendre la liaison de session facultative** : compatible avec plus de clients, mais la fenêtre
  d'accord ne saurait plus quelle machine elle nomme.
- **Un type de secret SFTP** : même serveur, même port et même authentification que SSH. À revoir si
  un dossier distant doit être retenu.

## Références

- [1] OpenSSH, « SSH agent restriction » : <https://www.openssh.com/agent-restrict.html>
- OpenSSH, `PROTOCOL.agent` : <https://sources.debian.org/src/openssh/1%3A10.2p1-5/PROTOCOL.agent>
- RFC 4252, § 7 ; RFC 8709 ; RFC 5656
- `ssh-key` 0.6.7 : <https://docs.rs/crate/ssh-key/0.6.7>
