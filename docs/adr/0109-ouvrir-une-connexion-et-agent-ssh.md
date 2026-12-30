# ADR 0109 — Ouvrir une connexion depuis Hirzla, agent SSH adossé au noyau

- Statut : accepté (2026-12-29, par Hadrien, sous sa responsabilité et sans l'avis du second
  mainteneur). Lot 5 sous réserve de la relecture de `crypto-bigint` (§ 9)
- Date : 2026-12-27, modifié le 2026-12-29 (types de clés, avis de l'ANSSI et réponses
  de Hadrien, § 9)
- Ticket : HIR-111
- Amende : ADR 0010 (points 1 et 4 : RSA), `api-locale.md` (nouvelle
  version), `crypto.md`, `cible-de-securite.md`, `modele-de-menace.md`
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
  noyau. RSA est stocké, jamais utilisé. `crypto.md` précise P-256 et P-384. Le § 9 propose de
  revenir sur l'exclusion de RSA ;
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
- Précision du code (lot 1, HIR-124) : sous Windows (`cmd`) et Linux (`sh`), un shell intermédiaire garde
  la fenêtre ouverte quand le client échoue, pour que son message soit lisible. Les caractères des
  arguments sont contrôlés de nouveau avant le lancement.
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

Précisions du code (lot 2, HIR-124 ; `api-locale.md` § 33) :

- Depuis OpenSSH 8.9, un client et un serveur récents n'emploient plus la méthode `publickey` de la
  RFC 4252 mais `publickey-hostbound-v00@openssh.com` : la même demande, avec la clé d'hôte à la fin.
  Constaté avec OpenSSH 10.2 le 2026-12-29. Le noyau accepte les deux formes et aucune autre. Il reçoit
  la clé d'hôte de la liaison de session et refuse une demande qui en porte une différente.
- `SshIdentities` rend aussi les clés inutilisables, avec la raison, pour que l'application puisse le
  dire. L'agent n'annonce que les autres.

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

Précisions du code (lot 3, HIR-124), constatées avec OpenSSH 10.6p1 d'Apple et 10.2 le 2026-12-29 :

- **Un fichier de configuration au lieu de `-o` et `-i`.** Avec `-J`, `ssh` lance un second `ssh` pour
  le rebond et ne lui transmet pas les options `-o` : la clé du rebond ne servirait pas. Il lui transmet
  `-F`. « Ouvrir » écrit donc un fichier de configuration et passe `-F`. Il contient un bloc `Host` par
  machine de la chaîne dont la clé est utilisable (`IdentityAgent`, `IdentitiesOnly yes`, `IdentityFile`
  vers la clé publique, `ForwardAgent no`), puis inclut `~/.ssh/config` et `/etc/ssh/ssh_config`, que
  `-F` ferait ignorer. Il ne contient aucun secret, mais des noms d'hôtes : mode 0600, dans le dossier
  0700 du canal, supprimé 60 secondes après le lancement ou au verrouillage.
- **Un canal par connexion.** Chaque connexion a sa propre socket, au nom tiré au sort. L'agent sait
  ainsi de quelle connexion et de quelle clé il s'agit sans se fier au programme, et n'annonce que cette
  clé. Rouvrir la même connexion reprend le même canal.
- **« Ouvrir » ne vaut accord que si l'empreinte de l'hôte est connue.** Sans elle, rien ne dit que la
  machine jointe est la bonne : la fenêtre s'ouvre, montre l'empreinte et propose de l'enregistrer.
- **Certificats d'hôte** : refusés dans ce lot. L'empreinte rangée est celle d'une clé, pas d'une
  autorité.
- **Clé inutilisable** (type refusé, phrase de passe absente, fichier illisible) : « Ouvrir » lance le
  client sans agent, comme au lot 1, et l'application dit pourquoi.
- **Windows** : dans une PR à part, après la mesure ci-dessous.

Précisions du code pour Windows (HIR-124), constatées le 2026-12-30 sous Windows 11 (26200), avec
`OpenSSH_for_Windows_9.5p2` :

- `IdentityAgent` accepte un tube écrit `//./pipe/nom`. La forme `\\.\pipe\nom` est lue `\.\pipe\nom` et
  échoue. Les chemins du fichier de configuration sont donc écrits avec des barres obliques.
- `ssh` envoie `session-bind@openssh.com` avant la liste et la signature. `-J` transmet `-F` au second
  `ssh`, et chaque machine de la chaîne atteint le tube de son propre bloc `Host`.
- Configuration et clé publique : `%LOCALAPPDATA%\Hirzla\agent`, dans le profil de l'utilisateur, dont le
  dossier hérite des droits. La configuration du système est `__PROGRAMDATA__/ssh/ssh_config`.
- **Limite** : `ssh` transmet `-F` au rebond sans guillemets. Un dossier utilisateur dont le nom contient
  un espace ou un accent n'a pas d'agent ; « Ouvrir » reste alors celui du lot 1, et l'application le dit.
- Le client est celui de Windows. Celui de Git pour Windows (10.0p2) n'ouvre pas un tube.
- L'attente d'un message n'est pas bornée : le nombre de clients par tube l'est.
- Avec le `sshd` de Windows (CI), une demande faite à travers un agent transféré n'arrive pas à Hirzla. Le
  refus lui-même est vérifié sans serveur, et le client annonce bien le transfert.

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

### 9. Types de clés et seuils de l'ANSSI

L'avis de l'ANSSI du 18 décembre 2026 demande, à titre transitoire, des courbes d'au moins 384 bits
et un RSA d'au moins 3 072 bits (`crypto.md`, § Avis de l'ANSSI). La version précédente de cet ADR
refusait RSA et n'acceptait donc, au-dessus du seuil, qu'ECDSA P-384. Or le guide des mécanismes
cryptographiques 3.00 ([2]) écrit qu'ECDSA « n'est pas compatible » avec SSH, qui demande des
signatures à sécurité forte en contrefaçon. Il ne restait aucun type sans réserve.

L'annexe de l'avis ([4]) traite OpenSSH. Pour l'authentification, elle range Ed25519 et P-256 parmi les
courbes de 256 bits, en rouge ; P-384 et P-521 parmi les courbes plus grandes disponibles ;
`ssh-mldsa44-ed25519` comme mécanisme hybride ; `rsa-sha2-512` et `rsa-sha2-256` comme autres
mécanismes. Elle confirme donc le classement ci-dessous.

| Type | Seuil de l'avis | Guide 3.00 | Agent |
| --- | --- | --- | --- |
| `ssh-mldsa87-p384` (hybride) | Atteint | Hybride recommandé | **Proposé**, lot 6 |
| RSA, 3 072 à 8 192 bits | Atteint | Taille recommandée ; PKCS#1 v1.5 écarté si l'exposant public est petit et la vérification mal faite | **Accepté**, SHA-2 seulement |
| RSA de moins de 3 072 bits | Non atteint | 2 048 bits toléré jusqu'à fin 2030 | Refusé |
| ECDSA P-384 | Atteint | Courbe conforme, réserve sur ECDSA dans SSH | Accepté |
| Ed25519 | Non atteint (255 bits) | Absent des mécanismes conformes | Accepté, signalé |
| ECDSA P-256 | Non atteint | Courbe conforme, réserve sur ECDSA dans SSH | Accepté, signalé |

- **RSA** : `rsa-sha2-512` et `rsa-sha2-256` (RFC 8332), selon ce que demande le client. La signature
  `ssh-rsa` (SHA-1) est refusée. Exposant public supérieur à 65 536 (règle du guide pour le
  chiffrement, recommandation pour tout usage), donc 65 537 au moins.
- **Ed25519 et P-256 restent acceptés** : ce sont les clés les plus courantes, et l'avis recommande
  sans interdire. Les refuser laisserait ces clés sur le disque, ce qui protège moins bien.
- **Signaler, sans bloquer** : la fiche de la clé porte la mention « Sous le seuil recommandé par
  l'ANSSI », avec la taille attendue. Elle n'apparaît ni dans la fenêtre d'accord, ni à chaque
  connexion : un avertissement répété ne se lit plus.
- **P-521** : au-dessus du seuil, mais hors de la liste de `crypto.md` et rare. Refusé dans ces lots.
- L'échange de clés dépend d'OpenSSH et non de Hirzla.

**Clés hybrides.** L'ADR 0010 place l'agent SSH hors du périmètre post-quantique, faute de choix. Ce
n'est plus tout à fait vrai :

| Type | OpenSSH | Pour Hirzla |
| --- | --- | --- |
| `ssh-mldsa87-p384` | Ajouté en 10.7 (2026-12-28), selon `draft-ietf-sshm-composite-sigs-01` | Même paire que la suite V1 (ML-DSA-87 et ECDSA P-384). Courbe au-dessus du seuil |
| `ssh-mldsa44-ed25519` | Activé en 10.6 (2026-10-06) | Hybride, mais partie classique sous le seuil. Autre jeu de paramètres ML-DSA que la suite V1 |

Proposition : viser `ssh-mldsa87-p384`, dans un lot 6. Rien à coder avant : la spécification est encore
un brouillon de l'IETF, le client et le serveur doivent tous deux être en 10.7, et `ssh-key` 0.6.7 ne
liste aucun type ML-DSA. La réserve du guide sur ECDSA dans SSH est à examiner pour la construction
composite. En attendant, une clé RSA d'au moins 3 072 bits est la voie sans réserve de taille.

Lire une clé RSA pose un problème que les autres n'ont pas. Le format `openssh-key-v1` contient `n`,
`e`, `d`, `p`, `q` et `iqmp`, mais pas `dP = d mod (p-1)` ni `dQ = d mod (q-1)`. `aws-lc-rs` 1.19.0
(`KeyPair::from_components`) les exige, puis vérifie la cohérence de l'ensemble.

| Voie | Constat |
| --- | --- |
| Fonction `rsa` de `ssh-key` 0.6.7 | Écartée : elle tire `rsa` 0.9, visé par RUSTSEC-2023-0071 (fuite de la clé par le temps de calcul, corrigé en 0.10.0) |
| Écrire les deux réductions à la main | Écartée : règle 1 |
| `crypto-bigint` (RustCrypto), pour ces deux réductions seulement | **Proposée, avec réserves.** Arithmétique à temps constant ; `aws-lc-rs` refuse la clé si le résultat est faux ; la signature reste à `aws-lc-rs` |

Relevé de `crypto-bigint` 0.7.12 (2026-12-07), le 2026-12-29 :

| Point | Constat |
| --- | --- |
| `unsafe` | Interdit par défaut (`deny`), avec 14 emplois locaux, surtout des conversions de références. À relire |
| Audit | NCC Group, sans résultat notable, mais le projet prévient que le code « a beaucoup divergé » depuis |
| Stabilité | 0.7.5 à 0.7.8 retirées de crates.io : figer la version |
| Réseau | Aucune fonction réseau attendue d'une bibliothèque de calcul ; à confirmer par `cargo tree` |

Si la dernière voie est refusée, RSA attend une version d'`aws-lc-rs` qui sache calculer ces valeurs.

## Lots

1. « Ouvrir » pour `ssh` et `sftp`, sans agent. Ne dépend pas du § 8. **Livré** (PR #258).
2. `SshIdentities` et `SshSign` dans le noyau, avec leurs refus, pour Ed25519 et ECDSA.
3. L'agent et l'accord, pour les sessions lancées par « Ouvrir ».
4. L'option pour les commandes lancées à la main.
5. Les clés RSA (§ 9), après le lot 4 (ordre confirmé par Hadrien le 2026-12-29).
6. Les clés hybrides `ssh-mldsa87-p384` (§ 9), quand la spécification et les outils sont prêts.

Pas de changement de format du coffre. `api-locale.md`, `crypto.md` (vérification de clé d'hôte),
`cible-de-securite.md` et le journal local (demande accordée ou refusée, sans titre ni hôte) sont
mis à jour avant le code du lot concerné.

Chaque refus des § 3 à 5 a son test négatif : octets quelconques, autre service, autre clé, session
différente, agent transféré, liaison absente ou mal signée, empreinte différente, coffre verrouillé,
délai dépassé, clé RSA trop courte, exposant trop petit, signature SHA-1 demandée. Le lot 3
est essayé contre un vrai `sshd`.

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
- Les clés RSA de moins de 3 072 bits restent inutilisables. L'application le dit et invite à en créer
  une nouvelle.
- Un utilisateur soumis à l'avis de l'ANSSI a un type de clé utilisable au-dessus du seuil.
- L'ADR 0010 et la liste des mécanismes d'interopérabilité de `crypto.md` admettent RSA pour l'agent
  SSH, et pour lui seul.
- La surface du noyau augmente : un lecteur de clés et un décodeur de demande SSH.

## À vérifier avant le code

- **Le corps de l'avis du 18 décembre** : le site refuse la lecture automatique. Seul le tableau de
  l'annexe sur WireGuard et OpenSSH a été vu (capture fournie par Hadrien le 2026-12-29), sans sa
  note 1, qui porte sur les mécanismes hybrides. Reste à lire par un mainteneur, avant le lot 5.
- Sous Windows : version d'OpenSSH livrée, prise en charge d'un tube par `IdentityAgent` et envoi
  de la liaison de session. **Vérifié le 2026-12-30**, voir § 6.
- Sous macOS : comportement de l'OpenSSH d'Apple (10.6p1 sur macOS 27.3) avec un `IdentityAgent`
  situé dans le dossier de l'application. Le dossier retenu est celui du canal local (`$TMPDIR/hirzla`),
  dont le chemin est court et sans espace.
- Sous Linux : le lanceur de terminal, qui varie selon le bureau.

## Questions aux mainteneurs

1. **RSA** : admettre la signature RSA-SHA-2 à partir de 3 072 bits (recommandé, § 9), ou garder le
   refus de l'ADR 0010 ? La recommandation a changé le 2026-12-29, à cause de l'avis de l'ANSSI.
   → **Réponse de Hadrien, 2026-12-29 : oui, à partir de 3 072 bits.**
2. **Dépendances** : accepter `ssh-key` 0.6.7 malgré l'absence d'audit public (§ 8) ? Et
   `crypto-bigint`, seulement si RSA est admis (§ 9) ?
   → **Réponse de Hadrien, 2026-12-29 : oui**, donnée avant le relevé de `crypto-bigint` du § 9.
   Cette bibliothèque n'entre dans le dépôt qu'après sa relecture, avant le lot 5.
3. **Accord mémorisé** jusqu'au verrouillage : l'accepter, ou demander à chaque fois ?
   → **Réponse de Hadrien, 2026-12-28 : accepté**, comme décrit au § 5 (case à cocher, par paire clé et
   machine, oublié au verrouillage).
4. **Ed25519 et P-256** : les accepter en les signalant (recommandé), les accepter sans rien dire, ou
   laisser une organisation les refuser par sa politique ?
   → **Réponse de Hadrien, 2026-12-29 : acceptés et signalés.**
5. **Clés hybrides** : viser `ssh-mldsa87-p384` dans un lot 6 (recommandé) ?
   → **Hadrien, 2026-12-29 : ordre des lots confirmé, lot 6 compris.**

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
- [2] ANSSI-PG-083, guide des mécanismes cryptographiques, version 3.00, 2026-03-20 :
  <https://messervices.cyber.gouv.fr/documents-guides/anssi-guide-mecanismes-crypto-3.00.pdf>
- [3] ANSSI-FT-116, transition post-quantique de SSHv2, 2026-02-02 :
  <https://messervices.cyber.gouv.fr/documents-guides/transition_post_quantique_ssh_v2.pdf>
- [4] ANSSI, avis du 18 décembre 2026 et son annexe `ECC256_annexe.pdf` (lecture partielle, voir plus
  haut) :
  <https://cyber.gouv.fr/actualites/courbes-elliptiques-et-transition-post-quantique/>
- RUSTSEC-2023-0071 : <https://rustsec.org/advisories/RUSTSEC-2023-0071.html>
- RFC 8332
- OpenSSH, notes de version 10.6 et 10.7 : <https://www.openssh.org/releasenotes.html>
- `crypto-bigint` 0.7.12 : <https://docs.rs/crate/crypto-bigint/0.7.12>
- OpenSSH, `PROTOCOL.agent` : <https://sources.debian.org/src/openssh/1%3A10.2p1-5/PROTOCOL.agent>
- RFC 4252, § 7 ; RFC 8709 ; RFC 5656
- `ssh-key` 0.6.7 : <https://docs.rs/crate/ssh-key/0.6.7>
