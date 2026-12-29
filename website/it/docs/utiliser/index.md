---
title: Primi passi con Hirzla
description: "Creare la cassaforte per password Hirzla in due passaggi, riprendere le password, creare il kit di recupero e conoscere la finestra."
---

# Primi passi

Al primo avvio, Hirzla crea la Sua cassaforte in due passaggi: scegliere la password principale,
poi riprendere le Sue password. Si ottiene una cassaforte locale in modalità Self, cifrata sulla
Sua postazione, che funziona senza server e offline. Questa pagina descrive l'applicazione desktop
nella versione 2.6.1.

Hirzla deve prima essere [installato](../installer/index.md). All'avvio, l'applicazione mostra
«Connessione al nucleo…» il tempo necessario ad avviare il nucleo, l'unico processo che detiene le
chiavi. Se il nucleo non risponde, una schermata propone **Riprova**.

## Iniziare { #commencer }

La schermata «Una sola password da ricordare» propone due pulsanti:

- **Crea la mia cassaforte** per una nuova cassaforte;
- **Ho già una cassaforte** se i Suoi segreti sono già in Hirzla su un altro dispositivo. Scegliere
  da dove vengono: «È collegata a un server Hirzla» (vedere [Unirsi a un
  server](../equipe/index.md)) o «Ho il file di esportazione di un armadietto» (vedere [Esportare
  un armadietto](exporter-un-casier.md)). Si crea poi la cassaforte di questa postazione e vi si
  riprendono i segreti.

![Schermata «Una sola password da ricordare» con i pulsanti Crea la mia cassaforte e Ho già una cassaforte](/assets/captures/bienvenue-clair.webp){ .capture .clair width="1600" height="1000" loading="lazy" }
![Schermata «Una sola password da ricordare» con i pulsanti Crea la mia cassaforte e Ho già una cassaforte](/assets/captures/bienvenue-sombre.webp){ .capture .sombre width="1600" height="1000" loading="lazy" }

## Passaggio 1: Scegliere la password principale { #etape-1-choisir-le-mot-de-passe-maitre }

1. Digitare la password principale in «Password principale». Hirzla indica quanti caratteri
   mancano, poi «Abbastanza lunga» a partire da 12.
2. Digitarla di nuovo in «Conferma»: compare «Le due voci coincidono».
3. Fare clic su **Crea la cassaforte**. La creazione calibra la cifratura su questa postazione e
   richiede alcuni secondi.

![Passaggio 1 di 2: schermata «Scelga la Sua password principale»](/assets/captures/creation-du-coffre-clair.webp){ .capture .clair width="1600" height="1000" loading="lazy" }
![Passaggio 1 di 2: schermata «Scelga la Sua password principale»](/assets/captures/creation-du-coffre-sombre.webp){ .capture .sombre width="1600" height="1000" loading="lazy" }

!!! warning "La password principale non può essere recuperata"
    Non è conservata da nessuna parte e nessuno può reimpostarla, nemmeno l'editore. Senza di essa,
    solo un kit di recupero riapre la cassaforte. Una frase di più parole è più facile da ricordare
    e più difficile da indovinare: vedere [Scegliere una password
    principale](../guides/mot-de-passe-maitre.md).

## Passaggio 2: Riprendere le password { #etape-2-reprendre-vos-mots-de-passe }

La cassaforte è creata e sbloccata. La schermata «Riprenda le Sue password» chiede da dove vengono
le Sue password: Chrome, Firefox, Bitwarden, KeePass o KeePassXC, o un altro file CSV. Il file
viene letto su questa postazione, nulla viene inviato. Vedere [Importare](importer.md).

Per farlo più tardi, fare clic su **Inizia con una cassaforte vuota**.

![Passaggio 2 di 2: schermata «Riprenda le Sue password» con l'elenco delle provenienze](/assets/captures/parcours-reprendre-clair.webp){ .capture .clair width="1600" height="1000" loading="lazy" }
![Passaggio 2 di 2: schermata «Riprenda le Sue password» con l'elenco delle provenienze](/assets/captures/parcours-reprendre-sombre.webp){ .capture .sombre width="1600" height="1000" loading="lazy" }

## Creare il kit di recupero { #creer-le-kit-de-recouvrement }

Finché non è stato creato, **Kit di recupero** resta nella barra laterale. Se dimentica la password
principale, solo questo kit riapre la Sua cassaforte.

1. Aprire **Kit di recupero** e fare clic su **Crea il kit**.
2. Scegliere la cartella in cui scrivere i frammenti. Hirzla vi scrive tre file `.hirzla-part`; due
   bastano per riaprire la cassaforte.
3. Consegnare ogni frammento a una persona di fiducia diversa, poi cancellare i file dalla
   cartella. Un solo frammento non rivela nulla.
4. Fare clic su **Fine**.

Il link **Scegli un altro numero di frammenti** permette di crearne di più o di meno. Vedere [Kit
di recupero e password principale](recouvrement.md).

![Pagina del kit di recupero prima della creazione](/assets/captures/parcours-recouvrement-clair.webp){ .capture .clair width="1600" height="1000" loading="lazy" }
![Pagina del kit di recupero prima della creazione](/assets/captures/parcours-recouvrement-sombre.webp){ .capture .sombre width="1600" height="1000" loading="lazy" }
![Kit creato: 2 frammenti su 3 riaprono la cassaforte, con l'elenco dei tre file](/assets/captures/parcours-kit-cree-clair.webp){ .capture .clair width="1600" height="1000" loading="lazy" }
![Kit creato: 2 frammenti su 3 riaprono la cassaforte, con l'elenco dei tre file](/assets/captures/parcours-kit-cree-sombre.webp){ .capture .sombre width="1600" height="1000" loading="lazy" }

## La finestra di Hirzla { #la-fenetre-de-hirzla }

La cassaforte si apre su **Tutti i segreti**, con il cursore nella ricerca: digitare alcune
lettere, poi ++enter++ per copiare la password.

![Cassaforte sbloccata: barra laterale, elenco di tutti i segreti e scheda del segreto scelto](/assets/captures/accueil-clair.webp){ .capture .clair width="1600" height="1000" loading="lazy" }
![Cassaforte sbloccata: barra laterale, elenco di tutti i segreti e scheda del segreto scelto](/assets/captures/accueil-sombre.webp){ .capture .sombre width="1600" height="1000" loading="lazy" }

La finestra è composta da quattro parti:

- **a sinistra**, la barra laterale: **Tutti i segreti**, **Preferiti**, gli armadietti e le loro
  cartelle, poi **Generatore**, **Cestino** e **Impostazioni**. In basso, il nome e lo stato della
  cassaforte, e **Blocca**;
- **in alto**: la ricerca «Cerca in tutti i segreti» e il pulsante **Aggiungi**;
- **al centro**: l'elenco del luogo scelto;
- **a destra**: la scheda del segreto scelto, con un solo pulsante principale.

### Elenco dei primi passi { #bien-demarrer }

**Per iniziare**, nella barra laterale, elenca ciò che resta da fare:

| Passaggio | Azione | Quando compare |
| --- | --- | --- |
| Apertura rapida | **Configura** | Se su questa postazione è possibile usare Windows Hello, Touch ID o una chiave FIDO2 |
| I Suoi primi segreti | **Importa** | Se la cassaforte è vuota |
| La Sua organizzazione | **Unisciti** | Se la cassaforte non è collegata ad alcun server |

Un passaggio completato scompare dall'elenco. **Nascondi «Per iniziare»** rimuove la voce; questa
scelta è conservata su questa postazione.

## Il primo segreto { #votre-premiere-entree }

1. Fare clic su **Aggiungi › Password** (o premere ++ctrl+n++).
2. Indicare un **Titolo** e il **Nome utente**. Hirzla ha già generato una password; digitare la
   propria se l'account esiste.
3. In «Indirizzi web (uno per riga)», indicare l'indirizzo del sito: l'estensione del browser
   proporrà questo nome utente solo su quel sito esatto.
4. Fare clic su **Salva**.

Il pulsante **Copia la password** della scheda la copia; gli appunti vengono svuotati dopo 30
secondi per impostazione predefinita. Dettagli in [Gestire i segreti](secrets.md).

## Impostare il blocco { #regler-le-verrouillage }

La cassaforte si blocca da sola dopo 5 minuti di inattività, quando la postazione va in
sospensione e quando si blocca la sessione. Il pulsante **Blocca** (o ++ctrl+l++) la blocca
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
