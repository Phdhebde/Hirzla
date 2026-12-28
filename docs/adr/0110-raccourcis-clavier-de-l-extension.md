# ADR 0110 — Raccourcis clavier de l'extension : remplir et générer

- Statut : proposé (demandé par le mainteneur le 2026-12-28 ; accepté à la fusion)
- Date : 2026-12-28
- Ticket : HIR-116
- Amende à l'acceptation : ADR 0026 § 1 (« chaque action demande un clic dans cette fenêtre »)

## Contexte

L'extension a un seul raccourci, `Alt+Maj+H`, qui ouvre sa fenêtre. Remplir demande ensuite
Entrée, générer demande `Alt+G`. Le mainteneur veut un raccourci pour chacune de ces actions.

L'ADR 0026 exige un geste que la page ne peut pas fabriquer, et le plaçait dans la fenêtre. Un
raccourci déclaré dans `commands` répond à la même exigence : le navigateur le reçoit, et un
événement de clavier créé par une page ne le déclenche pas. Il accorde aussi `activeTab`.

## Décision

**Deux raccourcis s'ajoutent. Ils ouvrent la fenêtre de l'extension et lui disent quoi faire ;
tout le reste du parcours est inchangé.**

| Raccourci par défaut | Effet |
| --- | --- |
| `Alt+Maj+H` (existant) | Ouvre la fenêtre |
| `Alt+Maj+F` | Remplit la page |
| `Alt+Maj+G` | Ouvre la fenêtre sur le générateur, un mot de passe déjà tiré |

1. **Remplir n'agit seul que s'il n'y a rien à choisir** : un seul secret pour l'origine exacte,
   un identifiant au plus, liste complète, aucun coffre verrouillé parmi plusieurs. Sinon, la
   fenêtre reste ouverte sur le premier compte et l'utilisateur choisit. Coffre verrouillé, champ
   caché ou page en `http` : la fenêtre affiche le même refus qu'aujourd'hui.
2. **Générer n'écrit rien dans la page.** « Utiliser sur cette page » demande toujours un clic, et
   l'enregistrement a toujours lieu avant le remplissage.
3. **La demande sert une fois**, pour l'onglet où la touche a été pressée, et expire après 3 s. Une
   fenêtre ouverte ensuite par l'icône ne remplit rien d'elle-même.
4. **Une fenêtre ouverte par le signal ignore la demande** et garde les règles de l'ADR 0104 § 5.

Ne changent pas : permissions, contrôle de l'origine à trois niveaux, cadre principal, champs
visibles, noyau, hôte natif. Le script d'arrière-plan garde en mémoire la dernière touche, le
temps d'ouvrir la fenêtre ; il n'enregistre rien.

## Conséquences

- Avec un seul compte, une combinaison de touches suffit. La fenêtre apparaît un court instant.
- Le compte rempli n'est pas montré avant : il est seul pour ce site, et la page le reçoit sans que
  le formulaire soit envoyé.
- Une page peut demander à l'utilisateur de presser ce raccourci. Elle n'obtiendrait que
  l'identifiant enregistré pour son hôte exact, comme avec un clic.
- Avant Chrome 127, le navigateur refuse à l'extension d'ouvrir sa fenêtre : ces deux raccourcis n'y
  font rien. `Alt+Maj+H` marche toujours.
- Si une autre extension a déjà pris une combinaison, le navigateur la laisse vide ; elle se choisit
  dans ses réglages.

## Alternatives écartées

- **Remplir depuis le script d'arrière-plan, sans fenêtre** : rien ne dirait pourquoi un
  remplissage est refusé, et le code des vérifications aurait deux chemins.
- **Toujours remplir le premier compte** : avec plusieurs comptes, le mauvais partirait dans la page.
- **Générer et remplir d'une seule touche** : un mot de passe rempli et non enregistré serait perdu.
