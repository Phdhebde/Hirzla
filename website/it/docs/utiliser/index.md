---
title: Primi passi con Hirzla
description: "Creare la cassaforte per password Hirzla in quattro passaggi: password principale, kit di recupero, schermata iniziale e primo segreto."
---

# Primi passi

Al primo avvio, Hirzla La guida in quattro passaggi: benvenuto, password principale, kit di
recupero, primi segreti. Si ottiene una cassaforte locale in modalità Self, cifrata sulla Sua
postazione, che funziona senza server e offline. Questo percorso è quello della versione 2.2.0.

Hirzla deve prima essere [installato](../installer/index.md). All'avvio, l'applicazione mostra
«Connexion au noyau…» (*Connessione al nucleo…*) il tempo necessario ad avviare il nucleo, l'unico
processo che detiene le chiavi. Se il nucleo non risponde, la schermata «Le noyau ne répond pas»
(*Il nucleo non risponde*) propone **Réessayer** (*Riprova*).

## Passaggio 1: Benvenuto { #etape-1-bienvenue }

La schermata «Bienvenue dans Hirzla» (*Benvenuto in Hirzla*) ricorda i tre principi della
cassaforte: cifrata su questa postazione, una sola chiave (la Sua password principale), nulla
lascia questa postazione finché non è configurato alcun server.

Fare clic su **Créer mon coffre** (*Crea la mia cassaforte*).

![Schermata «Bienvenue dans Hirzla» con il pulsante Créer mon coffre](/assets/captures/bienvenue-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Schermata «Bienvenue dans Hirzla» con il pulsante Créer mon coffre](/assets/captures/bienvenue-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

## Passaggio 2: Scegliere la password principale { #etape-2-choisir-le-mot-de-passe-maitre }

1. Digitare la password principale in «Mot de passe maître» (*Password principale*), poi di
   nuovo in «Confirmation» (*Conferma*).
2. I due criteri si spuntano man mano che si digita: «Au moins 12 caractères» (*Almeno 12
   caratteri*) e «Les deux saisies sont identiques» (*Le due immissioni sono identiche*).
3. Fare clic su **Créer le coffre** (*Crea la cassaforte*). Il pulsante mostra «Création du
   coffre…» (*Creazione della cassaforte…*): la creazione calibra la cifratura su questa
   postazione, servono alcuni secondi.

Il link **Retour** (*Indietro*) riporta alla schermata precedente.

![Schermata «Choisissez votre mot de passe maître» con i suoi due criteri](/assets/captures/creation-du-coffre-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Schermata «Choisissez votre mot de passe maître» con i suoi due criteri](/assets/captures/creation-du-coffre-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

!!! warning "La password principale non può essere recuperata"
    Non è memorizzata da nessuna parte e nessuno può reimpostarla, nemmeno l'editore. Senza di
    essa, solo un kit di recupero riapre la cassaforte. Una frase di più parole è più facile da
    ricordare e più difficile da indovinare: vedere
    [Scegliere una password principale](../guides/mot-de-passe-maitre.md).

## Passaggio 3: Creare il kit di recupero { #etape-3-creer-le-kit-de-recouvrement }

La cassaforte è creata e sbloccata («Coffre créé. Il est ouvert.», *Cassaforte creata. È
sbloccata.*). La schermata «Prévoyez l'oubli du mot de passe maître» (*Preveda la perdita
della password principale*) propone subito un kit di recupero.

1. Fare clic su **Créer le kit de recouvrement…** (*Crea il kit di recupero…*).
2. Scegliere la cartella in cui scrivere i frammenti.
3. Hirzla scrive tre file `.hirzla-part` e mostra «Kit … créé : 2 parts sur 3 rouvrent le
   coffre.» (*Kit … creato: 2 frammenti su 3 riaprono la cassaforte.*), con l'elenco dei file.
4. Fare clic su **Continuer** (*Continua*).

In questo passaggio, il kit conta sempre 3 frammenti, di cui 2 sono sufficienti. Consegnare ogni
frammento a una persona di fiducia diversa (chiavetta USB, cassaforte fisica…), poi cancellarli
dalla cartella: un frammento da solo non rivela nulla.

Il link **Plus tard, depuis les réglages** (*Più tardi, dalle impostazioni*) salta il passaggio.
Sarà possibile creare il kit, o sceglierne il numero di frammenti, in **Réglages › Sécurité › Kit de
recouvrement** (*Impostazioni › Sicurezza › Kit di recupero*): vedere
[Kit di recupero e password principale](recouvrement.md).

![Schermata «Prévoyez l'oubli du mot de passe maître» prima della creazione del kit](/assets/captures/parcours-recouvrement-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Schermata «Prévoyez l'oubli du mot de passe maître» prima della creazione del kit](/assets/captures/parcours-recouvrement-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

![Kit creato: 2 frammenti su 3 riaprono la cassaforte, con l'elenco dei tre file](/assets/captures/parcours-kit-cree-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Kit creato: 2 frammenti su 3 riaprono la cassaforte, con l'elenco dei tre file](/assets/captures/parcours-kit-cree-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

## Passaggio 4: Aggiungere i primi segreti { #etape-4-ajouter-vos-premiers-secrets }

La schermata «Votre coffre est prêt» (*La Sua cassaforte è pronta*) propone tre scelte:

| Scelta | Effetto |
| --- | --- |
| **Importer** (*Importa*) | Apre **Réglages › Données › Importer** (*Impostazioni › Dati › Importa*): Bitwarden, Chrome, Firefox, KeePass… Vedere [Importare](importer.md). |
| **Créer un premier secret** (*Crea un primo segreto*) | Apre il modulo «Nouveau secret» (*Nuovo segreto*). Vedere [Gestire i segreti](secrets.md). |
| **Ouvrir mon coffre** (*Apri la mia cassaforte*) | Mostra la schermata iniziale della cassaforte. |

![Schermata «Votre coffre est prêt» con Importer, Créer un premier secret e Ouvrir mon coffre](/assets/captures/parcours-pret-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Schermata «Votre coffre est prêt» con Importer, Créer un premier secret e Ouvrir mon coffre](/assets/captures/parcours-pret-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

## La schermata iniziale della cassaforte { #laccueil-du-coffre }

La cassaforte si apre sulla schermata **Accueil** (*Home*): «Bonjour» (*Buongiorno*) o
«Bonsoir» (*Buonasera*) dopo le 18, poi il numero di segreti, di armadietti e di preferiti.

Il blocco **Bien démarrer** (*Per iniziare*) conta i Suoi progressi («2 sur 4», *2 su 4*) su
quattro schede al massimo:

| Scheda | Azione | Quando compare |
| --- | --- | --- |
| Kit de recouvrement (*Kit di recupero*) | **Créer le kit** (*Crea il kit*) | Sempre |
| Ouverture rapide (*Apertura rapida*) | **Configurer** (*Configura*) | Se Windows Hello, Touch ID o una chiave FIDO2 è possibile su questa postazione |
| Vos premiers secrets (*I Suoi primi segreti*) | **Importer** | Sempre |
| Votre organisation (*La Sua organizzazione*) | **Rejoindre** (*Unisciti*) | Sempre |

Una scheda completata mostra «Fait» (*Fatto*). Il link **Masquer** (*Nascondi*) rimuove il
blocco; questa scelta viene conservata su questa postazione. Seguono i blocchi **Favoris**
(*Preferiti*, link **Tout voir**, *Vedi tutto*) e **Casiers** (*Armadietti*). Se la cassaforte è
vuota, la schermata iniziale mostra «Votre coffre est vide» (*La Sua cassaforte è vuota*),
con **Nouveau secret** (*Nuovo segreto*) e **Importer…**.

![Schermata iniziale della cassaforte sbloccata: Bonjour, blocco Bien démarrer e preferiti](/assets/captures/accueil-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Schermata iniziale della cassaforte sbloccata: Bonjour, blocco Bien démarrer e preferiti](/assets/captures/accueil-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

La finestra si compone di tre parti:

- **in alto**: la ricerca «Filtrer la liste» (*Filtra l'elenco*) (tasto **Ctrl K** per la
  palette), il pulsante **Nouveau secret**, lo stato della cassaforte e **Verrouiller**
  (*Blocca*);
- **a sinistra**: «Coffre» (*Cassaforte*: **Accueil**, **Tous les secrets**, *Tutti i segreti*,
  **Favoris**, **Corbeille**, *Cestino*), «Casiers» con le relative cartelle, e «Outils»
  (*Strumenti*: **Générateur**, *Generatore*, **Serveur**, *Server*, **Réglages**,
  *Impostazioni*);
- **al centro**: la vista scelta, per esempio l'elenco dei segreti e la scheda del segreto
  selezionato.

## Il primo segreto { #votre-premiere-entree }

1. Fare clic su **Nouveau secret** (o ++ctrl+n++).
2. Mantenere il tipo **Mot de passe** (*Password*), indicare un **Titre** (*Titolo*),
   l'**Identifiant** (*Nome utente*) e il **Mot de passe** (o fare clic su **Générer**, *Genera*).
3. In «Adresses web (une par ligne)» (*Indirizzi web, uno per riga*), indicare l'indirizzo del
   sito: l'estensione del browser proporrà questo nome utente solo su quel sito esatto.
4. Fare clic su **Enregistrer** (*Salva*).

Il segreto compare in **Tous les secrets**. La sua scheda propone **Copier le mot de passe**
(*Copia la password*) e **Copier l'identifiant** (*Copia il nome utente*); per impostazione
predefinita gli appunti vengono svuotati dopo 30 secondi. Dettagli in
[Gestire i segreti](secrets.md).

## Impostare il blocco { #regler-le-verrouillage }

La cassaforte si blocca da sola dopo 5 minuti di inattività, quando la postazione va in
sospensione e quando si blocca la sessione. Il pulsante **Verrouiller** (o ++ctrl+l++) la blocca
in qualsiasi momento. Per modificare questi valori, o per sbloccare la cassaforte con Windows
Hello, Touch ID o una chiave FIDO2: vedere [Bloccare e sbloccare](deverrouillage.md).

## Dov'è la cassaforte? { #ou-est-le-coffre }

La cassaforte è un file cifrato:

| Sistema | Posizione della prima cassaforte |
| --- | --- |
| Windows | `%APPDATA%\Hirzla\coffre.hirzla` |
| macOS | `~/Library/Application Support/Hirzla/coffre.hirzla` |
| Linux | `~/.local/share/hirzla/coffre.hirzla` (o `$XDG_DATA_HOME/hirzla/`) |

Eseguirne il backup come per qualsiasi file: senza la password principale o il kit di recupero,
è inutilizzabile. Per tenere più casseforti sulla stessa postazione, vedere
[Più casseforti](plusieurs-coffres.md).

## Passi successivi { #ensuite }

- [Installare l'estensione del browser](../installer/extension.md), poi
  [compilare e salvare nel browser](navigateur.md)
- [Importare da un altro gestore di password](importer.md)
- [Unirsi al server della propria organizzazione](../equipe/index.md)
- [Usare la riga di comando](../cli/index.md)
