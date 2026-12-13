<!--
Modèle des notes de version (ADR 0064, 0073). Le flux « Livraison » remplace {{ETAT}} (ce
qui reste à faire à l'éditeur avant de publier), {{VERSION}}, {{NOTES}} (section de
CHANGELOG.md pour cette version) et {{WINDOWS}} (signature Authenticode présente ou non).
Ce commentaire n'est pas recopié.
-->
{{ETAT}}

## Hirzla {{VERSION}}

Coffre-fort de mots de passe post-quantique pour Windows, macOS et Linux, seul sur un poste
(mode Self) ou relié à un serveur `hirzlad` qui ne peut rien lire (mode Serveur).

{{NOTES}}

## Téléchargements

| Système | Fichier |
| --- | --- |
| Windows 10 et 11 (x64) | `Hirzla_{{VERSION}}_x64_fr-FR.msi` |
| macOS 11 et suivants (Apple Silicon) | `Hirzla_{{VERSION}}_aarch64.pkg` |
| Debian, Ubuntu (x86-64) | `Hirzla_{{VERSION}}_amd64.deb` |
| Fedora, RHEL, openSUSE (x86-64) | `Hirzla-{{VERSION}}-1.x86_64.rpm` |
| Ligne de commande seule, Linux | `hirzla-cli-{{VERSION}}-linux-x86_64.tar.gz` |
| Serveur `hirzlad`, Linux | `hirzlad-{{VERSION}}-linux-x86_64.tar.gz` |
| Extension Firefox et Chromium | `hirzla-extension-{{VERSION}}.zip` |

Chaque installeur dépose côte à côte le noyau `hirzla-core`, l'application, la ligne de
commande `hirzla` et l'hôte natif de l'extension, avec le manifeste des clients
`hirzla-clients.manifest`, signé par la clé d'éditeur hybride (ECDSA P-384 +
ML-DSA-87). Le noyau refuse de démarrer sans lui. Sous macOS, le paquet `.pkg` installe
`Hirzla.app` dans `/Applications` et le manifeste, hors de l'application, dans
`/Library/Application Support/Hirzla/` (propriété de root). Les manifestes de chaque plateforme
(`hirzla-clients-<plateforme>.manifest`) et les nomenclatures logicielles CycloneDX
(`*.cdx.json`) sont joints à cette page.

## Vérifier un téléchargement

Marche à suivre complète : <https://docs.hirzla.fr/securite/verifier/>.

1. Empreintes : `sha256sum -c SHA256SUMS --ignore-missing`.
2. Provenance de compilation (Sigstore) :
   `gh attestation verify FICHIER --repo Phdhebde/Hirzla`.
3. Manifeste des clients, avec la clé d'éditeur `docs/cles/hirzla-editeur.hex` du dépôt (outil
   `hirzla-signer`, compilé depuis les sources de cette version) :
   `hirzla-signer verifier --cles-hex "$(tr -d '\n' < docs/cles/hirzla-editeur.hex)" --version {{VERSION}} --plateforme linux-x86_64 hirzla-clients-linux-x86_64.manifest`.

## Avertissements à l'installation

{{WINDOWS}}

Le paquet macOS ne porte pas de signature Apple (ADR 0063) : macOS refuse d'ouvrir un paquet
d'un développeur non identifié (clic droit sur le `.pkg` › *Ouvrir*, ou
`sudo installer -pkg Hirzla_{{VERSION}}_aarch64.pkg -target /`). L'installation sous macOS
demande les droits d'administrateur.

Le produit vérifie dans tous les cas ses propres exécutables par la clé d'éditeur. Aucun
installeur ne télécharge quoi que ce soit ; l'application fonctionne en réseau isolé.

## Limites

- **macOS** : paquet d'installation `.pkg` seulement, pas d'image disque (ADR 0065) ; une
  copie de `Hirzla.app` glissée ailleurs à la main ne trouve son manifeste que si le `.pkg`
  de la même version est installé.
- **Pas d'AppImage** : son outil de fabrication (linuxdeploy) réécrit les exécutables, qui ne
  seraient plus ceux du manifeste signé ; le flux l'écarte. Sur une autre distribution, seule la
  ligne de commande est proposée, en archive.

## Licence

Hirzla est un logiciel libre distribué sous GNU AGPL 3.0 ou ultérieure (`LICENSE`,
`LICENSING.md`).
