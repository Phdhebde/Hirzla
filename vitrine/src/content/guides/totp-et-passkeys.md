---
title: Codes TOTP et clés d’accès (passkeys) expliqués
h1: Codes TOTP et clés d’accès (passkeys), comment ça marche et où les ranger ?
description: Codes TOTP (RFC 6238), clés d’accès WebAuthn, résistance à l’hameçonnage, et le débat sur le TOTP rangé dans le gestionnaire de mots de passe.
answer: Un code TOTP est un code à 6 ou 8 chiffres calculé toutes les 30 secondes à partir d’un secret partagé avec le site ; une clé d’accès (passkey) est une paire de clés liée au site, qui signe un défi sans jamais rien révéler de réutilisable. Les deux renforcent un compte, mais seule la clé d’accès résiste vraiment à l’hameçonnage.
datePublished: 2026-12-12
dateModified: 2026-12-12
order: 8
productLinks:
  - href: /gestionnaire-de-mots-de-passe-open-source/
    label: Hirzla, gestionnaire de mots de passe libre
  - href: /securite/
    label: Le noyau isolé et le modèle de sécurité de Hirzla
  - href: /post-quantique/
    label: Ce que couvre le chiffrement post-quantique de Hirzla
related:
  - apres-une-fuite-de-mots-de-passe
  - ordinateur-quantique-et-mots-de-passe
  - recommandations-anssi-cnil
sources:
  - label: RFC 6238, TOTP - Time-Based One-Time Password Algorithm (mai 2011)
    href: https://www.rfc-editor.org/rfc/rfc6238
  - label: W3C, Web Authentication Level 3
    href: https://www.w3.org/TR/webauthn-3/
  - label: FIDO Alliance, Passkeys
    href: https://fidoalliance.org/passkeys/
  - label: ANSSI, Recommandations relatives à l’authentification multifacteur et aux mots de passe (ANSSI-PG-078, 2021)
    href: https://messervices.cyber.gouv.fr/documents-guides/anssi-guide-authentification_multifacteur_et_mots_de_passe.pdf
  - label: ADR 0010, mécanismes cryptographiques imposés par des tiers
    href: https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0010-mecanismes-imposes-par-des-tiers.md
  - label: ADR 0078, codes TOTP
    href: https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0078-codes-totp.md
  - label: ADR 0079, clés d’accès (passkeys)
    href: https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0079-cles-d-acces-passkeys.md
---

Un mot de passe seul ne suffit plus pour les comptes importants. Les sites proposent deux renforts courants : le **code TOTP**, ces six chiffres qui changent toutes les 30 secondes, et la **clé d’accès** (passkey en anglais), qui remplace le mot de passe par une signature. Ce guide explique comment chacun fonctionne, ce qu’il protège vraiment, et où les ranger.

## Qu’est-ce qu’un code TOTP ?

Un code TOTP est un mot de passe à usage unique calculé à partir de l’heure et d’un secret que vous partagez avec le site. Le mécanisme est décrit par la [RFC 6238](https://www.rfc-editor.org/rfc/rfc6238), publiée en 2011.

Le principe :

1. À l’activation, le site vous donne un **secret**, sous forme de QR code ou de clé en base32 (une suite de lettres et de chiffres). Le site en garde une copie.
2. Votre application calcule un code à partir de ce secret et de l’heure courante, découpée en périodes de 30 secondes par défaut (fonction HMAC, puis troncature en 6 à 8 chiffres).
3. Le site fait le même calcul et compare. Il accepte en général aussi la période précédente et la suivante, pour tolérer un léger décalage d’horloge.

Le code ne voyage qu’une fois et expire vite : un mot de passe volé ne suffit plus pour entrer. C’est un net progrès par rapport au mot de passe seul, et par rapport au code reçu par SMS, que l’ANSSI recommande de ne pas utiliser comme moyen de réception d’un facteur d’authentification (recommandation R8 de son [guide sur l’authentification](https://messervices.cyber.gouv.fr/documents-guides/anssi-guide-authentification_multifacteur_et_mots_de_passe.pdf)).

## Le TOTP protège-t-il de l’hameçonnage ?

Non, pas complètement. Le code TOTP ne sait pas sur quel site vous le tapez. Si une fausse page imite votre banque, vous y saisissez votre mot de passe et votre code, et l’attaquant les rejoue aussitôt sur le vrai site, dans la fenêtre de 30 secondes. Ces attaques en temps réel existent et sont outillées.

Le TOTP reste très utile contre les attaques les plus fréquentes : mots de passe issus d’une fuite, réutilisés ou devinés. Il ne remplace pas la vigilance devant un lien reçu par message.

## Qu’est-ce qu’une clé d’accès (passkey) ?

Une clé d’accès est une paire de clés cryptographiques créée pour un site précis : la clé privée reste chez vous, le site ne garde que la clé publique. Elle repose sur les normes FIDO2 et WebAuthn ([W3C, Web Authentication Level 3](https://www.w3.org/TR/webauthn-3/)).

À la connexion, le site envoie un défi aléatoire, et votre authentificateur le signe avec la clé privée. Il n’y a **aucun secret partagé** : une fuite de la base du site ne livre que des clés publiques, inutilisables pour se connecter.

Surtout, la clé est **liée au site**. Le navigateur transmet l’origine réelle de la page, et l’authentificateur refuse de signer pour un autre domaine que celui pour lequel la clé a été créée. Une fausse page sur un domaine voisin ne peut rien obtenir. C’est ce qui rend les clés d’accès résistantes à l’hameçonnage, ce que le TOTP n’est pas.

La [FIDO Alliance distingue deux familles](https://fidoalliance.org/passkeys/) :

| Type | Où vit la clé privée | Avantage | Limite |
| --- | --- | --- | --- |
| Clé liée à un appareil | Une clé de sécurité matérielle (USB, NFC) ou une puce dédiée | Assurance la plus élevée : la clé ne peut pas être copiée | Perdre l’appareil, c’est perdre la clé ; il en faut une de secours |
| Clé synchronisée | Un gestionnaire (système ou application tierce) qui la copie entre vos appareils | Disponible partout, sauvegardée | Aussi exposée que le gestionnaire qui la garde |

## Où ranger ses codes TOTP ?

Il y a deux réponses défendables, et le bon choix dépend de ce que vous craignez le plus.

**Argument pour un appareil séparé** (application d’authentification sur le téléphone, clé matérielle) : la double authentification vise à exiger deux éléments **indépendants**. Si le mot de passe et le secret TOTP sont dans le même coffre, quelqu’un qui obtient le coffre ouvert obtient les deux. On parle de « tous les œufs dans le même panier ». Pour les comptes les plus critiques (la messagerie principale, qui permet de réinitialiser tout le reste, ou le compte d’administration), garder le second facteur à part reste la position la plus prudente.

**Argument pour le gestionnaire de mots de passe** : le TOTP protège avant tout contre le mot de passe volé ailleurs (fuite d’un site, réutilisation, hameçonnage simple). Un secret TOTP rangé dans un coffre chiffré remplit très bien ce rôle. Il est sauvegardé avec le coffre, alors qu’un téléphone perdu sans sauvegarde peut vous bloquer hors de vos comptes. Et une double authentification activée partout, parce qu’elle est simple, vaut souvent mieux qu’une double authentification parfaite activée sur trois comptes.

Une position intermédiaire, courante : les TOTP de la plupart des comptes dans le gestionnaire, et un facteur séparé (clé matérielle ou autre appareil) pour la messagerie principale, le gestionnaire lui-même et les comptes d’administration. Dans tous les cas, conservez les **codes de secours** que les sites fournissent à l’activation, ailleurs que dans le seul appareil qui calcule les codes.

## Où ranger ses clés d’accès ?

Le même compromis existe pour les clés d’accès. Une clé matérielle offre la meilleure garantie, au prix de la gestion d’une clé de secours. Une clé synchronisée dans un gestionnaire est plus pratique et sauvegardée, mais elle n’est jamais mieux protégée que le coffre qui la contient. La résistance à l’hameçonnage, elle, est la même dans les deux cas : elle vient du lien entre la clé et le site.

## Que fait Hirzla avec les codes TOTP ?

Hirzla calcule les codes TOTP dans son noyau isolé, sans jamais rendre le secret à l’interface. Depuis la version 1.1.0, la fiche d’un secret affiche le code, un anneau qui se vide et les secondes restantes ; « Copier le code TOTP » le place dans le presse-papiers, effacé après le délai réglé.

- **Ajout** : vous collez l’adresse `otpauth://totp/…` ou la clé base32 que donne le site, dans la fiche d’un mot de passe ou dans un secret de type « Code TOTP ». La lecture d’un QR code par caméra ou capture n’est pas proposée.
- **Import** : les TOTP d’une base KeePass ou KeePassXC sont repris (voir [migrer vers Hirzla](/guides/migrer-vers-hirzla/)).
- **Limites** : les codes HOTP (à compteur) et Steam sont refusés. Le code dépend de l’horloge du poste, sans synchronisation réseau par Hirzla. L’extension de navigateur ne fournit pas de code TOTP aujourd’hui : il se copie depuis l’application ou avec `hirzla totp` en ligne de commande.

La marche à suivre est dans la [documentation sur les codes TOTP](https://phdhebde.github.io/Hirzla/utiliser/secrets/).

## Que fait Hirzla avec les clés d’accès ?

Depuis la version 1.2.0, Hirzla crée et utilise des clés d’accès dans le navigateur, par son extension. Le réglage « Clés d’accès » de l’extension est **désactivé par défaut**. Activé, il demande l’accès aux sites `https`, et chaque création ou connexion se confirme dans une fenêtre de Hirzla ; « Un autre appareil » rend la main à l’authentificateur du navigateur.

- **Le noyau vérifie le site** : il ne signe que pour le domaine de la page ou l’un de ses domaines parents, jamais pour un suffixe public (liste compilée dans le logiciel, sans appel réseau). Une extension compromise ne peut pas le faire signer pour un autre site.
- **La clé privée ne quitte jamais le noyau** et n’est jamais affichée. La clé d’accès est rangée dans le coffre, synchronisée et partageable comme les autres secrets.
- **Vérification de l’utilisateur** : elle n’est annoncée au site que si le coffre a été ouvert il y a moins de 5 minutes.

Les limites, dites franchement :

- **Une clé d’accès dans un coffre est moins protégée qu’une clé matérielle.** L’application l’indique sur la fiche.
- **L’extension s’installe à la main** (elle n’est pas sur les boutiques), pour Firefox 128 et plus et les navigateurs Chromium. Voir la [documentation d’installation de l’extension](https://phdhebde.github.io/Hirzla/installer/extension/).
- **Pas d’import de clés d’accès** depuis un autre gestionnaire : Hirzla utilise celles qu’il a créées.
- **Pas d’application mobile publiée** : les applications Android et iOS sont en développement.
- Cette fonction est hors de la configuration visée par l’évaluation CSPN en préparation.

## Pourquoi ces mécanismes ne sont-ils pas post-quantiques dans Hirzla ?

Parce que c’est le site qui choisit l’algorithme, pas le gestionnaire. Un code TOTP repose sur HMAC ; une clé d’accès sur ECDSA P-256 ou Ed25519, comme l’exige le site. Hirzla ne peut pas les rendre hybrides sans casser la compatibilité.

L’[ADR 0010](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0010-mecanismes-imposes-par-des-tiers.md) les classe comme mécanismes d’interopérabilité, hors du périmètre post-quantique. Ils ne servent jamais à protéger une donnée de Hirzla : le secret TOTP et la clé privée sont eux-mêmes scellés dans le coffre, protégés comme tout le reste (voir [ce que l’ordinateur quantique change pour vos mots de passe](/guides/ordinateur-quantique-et-mots-de-passe/)). Notez enfin que HMAC, symétrique, n’est pas menacé par l’algorithme de Shor.
