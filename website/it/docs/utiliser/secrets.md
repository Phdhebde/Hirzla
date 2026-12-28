---
title: Gestire i segreti
description: "Creare, copiare, rivelare e ritrovare le password in Hirzla: tipi di segreti, ricerca, palette Ctrl+K, preferiti, cronologia e cestino."
---

# Gestire i segreti

!!! info "Dalla versione 2.6.0"

    L'applicazione desktop ha una nuova presentazione: una barra laterale mostra gli armadietti, le
    loro cartelle, il cestino e le impostazioni, e la scheda ha un solo pulsante principale. Le
    schermate e parte dei testi e delle scorciatoie di questa pagina mostrano ancora la precedente.

Un segreto è una voce della cassaforte: password, nota, codice TOTP, connessione, chiave SSH,
passkey. Resta **sigillato** (cifrato) finché non lo si rivela o non lo si copia, e ogni modifica
conserva la versione precedente. Questa pagina descrive l'applicazione desktop nella versione
2.3.0.

![Elenco dei segreti a sinistra e scheda di una password a destra](/assets/captures/liste-et-fiche-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Elenco dei segreti a sinistra e scheda di una password a destra](/assets/captures/liste-et-fiche-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

## I tipi di segreti { #les-types-de-secrets }

| Tipo | Che cosa contiene | Creare nell'applicazione | Modificare |
| --- | --- | --- | --- |
| Password | Nome utente, password, TOTP facoltativo, indirizzi web, note | Sì | Sì |
| Nota | Un testo sigillato | Sì | Sì |
| Codice TOTP | Un codice di autenticazione a due fattori da solo. Vedere [Codici TOTP](totp.md) | Sì | Sì |
| Connessione SSH, connessione RDP | Host, porta, nome utente, password, host di salto. Vedere [SSH e RDP](connexions.md) | Sì | Sì |
| Chiave SSH | Una chiave privata OpenSSH, la sua chiave pubblica e la sua passphrase | Sì, da un file | No |
| Passkey | Una passkey creata dall'estensione. Vedere [Passkey](cles-d-acces.md) | No, solo dall'estensione | No |

Qualsiasi segreto può essere contrassegnato come **preferito** dalla sua scheda. Le
**etichette** si inseriscono nel modulo di creazione o di modifica.

## Creare un segreto { #creer-un-secret }

1. Fare clic su **Nuovo segreto**, o ++ctrl+n++.
2. Scegliere il **Tipo**: **Password**, **Nota**,
   **Connessione SSH**, **Connessione RDP**, **Chiave SSH**
   (*Chiave SSH*) o **Codice TOTP**. I campi si adattano al tipo.
3. Compilare i campi, poi fare clic su **Salva**.

![Modulo Nouveau secret: nome utente, password con il generatore aperto, TOTP, indirizzi web ed etichette](/assets/captures/nouveau-secret-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Modulo Nouveau secret: nome utente, password con il generatore aperto, TOTP, indirizzi web ed etichette](/assets/captures/nouveau-secret-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

I campi di una **password**:

| Campo | Ruolo |
| --- | --- |
| Titolo | Obbligatorio. È il nome visualizzato nell'elenco. |
| Armadietto | Compare solo se si può scrivere in più armadietti. |
| Nome utente | Il nome utente o l'indirizzo e-mail dell'account. |
| Password | **Mostra** mostra il testo digitato; **Genera** apre il generatore sotto il campo. |
| Double authentification (TOTP) (*Autenticazione a due fattori*) | L'indirizzo `otpauth://totp/…` o la chiave base32 fornita dal sito. |
| Adresses web (une par ligne) (*Indirizzi web, uno per riga*) | I siti in cui l'estensione proporrà questo nome utente. |
| Étiquettes (séparées par des virgules) (*Etichette, separate da virgole*) | Parole per classificare e ritrovare il segreto. |
| Nota | Testo libero, sigillato come la password. |
| Preferito | Aggiunge il segreto ai preferiti. |

Sotto il campo della password, **Genera** propone un valore estratto secondo un profilo («Par
défaut», *Predefinito*, «Lunga durata, 256 bit», *Lunga durata, 256 bit*…) con la sua entropia:
**Altro valore** ne estrae uno nuovo, **Usa** lo inserisce nel
campo. Vedere [Generatore](generateur.md).

### Più nomi utente per lo stesso account { #plusieurs-identifiants }

A volte un sito accetta un indirizzo e-mail, un telefono o un numero cliente con la stessa password.
Sotto **Nome utente**, faccia clic su **Aggiungi un nome utente**: ciascuno può avere un'etichetta e
la freccia **Usa come principale** lo scambia con il primo. Un segreto ne conserva otto oltre al principale.

La scheda li mostra tutti con il pulsante **Copia** e la ricerca li trova.

!!! warning "Aggiorni prima tutti i Suoi dispositivi"
    Un dispositivo con una versione precedente di Hirzla non vede più le modifiche di un segreto con
    più nomi utente, password compresa, finché non viene aggiornato. Una versione precedente non può
    nemmeno aprire il file della cassaforte in cui l'ha creato.

Un segreto creato mentre è visualizzata una cartella viene archiviato in quella cartella.
Altrimenti, va nella radice dell'armadietto personale (o dell'armadietto scelto).

### Profili { #profils }

Un profilo conserva i recapiti di una persona: nome, cognome, e-mail, telefono, indirizzo e, se
serve, titolo di cortesia, altri nomi, data di nascita, azienda e regione. **Aggiungi › Profilo** ne
crea uno; tutto è facoltativo tranne il titolo.

Nella scheda, ogni riga ha il suo pulsante **Copia**, e **Copia l'indirizzo postale** copia via, CAP
e città in una volta. Su Android un profilo si visualizza e si copia; si crea e si modifica da un
computer. Hirzla non compila ancora i moduli di iscrizione con un profilo.

!!! warning "Aggiorni prima tutti i suoi dispositivi"
    Una versione precedente di Hirzla non può aprire il file di una cassaforte in cui ha creato un
    profilo.

### Indirizzi web { #adresses-web }

L'estensione del browser propone un nome utente solo su una pagina `https` il cui host è
**esattamente** uno degli indirizzi del segreto: né sottodominio, né dominio superiore. Indicare
quindi ogni host utile, uno per riga (per esempio `https://compte.exemple.fr` e
`https://www.exemple.fr`). Gli indirizzi si aggiungono ai tipi Password e Codice TOTP. Vedere
[Compilare e salvare nel browser](navigateur.md).

### Etichette { #etiquettes }

Separare le etichette con virgole: `banque, famille`. Compaiono sulla scheda e la ricerca ne tiene
conto. Indirizzi ed etichette si possono modificare dalla versione 1.2.0.

## La scheda di un segreto { #la-fiche-dun-secret }

Fare clic su un segreto dell'elenco per aprirne la scheda. In testa, il tipo, l'armadietto e la
cartella, poi il titolo. A destra:

- la stella **Aggiungi ai preferiti** / **Rimuovi dai preferiti**
  (*Rimuovi dai preferiti*);
- **Modifica**;
- il menu **⋯** («Altre azioni»): **Déplacer…** (*Sposta…*, se l'armadietto ha
  cartelle), **Cronologia**, **Sposta nel cestino**.

Sotto il titolo, le azioni più frequenti del tipo: **Copia la password**, **Copia il nome utente**, **Copia il codice TOTP**, **Copier le contenu** (*Copia il contenuto*, nota) o **Copier la clé publique**
(*Copia la chiave pubblica*, chiave SSH), e **Digita in un'applicazione…** quando il sistema lo consente (vedere
[Digitazione automatica](saisie-automatique.md)).

### Rivelare un campo { #reveler-un-champ }

Un campo segreto mostra dei punti e lo stato «Sigillato». Il pulsante a forma di occhio
(«Rivela: password») lo dissigilla: lo stato passa a «Dissigillato» e compare un conto alla rovescia «Nascosto tra 15 s». Il
campo si nasconde da solo allo scadere del tempo, impostabile in **Réglages › Général ›
Affichage** (*Impostazioni › Generale › Visualizzazione*: 5, 10, 15 o 30 secondi). Lo stesso
pulsante («Nascondi: password») lo richiude subito.

![Scheda di una password dissigillata, con il conto alla rovescia «Nascosto tra 15 s»](/assets/captures/secret-revele-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Scheda di una password dissigillata, con il conto alla rovescia «Nascosto tra 15 s»](/assets/captures/secret-revele-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

### Copiare, e gli appunti { #copier-et-le-presse-papiers }

Ogni campo ha il suo pulsante di copia («Copia: password»).
L'applicazione annuncia, per esempio: «Mot de passe copié. Le presse-papiers sera effacé dans
30 s.» (*Password copiata. Gli appunti verranno svuotati tra 30 s.*).

- Il valore passa dal nucleo agli appunti senza attraversare la pagina dell'applicazione.
- Viene contrassegnato per restare fuori dalla cronologia degli appunti e dalla loro
  sincronizzazione nel cloud (Windows), o come contenuto nascosto (macOS).
- Viene cancellato allo scadere del tempo, **solo se** gli appunti lo contengono ancora: ciò che
  si è copiato nel frattempo non viene toccato. Viene cancellato anche al blocco e quando si esce
  da Hirzla.

Il tempo si imposta in **Impostazioni › Sicurezza › Cassaforte**: 10, 20, 30, 60, 120 o 300 secondi, 30 per impostazione predefinita.

## Modificare un segreto { #modifier-un-secret }

Fare clic su **Modifica**. Il modulo «Modifica il segreto» riprende il
titolo, il nome utente, gli indirizzi e le etichette. I valori sigillati (password, TOTP, note)
non vengono mostrati di nuovo:

- lasciare il campo vuoto per mantenere il valore attuale;
- inserire un nuovo valore per sostituirlo;
- spuntare **Cancella la password attuale**, **Rimuovi il TOTP attuale** o **Cancella le note attuali** per eliminarlo.

La chiave SSH e la passkey non si modificano: il pulsante **Modifica** non compare.

## Ritrovare un segreto { #retrouver-un-secret }

### Elenco e filtri { #liste-et-filtres }

**Tutti i segreti** elenca i segreti attivi della cassaforte. Sopra
l'elenco, i filtri a pillola filtrano per tipo: **Tutto**, **Mots de passe**
(*Password*, codici TOTP inclusi), **Chiavi SSH**, **Connessioni**,
**Nota**. Le passkey compaiono solo sotto **Tutto**.

Da tastiera: ++arrow-up++ e ++arrow-down++ scorrono l'elenco, ++home++ e ++end++ vanno al primo e
all'ultimo, ++enter++ passa alla scheda.

Un doppio clic su un segreto dell'elenco apre il suo sito nel browser del sistema: il primo
indirizzo `http` o `https` del segreto. Senza indirizzo, l'applicazione lo indica («Questo
segreto non ha alcun indirizzo web da aprire.»).

Nella scheda, ogni sito di **Siti** è un link: un clic apre, nello stesso browser, il primo
indirizzo del segreto su quel sito.

### Ricerca { #recherche }

Digitare in «Filtra l'elenco», in alto nella finestra, o premere ++ctrl+f++.
Il nucleo cerca nel titolo, nel nome utente, negli indirizzi e nelle etichette, su tutta la
cassaforte, armadietti condivisi leggibili inclusi. Il contenuto delle note e delle password non
viene cercato.

++escape++ svuota la ricerca; ++arrow-down++ passa all'elenco. Digitare da un'altra vista mostra
l'elenco filtrato.

![Ricerca «routeur»: un solo segreto trovato, la sua scheda a destra](/assets/captures/recherche-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Ricerca «routeur»: un solo segreto trovato, la sua scheda a destra](/assets/captures/recherche-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

### Palette Ctrl+K { #palette-ctrlk }

La palette «Cerca un segreto o un'azione» porta dritto a
un segreto o a un comando:

1. Premere ++ctrl+k++ (++cmd+k++ su macOS), o fare clic sul tasto **Ctrl K** della barra di
   ricerca.
2. Digitare alcune lettere. I risultati sono raggruppati: «Preferiti» (*Preferiti*, prima di
   qualsiasi digitazione), «Segreti», i segreti delle **altre casseforti sbloccate**
   («Coffre “ alias ”», *Cassaforte «alias»*), poi «Azioni».
3. ++enter++ apre il segreto; ++ctrl+enter++ ne copia la password; ++arrow-up++ e ++arrow-down++
   selezionano; ++escape++ chiude.

Scegliere un segreto di un'altra cassaforte passa alla scheda di quella cassaforte. Le azioni
proposte: «Nuovo segreto», «Home», «Importa segreti»,
«Generatore di password», «Server», «Impostazioni», «Blocca la cassaforte».

![Palette Ctrl+K aperta sulla digitazione «ma», con l'elenco dei segreti](/assets/captures/palette-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Palette Ctrl+K aperta sulla digitazione «ma», con l'elenco dei segreti](/assets/captures/palette-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

### Preferiti { #favoris }

Fare clic sulla stella della scheda, o spuntare **Preferito** nel modulo. I preferiti sono riuniti
sotto **Preferiti**, a sinistra, nella schermata iniziale e in cima alla palette.

## Cronologia e ripristino { #historique-et-restauration }

Ogni modifica conserva la versione precedente.

1. Sulla scheda, aprire il menu **⋯**, poi **Cronologia**.
2. La finestra «Historique de “ … ”» (*Cronologia di «…»*) elenca le versioni, dalla più recente,
   con la loro data e i campi modificati («Modificato: password»).
3. Per ogni versione, **Révéler** (*Rivela*) e **Copia** danno accesso ai vecchi
   valori.
4. **Ripristina questa versione** la rende lo stato attuale del
   segreto, dopo conferma.

Ripristinare una versione crea una nuova versione: nulla viene cancellato, e la versione
precedente resta nella cronologia.

![Finestra Cronologia di un segreto, con le sue versioni e il pulsante Rétablir cette version](/assets/captures/historique-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Finestra Cronologia di un segreto, con le sue versioni e il pulsante Rétablir cette version](/assets/captures/historique-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

## Cestino { #corbeille }

- **Sposta nel cestino**: menu **⋯** della scheda. Il segreto lascia l'elenco e va in
  **Cestino**, a sinistra.
- **Ripristina**: nel cestino, aprire il segreto e fare clic su **Ripristina**.
  Torna nell'elenco.
- **Elimina definitivamente**: nel cestino, menu **⋯**. Questa
  azione non può essere annullata.

Eliminare una cartella sposta nel cestino anche i segreti che contiene. Il cestino non si svuota
da solo.

![Cestino con un segreto e il suo pulsante Restaurer](/assets/captures/corbeille-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Cestino con un segreto e il suo pulsante Restaurer](/assets/captures/corbeille-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

## File allegati { #fichiers-joints }

Un'importazione KeePass (KDBX) o l'importazione di un'esportazione di armadietto riprende gli
allegati: vengono conservati sigillati nella cassaforte, con il segreto a cui appartengono, e il
resoconto dell'importazione li conta. Anche un'esportazione di armadietto li porta con sé.

!!! warning "Limitazione"
    L'applicazione e la riga di comando non hanno alcuna interfaccia per i file allegati: nella
    versione 2.6.0 è impossibile aggiungerne, vederli o salvarli sul disco. Un segreto del tipo
    «File» mostra «Questo tipo di segreto verrà mostrato in una prossima versione dell'applicazione.»

## Da riga di comando { #en-ligne-de-commande }

```sh
hirzla ls banque                     # elenco, con una ricerca
hirzla get "Messagerie Proton"       # copia la password (cancellazione allo scadere del tempo)
hirzla set "Wi-Fi maison" --generer  # crea o modifica, con un valore estratto
hirzla history "Messagerie Proton"   # versioni
hirzla restore "Messagerie Proton" --version 2
hirzla rm "Ancien forum"             # cestino; --purger per eliminare definitivamente
```

Vedere [Segreti, TOTP, connessioni, generatore](../cli/secrets.md).
