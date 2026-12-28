---
title: Compilare e salvare nel browser
description: Compilare una password su richiesta in Firefox, Chrome o Edge con l'estensione Hirzla, solo sul sito esatto in https, e salvare un nome utente.
---

# Compilare e salvare nel browser

L'estensione Hirzla compila un nome utente salvato nella cassaforte quando lo si richiede, e solo
sul sito esatto, in `https`, per cui è stato salvato. Permette anche di salvare il nome utente
appena digitato in una pagina, e di generare una password. Non conserva alcun segreto e non sblocca mai la
cassaforte: è il nucleo a leggere e scrivere.

Per installare l'estensione e il suo host nativo, vedere
[Installare l'estensione](../installer/extension.md). Le passkey hanno una pagina dedicata:
[Passkey](cles-d-acces.md).

## Prima di iniziare { #avant-de-commencer }

- Sbloccare la cassaforte con l'applicazione o con `hirzla unlock`. Con la cassaforte bloccata,
  la finestra dell'estensione mostra «Le coffre est verrouillé. Ouvrez-le avec l'application ou
  « hirzla unlock », puis rouvrez Hirzla.» (*La cassaforte è bloccata. La sblocchi con
  l'applicazione o con «hirzla unlock», poi riapra Hirzla.*) e un pulsante **Ouvrir Hirzla**
  (*Apri Hirzla*).
- **Ouvrir Hirzla** porta in primo piano la finestra dell'applicazione. Non avvia
  l'applicazione: se non è in esecuzione, l'estensione risponde «Apra Hirzla su questo computer.»
  (*Apra Hirzla su questa postazione.*).
- Il pulsante a forma di lucchetto in alto nella finestra (**Blocca la cassaforte**, *Blocca la
  cassaforte*) blocca tutte le casseforti sbloccate su questa postazione.

## Compilare un nome utente { #remplir-un-identifiant }

1. Andare sulla pagina di accesso del sito.
2. Fare clic sull'icona Hirzla nella barra del browser, o premere ++alt+shift+h++ (scorciatoia
   modificabile nelle impostazioni del browser).
3. La finestra mostra l'origine esatta della pagina e «Sito verificato: dominio esatto, in https»
   (*Sito verificato: dominio esatto, in https*). Sotto **Credenziali per questo sito**, fare clic su **Compila** accanto all'account desiderato.

L'estensione compila la password, e il nome utente se è visibile nello stesso modulo, prima del
campo della password. Non invia il modulo: è l'utente a fare clic sul pulsante di accesso. Nulla
viene mai compilato senza il Suo clic.

Nessun nome utente per questo indirizzo: «Nessuna credenziale salvata per questo sito esatto.» Elenco troppo lungo: «Esistono altre credenziali: usi l'applicazione.»

### Che cosa viene proposto { #ce-qui-est-propose }

- I segreti di tipo **Password**, esclusi quelli nel cestino, che hanno un
  indirizzo web.
- Dalla versione 2.2.0, quelli degli **armadietti condivisi** che si possono leggere (modalità
  Server). Prima veniva proposto solo l'armadietto personale.
- Con più casseforti sbloccate (dalla 2.1.0), i nomi utente di ogni cassaforte sbloccata,
  ciascuno contrassegnato «Coffre : alias» (*Cassaforte: alias*). Una cassaforte bloccata non
  viene mai interrogata: l'estensione lo segnala («Coffre verrouillé : …», *Cassaforte bloccata:
  …*) e non ne propone i nomi utente. Vedere [Più casseforti](plusieurs-coffres.md).

## Mostrare Hirzla nelle pagine di accesso { #afficher-hirzla-sur-les-pages-de-connexion }

Il **segnale nelle pagine** mostra un'etichetta «Usa Hirzla» accanto al campo di accesso in cui ci
si trova. Un clic apre la finestra dell'estensione, dove si sceglie l'account. Il segnale è
**disattivato per impostazione predefinita**; esiste dalla versione 2.6.0.

1. Alla prima apertura, la finestra propone «Mostra Hirzla nelle pagine di accesso». Fare clic su
   **Attiva**. In seguito, usare **Segnale nelle pagine** (++alt+s++).
2. Il browser chiede di consentire l'estensione su tutti i siti `https`: accettare. L'estensione ne
   ha bisogno per riconoscere i campi di accesso.

- L'etichetta è la stessa che si abbia o meno un account, con la cassaforte aperta o bloccata: il
  sito non può dedurne nulla. Nulla viene chiesto alla cassaforte prima del clic. Il sito può
  invece sapere che Hirzla è installato.
- La croce la nasconde fino al prossimo caricamento della pagina. Da tastiera, ++alt+shift+h++ apre
  la stessa finestra.
- Aperta dall'etichetta, la finestra attende mezzo secondo prima di accettare una scelta: un doppio
  clic o un tasto rimasto premuto non compila nulla.
- Se l'etichetta indica «Faccia clic sull'icona di Hirzla», il browser ha rifiutato di aprire la
  finestra: usare l'icona nella sua barra degli strumenti.
- Serve almeno Chrome, Edge o Brave 127, oppure Firefox 149.

Una pagina malevola può imitare questa etichetta. **Hirzla non chiederà mai la password principale in
una pagina web.**

## Le regole dell'origine { #les-regles-de-lorigine }

Queste regole proteggono dal phishing: a un sito falso non viene proposta alcuna password.

| Regola | Effetto |
| --- | --- |
| `https` obbligatorio | Una pagina in `http` viene rifiutata: «Hirzla compila solo le pagine servite in https.» |
| Host esatto | L'host della pagina deve essere esattamente uno degli host salvati con il segreto. Né sottodominio, né dominio superiore, né variante con `www.`: `compte.exemple.fr` non compila `exemple.fr`, e viceversa. Un nome internazionalizzato viene confrontato nella sua forma ASCII. |
| Porta | La porta non viene considerata: `https://exemple.fr:8443` e `https://exemple.fr` sono lo stesso sito. |
| Origine riletta | L'origine letta all'apertura della finestra viene riletta subito prima della compilazione. Se nel frattempo la pagina è cambiata: «La pagina è cambiata nel frattempo. Riapra Hirzla sulla pagina desiderata.» |
| Documento principale | Viene compilato solo il documento principale della pagina, mai un frame (`iframe`) né un componente chiuso (shadow DOM): «Compilazione automatica rifiutata: viene compilato solo il documento principale della pagina.» |
| Campo visibile | Il campo della password deve essere visualizzato, sufficientemente opaco, di almeno 8 × 8 pixel e non coperto: altrimenti «Compilazione automatica rifiutata: il campo password è nascosto o coperto.» |

Perché un segreto venga proposto su un sito, aggiungere l'indirizzo esatto nel campo **Indirizzi web (uno per riga)** del segreto, nell'applicazione. Vedere
[Gestire i segreti](secrets.md).

## Salvare un nome utente { #enregistrer-un-identifiant }

1. Digitare nome utente e password nella pagina, senza ancora inviare.
2. Aprire la finestra dell'estensione e fare clic su **Salva la credenziale digitata**.
3. Il modulo **Nuova credenziale** riprende quanto digitato nella pagina.
   Verificare il **Titolo** e l'**Nome utente**. Con più casseforti
   sbloccate, scegliere la **Cassaforte**. Scegliere se necessario l'**Armadietto** e la
   **Cartella**.
4. Fare clic su **Salva**. L'estensione annuncia «Credenziale salvata.»
   (*Nome utente salvato.*).

Il testo del modulo ricorda che la password verrà salvata solo per l'origine visualizzata. Gli
elenchi **Armadietto** e **Cartella** (con l'opzione «Radice dell'armadietto») propongono gli
armadietti in cui si può scrivere: l'armadietto personale, scelto per impostazione predefinita,
e in modalità Server gli armadietti condivisi in cui il proprio ruolo è Editor o superiore.
Senza scelta della cassaforte, la credenziale va nella cassaforte predefinita se è sbloccata,
altrimenti nella prima cassaforte sbloccata. Con un nucleo 2.2.0 o precedente, gli elenchi non
compaiono e la credenziale va nell'armadietto personale, nella radice.

- Un nome utente che esiste già per quel sito, con lo stesso nome, non viene mai sostituito:
  «Esiste già una credenziale con questo nome utente per questo sito. La modifichi nell'applicazione.»
- Dopo la versione 2.6.0, l'estensione può anche proporlo di propria iniziativa: vedere sotto.

### Proporlo dopo un accesso { #le-proposer-apres-une-connexion }

**Proponi di salvare** (++alt+p++) è disattivato per impostazione predefinita. Una volta attivato,
quando si invia un modulo di accesso, Hirzla legge il nome utente e la password. Se non li conosce per
quel sito, si apre la sua finestra: fare clic su **Salva** se l'accesso è riuscito, altrimenti su **Non
ora**.

- Nulla viene salvato senza il Suo clic. La password viene dimenticata dopo due minuti al massimo.
- Un contrassegno «+» resta sull'icona finché la proposta è in attesa.
- Non viene proposto nulla se la cassaforte è bloccata, nella navigazione privata o quando si cambia
  una password. Alcuni siti non vengono riconosciuti: salvare allora come indicato sopra.
- Il browser chiede l'accesso a tutti i siti `https`.

## Generare una password { #generer-un-mot-de-passe }

La scheda **Generatore** della finestra estrae una password tramite il nucleo:

1. Impostare la **Longueur** (*Lunghezza*, da 8 a 128, 20 per impostazione predefinita) e la
   casella **Symboles** (*Simboli*, spuntata per impostazione predefinita).
2. Fare clic su **Genera**.
3. Su una pagina di registrazione o di cambio password, fare clic su **Usa su questa pagina**
   (*Usa in questa pagina*). Si apre il modulo **Nuova credenziale** («La password generata
   verrà salvata, poi compilata nella pagina, solo per …»).
4. Fare clic su **Salva e compila**. La password viene salvata nella cassaforte prima di essere
   compilata nei campi della nuova password della pagina: non va persa se la pagina viene
   chiusa. L'estensione annuncia «Credenziale salvata e compilata nella pagina.»

Questo generatore non ha né modalità né profili. Per una passphrase, un PIN o un profilo, usare il
[generatore dell'applicazione](generateur.md).

## Messaggi di errore { #messages-derreur }

| Messaggio | Che cosa fare |
| --- | --- |
| «L'host Hirzla non è installato per questo browser…» | Manca il manifesto dell'host nativo: vedere [Installare l'estensione](../installer/extension.md). |
| «Il nucleo Hirzla non è avviato…» | Sbloccare la cassaforte con l'applicazione o con `hirzla unlock`. |
| «Il processo in ascolto non è il nucleo Hirzla atteso: connessione rifiutata.» | Un altro programma si spaccia per il nucleo. Chiudere Hirzla e reinstallarlo da una fonte verificata. |
| «Nessun campo password visibile su questa pagina.» | Aprire il modulo di accesso del sito, poi riprovare. |
| «Digiti prima una password nella pagina.» | Per **Salva la credenziale digitata**, la pagina deve contenere la password digitata. |
| «Questa cassaforte non è più registrata su questo computer. Riapra Hirzla.» | Nel frattempo la cassaforte è stata rimossa o eliminata: chiudere e riaprire la finestra. |

## Limitazioni { #limites }

!!! warning "Limitazione"
    L'estensione non aggiorna una password esistente: modificarla nell'applicazione. Non digita
    codici TOTP, non compila né frame né pagine in `http`, e non memorizza un nuovo indirizzo al
    momento della compilazione (ADR 0092). Non è pubblicata in alcuno store (Firefox Add-ons,
    Chrome Web Store): si installa manualmente.
