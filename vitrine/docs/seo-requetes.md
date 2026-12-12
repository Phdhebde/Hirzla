# Requêtes cibles du site vitrine (non publié)

Établi le 2026-12-12, sans outil payant : intuition des requêtes, suggestions de saisie des
moteurs, blocs « Autres questions posées » observables, recherches associées, vocabulaire des
forums francophones et des pages ANSSI et CNIL. **Aucun volume de recherche n'est donné** : les
priorités reflètent l'adéquation entre la requête et ce que Hirzla livre réellement (v2.2.0),
pas un trafic mesuré. À revoir avec Google Search Console et Bing Webmaster Tools trois mois
après la mise en ligne.

## Légende

- **Intention** : informationnelle (comprendre), navigationnelle (aller sur un site connu),
  commerciale (comparer avant de choisir), transactionnelle (télécharger, installer).
- **Priorité** : P1 = page dédiée, requête au cœur de l'offre ; P2 = section ou guide qui y
  répond directement ; P3 = couverte en passant (FAQ, glossaire), à surveiller.
- **Page cible** : une seule page par requête, pour éviter que deux pages se concurrencent.
  Les procédures restent sur le site de documentation, lié depuis la page cible.

## 1. Gestionnaire de mots de passe

### Générique

| Requête | Intention | Page cible | Priorité |
| --- | --- | --- | --- |
| gestionnaire de mots de passe | commerciale | `/` | P1 |
| meilleur gestionnaire de mots de passe | commerciale | `/comparatif/` | P2 |
| coffre-fort de mots de passe | commerciale | `/` | P1 |
| logiciel gestionnaire de mots de passe windows / mac / linux | transactionnelle | `/telecharger/` | P2 |
| comment choisir un gestionnaire de mots de passe | informationnelle | `/guides/choisir-un-gestionnaire-de-mots-de-passe/` | P1 |
| gestionnaire de mots de passe c'est quoi | informationnelle | `/glossaire/#gestionnaire-de-mots-de-passe` | P3 |
| hirzla | navigationnelle | `/` | P1 |
| hirzla télécharger | transactionnelle | `/telecharger/` | P1 |

Autres questions posées : Quel est le gestionnaire de mots de passe le plus sûr ? Est-ce
dangereux de mettre tous ses mots de passe au même endroit ? Que se passe-t-il si le
gestionnaire est piraté ? Un gestionnaire de mots de passe est-il vraiment utile ? Que faire si
j'oublie le mot de passe maître ? → guide « choisir », FAQ `#mot-de-passe-maitre-oublie`,
`/securite/`.

### Gratuit

| Requête | Intention | Page cible | Priorité |
| --- | --- | --- | --- |
| gestionnaire de mots de passe gratuit | commerciale | `/` | P1 |
| gestionnaire de mots de passe gratuit sans abonnement | commerciale | `/` | P1 |
| gestionnaire de mots de passe gratuit pour entreprise | commerciale | `/entreprise/` | P2 |
| hirzla gratuit / hirzla prix | navigationnelle | `/faq/#hirzla-est-il-gratuit` | P3 |

Autres questions posées : Existe-t-il un bon gestionnaire de mots de passe gratuit ? Pourquoi
un gestionnaire gratuit ? Quel est le piège ? → FAQ « Licence et prix », `/licence/`.

### Open source, libre

| Requête | Intention | Page cible | Priorité |
| --- | --- | --- | --- |
| gestionnaire de mots de passe open source | commerciale | `/gestionnaire-de-mots-de-passe-open-source/` | P1 |
| gestionnaire de mots de passe libre | commerciale | `/gestionnaire-de-mots-de-passe-open-source/` | P1 |
| open source password manager (anglais, secondaire) | commerciale | `/gestionnaire-de-mots-de-passe-open-source/` | P3 |
| gestionnaire de mots de passe AGPL | informationnelle | `/licence/` | P3 |

Autres questions posées : Un logiciel open source est-il plus sûr ? Le code est-il audité ?
Qui maintient le projet ? → page open source ; FAQ `#audite` (réponse honnête : pas d'audit
externe à ce jour).

### Français, souverain

| Requête | Intention | Page cible | Priorité |
| --- | --- | --- | --- |
| gestionnaire de mots de passe français | commerciale | `/` | P2 |
| gestionnaire de mots de passe souverain | commerciale | `/entreprise/` | P2 |
| gestionnaire de mots de passe hébergé en France | commerciale | `/serveur/` | P3 |

Intention déduite : éviter un service hébergé hors d'Europe. Réponse factuelle de Hirzla :
aucun service hébergé par l'éditeur, serveur auto-hébergé, aucune connexion sortante. Ne pas
écrire « hébergé en France » (il n'y a pas d'hébergement) ni « solution souveraine
certifiée ». Mentionner la position ANSSI exacte.

### Hors ligne, sans cloud

| Requête | Intention | Page cible | Priorité |
| --- | --- | --- | --- |
| gestionnaire de mots de passe hors ligne | commerciale | `/hors-ligne/` | P1 |
| gestionnaire de mots de passe sans cloud | commerciale | `/hors-ligne/` | P1 |
| gestionnaire de mots de passe local | commerciale | `/hors-ligne/` | P1 |
| gestionnaire de mots de passe réseau isolé / air gap | commerciale | `/hors-ligne/` | P2 |
| gestionnaire de mots de passe sans compte | commerciale | `/hors-ligne/` | P2 |

Autres questions posées : Comment synchroniser sans cloud ? Que se passe-t-il si je perds mon
ordinateur ? Comment sauvegarder un coffre local ? → `/hors-ligne/`, guide « où stocker »,
docs `/utiliser/recouvrement/`.

## 2. Stockage

| Requête | Intention | Page cible | Priorité |
| --- | --- | --- | --- |
| où stocker ses mots de passe | informationnelle | `/guides/ou-stocker-ses-mots-de-passe/` | P1 |
| où ranger ses mots de passe | informationnelle | `/guides/ou-stocker-ses-mots-de-passe/` | P1 |
| comment stocker ses mots de passe en sécurité | informationnelle | `/guides/ou-stocker-ses-mots-de-passe/` | P1 |
| sauvegarder ses mots de passe | informationnelle | `/guides/ou-stocker-ses-mots-de-passe/` | P2 |
| enregistrer ses mots de passe dans le navigateur, est-ce sûr | informationnelle | `/guides/ou-stocker-ses-mots-de-passe/` | P2 |
| carnet de mots de passe papier | informationnelle | `/guides/ou-stocker-ses-mots-de-passe/` | P3 |

Autres questions posées : Est-il sûr d'enregistrer ses mots de passe dans Chrome ou Firefox ?
Faut-il noter ses mots de passe sur papier ? Un fichier Excel protégé suffit-il ? Que faire
après une fuite ? → guide « où stocker », guide `apres-une-fuite-de-mots-de-passe`.

## 3. Entreprise

| Requête | Intention | Page cible | Priorité |
| --- | --- | --- | --- |
| gestionnaire de mots de passe entreprise | commerciale | `/entreprise/` | P1 |
| partager des mots de passe en équipe | informationnelle | `/guides/partager-des-mots-de-passe-en-equipe/` | P1 |
| coffre-fort de mots de passe d'équipe | commerciale | `/entreprise/` | P1 |
| gestionnaire de mots de passe auto-hébergé | commerciale | `/serveur/` | P1 |
| gestionnaire de mots de passe self-hosted | commerciale | `/serveur/` | P2 |
| gestionnaire de mots de passe on-premise | commerciale | `/serveur/` | P2 |
| gestionnaire de mots de passe administration / collectivité | commerciale | `/entreprise/` | P2 |
| journal d'audit mots de passe | informationnelle | `/serveur/` | P3 |
| PAM / bastion d'administration / gestion des comptes à privilèges | commerciale | `/entreprise/` (mention de la place de Hirzla seulement) | P3 |

Autres questions posées : Comment partager un mot de passe avec un collègue sans l'envoyer par
e-mail ? Comment retirer l'accès d'un salarié qui part ? Un administrateur peut-il voir nos
mots de passe ? Que se passe-t-il si le serveur tombe ? → guide « partager », FAQ
`#administrateur-acces-casiers`, `#serveur-en-panne`, `#appareil-perdu`.

PAM et bastion : Hirzla n'est pas un bastion PAM. Ne pas se positionner sur « logiciel PAM »
ni promettre d'enregistrement de sessions ; dire seulement ce que Hirzla range (connexions SSH
et RDP comme secrets).

## 4. Génération

| Requête | Intention | Page cible | Priorité |
| --- | --- | --- | --- |
| générateur de mot de passe | transactionnelle | `/generateur-de-mot-de-passe/` | P1 |
| générateur de mot de passe sécurisé / fort | transactionnelle | `/generateur-de-mot-de-passe/` | P1 |
| générateur de phrase de passe | transactionnelle | `/generateur-de-mot-de-passe/` | P1 |
| phrase de passe ou mot de passe | informationnelle | `/guides/phrase-de-passe-ou-mot-de-passe/` | P1 |
| mot de passe robuste / mot de passe fort exemple | informationnelle | `/guides/phrase-de-passe-ou-mot-de-passe/` | P2 |
| combien de caractères pour un mot de passe sûr | informationnelle | `/guides/phrase-de-passe-ou-mot-de-passe/` | P2 |
| créer un mot de passe maître | informationnelle | `/guides/creer-un-mot-de-passe-maitre/` | P1 |
| entropie mot de passe | informationnelle | `/glossaire/#entropie` | P3 |

Autres questions posées : Qu'est-ce qu'un mot de passe fort selon l'ANSSI ? Combien de temps
pour casser un mot de passe de 12 caractères ? Une phrase de passe est-elle plus sûre ? Le
générateur en ligne voit-il mes mots de passe ? → le générateur tourne dans le navigateur
(préciser sur la page), guide « phrase de passe », guide « recommandations ».

## 5. Authentification

| Requête | Intention | Page cible | Priorité |
| --- | --- | --- | --- |
| double authentification c'est quoi | informationnelle | `/guides/totp-et-passkeys/` | P2 |
| TOTP | informationnelle | `/guides/totp-et-passkeys/` | P2 |
| application d'authentification alternative / gestionnaire avec TOTP | commerciale | `/guides/totp-et-passkeys/` | P2 |
| passkey / clé d'accès c'est quoi | informationnelle | `/guides/totp-et-passkeys/` | P1 |
| gestionnaire de mots de passe passkey | commerciale | `/guides/totp-et-passkeys/` | P2 |
| clé FIDO2 gestionnaire de mots de passe / YubiKey | commerciale | `/securite/` | P3 |

Autres questions posées : Les passkeys remplacent-elles les mots de passe ? Où sont stockées
les passkeys ? Faut-il garder TOTP et mots de passe dans le même coffre ? → guide « TOTP et
passkeys » (répondre honnêtement sur le compromis du même coffre), glossaire `#passkey`,
`#totp`, `#fido2`.

## 6. Post-quantique

| Requête | Intention | Page cible | Priorité |
| --- | --- | --- | --- |
| gestionnaire de mots de passe post-quantique | commerciale | `/post-quantique/` | P1 |
| chiffrement post-quantique | informationnelle | `/post-quantique/` | P1 |
| ordinateur quantique mots de passe | informationnelle | `/guides/ordinateur-quantique-et-mots-de-passe/` | P1 |
| ML-KEM / ML-KEM-1024 / FIPS 203 | informationnelle | `/glossaire/#ml-kem` | P2 |
| ML-DSA / FIPS 204 | informationnelle | `/glossaire/#ml-dsa` | P2 |
| harvest now decrypt later / enregistrer maintenant déchiffrer plus tard | informationnelle | `/glossaire/#enregistrer-maintenant-dechiffrer-plus-tard` | P2 |
| cryptographie hybride post-quantique ANSSI | informationnelle | `/post-quantique/` | P2 |
| AES-256 ordinateur quantique | informationnelle | `/faq/#aes-256-quantique` | P3 |

Autres questions posées : Quand l'ordinateur quantique cassera-t-il le chiffrement ? Mes mots
de passe sont-ils déjà en danger ? Pourquoi l'ANSSI recommande-t-elle l'hybride ? AES-256
est-il cassé par le quantique ? → page post-quantique, guide « ordinateur quantique », FAQ
« Post-quantique ». Ne jamais avancer de date d'arrivée de l'ordinateur quantique.

## 7. Migration et alternatives

| Requête | Intention | Page cible | Priorité |
| --- | --- | --- | --- |
| alternative à KeePass | commerciale | `/alternative-keepass/` | P1 |
| KeePass vs KeePassXC vs … | commerciale | `/comparatif/` | P2 |
| alternative à Bitwarden / Bitwarden vs | commerciale | `/comparatif/` | P2 |
| alternative à 1Password | commerciale | `/comparatif/` | P2 |
| alternative à LastPass | commerciale | `/comparatif/` | P2 |
| importer KeePass KDBX | transactionnelle | `/guides/migrer-vers-hirzla/` | P1 |
| importer CSV mots de passe / exporter mots de passe Chrome | transactionnelle | `/guides/migrer-vers-hirzla/` | P2 |
| changer de gestionnaire de mots de passe | informationnelle | `/guides/migrer-vers-hirzla/` | P2 |

Autres questions posées : Comment quitter LastPass après la fuite ? Comment exporter ses mots
de passe de Chrome ? Que devient le fichier CSV après l'import ? → guide « migrer » (supprimer
le CSV en clair), guide « après une fuite ». Une seule page comparative (`/comparatif/`) plus
une page KeePass : pas de page « alternative à X » par concurrent (voir § 9).

## 8. Recommandations officielles

| Requête | Intention | Page cible | Priorité |
| --- | --- | --- | --- |
| recommandations ANSSI mots de passe | informationnelle | `/guides/recommandations-anssi-cnil/` | P1 |
| recommandation CNIL mot de passe | informationnelle | `/guides/recommandations-anssi-cnil/` | P1 |
| gestionnaire de mots de passe recommandé par l'ANSSI | commerciale | `/guides/recommandations-anssi-cnil/` | P2 |
| gestionnaire de mots de passe certifié ANSSI / CSPN | commerciale | `/faq/#certifie-anssi` | P2 |

Autres questions posées : L'ANSSI recommande-t-elle un gestionnaire de mots de passe ? Quelle
longueur de mot de passe recommande la CNIL ? Faut-il changer ses mots de passe régulièrement ?
→ guide « recommandations » avec liens vers les textes ANSSI et CNIL. Sur « certifié ANSSI »,
la page répond exactement : « Conçu selon les recommandations de l'ANSSI. Ni certifié ni
qualifié à ce jour. » C'est une requête où répondre non est utile et crédible.

## 9. Ce qui n'est délibérément pas ciblé

- **Pas de pages satellites** (doorway pages) : pas de « gestionnaire de mots de passe à Lyon /
  Paris / pour avocats / pour PME » déclinées sur le même gabarit, pas de page par concurrent
  (« alternative à 1Password », « alternative à LastPass » séparées), pas de variantes de
  mots-clés sur des pages quasi identiques. Une requête, une page qui y répond.
- **Pas de promesses que le produit ne tient pas** : pas de ciblage « gestionnaire de mots de
  passe Android / iPhone » (applications en développement, non publiées), « extension Chrome
  Web Store », « gestionnaire de mots de passe en ligne / web », « Mac Intel », « certifié
  ANSSI » en positif, « inviolable ».
- **Pas de PAM** au sens produit : Hirzla n'est pas un bastion ; la page entreprise le dit.
- **Pas de contenu généré en masse** ni de glossaire gonflé de termes sans lien avec le
  produit ; pas de texte caché, pas de bourrage de mots-clés, pas d'échange de liens.
- **Pas d'anglais pour l'instant** au-delà de termes techniques : la structure `/en/` est prête
  mais aucune page traduite n'est publiée.
- **Pas de requêtes de marque des concurrents** dans les titres ou les descriptions
  (« Bitwarden » apparaît seulement dans le comparatif, de façon factuelle).

## 10. Suivi

- Mesurer avec Search Console et Bing Webmaster Tools (aucun outil de mesure sur le site).
- Comparer chaque trimestre les requêtes réelles à ce tableau ; ajouter une question à la FAQ
  ou au guide concerné plutôt qu'une nouvelle page quand la requête est proche d'une existante.
