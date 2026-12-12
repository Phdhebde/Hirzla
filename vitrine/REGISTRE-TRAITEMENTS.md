# Registre des activités de traitement — site hirzla.fr (non publié)

Registre simplifié (article 30 du RGPD), tenu par l'éditeur. Ce fichier est à la racine de
`vitrine/`, hors de `public/` et de `dist/` : il n'est **jamais** déployé. À compléter et à
tenir à jour par l'éditeur. Les champs `«À REMPLIR»` sont à remplacer.

- Responsable du traitement : «À REMPLIR : prénom et nom», éditeur en nom propre
- Contact : contact@hirzla.fr
- Délégué à la protection des données : aucun (non obligatoire pour ce traitement)
- Dernière mise à jour : 2026-12-12

## 1. Journaux techniques de l'hébergeur

| Rubrique | Contenu |
| --- | --- |
| Finalité | Fonctionnement et sécurité du site (diagnostic, lutte contre les abus) |
| Base légale | Intérêt légitime (art. 6.1.f) |
| Personnes concernées | Visiteurs du site |
| Données | Adresse IP, date et heure, URL demandée, code de réponse, taille, User-Agent, référent éventuel |
| Destinataires | OVH SAS (hébergeur, sous-traitant), éditeur sur demande |
| Transfert hors UE | Non (hébergement en France) |
| Durée de conservation | «À REMPLIR : durée fixée par OVHcloud pour l'hébergement gratuit» |
| Mesures de sécurité | Accès au compte OVH protégé (mot de passe robuste, double authentification), HTTPS |

## 2. Messages reçus à contact@hirzla.fr

| Rubrique | Contenu |
| --- | --- |
| Finalité | Répondre aux demandes (questions, signalements, presse) |
| Base légale | Intérêt légitime |
| Personnes concernées | Personnes qui écrivent |
| Données | Adresse électronique, nom, contenu du message, pièces jointes |
| Destinataires | Éditeur ; fournisseur de messagerie («À REMPLIR : fournisseur et pays») |
| Transfert hors UE | «À REMPLIR : selon le fournisseur de messagerie» |
| Durée de conservation | Durée de l'échange, puis suppression dans les 12 mois après le dernier message, sauf obligation légale |
| Mesures de sécurité | Compte de messagerie protégé par double authentification |

## 3. Vérification d'une version plus récente (page Télécharger)

| Rubrique | Contenu |
| --- | --- |
| Finalité | Indiquer au visiteur qu'une version plus récente est publiée |
| Base légale | Demande du visiteur (clic) |
| Données | Adresse IP et en-têtes, transmis par le navigateur directement à GitHub |
| Destinataires | GitHub Inc. (responsable de son propre traitement) |
| Transfert hors UE | États-Unis : Data Privacy Framework et clauses contractuelles types déclarés par GitHub |
| Durée | Aucune conservation par l'éditeur |

## 4. Téléchargements et documentation

Servis par GitHub (releases, GitHub Pages) : l'éditeur ne reçoit aucune donnée. Même
encadrement que le point 3.

## 5. Préférence de thème

Stockage local du navigateur (`localStorage`, clé `hirzla-theme`), valeurs `light` ou `dark`.
Aucune donnée personnelle, jamais transmise. Exemptée de consentement (strictement nécessaire au
service demandé). Aucun autre stockage, aucun cookie : vérifié en CI (`tests/e2e/vie-privee.spec.ts`).

## Mesure d'audience

Aucune. Si une mesure est ajoutée : solution auto-hébergée, configurée selon la liste et les
conditions de la CNIL pour l'exemption de consentement ; sinon, bandeau conforme (refus aussi
simple que l'acceptation, aucun dépôt avant choix, retrait possible à tout moment), et mise à jour
de ce registre et de `/confidentialite/` avant la mise en ligne.
