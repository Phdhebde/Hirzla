---
title: Clés d'accès (passkeys)
description: "Créer et utiliser des clés d'accès (passkeys) gardées dans le coffre Hirzla depuis l'extension : activation, connexion, hameçonnage et limites."
---

# Clés d'accès (passkeys)

Hirzla peut créer et garder vos clés d'accès (passkeys, norme WebAuthn) dans le coffre, puis s'en
servir pour vous connecter aux sites. Tout passe par l'extension de navigateur, et le mode est
**désactivé par défaut**. La clé privée ne quitte jamais le noyau : il signe pour le site, après
votre clic. Disponible depuis la version 1.2.0.

Il vous faut l'extension Hirzla et son hôte natif installés : voir
[Installer l'extension](../installer/extension.md).

## Activer le mode Clés d'accès

1. Ouvrez la fenêtre de l'extension (icône Hirzla ou ++alt+shift+h++).
2. Dans la carte **Clés d'accès**, qui indique « Désactivées : Hirzla ne lit aucune page. »,
   cliquez sur **Activer**.
3. Le navigateur vous demande d'autoriser l'extension sur tous les sites en `https` : acceptez.
4. La carte indique « Activées : Hirzla propose ses clés d'accès sur les sites en https. ».

Pour voir les demandes de connexion des sites, l'extension doit placer un petit script dans chaque
page `https` (cadre principal seulement). C'est pourquoi le mode est désactivé par défaut : tant
qu'il l'est, Hirzla ne lit aucune page. **Désactiver** retire ces scripts et rend l'autorisation
au navigateur.

!!! warning "Limite"
    En version 2.2.0, la demande d'autorisation du navigateur ferme souvent la fenêtre de
    l'extension avant la fin de l'activation. Si la carte indique encore « Désactivées » quand
    vous la rouvrez, cliquez de nouveau sur **Activer** : l'autorisation est déjà donnée, aucune
    question n'est reposée. Rechargez ensuite les onglets déjà ouverts.

!!! info "Prochaine version"
    Disponible sur la branche de développement, pas encore dans une version publiée (2.2.0).
    L'extension active le mode même quand la demande du navigateur ferme sa fenêtre, et l'étend
    aux onglets `https` déjà ouverts.

## Créer une clé d'accès

1. Coffre ouvert, sur le site, choisissez de créer une clé d'accès (souvent dans les réglages de
   sécurité de votre compte).
2. Une fenêtre « Nouvelle clé d'accès » de Hirzla s'ouvre : « Créer une clé d'accès Hirzla pour
   ce site : », avec le nom du site et du compte.
3. Vérifiez le site affiché en haut, puis cliquez sur **Créer la clé d'accès**.

La clé est rangée dans le casier personnel de votre coffre (avec plusieurs coffres ouverts : le
coffre par défaut s'il est ouvert, sinon le premier coffre ouvert). Comme tout le casier
personnel, elle reste sur cet appareil : elle n'est pas envoyée au serveur en mode Serveur.

!!! info "Prochaine version"
    Disponible sur la branche de développement, pas encore dans une version publiée (2.2.0).
    La fenêtre de création propose des listes « Casier » et « Dossier » pour choisir où ranger
    la clé.

## Se connecter avec une clé d'accès

1. Sur le site, choisissez de vous connecter avec une clé d'accès.
2. La fenêtre « Connexion par clé d'accès » liste vos comptes pour ce site : « Se connecter
   avec : ». Avec plusieurs coffres, chaque compte indique « Coffre : alias ».
3. Cliquez sur **Utiliser** à côté du compte voulu.

D'autres boutons :

| Bouton | Effet |
| --- | --- |
| **Utiliser un autre appareil** | Rend la main au navigateur, qui propose son propre authentificateur (téléphone, clé de sécurité, système). |
| **Annuler** | Refuse la demande ; le site reçoit un refus. |
| **Réessayer** | Après un message d'erreur, par exemple une fois le coffre ouvert. |

Hirzla laisse le navigateur répondre seul, sans ouvrir sa fenêtre, quand le mode est désactivé,
quand le noyau ne répond pas, quand il n'y a pas de coffre, ou quand le coffre est ouvert mais
qu'aucun compte Hirzla n'existe pour ce site. Si le coffre est verrouillé, la fenêtre s'ouvre et
vous invite à l'ouvrir.

### Messages fréquents

| Message | Que faire |
| --- | --- |
| « Le coffre est verrouillé. Ouvrez-le dans Hirzla, puis cliquez sur Réessayer. » | Ouvrez le coffre dans l'application, puis **Réessayer**. |
| « Ce site demande une vérification récente… » | Le site exige que vous ayez prouvé votre identité récemment. Verrouillez puis rouvrez le coffre dans Hirzla, puis **Réessayer**. |
| « Une clé d'accès Hirzla existe déjà pour ce compte sur ce site. » | Utilisez la clé existante. |
| « Ce site demande un algorithme que Hirzla ne prend pas en charge. » | Utilisez un autre appareil. |
| « Hirzla ne répond pas. Ouvrez l'application Hirzla, puis cliquez sur Réessayer. » | Lancez l'application. |

Hirzla n'annonce au site une vérification de l'utilisateur que si le coffre a été ouvert il y a
moins de 5 minutes, par le mot de passe maître ou une méthode matérielle.

## Protection contre l'hameçonnage

Une clé d'accès est liée à un domaine. Le **noyau** vérifie, avant toute signature :

- que la page est servie en `https` ;
- que le domaine de la clé est le site lui-même ou un domaine parent (`exemple.fr` pour
  `compte.exemple.fr`) ;
- que ce domaine n'est pas un suffixe public (`fr`, `co.uk`, `github.io`…), d'après une liste
  figée dans chaque version de Hirzla, sans appel réseau.

L'origine est celle que donne le navigateur, jamais celle qu'affirme la page. Un faux site sous un
autre nom de domaine ne peut donc pas faire signer une clé du vrai site, même si l'extension ou
l'hôte natif étaient compromis. La fenêtre de Hirzla affiche le site vu par le navigateur (« Site
vu par le navigateur, en https ») ou le domaine de la clé ; la page ne peut ni dessiner dans cette
fenêtre ni y cliquer.

## Dans l'application

Une clé d'accès apparaît dans la liste avec le type « Clé d'accès » (sous le filtre **Tout**). Sa
fiche montre le « Site », l'« Identifiant », le « Nom affiché », et rappelle :

- « Clé privée » : gardée dans le coffre, jamais affichée ni copiée ; elle signe pour ce site
  seulement, depuis l'extension Hirzla ;
- « Protection » : une clé d'accès gardée dans un coffre est moins protégée qu'une clé de
  sécurité matérielle : elle est aussi exposée qu'un fichier de votre poste.

Vous pouvez la marquer favorite, la mettre à la corbeille ou la supprimer comme tout secret. Elle
ne se modifie pas, et l'application ne peut pas en créer. La ligne de commande la liste
(`hirzla ls`) mais ne signe jamais.

## Limites

!!! warning "Limite"
    - Une clé d'accès dans un coffre logiciel est moins protégée qu'une clé de sécurité
      matérielle : un logiciel malveillant qui contrôle votre session pendant que le coffre est
      ouvert peut s'en servir.
    - Seul le cadre principal de la page est servi : une connexion par clé d'accès dans un cadre
      intégré passe par le navigateur.
    - Activer le mode place un script dans chaque page `https`, et une page peut savoir que le
      mode est activé.
    - Algorithmes ES256 et Ed25519 seulement. Pas d'import ni d'export de clés d'accès vers un
      autre gestionnaire.
    - Hirzla n'est pas inscrit comme fournisseur de clés d'accès du système (Windows, macOS) : il
      ne sert que dans le navigateur où l'extension est installée.
    - Le mode Clés d'accès est hors de la configuration visée pour l'évaluation CSPN.

Le fonctionnement détaillé est décrit dans
l'[ADR 0079](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0079-cles-d-acces-passkeys.md).
