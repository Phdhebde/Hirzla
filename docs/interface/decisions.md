# Décisions d'interface

Partis pris de la refonte de l'application de bureau (HIR-88), sur maquette validée le
25 décembre 2026. L'emplacement de chaque fonction est dans [`inventaire.md`](inventaire.md),
la charte dans `brand/README.md`.

1. **Aucune fonction ne disparaît.** Ce qui quitte l'écran principal reste à un menu de distance,
   et tous les raccourcis d'avant gardent leur touche.
2. **Les lieux sont visibles.** La barre latérale nomme les casiers, les dossiers et la corbeille.
   Elle ne déplie que le chemin jusqu'au lieu affiché et le niveau juste en dessous (HIR-102) ; un
   chevron signale les dossiers qui en contiennent d'autres.
   La navigation au clavier seul, introduite en 2.5.0, continue de fonctionner à l'identique.
3. **Une action principale par écran.** Sur une fiche, c'est copier le mot de passe. Une seconde
   pression sur Entrée copie le code TOTP, dans l'ordre où un site les demande.
4. **Un menu court, un menu complet.** « … » ne propose que ce qui s'applique au secret ; Ctrl+K
   garde la liste entière avec ses raccourcis. La barre de raccourcis du bas est retirée.
5. **Annuler plutôt que confirmer.** La mise à la corbeille se fait aussitôt et s'annule. La
   suppression définitive demande toujours une confirmation, celle d'un dossier aussi : elle dit
   combien de secrets partent à la corbeille. Pendant une recherche, la touche qui supprime efface
   le texte tant qu'aucun résultat n'a été désigné.
6. **Déplacer dit qui pourra lire.** Une seule fenêtre range dans un dossier ou change de casier.
   Avant de valider, elle nomme les personnes qui gagnent ou perdent la lecture et rappelle ce
   qui ne se reprend pas (ADR 0103). Les règles viennent du noyau, l'interface n'en recopie aucune.
   Casiers et dossiers y forment un seul arbre, replié au départ, sous un champ de recherche qui
   regarde le chemin entier (HIR-101). Le clavier reste dans le champ. Entrée déplace, sauf si
   quelqu'un gagne la lecture : elle mène alors au bouton « Partager et déplacer », à presser pour
   lui-même. La liste garde sa hauteur ; si la place manque, elle cède avant l'avertissement.
   « Nouveau dossier » crée dans le lieu désigné, nomme ce lieu, puis choisit le dossier créé.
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

## Disposition classique (HIR-92)

Validée sur maquette le 25 décembre 2026, avec la recherche rapide de l'ADR 0105 : les deux
fenêtres doivent se distinguer au premier regard.

11. **Une application de bureau classique.** Fenêtre de 1280 × 800 à l'ouverture, 960 × 600 au
    minimum. Trois colonnes, et au-dessus d'elles une barre avec la recherche et « Ajouter »,
    présente sur toutes les pages.
12. **Le champ du haut cherche partout.** Où que l'on soit, il parcourt tous les secrets ; Échap
    ramène au lieu quitté, y compris une page de réglages. Seule la corbeille se cherche à part.
13. **Des lignes de 56 px**, l'identifiant sous le nom : c'est lui qui départage deux noms
    identiques. Les nouvelles dimensions sont des multiples de 4.
14. **Des contours qui se voient.** `--hz-bordure-forte`, le contour des boutons et des champs,
    atteint un contraste de 3 avec la page, en clair comme en sombre.
15. **Les actions de la fiche sur une ligne** : copier, seul bouton plein, puis ouvrir le site,
    modifier et « Plus ». Chaque champ se copie aussi sur sa ligne.

16. **« Tout voir » ouvre le tableau des casiers** : nom, personnes, secrets, votre accès, avec un
    champ qui le réduit et « Nouveau casier ». Le volet de droite n'y a plus d'objet ; l'aperçu ne
    reste que pour les dossiers. Un accès perdu se lit dans sa colonne.

17. **« Plus » et le clic droit ouvrent le même menu**, sous le bouton ou au pointeur : copier,
    puis ranger, puis « Toutes les actions », et la corbeille en dernier. Un champ de recherche le
    réduit, chaque ligne montre son raccourci.
18. **Un double clic copie**, comme Entrée. Ouvrir le site reste sur la fiche et dans « Plus ».
19. **« Ajouter » demande quoi** : mot de passe, connexion SSH, SFTP ou RDP, clé SSH, casier
    partagé, import.
    Ctrl+N ouvre directement le formulaire.
20. **Le coffre est en bas à gauche**, avec son état, à côté de « Verrouiller ». Son menu ne
    liste que les coffres ; avec un seul coffre, il n'y en a pas.

21. **Les Réglages par rubriques**, rangées sous ce qu'elles touchent : ce poste, le coffre,
    le partage. Plus de page « essentielle » qui répète les autres, plus de bouton
    « Enregistrer » pour un choix : il s'applique aussitôt, un refus remet la valeur d'avant.
    La recherche de mises à jour garde le sien : l'adresse et l'accord de la contacter se
    valident ensemble.
    Serveur, Organisation et Import s'ouvrent de là, et y reviennent.

## Recherche rapide (HIR-91, ADR 0105)

22. **Une petite fenêtre sans cadre**, 800 × 492 : un champ, cinq résultats au plus, une ligne
    d'aide. Pas de pastille ni de bouton par ligne : elle ne doit pas ressembler à l'application.
23. **Rien avant la première lettre**, et aucune valeur secrète. Ce qui ne peut pas se copier le
    dit à la place d'une copie inattendue.
24. **Proposée une fois, jamais imposée** : les touches sont affichées, l'essai se fait sur
    place, et « Fonctionne » n'apparaît qu'après un appui reçu.
25. **Sans animation**, à l'ouverture comme à la fermeture.
26. **Toujours la petite fenêtre depuis une autre application**, même si la grande est ouverte
    ailleurs : appuyer sur le raccourci ne doit pas faire quitter son travail. La grande se
    ferme ; seule une saisie en cours y ramène.
27. **Les actions du résultat choisi dans une barre fixe**, sous la liste, avec leurs touches :
    elles se trouvent sans connaître le clavier, et la liste ne bouge pas quand on la parcourt.
    Une seule action principale, copier. Un clic choisit, un double clic copie, comme dans la
    grande fenêtre (décision 18). Si la place manque, les touches s'effacent avant les mots.
28. **« Remplir » à côté de copier, jamais à sa place** (HIR-95). Entrée garde l'action sans
    risque. L'avertissement nomme l'application en premier, en gras ; pour un navigateur, il
    demande de vérifier l'adresse et ne peut pas être désactivé. Le choix de ce qui est tapé est
    dans l'avertissement : une page en deux étapes se remplit en deux fois.

## Contenu des secrets (HIR-108, HIR-110, HIR-112)

29. **Un seul champ « Identifiant », les autres sur demande** (HIR-108, ADR 0107). « Ajouter un
    identifiant » ouvre une ligne : son libellé, la valeur, « Utiliser comme principal » (flèche vers
    le haut) et « Retirer ». Le libellé est à côté de la valeur, au-dessus quand la place manque
    (demandé après essai). Deux actions ne justifient pas un menu. Sur la fiche, chaque identifiant a sa
    ligne et son « Copier ». Une recherche qui a trouvé un autre identifiant le montre sous le nom.

30. **Une connexion dit son protocole** (HIR-110). « Connexion à un serveur » n'a pas été reconnu
    par qui cherchait SSH ou SFTP : « Ajouter » nomme les trois. SFTP n'est pas un type à part,
    c'est la même connexion SSH. « Se connecter avec » choisit mot de passe, clé ou les deux ;
    changer de choix annonce ce que l'enregistrement retire. Rebond, empreinte et note
    n'apparaissent que sur demande. Sans mot de passe, le bouton principal copie la commande.

31. **Un profil se copie, il ne se révèle pas** (HIR-112, ADR 0108). Ses lignes sont lisibles dès que la
    fiche s'ouvre : ce sont des coordonnées, pas des mots de passe ; seule la note reste scellée. Le
    bouton principal copie l'adresse postale entière, sinon le mail. Le formulaire montre d'abord ce
    que demandent la plupart des sites ; date de naissance, société et région sont sur demande.

32. **La fenêtre d'accord SSH refuse par défaut** (HIR-124, ADR 0109). Elle s'ouvre sans que l'utilisateur
    l'ait demandée : « Refuser » a le clavier, Échap refuse. Elle nomme le programme, la clé et la
    connexion, puis montre l'empreinte ; aucune case n'est cochée d'avance. Un refus du noyau est une
    fenêtre à fermer, pas un message qui passe. Le type de clé sous le seuil de l'ANSSI est dit sur la
    fiche de la clé, pas ici. À faire accorder par les mainteneurs.

**Accordé par les deux mainteneurs le 2026-12-28** (accord de Max transmis par Hadrien ; il vaut aussi
pour « Remplir » sous macOS, ADR 0072 § 9) : la décision 17 remplace la 4
(« … » court et sans raccourcis), la 21 remplace la 9 (six réglages essentiels d'abord), la 18
change le double clic, qui ouvrait le site.
