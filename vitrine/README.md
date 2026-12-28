# Site vitrine de Hirzla (hirzla.fr)

Site statique Astro, publié sur **https://hirzla.fr** (hébergement gratuit OVHcloud lié au
domaine : Apache mutualisé, SFTP, 100 Mo, aucun code serveur). Il présente, convainc et fait
télécharger ; la documentation reste le site Zensical de `website/`, publié sur
`DOCS_URL` (aujourd'hui https://docs.hirzla.fr/, demain docs.hirzla.fr).

## Construire et prévisualiser

Node 22.12 ou plus (CI : Node 24).

```sh
cd vitrine
npm ci                      # dépendances figées par package-lock.json
npm run dev                 # http://localhost:4321, rechargement à chaud
npm run build               # lit la dernière release GitHub, puis dist/
npm run build:offline       # sans appel à l'API GitHub (garde src/data/release.json)
node tests/serve-dist.mjs   # sert dist/ avec les en-têtes de .htaccess (CSP réelle)
```

`npm run build` enchaîne :

1. `scripts/fetch-release.mjs` : `GET /repos/Phdhebde/Hirzla/releases/latest` (jeton
   `GITHUB_TOKEN` facultatif), écrit `src/data/release.json` avec le nom, la taille, l'URL et
   l'empreinte SHA-256 de chaque fichier (champ `digest` de l'API, sinon `SHA256SUMS`). Si
   l'API échoue, le `release.json` commité est gardé et un avertissement est affiché.
2. `astro build` : HTML pré-rendu, CSS et JS en fichiers externes, images AVIF et WebP.
   Le build échoue si un lien de téléchargement sort de
   `https://github.com/Phdhebde/Hirzla/releases/download/`.
3. `scripts/postbuild.mjs` : liens de documentation vers `DOCS_URL`, un sitemap par langue et
   leur index `sitemap.xml` (dates réelles tirées de git), `llms.txt` et `llms-full.txt` par
   langue générés depuis les pages, `500.html`.

## L'accueil

- Textes des cinq langues dans `src/data/accueil/` (même forme pour toutes, `types.ts`), page
  dans `src/components/accueil/Accueil.astro`, styles dans `src/styles/accueil.css`.
- Tout le contenu est dans le HTML. `src/scripts/accueil.ts` y ajoute l'ouverture animée, la
  recherche (réponses déjà dans la page, rien n'est envoyé), le choix du profil et la
  démonstration du serveur aveugle (chiffrement WebCrypto dans le navigateur).
- La scène 3D (`src/scripts/vault3d.ts`, three.js) ne se charge ni avec un mouvement réduit, ni en
  économie de données, ni sur un appareil modeste ou sans carte graphique ; sur téléphone, seulement au premier geste.
  `?sans-3d` montre la version immobile.
- L'image fixe `src/assets/coffre-scelle.png` est un rendu de la même scène : après un changement
  de la scène, `node scripts/render-poster.mjs` (`PW_CHROMIUM` pour un Chromium déjà installé).
- Les autres pages suivent la même direction, sans effet au défilement.

## Contrôles

| Commande | Ce qu'elle vérifie |
| --- | --- |
| `npx astro check` | Types TypeScript stricts |
| `npm run test:unit` | Générateur de mots de passe : port fidèle de `hirzla-core` (ADR 0068), entropies du tableau de l'ADR ; table des langues et des adresses |
| `npm run size` | Budgets : site ≤ 20 Mo visé (cinq langues), échec au-delà de 50 Mo ; page ≤ 150 Ko gzip hors 3D ; scène 3D ≤ 400 Ko gzip ; image ≤ 300 Ko |
| `npm run check:dist` | Aucun script ni style en ligne, aucune ressource tierce, aucun cookie, aucun stockage hors `hirzla-theme`, aucun appel réseau hors `api.github.com`, liens de téléchargement, un `h1`, titres ≤ 60 et descriptions ≤ 155 uniques, liens internes et vers la documentation, `alt` des images, `<html lang>` et `hreflang` réciproques avec `x-default` |
| `npx html-validate "dist/**/*.html"` | Validation HTML |
| `npx playwright test` | Pages (traductions comprises) sous la CSP réelle, sélecteur de langue, téléchargement avec et sans JavaScript, thèmes, mouvement réduit, cookies et requêtes tierces, axe-core (WCAG 2.2 AA) en clair et en sombre, bureau et mobile |
| `npx @lhci/cli@0.17.0 autorun` | Lighthouse mobile ≥ 95 dans les quatre catégories, LCP < 2 s, CLS < 0,05 |

Tout tourne en CI (`.github/workflows/vitrine.yml`) sur chaque demande de fusion qui touche
`vitrine/`, `brand/` ou les captures.

## Drapeaux de configuration (`src/config.ts`)

| Constante | Rôle |
| --- | --- |
| `DOCS_URL` | Adresse de la documentation. Passer à `https://docs.hirzla.fr` quand le DNS pointe vers GitHub Pages : une ligne, puis un nouveau build |
| `SIGNPATH_ACTIVE` | `true` quand la SignPath Foundation a accepté le projet : la phrase « Free code signing provided by SignPath.io, certificate by SignPath Foundation » devient effective (téléchargement, `/code-signing-policy/`). Demande refusée le 2026-12-13 : reste à `false` |
| `WINDOWS_SIGNED` | `true` quand le MSI publié porte une signature Authenticode : l'avertissement SmartScreen disparaît de la page Télécharger |
| `CONTACT_EMAIL`, `ENTITY_DESCRIPTION`, `ENTITY_DESCRIPTIONS` | Adresse de contact ; description courte de Hirzla, identique partout (une par langue) |

## Champs légaux à remplir (`src/data/legal.ts`)

Tant qu'un champ vaut `null`, la page affiche `«À REMPLIR : …»` et **le déploiement refuse
de publier** (`check-dist --production`) : éditeur (nom, adresse ou option d'anonymat de
l'art. 6 III-2 LCEN, téléphone, SIREN), directeur de la publication, responsable du
traitement, régime de la marque, durée de conservation des journaux OVH, rôles de la code
signing policy. Le registre des traitements (`REGISTRE-TRAITEMENTS.md`, non publié) est à
compléter en parallèle.

## Déployer

Job `deploy` du workflow, dans l'environnement protégé GitHub **`vitrine-ovh`**, sur `push`
vers `main`, sur `release: published` (la page Télécharger affiche la nouvelle version
quelques minutes après la publication) et à la demande (`workflow_dispatch`).

Secrets de l'environnement `vitrine-ovh` :

| Secret | Valeur |
| --- | --- |
| `OVH_FTP_HOST` | Serveur FTP de l'hébergement (espace client OVH › Hébergements › FTP-SSH) |
| `OVH_FTP_USER` | Identifiant FTP |
| `OVH_FTP_PASSWORD` | Mot de passe FTP |
| `OVH_FTP_DIR` | Dossier cible relatif, `www` |
| `OVH_SFTP_KNOWN_HOSTS` | Clé publique du serveur SFTP, sortie de `ssh-keyscan -t ed25519,rsa ftp.cluster129.hosting.ovh.net` (à vérifier une fois par une connexion SFTP manuelle) |

Le dépôt passe par **SFTP** (port 22, activé pour l'identifiant dans OVH › FTP-SSH), avec
l'identifiant et le mot de passe FTP. La clé du serveur est épinglée : si elle ne correspond
plus au secret `OVH_SFTP_KNOWN_HOSTS`, le job échoue au lieu de se connecter.

Le job envoie `dist/` en miroir (`lftp mirror --reverse --delete --only-newer`) **dans
`OVH_FTP_DIR` uniquement** : rien hors de ce dossier n'est touché. Puis il vérifie en ligne
les en-têtes de sécurité, le cache, la redirection `http` → `https`, la page Télécharger et
`security.txt`, et échoue visiblement sinon.

### Si OVH ignore un en-tête

L'offre gratuite peut ne pas activer `mod_headers`. Après le premier déploiement :

```sh
curl -sI https://hirzla.fr/ | grep -iE 'content-security|strict-transport|x-content|referrer|permissions|x-frame|cross-origin'
```

S'il manque la CSP, ajouter en repli dans `src/layouts/Base.astro`, en tête de `<head>` :
`<meta http-equiv="Content-Security-Policy" content="…">` avec la même valeur que
`.htaccess`, **sans** `frame-ancestors` (ignoré en `<meta>`). `X-Frame-Options`,
`Strict-Transport-Security` et `Permissions-Policy` n'ont pas d'équivalent `<meta>` : les
signaler dans le suivi.

### HSTS

`.htaccess` envoie d'abord `max-age=300; includeSubDomains`. Marche à suivre :

1. vérifier que **chaque** sous-domaine répond en HTTPS (`hirzla.fr`, `www.hirzla.fr`,
   `docs.hirzla.fr` une fois créé) ;
2. passer à `max-age=86400`, attendre une semaine sans incident ;
3. passer à `max-age=31536000` ;
4. `preload` seulement avec l'accord de l'éditeur (inscription difficile à annuler).

### Cache

| Fichiers | `Cache-Control` |
| --- | --- |
| `/_astro/` (styles, scripts, polices, images : le nom change avec le contenu) | un an, `immutable` |
| pages HTML, `.txt`, `.xml`, `.webmanifest` | `no-cache` (revalidation à chaque visite) |
| icônes et image de partage à la racine | un jour |

Un style, un script ou une police s'importe donc depuis `src/`, jamais depuis `public/`
(`check-dist` le vérifie). La règle d'un an vit dans `public/_astro/.htaccess`, dans un
`<FilesMatch>` : sans lui, Apache ferait gagner la règle d'un jour du `.htaccess` racine.

### IndexNow

Après chaque déploiement, le flux envoie toutes les URL du sitemap à IndexNow
(`.github/scripts/indexnow.py`), qui les transmet à Bing, Yandex, Seznam, Naver et Yep.
La clé est publique (ce n'est pas un secret) : `INDEXNOW_KEY` dans le flux, servie par
`public/46f084e030de18b3e257fd7ade55b528.txt`. Pour la changer, renommer ce fichier, changer son contenu et la variable
ensemble ; la construction vérifie qu'ils concordent. L'étape ne fait jamais échouer un
déploiement.

## Sécurité et vie privée

- CSP sans `unsafe-inline` ni `unsafe-eval`, Trusted Types exigés : tout script et toute
  feuille de style sont des fichiers (`build.inlineStylesheets: 'never'`,
  `assetsInlineLimit: 0`). Les seuls blocs en ligne sont les données JSON-LD
  (`application/ld+json`), que les navigateurs n'exécutent pas.
- Aucune ressource tierce, aucun cookie. Seul stockage : `localStorage["hirzla-theme"]`, si
  le visiteur choisit un thème. L'unique origine tierce (`connect-src https://api.github.com`)
  sert au bouton « Vérifier une version plus récente », sur clic.
- three.js est importé dynamiquement, après le premier affichage, et seulement si : WebGL2,
  `prefers-reduced-motion: no-preference`, pas de `Save-Data`, ≥ 4 cœurs, ≥ 4 Go de
  mémoire annoncée, écran ≥ 48 rem avec pointeur fin. Sinon : image fixe du coffre.

## Organisation

```text
vitrine/
  astro.config.mjs        sortie statique, aucun script ni style en ligne
  public/                 .htaccess, robots.txt, .well-known/security.txt, icônes
  scripts/                release, post-build, contrôles, captures, image du coffre
  src/config.ts           drapeaux et adresses
  src/i18n/               langues, adresses, textes partagés (voir « Langues »)
  src/data/               release.json, legal.ts, faq/<lang>.ts, glossaire/<lang>.ts
  src/content/guides/     guides (Markdown, datés) ; traductions dans <lang>/
  src/scripts/vault3d.ts  scène 3D procédurale (aucun modèle, aucun WebAssembly)
  src/lib/generator.ts    port du générateur de hirzla-core (ADR 0068)
  tests/                  unitaires (node:test), e2e (Playwright), serveur de test
  docs/                   faits vérifiés, requêtes SEO (non publiés)
  REGISTRE-TRAITEMENTS.md registre RGPD (non publié)
```

Après un changement de la scène 3D : `npm run poster` refait l'image fixe
(`src/assets/coffre-scelle.png`) depuis la même scène. Après un changement du logo :
`node scripts/make-icons.mjs`.

## Langues

Cinq langues : le français, langue source, à la racine ; l’anglais, l’espagnol, l’italien et
l’allemand sous `/en/`, `/es/`, `/it/`, `/de/`, avec des adresses traduites. Charte et
glossaire : `docs/traduction.md` (racine du dépôt). Aucune redirection selon la langue du
navigateur ; `x-default` pointe vers la page française.

```text
src/i18n/langs.ts     langues, codes html / og:locale / schema.org, langFromPath()
src/i18n/routes.ts    clé → adresse par langue ; path(), href(), alternatesOf(), routeKeyOf()
src/i18n/ui.ts        textes des composants partagés (en-tête, pied, cartes, schémas, guides…)
src/i18n/client.ts    textes des scripts du navigateur, choisis d’après <html lang>
src/pages/<lang>/…    pages traduites (copie de la page française, texte traduit)
src/data/faq/<lang>.ts, src/data/glossaire/<lang>.ts   FAQ et glossaire traduits
src/content/guides/<lang>/<slug>.md                     guides traduits
```

**Traduire une page** : copier la page française à l’adresse donnée par `routes.ts`
(`src/pages/en/download.astro` pour `/en/download/`, `src/pages/en/index.astro` pour `/en/`),
traduire le texte, garder `route="<clé>"` sur `<Base>`. La langue se déduit de l’adresse ; le
layout refuse de construire une page placée à une autre adresse que celle de sa clé. Les liens
internes passent par `href(clé, lang)` (version française tant que la page n’est pas
traduite), la documentation par `docs(chemin, lang)`. Dès qu’une page existe, `hreflang`, le
sélecteur de langue, les sitemaps et `llms.txt` la prennent en compte, sans autre réglage.

**Pages légales** (mentions légales, confidentialité, licence, accessibilité) : le droit
applicable reste le droit français et **la version française fait foi** ; chaque traduction
porte en tête l’avertissement `ui.legalNotice`.

**Code signing policy** : `/code-signing-policy/` reste une page unique en anglais (texte
imposé par SignPath), jamais traduite ; elle garde son résumé français.

**Application** : l’interface de l’application n’existe qu’en français. Les pages d’accueil et
de téléchargement des autres langues le disent (`AvisLangueApp`), et les données structurées
gardent `inLanguage: "fr"` pour le logiciel.

**Après le build** : `sitemap.xml` est l’index de `sitemap-fr.xml`, `sitemap-en.xml`… (chaque
URL avec ses `xhtml:link hreflang`) ; `/llms.txt` et `/llms-full.txt` en français,
`/<lang>/llms.txt` et `/<lang>/llms-full.txt` pour chaque langue qui a des pages.
`check-dist` vérifie `<html lang>`, `x-default` et la réciprocité des `hreflang`.
