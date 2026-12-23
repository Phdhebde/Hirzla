# Documentation publique de Hirzla

La documentation des utilisateurs, des équipes, des administrateurs de `hirzlad`, des
évaluateurs et des contributeurs. Les spécifications et les ADR restent dans `docs/`, à la
racine du dépôt ; la présentation commerciale est sur la vitrine <https://hirzla.fr> (autre
site, dossier `vitrine/`).

Le site est construit par [Zensical](https://zensical.org) et publié sur GitHub Pages :
<https://docs.hirzla.fr/> en français (version de référence), et traduit en entier en anglais
(`/en/`), espagnol (`/es/`), italien (`/it/`) et allemand (`/de/`).

## Construire en local

```sh
cd website
python3 -m venv .venv && .venv/bin/pip install -r requirements.txt
.venv/bin/zensical serve                       # aperçu du site français sur http://localhost:8000
# Site complet, cinq langues, tel que publié, dans site/ (zensical doit être dans le PATH) :
PATH="$PWD/.venv/bin:$PATH" ./scripts/build.sh
```

Chaque traduction est un site Zensical à part (`en/`, `es/`, `it/`, `de/`), construit après le
site français et copié dans `site/<langue>/` : il lui emprunte sa feuille de style, ses
typographies et ses captures (chemins absolus `/stylesheets/…`, `/assets/…`).

## Traductions

- Charte et glossaire en cinq langues : [`docs/traduction.md`](../docs/traduction.md).
- Une page traduite a **le même chemin** que la page française (`de/docs/installer/windows.md`)
  et les mêmes titres, dans le même ordre : `scripts/i18n_sync.py` donne à chaque titre traduit
  l'ancre du titre français (`{ #ancre }`), si bien que liens et ancres sont identiques partout.
- `<langue>/zensical.toml` est **généré** par `scripts/i18n_sync.py` à partir de `zensical.toml`
  et des libellés de `scripts/i18n_nav.py`. Pour ajouter une page : l'écrire en français, l'ajouter
  à la navigation française, ajouter son libellé dans `i18n_nav.py` pour chaque langue, écrire
  les traductions, puis lancer `python3 scripts/i18n_sync.py`. `build.sh` refuse de construire si
  une traduction manque ou si ses titres ne suivent pas le français (`--check`).
- Les libellés de l'application restent en français (l'interface n'est pas traduite), suivis
  de leur traduction en italique à leur première occurrence.
- `hreflang` (dans `overrides/main.html`), sélecteur de langue vers la même page, `llms.txt`,
  `llms-full.txt` et FAQPage par langue (`scripts/postbuild.py`), un `sitemap.xml` par langue
  (déclarés dans `docs/robots.txt`).

## Organisation

| Chemin | Rôle |
| --- | --- |
| `zensical.toml` | Configuration du site français : navigation, thème, extensions, version publiée (`[project.extra]`) |
| `docs/` | Pages en Markdown, une par tâche ou par question |
| `docs/assets/` | Logo, typographies de la charte (OFL), captures d'écran, image de partage |
| `docs/stylesheets/hirzla.css` | Habillage selon `brand/` |
| `en/`, `es/`, `it/`, `de/` | Traductions : `docs/` traduit, `zensical.toml` généré |
| `overrides/main.html` | Métadonnées de partage et données structurées (schema.org), pour les cinq langues, `hreflang` |
| `scripts/build.sh` | Construit les cinq langues dans `site/` |
| `scripts/i18n_sync.py`, `scripts/i18n_nav.py` | Configuration des traductions, ancres, pages manquantes |
| `scripts/postbuild.py` | `llms.txt`, `llms-full.txt`, FAQPage par langue, sélecteur de langue, redirections des pages supprimées, titres ≤ 60 caractères |
| `docs/robots.txt` | Robots, adresses des plans du site |

## Règles de rédaction

- **Le dépôt fait foi.** Ne décrivez comme disponible que ce qui est dans une version publiée.
  Le reste porte un encadré : `!!! info "Prochaine version"` (sur `dev`, pas encore publié),
  `!!! warning "Pas encore disponible"` (spécifié, non codé), `!!! note "En développement"`
  (Android, iOS), `!!! warning "Limite"` (limite connue). La page
  `docs/decouvrir/fonctions.md` tient l'état de chaque fonction : mettez-la à jour à chaque version.
- Le site suit `brand/README.md` : vouvoiement, ton factuel, vocabulaire de `docs/glossaire.md`,
  libellés de l'interface exacts et en gras. Jamais « certifié », « qualifié », « inviolable »,
  ni conformité à un référentiel. Pas de tiret cadratin.
- Chaque page porte un `title` et une `description` (une phrase de 120 à 160 caractères, entre
  guillemets si elle contient « : ») : ils servent aux moteurs de recherche et à `llms.txt`.
- Aucune ressource tierce : typographies et images sont servies par le site, sans CDN (pas de
  Mermaid, que le thème chargerait depuis unpkg). Le flux « Site » le vérifie.
- Une question de la FAQ est un titre de niveau 3 terminé par « ? », suivi d'une réponse
  courte qui se suffit à elle-même : elle alimente les données structurées `FAQPage`.
- Captures : `apps/desktop/scripts/captures.mjs` les produit contre le faux noyau ; convertissez-les
  en WebP de 1600 px de large dans `docs/assets/captures/` (paire `-clair` / `-sombre`).
- Contact public : contact@hirzla.fr.

## À chaque version

1. `[project.extra] version` et `date_version` dans `zensical.toml`, puis `python3 scripts/i18n_sync.py`.
2. `docs/decouvrir/fonctions.md` : les lignes « Prochaine version » passent en « Disponible ».
3. Les encadrés « Prochaine version » des autres pages (`grep -rn "Prochaine version" docs`).
4. Les mêmes changements dans les quatre traductions.

## Publication

Le flux `.github/workflows/site.yml` construit les cinq langues à chaque changement de
`website/` et publie depuis `main`. Le domaine `docs.hirzla.fr` se règle dans **Settings ›
Pages › Custom domain** (pas de fichier `CNAME`), avec **Source : GitHub Actions**.

### IndexNow

Après chaque déploiement, le flux envoie toutes les URL du sitemap à IndexNow
(`.github/scripts/indexnow.py`), qui les transmet à Bing, Yandex, Seznam, Naver et Yep.
La clé est publique (ce n'est pas un secret) : `INDEXNOW_KEY` dans le flux, servie par
`docs/46f084e030de18b3e257fd7ade55b528.txt`. Pour la changer, renommer ce fichier, changer son contenu et la variable
ensemble ; la construction vérifie qu'ils concordent. L'étape ne fait jamais échouer un
déploiement.
