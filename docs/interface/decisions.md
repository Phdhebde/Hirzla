# Décisions d'interface

Partis pris de la refonte de l'application de bureau (HIR-88), sur maquette validée le
25 décembre 2026. L'emplacement de chaque fonction est dans [`inventaire.md`](inventaire.md),
la charte dans `brand/README.md`.

1. **Aucune fonction ne disparaît.** Ce qui quitte l'écran principal reste à un menu de distance,
   et tous les raccourcis d'avant gardent leur touche.
2. **Les lieux sont visibles.** La barre latérale nomme les casiers, les dossiers et la corbeille.
   La navigation au clavier seul, introduite en 2.5.0, continue de fonctionner à l'identique.
3. **Une action principale par écran.** Sur une fiche, c'est copier le mot de passe. Une seconde
   pression sur Entrée copie le code TOTP, dans l'ordre où un site les demande.
4. **Un menu court, un menu complet.** « … » ne propose que ce qui s'applique au secret ; Ctrl+K
   garde la liste entière avec ses raccourcis. La barre de raccourcis du bas est retirée.
5. **Annuler plutôt que confirmer.** La mise à la corbeille se fait aussitôt et s'annule. La
   suppression définitive demande toujours une confirmation.
6. **Déplacer dit qui pourra lire.** Une seule fenêtre range dans un dossier ou change de casier.
   Avant de valider, elle nomme les personnes qui gagnent ou perdent la lecture et rappelle ce
   qui ne se reprend pas (ADR 0103). Les règles viennent du noyau, l'interface n'en recopie aucune.
7. **Deux étapes pour commencer.** Le mot de passe maître, puis la reprise des mots de passe
   existants. Le kit de recouvrement se propose ensuite, quand il y a quelque chose à protéger ;
   l'entrée reste dans la barre latérale tant qu'il n'est pas créé.
8. **Peu de champs d'abord.** Un nouveau secret montre le titre, l'identifiant, le mot de passe et
   l'adresse ; le reste est sous « Ajouter une note, une clé SSH, une connexion… ». Un mot de passe est proposé d'office,
   seulement pour le type Mot de passe.
9. **L'essentiel des réglages d'abord.** Six lignes, enregistrées aussitôt ; le reste derrière
   « Tous les réglages ».
10. **Une suggestion n'est pas un résultat.** Quand la recherche ne trouve rien d'exact, les
    secrets proches s'affichent sous « Vouliez-vous dire ». Aucun n'est choisi d'office : Entrée ne
    copie rien que l'utilisateur n'ait désigné (HIR-90).
