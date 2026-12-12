# Documentation publique de Hirzla

La documentation des utilisateurs, des équipes, des administrateurs de `hirzlad`, des
évaluateurs et des contributeurs. Les spécifications et les ADR restent dans `docs/`, à la
racine du dépôt ; la présentation commerciale est sur la vitrine <https://hirzla.fr> (autre
site, dossier `vitrine/`).

Le site est construit par [Zensical](https://zensical.org) et publié sur GitHub Pages :
<https://docs.hirzla.fr/> (français, complet) et <https://docs.hirzla.fr/en/> (résumé en anglais).

## Construire en local

```sh
cd website
python3 -m venv .venv && .venv/bin/pip install -r requirements.txt
.venv/bin/zensical serve                       # aperçu du site français sur http://localhost:8000
# Site complet, tel que publié, dans site/ :
.venv/bin/zensical build --clean
(cd en && ../.venv/bin/zensical build --clean) && cp -r en/site site/en
python3 scripts/postbuild.py
```

Le résumé anglais se construit après le site français : il lui emprunte sa feuille de style,
ses typographies et ses captures (chemins absolus `/stylesheets/…`, `/assets/…`).

## Organisation

| Chemin | Rôle |
| --- | --- |
| `zensical.toml` | Configuration du site français : navigation, thème, extensions, version publiée (`[project.extra]`) |
| `docs/` | Pages en Markdown, une par tâche ou par question |
| `docs/assets/` | Logo, typographies de la charte (OFL), captures d'écran, image de partage |
| `docs/stylesheets/hirzla.css` | Habillage selon `brand/` |
| `en/` | Résumé en anglais : `en/zensical.toml` et `en/docs/` |
| `overrides/main.html` | Métadonnées de partage et données structurées (schema.org), pour les deux langues |
| `scripts/postbuild.py` | Écrit `llms.txt`, `llms-full.txt` et les données structurées de la FAQ |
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

1. `[project.extra] version` et `date_version` dans `zensical.toml` et `en/zensical.toml`.
2. `docs/decouvrir/fonctions.md` : les lignes « Prochaine version » passent en « Disponible ».
3. Les encadrés « Prochaine version » des autres pages (`grep -rn "Prochaine version" docs`).

## Publication

Le flux `.github/workflows/site.yml` construit les deux langues à chaque changement de
`website/` et publie depuis `main`. Le domaine `docs.hirzla.fr` se règle dans **Settings ›
Pages › Custom domain** (pas de fichier `CNAME`), avec **Source : GitHub Actions**.
