---
title: Compilare e salvare nel browser
description: Compilare una password su richiesta in Firefox, Chrome o Edge con l'estensione Hirzla, solo sul sito esatto in https, e salvare un nome utente.
---

# Compilare e salvare nel browser

L'estensione Hirzla compila un nome utente salvato nella cassaforte quando lo si richiede, e solo
sul sito esatto, in `https`, per cui è stato salvato. Permette anche di salvare il nome utente
appena digitato in una pagina, e di generare una password. Non conserva nulla e non sblocca mai la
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
  l'applicazione: se non è in esecuzione, l'estensione risponde «Ouvrez Hirzla sur ce poste.»
  (*Apra Hirzla su questa postazione.*).
- Il pulsante a forma di lucchetto in alto nella finestra (**Verrouiller le coffre**, *Blocca la
  cassaforte*) blocca tutte le casseforti sbloccate su questa postazione.

## Compilare un nome utente { #remplir-un-identifiant }

1. Andare sulla pagina di accesso del sito.
2. Fare clic sull'icona Hirzla nella barra del browser, o premere ++alt+shift+h++ (scorciatoia
   modificabile nelle impostazioni del browser).
3. La finestra mostra l'origine esatta della pagina e «Site vérifié : domaine exact, en https»
   (*Sito verificato: dominio esatto, in https*). Sotto **Identifiants pour ce site** (*Nomi
   utente per questo sito*), fare clic su **Remplir** (*Compila*) accanto all'account desiderato.

L'estensione compila la password, e il nome utente se è visibile nello stesso modulo, prima del
campo della password. Non invia il modulo: è l'utente a fare clic sul pulsante di accesso. Nulla
viene mai compilato senza il Suo clic.

Nessun nome utente per questo indirizzo: «Aucun identifiant enregistré pour ce site exact.»
(*Nessun nome utente salvato per questo sito esatto.*). Elenco troppo lungo: «D'autres
identifiants existent : utilisez l'application.» (*Esistono altri nomi utente: usi
l'applicazione.*).

### Che cosa viene proposto { #ce-qui-est-propose }

- I segreti di tipo **Mot de passe** (*Password*), esclusi quelli nel cestino, che hanno un
  indirizzo web.
- Dalla versione 2.2.0, quelli degli **armadietti condivisi** che si possono leggere (modalità
  Server). Prima veniva proposto solo l'armadietto personale.
- Con più casseforti sbloccate (dalla 2.1.0), i nomi utente di ogni cassaforte sbloccata,
  ciascuno contrassegnato «Coffre : alias» (*Cassaforte: alias*). Una cassaforte bloccata non
  viene mai interrogata: l'estensione lo segnala («Coffre verrouillé : …», *Cassaforte bloccata:
  …*) e non ne propone i nomi utente. Vedere [Più casseforti](plusieurs-coffres.md).

## Le regole dell'origine { #les-regles-de-lorigine }

Queste regole proteggono dal phishing: a un sito falso non viene proposta alcuna password.

| Regola | Effetto |
| --- | --- |
| `https` obbligatorio | Una pagina in `http` viene rifiutata: «Hirzla ne remplit que les pages servies en https.» (*Hirzla compila solo le pagine servite in https.*) |
| Host esatto | L'host della pagina deve essere esattamente uno degli host salvati con il segreto. Né sottodominio, né dominio superiore, né variante con `www.`: `compte.exemple.fr` non compila `exemple.fr`, e viceversa. Un nome internazionalizzato viene confrontato nella sua forma ASCII. |
| Porta | La porta non viene considerata: `https://exemple.fr:8443` e `https://exemple.fr` sono lo stesso sito. |
| Origine riletta | L'origine letta all'apertura della finestra viene riletta subito prima della compilazione. Se nel frattempo la pagina è cambiata: «La page a changé entre-temps. Rouvrez Hirzla sur la page voulue.» (*Nel frattempo la pagina è cambiata. Riapra Hirzla sulla pagina desiderata.*) |
| Documento principale | Viene compilato solo il documento principale della pagina, mai un frame (`iframe`) né un componente chiuso (shadow DOM): «Remplissage refusé : seul le document principal de la page est rempli.» (*Compilazione rifiutata: viene compilato solo il documento principale della pagina.*) |
| Campo visibile | Il campo della password deve essere visualizzato, sufficientemente opaco, di almeno 8 × 8 pixel e non coperto: altrimenti «Remplissage refusé : le champ de mot de passe est masqué ou recouvert.» (*Compilazione rifiutata: il campo della password è nascosto o coperto.*) |

Perché un segreto venga proposto su un sito, aggiungere l'indirizzo esatto nel campo **Adresses
web (une par ligne)** (*Indirizzi web, uno per riga*) del segreto, nell'applicazione. Vedere
[Gestire i segreti](secrets.md).

## Salvare un nome utente { #enregistrer-un-identifiant }

1. Digitare nome utente e password nella pagina, senza ancora inviare.
2. Aprire la finestra dell'estensione e fare clic su **Enregistrer l'identifiant saisi** (*Salva
   il nome utente digitato*).
3. Il modulo **Nouvel identifiant** (*Nuovo nome utente*) riprende quanto digitato nella pagina.
   Verificare il **Titre** (*Titolo*) e l'**Identifiant** (*Nome utente*). Con più casseforti
   sbloccate, scegliere la **Coffre** (*Cassaforte*).
4. Fare clic su **Enregistrer** (*Salva*). L'estensione annuncia «Identifiant enregistré.»
   (*Nome utente salvato.*).

Il testo del modulo ricorda che la password verrà salvata solo per l'origine visualizzata. Nella
versione 2.2.0, il nome utente va nell'armadietto personale della cassaforte scelta, nella radice.
Senza scelta della cassaforte, va nella cassaforte predefinita se è sbloccata, altrimenti nella
prima cassaforte sbloccata.

- Un nome utente che esiste già per quel sito, con lo stesso nome, non viene mai sostituito:
  «Un identifiant avec ce nom existe déjà pour ce site. Modifiez-le dans l'application.» (*Esiste
  già un nome utente con questo nome per questo sito. Lo modifichi nell'applicazione.*).
- L'estensione non rileva l'invio di un modulo: non propone nulla di propria iniziativa, è
  l'utente a fare clic su **Enregistrer l'identifiant saisi**.

!!! info "Prossima versione"
    Disponibile sul ramo di sviluppo, non ancora in una versione pubblicata (2.2.0).

Sul ramo di sviluppo, il modulo **Nouvel identifiant** acquisisce due elenchi, **Casier**
(*Armadietto*) e **Dossier** (*Cartella*, con l'opzione «Racine du casier», *Radice dell'armadietto*). Propongono gli armadietti in cui si può scrivere, compreso un armadietto condiviso in
cui il proprio ruolo è Editor o superiore. Con un nucleo meno recente, gli elenchi non compaiono e
il nome utente va nell'armadietto personale.

## Generare una password { #generer-un-mot-de-passe }

La scheda **Générateur** (*Generatore*) della finestra estrae una password tramite il nucleo:

1. Impostare la **Longueur** (*Lunghezza*, da 8 a 128, 20 per impostazione predefinita) e la
   casella **Symboles** (*Simboli*, spuntata per impostazione predefinita).
2. Fare clic su **Générer** (*Genera*).
3. Su una pagina di registrazione o di cambio password, fare clic su **Utiliser sur cette page**
   (*Usa in questa pagina*). Nella versione 2.2.0, l'estensione compila i campi della nuova
   password nella pagina, poi apre il modulo **Nouvel identifiant** per salvarla.

Questo generatore non ha né modalità né profili. Per una passphrase, un PIN o un profilo, usare il
[generatore dell'applicazione](generateur.md).

!!! info "Prossima versione"
    Disponibile sul ramo di sviluppo, non ancora in una versione pubblicata (2.2.0).

Sul ramo di sviluppo, **Utiliser sur cette page** apre prima il modulo («Le mot de passe généré
sera enregistré, puis rempli dans la page, pour …», *La password generata verrà salvata, poi
compilata nella pagina, per …*) con il pulsante **Enregistrer et remplir** (*Salva e compila*). La
password viene salvata nella cassaforte prima di essere compilata: non può più andare persa se la
pagina viene chiusa. L'estensione annuncia poi «Identifiant enregistré et rempli dans la page.»
(*Nome utente salvato e compilato nella pagina.*).

## Messaggi di errore { #messages-derreur }

| Messaggio | Che cosa fare |
| --- | --- |
| «L'hôte Hirzla n'est pas installé pour ce navigateur…» (*L'host Hirzla non è installato per questo browser…*) | Manca il manifesto dell'host nativo: vedere [Installare l'estensione](../installer/extension.md). |
| «Le noyau Hirzla n'est pas démarré…» (*Il nucleo Hirzla non è avviato…*) | Sbloccare la cassaforte con l'applicazione o con `hirzla unlock`. |
| «Le processus à l'écoute n'est pas le noyau Hirzla attendu : connexion refusée.» (*Il processo in ascolto non è il nucleo Hirzla previsto: connessione rifiutata.*) | Un altro programma si spaccia per il nucleo. Chiudere Hirzla e reinstallarlo da una fonte verificata. |
| «Aucun champ de mot de passe visible sur cette page.» (*Nessun campo password visibile in questa pagina.*) | Aprire il modulo di accesso del sito, poi riprovare. |
| «Saisissez d'abord un mot de passe dans la page.» (*Digiti prima una password nella pagina.*) | Per **Enregistrer l'identifiant saisi**, la pagina deve contenere la password digitata. |
| «Ce coffre n'est plus inscrit sur ce poste. Rouvrez Hirzla.» (*Questa cassaforte non è più registrata su questa postazione. Riapra Hirzla.*) | Nel frattempo la cassaforte è stata rimossa o eliminata: chiudere e riaprire la finestra. |

## Limitazioni { #limites }

!!! warning "Limitazione"
    L'estensione non aggiorna una password esistente: modificarla nell'applicazione. Non digita
    codici TOTP, non compila né frame né pagine in `http`, e non memorizza un nuovo indirizzo al
    momento della compilazione (ADR 0092). Non è pubblicata in alcuno store (Firefox Add-ons,
    Chrome Web Store): si installa manualmente.
