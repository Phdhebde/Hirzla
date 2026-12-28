---
title: Gestire i segreti
description: "Creare, copiare, rivelare, riordinare e ritrovare le password in Hirzla: tipi di segreti, ricerca, azioni Ctrl+K, cronologia e cestino."
---

# Gestire i segreti

Un segreto è una voce della cassaforte: password, nota, codice TOTP, connessione, chiave SSH,
passkey, profilo. Resta **sigillato** (cifrato) finché non lo si rivela o non lo si copia, e ogni
modifica conserva la versione precedente. Questa pagina descrive l'applicazione desktop nella
versione 2.6.0.

![Armadietto personale: barra laterale, cartelle e segreti al centro, scheda di una password a destra](/assets/captures/liste-et-fiche-clair.webp){ .capture .clair width="1600" height="1000" loading="lazy" }
![Armadietto personale: barra laterale, cartelle e segreti al centro, scheda di una password a destra](/assets/captures/liste-et-fiche-sombre.webp){ .capture .sombre width="1600" height="1000" loading="lazy" }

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

Fare clic su **Aggiungi**, in alto a destra, poi scegliere:

| Scelta | Che cosa crea |
| --- | --- |
| Password (++ctrl+n++) | Una password. È anche la strada per una nota o un codice TOTP da solo. |
| Connessione SSH, SFTP o RDP | Una connessione. Vedere [SSH e RDP](connexions.md). |
| Chiave SSH | Una chiave SSH, dal suo file. |
| Profilo | I recapiti di una persona. Vedere [Profili](#profils). |
| Armadietto condiviso | Un armadietto condiviso, se la cassaforte è collegata a un server. Vedere [Armadietti e cartelle](casiers-et-dossiers.md). |
| Importa (++alt+i++) | I segreti di un file. Vedere [Importare](importer.md). |

![Menu Aggiungi aperto: password, connessione, chiave SSH, profilo, importa](/assets/captures/ajouter-clair.webp){ .capture .clair width="1600" height="1000" loading="lazy" }
![Menu Aggiungi aperto: password, connessione, chiave SSH, profilo, importa](/assets/captures/ajouter-sombre.webp){ .capture .sombre width="1600" height="1000" loading="lazy" }

Per una password basta l'essenziale: titolo, nome utente, password e indirizzi web. Hirzla propone
una password già generata («Generata per Lei. Digiti la Sua per sostituirla.»). Il link **Aggiungi
una nota, una chiave SSH, una connessione…** mostra la scelta del tipo e gli altri campi. Terminare
con **Salva**.

![Modulo Nuovo segreto: titolo, nome utente, password generata e indirizzi web](/assets/captures/nouveau-secret-clair.webp){ .capture .clair width="1600" height="1000" loading="lazy" }
![Modulo Nuovo segreto: titolo, nome utente, password generata e indirizzi web](/assets/captures/nouveau-secret-sombre.webp){ .capture .sombre width="1600" height="1000" loading="lazy" }

I campi di una **password**:

| Campo | Ruolo |
| --- | --- |
| Titolo | Obbligatorio. È il nome visualizzato nell'elenco. Un indirizzo web incollato qui compila anche gli indirizzi. |
| Armadietto | Compare solo se si può scrivere in più armadietti. |
| Nome utente | Il nome utente o l'indirizzo e-mail dell'account. |
| Password | **Mostra** mostra il testo digitato; **Genera** apre il generatore sotto il campo. |
| Indirizzi web (uno per riga) | I siti in cui l'estensione proporrà questo nome utente. |
| Autenticazione a due fattori (TOTP) | L'indirizzo `otpauth://totp/…` o la chiave base32 fornita dal sito. |
| Etichette (separate da virgole) | Parole per classificare e ritrovare il segreto. |
| Note | Testo libero, sigillato come la password. |
| Preferito | Aggiunge il segreto ai preferiti. |

**Genera** propone un valore estratto secondo un profilo («Predefinito», «Lunga durata, 256 bit»…)
con la sua entropia: **Altro valore** ne estrae uno nuovo, **Usa** lo inserisce nel campo. Vedere
[Generatore](generateur.md).

### Più nomi utente per lo stesso account { #plusieurs-identifiants }

A volte un sito accetta un indirizzo e-mail, un telefono o un numero cliente con la stessa password.
Sotto **Nome utente**, faccia clic su **Aggiungi un nome utente**: ciascuno può avere un'etichetta e
la freccia **Usa come principale** lo scambia con il primo. Un segreto ne conserva otto oltre al
principale.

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

Scegliere un segreto nell'elenco: la sua scheda compare a destra. Sotto il titolo si può fare clic
sulla posizione del segreto, poi vengono i pulsanti:

- il pulsante principale copia ciò che si cerca: **Copia la password** per una password, **Copia il
  codice TOTP**, **Copia il contenuto** per una nota, **Copia la chiave pubblica** per una chiave
  SSH. Quando una password ha anche un codice TOTP, il pulsante propone quel codice subito dopo la
  copia della password;
- **Apri il sito** apre il primo indirizzo del segreto nel browser del sistema;
- **Modifica**;
- **Altro** apre il menu delle altre azioni: copiare un altro campo, **Aggiungi ai preferiti**,
  **Sposta…**, **Cronologia delle versioni**, **Digita in un'applicazione…** quando il sistema lo
  consente (vedere [Digitazione automatica](saisie-automatique.md)), **Sposta nel cestino**. Un
  clic destro sul segreto nell'elenco apre lo stesso menu.

![Menu Altro di una scheda, con ogni azione e la sua scorciatoia](/assets/captures/menu-de-la-fiche-clair.webp){ .capture .clair width="1600" height="1000" loading="lazy" }
![Menu Altro di una scheda, con ogni azione e la sua scorciatoia](/assets/captures/menu-de-la-fiche-sombre.webp){ .capture .sombre width="1600" height="1000" loading="lazy" }

### Rivelare un campo { #reveler-un-champ }

Un campo segreto mostra dei punti e lo stato «Sigillato». Fare clic su **Mostra**: lo stato passa a
«Dissigillato» e compare un conto alla rovescia «Nascosto tra 15 s». Il campo si nasconde da solo
allo scadere del tempo, impostabile in **Impostazioni › Generale** (5, 10, 15 o 30 secondi).
**Nascondi** lo richiude subito.

![Scheda di una password dissigillata, con il conto alla rovescia «Nascosto tra 15 s»](/assets/captures/secret-revele-clair.webp){ .capture .clair width="1600" height="1000" loading="lazy" }
![Scheda di una password dissigillata, con il conto alla rovescia «Nascosto tra 15 s»](/assets/captures/secret-revele-sombre.webp){ .capture .sombre width="1600" height="1000" loading="lazy" }

### Copiare, e gli appunti { #copier-et-le-presse-papiers }

Ogni riga della scheda ha il suo pulsante **Copia**. Un doppio clic su un segreto dell'elenco, o il
tasto ++enter++, fa la stessa cosa del pulsante principale.

- Il valore passa dal nucleo agli appunti senza attraversare la pagina dell'applicazione.
- Viene contrassegnato per restare fuori dalla cronologia degli appunti e dalla loro
  sincronizzazione nel cloud (Windows), o come contenuto nascosto (macOS).
- Viene cancellato allo scadere del tempo, **solo se** gli appunti lo contengono ancora: ciò che si
  è copiato nel frattempo non viene toccato. Viene cancellato anche al blocco e quando si esce da
  Hirzla.

Il tempo si imposta in **Impostazioni › Sicurezza**: 10, 15, 20 o 30 secondi, 1, 2 o 5 minuti, 30
secondi per impostazione predefinita.

## Modificare un segreto { #modifier-un-secret }

Fare clic su **Modifica**. Il modulo «Modifica il segreto» riprende il
titolo, il nome utente, gli indirizzi e le etichette. I valori sigillati (password, TOTP, note)
non vengono mostrati di nuovo:

- lasciare il campo vuoto per mantenere il valore attuale;
- inserire un nuovo valore per sostituirlo;
- spuntare **Cancella la password attuale**, **Rimuovi il TOTP attuale** o **Cancella le note
  attuali** per eliminarlo.

La chiave SSH e la passkey non si modificano: il pulsante **Modifica** non compare.

## Ritrovare un segreto { #retrouver-un-secret }

### Ricerca { #recherche }

Basta digitare: ovunque ci si trovi nell'elenco, il testo va nella ricerca, in alto nella finestra.
Anche ++ctrl+f++ vi porta il cursore. Il nucleo cerca nel titolo, nel nome utente, negli indirizzi
e nelle etichette, su tutta la cassaforte, armadietti condivisi leggibili inclusi. Il contenuto
delle note e delle password non viene cercato.

Compaiono anche gli armadietti e le cartelle il cui nome corrisponde, così come i segreti delle
altre casseforti sbloccate. Nel cestino, la ricerca riguarda solo il cestino. ++escape++ la svuota.

![Ricerca «routeur»: un solo segreto trovato, la sua scheda a destra](/assets/captures/recherche-clair.webp){ .capture .clair width="1600" height="1000" loading="lazy" }
![Ricerca «routeur»: un solo segreto trovato, la sua scheda a destra](/assets/captures/recherche-sombre.webp){ .capture .sombre width="1600" height="1000" loading="lazy" }

### Elenco e filtri { #liste-et-filtres }

**Tutti i segreti** elenca i segreti attivi della cassaforte. Un armadietto mostra prima le sue
cartelle, poi i segreti conservati direttamente in quel punto. Il menu «Tutti i tipi», sopra
l'elenco, mantiene un solo tipo.

++arrow-up++ e ++arrow-down++ scorrono l'elenco, ++arrow-right++ entra in una cartella,
++arrow-left++ ne esce.

### Preferiti { #favoris }

**Aggiungi ai preferiti**, nel menu **Altro** (++ctrl+d++), contrassegna il segreto con una stella.
I preferiti sono riuniti sotto **Preferiti**, nella barra laterale.

### Tutte le azioni: Ctrl+K { #toutes-les-actions-ctrlk }

++ctrl+k++ mostra tutto ciò che si può fare con il segreto o la cartella scelti, con le
scorciatoie, poi le azioni generali. Digitare per filtrare, ++enter++ per eseguire. **Assegna una
scorciatoia…** dà una scorciatoia propria a quel segreto o a quella cartella. Vedere [Scorciatoie
da tastiera](raccourcis.md).

## Spostare un segreto { #deplacer-un-secret }

1. Nel menu **Altro**, scegliere **Sposta…** (++ctrl+shift+m++).
2. Cercare un armadietto o una cartella per nome, o sceglierlo nell'elenco. **Nuova cartella** ne
   crea una senza lasciare la finestra.
3. Verificare la destinazione mostrata, poi fare clic su **Sposta**.

Se la destinazione cambia chi può leggere il segreto, la finestra nomina le persone che ottengono o
perdono l'accesso, e il pulsante diventa **Condividi e sposta** quando altre persone ottengono
l'accesso. Un segreto con un file allegato non cambia armadietto. Vedere [Armadietti e
cartelle](casiers-et-dossiers.md).

![Finestra Sposta: ricerca «infra», cartella trovata e destinazione mostrata](/assets/captures/deplacer-clair.webp){ .capture .clair width="1600" height="1000" loading="lazy" }
![Finestra Sposta: ricerca «infra», cartella trovata e destinazione mostrata](/assets/captures/deplacer-sombre.webp){ .capture .sombre width="1600" height="1000" loading="lazy" }

Per agire su più segreti, aprire un armadietto e fare clic su **Seleziona**, spuntarli, poi
**Sposta…** o **Sposta nel cestino**. **Termina** esce da questa modalità.

## Cronologia e ripristino { #historique-et-restauration }

Ogni modifica conserva la versione precedente.

1. Nel menu **Altro**, scegliere **Cronologia delle versioni** (++ctrl+shift+h++).
2. La pagina elenca le versioni a sinistra, la più recente per prima, con la data. Sceglierne una:
   i suoi campi modificati sono segnalati.
3. Rivelare o copiare i vecchi valori con i pulsanti di ogni campo.
4. **Ripristina questa versione** la rende lo stato attuale del segreto, dopo conferma.

Ripristinare una versione crea una nuova versione: nulla viene cancellato, e la versione precedente
resta nella cronologia.

![Pagina Cronologia di un segreto: versioni a sinistra, versione scelta a destra e pulsante Ripristina questa versione](/assets/captures/historique-clair.webp){ .capture .clair width="1600" height="1000" loading="lazy" }
![Pagina Cronologia di un segreto: versioni a sinistra, versione scelta a destra e pulsante Ripristina questa versione](/assets/captures/historique-sombre.webp){ .capture .sombre width="1600" height="1000" loading="lazy" }

## Cestino { #corbeille }

- **Sposta nel cestino**: ultima scelta del menu **Altro**, o ++ctrl+backspace++. Il segreto lascia
  l'elenco. **Annulla**, nel messaggio mostrato, o ++ctrl+z++ lo rimette al suo posto.
- **Rimetti nella cassaforte**: aprire **Cestino** nella barra laterale, scegliere il segreto e
  fare clic su questo pulsante.
- **Elimina definitivamente**: nel cestino, menu **Altro**. Questa azione non può essere annullata.

Eliminare una cartella sposta nel cestino anche i segreti che contiene. Il cestino non si svuota da
solo.

![Cestino con un segreto e il suo pulsante Rimetti nella cassaforte](/assets/captures/corbeille-clair.webp){ .capture .clair width="1600" height="1000" loading="lazy" }
![Cestino con un segreto e il suo pulsante Rimetti nella cassaforte](/assets/captures/corbeille-sombre.webp){ .capture .sombre width="1600" height="1000" loading="lazy" }

## File allegati { #fichiers-joints }

Un'importazione KeePass (KDBX) o l'importazione di un'esportazione di armadietto riprende gli
allegati: vengono conservati sigillati nella cassaforte, con il segreto a cui appartengono, e il
resoconto dell'importazione li conta. Anche un'esportazione di armadietto li porta con sé.

!!! warning "Limitazione"
    L'applicazione e la riga di comando non hanno alcuna interfaccia per i file allegati: nella
    versione 2.6.0 è impossibile aggiungerne, vederli o salvarli sul disco. Un segreto del tipo
    «File» mostra «Questo tipo di segreto verrà mostrato in una prossima versione
    dell'applicazione.»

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
