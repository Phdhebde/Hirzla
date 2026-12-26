# ADR 0108 — Profils pour remplir un formulaire d'inscription

- Statut : accepté (2026-12-26, par le mainteneur)
- Date : 2026-12-26
- Ticket : HIR-104
- Amende à l'acceptation : `format.md` § 5.3 et § 8 (format v7) ; `api-locale.md` (nouvelle version) ;
  `modele-de-menace.md` ; ADR 0026 § 4 (une exception, § 3 ci-dessous)
- Ne change pas : le remplissage des mots de passe, la suite cryptographique, les rôles

## Contexte

Créer un compte demande souvent le nom, le prénom, l'adresse, le téléphone et le mail. L'utilisateur
les retape à chaque fois. D'autres gestionnaires, dont Bitwarden, rangent ces données dans une
« identité » et remplissent le formulaire.

Hirzla n'a pas de type pour cela. Une note ou des champs personnalisés gardent les valeurs, mais rien
ne sait laquelle est le code postal.

Ce remplissage diffère de celui d'un mot de passe sur un point : **un profil n'est lié à aucun
site**. La protection principale de l'ADR 0026, l'origine exacte vérifiée par le noyau, ne s'applique
pas. Une page peut aussi demander le nom et le mail à la vue de tous, et placer hors de l'écran des
champs pour l'adresse et le téléphone. Cette attaque est connue contre le remplissage automatique des
navigateurs.

## Décision

**Un nouveau type de secret, « Profil », range des coordonnées. L'utilisateur le remplit dans une
page par un geste, après avoir vu la liste exacte des valeurs qui partent et le site qui les reçoit.
La fonction est désactivée par défaut dans le navigateur.**

### 1. Format : type 9 `Profile` (v7)

Tous les champs sont des registres (règle R), facultatifs, de valeur `tstr`. Ils s'ajoutent aux champs
communs (titre, notes, favori, dossier, étiquettes, fichiers joints) et aux champs personnalisés.

| Clé | Nom | Contenu | Limite |
| --- | --- | --- | --- |
| 60 | `honorific` | Civilité, texte libre | 64 |
| 61 | `given_name` | Prénom | 256 |
| 62 | `additional_name` | Autres prénoms | 256 |
| 63 | `family_name` | Nom | 256 |
| 64 | `birth_date` | `AAAA-MM-JJ`, date valide du calendrier grégorien | 10 exactement |
| 65 | `organization` | Société | 256 |
| 66 | `email` | Mail | 1 024 |
| 67 | `phone` | Téléphone, tel que saisi | 64 |
| 68 | `street_address` | Adresse, 1 à 4 lignes séparées par U+000A | 1 024 |
| 69 | `postal_code` | Code postal, texte (zéros de tête gardés) | 32 |
| 70 | `locality` | Ville | 256 |
| 71 | `region` | Région ou État | 256 |
| 72 | `country` | Code ISO 3166-1 alpha-2 en majuscules | 2 exactement |

- Seuls `street_address` et `notes` admettent un saut de ligne. Les autres refusent tout caractère de
  contrôle. Un champ vide n'est pas écrit.
- **Aucun de ces champs n'entre dans l'index** (« sensible : oui »). Un profil se cherche par son
  titre et ses étiquettes. La fiche ouverte les affiche toutefois sans masque : les masquer un par un
  gênerait sans protéger.
- **Pas de champ prévu pour un numéro de pièce d'identité, de sécurité sociale ou de carte
  bancaire.** Un champ personnalisé sensible peut le garder. Il n'est jamais proposé au remplissage.
- Le pseudo et le mot de passe n'y sont pas : ils appartiennent au compte créé, pas à la personne.

Un secret de type 9 est un objet v7. Un noyau plus ancien le rejette et ne le montre pas. Les autres
secrets du casier restent lisibles.

Un profil se range, se partage et se déplace comme tout secret. Le partager donne ces données aux
lecteurs du casier : la fenêtre de déplacement les nomme déjà (ADR 0103).

### 2. Application

- « Profil » apparaît dans « Ajouter ». Le formulaire montre d'abord prénom, nom, mail, téléphone et
  adresse ; le reste est sous « Ajouter d'autres champs ».
- La fiche a un bouton « Copier » par ligne et « Copier l'adresse complète ». C'est l'usage de base,
  sans extension.
- Plusieurs profils sont possibles (personnel, travail). Les favoris sont proposés en premier.

### 3. Remplissage dans le navigateur

**Réglage « Profils dans le navigateur », désactivé par défaut**, dans les réglages du noyau et non de
l'extension. Désactivé, le noyau refuse les opérations ci-dessous au profil navigateur. C'est le même
principe que le mode « Clés d'accès » (ADR 0079).

Deux opérations pour ce profil de client, à numéroter dans `api-locale.md` :

- `ListProfiles` : casier, identifiant et **titre** des profils actifs, sans aucune valeur ;
- `FillProfile` `{casier, secret, origine, champs demandés}` : les valeurs des seuls champs demandés,
  parmi les clés 60 à 72. Jamais les notes, les champs personnalisés ni les fichiers. Origine `https`
  obligatoire. En mode Serveur, elle donne l'événement `secret_used` existant (action `fill`), sans le
  site ni les champs, comme tout remplissage (`evenements.md`).

Déroulement :

1. L'utilisateur ouvre la fenêtre de l'extension et choisit « Remplir avec un profil ».
2. L'extension lit le formulaire du **cadre principal**, champs visibles seulement (ADR 0026 § 2 et
   § 3). Elle associe chaque champ par sa valeur `autocomplete` normalisée par le WHATWG, puis, à
   défaut, par `type`, `name`, `id` et étiquette, selon une liste fermée dans les cinq langues.
3. La fenêtre affiche le **site** et chaque donnée trouvée, avec une case par ligne. Les correspondances
   par `autocomplete` ou par `type` sont cochées. Celles déduites d'un nom ne le sont pas. La **date de
   naissance** n'est jamais cochée d'office.
4. L'utilisateur clique sur « Remplir ». L'extension demande au noyau les seuls champs cochés, revérifie
   l'origine et la visibilité, puis remplit. Hirzla n'envoie jamais le formulaire.

Un champ caché, hors de l'écran ou d'un cadre tiers n'est ni listé ni rempli. Un champ déjà rempli
n'est pas écrasé. Un pays se choisit dans une liste par son code, puis par son nom.

### 4. Créer le compte d'un seul trait

Si la page a aussi un champ de nouveau mot de passe, la même fenêtre propose d'en générer un, puis
d'enregistrer le secret avec l'adresse du site et le mail du profil comme identifiant. Le téléphone
rempli peut y être ajouté comme second identifiant. L'enregistrement reste
confirmé (ADR 0026 § 7).

### 5. Livraison

1. Format, noyau, application de bureau et CLI : ranger, afficher, copier.
2. Extension : remplissage (§ 3), puis création de compte (§ 4).
3. Téléphones : affichage et copie avec l'étape 1 ; remplissage par le système plus tard.

L'import des identités d'un autre gestionnaire n'est pas dans cet ADR.

### 6. Tests

Aller-retour et vecteurs v7 du type 9 ; refus : date invalide, code de pays inconnu, caractère de
contrôle, champ 60 à 72 sur un autre type ; index sans aucune de ces valeurs ; opérations refusées
quand le réglage est désactivé ; `FillProfile` sans origine `https` ou avec un champ hors liste ;
pages piégées : champ transparent, hors écran, sous un autre élément, dans un cadre, ajouté entre la
liste et le remplissage.

## Conséquences

- Les coordonnées sont protégées comme les autres secrets, sans copie dans le navigateur.
- **Risque accepté quand le réglage est activé** : une extension ou un hôte natif compromis peut lire
  les champs 60 à 72 des profils, sans le frein de l'origine enregistrée. Il doit nommer une origine,
  que le noyau ne peut pas vérifier. D'où le réglage désactivé par défaut et l'absence de tout numéro
  officiel.
- Un site qui affiche honnêtement un champ inutile le recevra si l'utilisateur laisse la case cochée.
- La reconnaissance des champs se trompera sur certains sites. La liste affichée avant le clic est le
  garde-fou.
- Des données personnelles de tiers peuvent entrer dans un casier partagé. Le serveur n'en voit rien.
- La fonction de l'extension est hors de la configuration évaluée CSPN, comme les clés d'accès.

## Alternatives écartées

- **Laisser faire le navigateur** : il sait le faire, mais garde ces données hors du coffre et les
  synchronise chez son éditeur.
- **Un modèle de note avec des champs personnalisés** : aucun changement de format, mais le sens de
  chaque ligne dépendrait d'un texte libre, donc pas de remplissage fiable.
- **Remplir sans montrer la liste** : un clic de moins, au prix de la fuite par champs placés dans la
  page à l'insu de l'utilisateur.
- **Confirmer chaque remplissage dans l'application de bureau** : plus sûr face à une extension
  compromise, mais un changement de fenêtre à chaque inscription. Peut devenir une option.
- **Carte bancaire dans le même type** : d'autres risques et d'autres règles. Un ADR à part, plus tard.

## Tranché par le mainteneur (2026-12-26)

1. Remplissage des profils dans le navigateur désactivé par défaut.
2. Les cartes bancaires viendront plus tard, par un ADR à part. Pas de champ dédié aux numéros
   officiels dans celui-ci.
3. Même version de format (v7) que l'ADR 0107.
