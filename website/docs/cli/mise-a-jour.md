---
title: Mise à jour hors ligne en ligne de commande
description: "Appliquer sans réseau une mise à jour signée de Hirzla avec hirzla mise-a-jour : signature hybride post-quantique, contenu vérifié, pas de retour arrière."
---

# Mise à jour hors ligne

`hirzla mise-a-jour` vérifie et installe un paquet de mise à jour signé par l'éditeur, transporté
par un support amovible ou par les outils de votre parc. Ni le réseau ni le noyau ne sont
utilisés : c'est la voie prévue pour les postes en réseau isolé.

!!! warning "Limite"
    Aucun paquet de mise à jour hors ligne (`.hirzla-maj`) n'est publié à ce jour : les releases
    ne contiennent que les installeurs. Pour mettre à jour, installez la nouvelle version avec
    son installeur (`.msi`, `.pkg`, `.deb`, `.rpm`) : voir
    [Mettre à jour](../installer/mise-a-jour.md). Les commandes ci-dessous servent aux paquets
    que l'éditeur fournirait à part.

## Ce qui est vérifié

Avant toute installation, la CLI contrôle :

1. **La signature** : le paquet doit porter la signature hybride de l'éditeur (ECDSA P-384 et
   ML-DSA-87, les deux doivent tenir), vérifiée avec la clé d'éditeur compilée dans `hirzla`,
   avant même de lire le manifeste.
2. **Le contenu** : chaque fichier est haché (SHA-384) et comparé au manifeste signé ; un
   contenu modifié, tronqué ou suivi d'octets est refusé. Seuls les fichiers `hirzla`,
   `hirzla-core`, `hirzla-desktop`, `hirzla-native-host` et `hirzla-clients.manifest` sont
   permis.
3. **Le manifeste des clients** inclus : signé par la même clé, de la même version et du même
   système, il doit nommer exactement les exécutables du paquet.
4. **Le système** : le paquet doit viser le système et l'architecture de `hirzla`
   (`linux-x86_64`, `windows-x86_64`, `macos-aarch64`).
5. **La version** : elle doit être strictement supérieure à la version installée.

### Pas de retour en arrière

`appliquer` refuse une version égale ou antérieure à la version installée (« retour en arrière
refusé »), sans option pour forcer. La version installée est la plus grande entre celle de
`hirzla` et celle du fichier `.hirzla-version` du dossier d'installation. Un paquet ancien mais
authentique ne peut donc pas réinstaller une version qui contenait une faille corrigée depuis.

Les fichiers sont écrits à côté de leur cible, vérifiés, puis mis en place ensemble par
renommage. Un échec avant cette étape ne modifie rien.

## `mise-a-jour verifier`

Vérifie un paquet et affiche son contenu, sans rien installer.

```text
hirzla mise-a-jour verifier FICHIER [--cle-editeur FICHIER]
```

| Option | Valeur | Défaut | Effet |
| --- | --- | --- | --- |
| `--cle-editeur` | fichier | clé compilée | Clé publique d'éditeur à utiliser. Réservée au développement : refusée par les versions publiées. |

La CLI affiche « Paquet authentique : signature hybride de l'éditeur vérifiée, contenu
intact. », la version, le système, chaque fichier avec sa taille et son SHA-384, puis s'il est
applicable sur ce poste.

```sh
hirzla mise-a-jour verifier hirzla-2.3.0-linux-x86_64.hirzla-maj
```

## `mise-a-jour appliquer`

Vérifie le paquet, puis l'installe.

```text
hirzla mise-a-jour appliquer FICHIER [--repertoire DOSSIER] [--cle-editeur FICHIER]
```

| Option | Valeur | Défaut | Effet |
| --- | --- | --- | --- |
| `--repertoire` | dossier | dossier réel de `hirzla` (liens symboliques résolus) | Dossier d'installation à mettre à jour. |
| `--cle-editeur` | fichier | clé compilée | Comme pour `verifier` : développement seulement. |

Procédure :

1. Arrêtez le noyau et l'application : `hirzla stop`, puis quittez Hirzla.
2. Vérifiez le paquet avec `hirzla mise-a-jour verifier`.
3. Appliquez-le avec les droits d'écriture sur le dossier d'installation.
4. Redémarrez l'application, puis ouvrez le coffre.

```sh
hirzla stop
hirzla mise-a-jour verifier hirzla-2.3.0-linux-x86_64.hirzla-maj
sudo hirzla mise-a-jour appliquer hirzla-2.3.0-linux-x86_64.hirzla-maj
```

Réponse : « Mise à jour X installée dans D. Redémarrez le noyau et l'application. »

!!! warning "Limite"
    - Sous macOS, l'installation dans `Hirzla.app` est refusée (le sceau de l'application
      couvre ses exécutables) : installez le `.pkg` de la nouvelle version.
    - Pour les paquets `.deb` et `.rpm`, préférez le gestionnaire de paquets : écraser des
      fichiers suivis par `dpkg` ou `rpm` le désynchronise.
    - Sous Windows, `C:\Program Files\Hirzla\` demande des droits d'administrateur.

Le nom `.hirzla-maj` n'est qu'une convention : la CLI juge le paquet sur son contenu et sa
signature, pas sur son extension.
