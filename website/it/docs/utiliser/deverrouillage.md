---
title: Bloccare e sbloccare la cassaforte
description: Sbloccare la cassaforte Hirzla con password principale, Windows Hello, Touch ID o chiave FIDO2, e impostare il blocco automatico e la sospensione.
---

# Bloccare e sbloccare

La cassaforte Hirzla è **bloccata** oppure **sbloccata**. Si sblocca sempre con la password
principale; è possibile aggiungere Windows Hello, Touch ID o una chiave di sicurezza FIDO2. Si
blocca da sola dopo 5 minuti di inattività, alla sospensione e al blocco della sessione, salvo
impostazione diversa.

## Sbloccare con la password principale { #ouvrir-avec-le-mot-de-passe-maitre }

La schermata «Apri la cassaforte» mostra «La cassaforte è bloccata.»

1. Digitare la password in «Password principale». Il pulsante a forma di
   occhio mostra o nasconde il testo digitato; «Blocco maiuscole attivo.» avvisa se il tasto è inserito.
2. Fare clic su **Apri**.

Dopo diversi tentativi falliti, il nucleo impone un'attesa: il pulsante mostra allora «Ouvrir
(N s)». Dopo un blocco automatico, la schermata lo indica: «La cassaforte è stata bloccata: inattività, sospensione o blocco della sessione.»

![Schermata Ouvrir le coffre, con il messaggio di rifiuto dopo una password errata](/assets/captures/deverrouillage-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Schermata Ouvrir le coffre, con il messaggio di rifiuto dopo una password errata](/assets/captures/deverrouillage-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

### Password dimenticata { #mot-de-passe-oublie }

Se esiste un kit di recupero, sotto il pulsante compare il link **Password persa? Apri con il kit di recupero**. Riunire il
numero di frammenti richiesto, scegliere una nuova password principale, poi fare clic su **Apri la cassaforte**. Vedere
[Kit di recupero e password principale](recouvrement.md).

### Cambiare la password principale { #changer-le-mot-de-passe-maitre }

In **Impostazioni › Sicurezza › Password principale**, inserire la password attuale, poi quella nuova (almeno 12 caratteri) e la sua
conferma, e fare clic su **Cambia la password**. Il nucleo sigilla di
nuovo la chiave della cassaforte con la nuova password; i segreti non vengono cifrati di nuovo.
La vecchia password non sblocca più la cassaforte.

## Sbloccare con un gesto: Windows Hello, Touch ID, chiave FIDO2 { #ouvrir-dun-geste-windows-hello-touch-id-cle-fido2 }

Disponibile dalla versione 1.1.0.

| Metodo | Sistema | Che cosa viene richiesto | Predefinito |
| --- | --- | --- | --- |
| Chiave di sicurezza FIDO2 | Windows, macOS, Linux | La chiave collegata, il suo PIN se ne ha uno, un tocco | Proposto |
| Windows Hello | Windows 10 e 11 | Volto, impronta digitale o PIN di Windows Hello | Disattivato |
| Touch ID | Mac dotato di Touch ID | Impronta digitale | Disattivato |

**La password principale resta sempre valida.** Viene richiesta di nuovo per aggiungere un
metodo, e sblocca la cassaforte se il metodo non funziona (dispositivo assente, impronte
modificate, chiave reimpostata). Una cassaforte conta al massimo otto metodi, password inclusa.

### Perché Windows Hello e Touch ID sono disattivati per impostazione predefinita { #pourquoi-windows-hello-et-touch-id-sont-desactives-par-defaut }

Il file della cassaforte resta solido quanto la Sua password principale, qualunque sia il metodo
aggiunto. Ma Windows Hello e Touch ID si basano su una crittografia classica (RSA e curva
P-256): chi avesse letto la chiave pubblica del metodo nella Sua sessione aperta, e disponesse in
seguito di un computer quantistico, potrebbe ricavare il segreto di quel metodo e sbloccare una
copia della cassaforte presa quel giorno, senza la password principale. Le chiavi FIDO2, che
usano un segreto simmetrico (`hmac-secret`), non presentano questo rischio.

Per consentirli su questa postazione:

1. Aprire **Impostazioni › Sicurezza**, scheda **Sblocco**.
2. Spuntare **Consenti Windows Hello / Touch ID**.
3. Leggere l'avviso «Consentire Windows Hello e Touch ID?», spuntare «Ho compreso questo rischio e consento questi metodi su questo computer.», poi fare clic su
   **Consenti**.

Questa scelta viene conservata su questa postazione. Togliere la spunta non rimuove un metodo
già aggiunto: continua a sbloccare la cassaforte finché non lo si rimuove.

![Finestra «Consentire Windows Hello e Touch ID?» e la relativa casella di conferma](/assets/captures/autoriser-windows-hello-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Finestra «Consentire Windows Hello e Touch ID?» e la relativa casella di conferma](/assets/captures/autoriser-windows-hello-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

### Aggiungere un metodo { #ajouter-une-methode }

1. Con la cassaforte sbloccata, andare in **Impostazioni › Sicurezza › Sblocco**.
2. Fare clic su **Aggiungi Chiave di sicurezza FIDO2…**,
   **Aggiungi Windows Hello…** o **Aggiungi Touch ID…**. Sono proposti solo i metodi possibili su questa postazione, e Windows Hello o
   Touch ID solo dopo essere stati consentiti.
3. Inserire la «Password principale» (e il «PIN della chiave di sicurezza», *PIN della chiave di
   sicurezza*, se ne richiede uno), fare clic su **Aggiungi**, poi seguire la
   richiesta del sistema. Per una chiave FIDO2: collegarla, poi toccarla quando lampeggia.

La chiave di sicurezza deve supportare l'estensione `hmac-secret`; una chiave che non la supporta
viene rifiutata. La stessa chiave sblocca la cassaforte su tutti i sistemi, e sblocca anche una
copia del file su un'altra postazione: è voluto. Se lo desidera, registri una seconda chiave come
chiave di riserva.

L'elenco indica lo stato di ogni metodo: «Toujours valable» (*Sempre valida*, password
principale), «Attiva», «Pronta su questo computer», «Pronta su questo computer, con il suo PIN» o «Non disponibile su questo computer». Senza metodi hardware, riassume: «Solo la password principale apre questa cassaforte su questo computer.»

![Impostazioni, scheda Déverrouillage: password principale, casella Autoriser Windows Hello / Touch ID, aggiunta di una chiave FIDO2](/assets/captures/reglages-deverrouillage-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Impostazioni, scheda Déverrouillage: password principale, casella Autoriser Windows Hello / Touch ID, aggiunta di una chiave FIDO2](/assets/captures/reglages-deverrouillage-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

### Sbloccare con il metodo { #ouvrir-avec-la-methode }

La schermata di sblocco propone il metodo sopra la password: **Apri con Windows Hello**, **Apri con Touch ID** o **Apri con la chiave di sicurezza**, poi «oppure con la password principale». Viene proposto solo il primo metodo utilizzabile su questa
postazione.

Hirzla non avvia mai la richiesta di propria iniziativa: non compare nulla finché non si fa clic.
Durante il gesto, il pulsante mostra «Segua la richiesta del sistema…» In caso di errore, il messaggio ricorda che la password principale sblocca sempre la
cassaforte.

### Rimuovere un metodo { #retirer-une-methode }

In **Impostazioni › Sicurezza › Sblocco**, fare clic su **Rimuovi** accanto
all'ultimo metodo dell'elenco. Solo l'ultimo può essere rimosso: per rimuoverne un altro,
rimuovere prima quelli che lo seguono. Una chiave Windows Hello rimossa viene eliminata anche da
Windows.

### Quando il metodo non sblocca più la cassaforte { #quand-la-methode-nouvre-plus-le-coffre }

Il messaggio «La chiave hardware non esiste più o non corrisponde più» compare dopo una reimpostazione di Windows Hello, l'aggiunta o
la rimozione di un'impronta Touch ID, o la reimpostazione della chiave di sicurezza. Sbloccare la
cassaforte con la password principale, rimuovere il metodo, poi aggiungerlo di nuovo. Dopo troppi
PIN errati, la chiave di sicurezza si blocca: sbloccare allora la cassaforte con la password
principale.

!!! warning "Limitazione"
    Lo sblocco hardware non è ancora stato provato su tutto l'hardware reale, e resta escluso
    dalla configurazione prevista per la valutazione CSPN. Il TPM non è proposto: esiste allo
    stato di prototipo, al di fuori dei file pubblicati.

## Cassaforte legata alla postazione (macOS, riga di comando) { #coffre-lie-au-poste-macos-ligne-de-commande }

Una cassaforte **legata alla postazione** si sblocca solo con la password principale **e** una
chiave custodita dal Secure Enclave di questo Mac: una copia del file portata altrove non si
sblocca più con la sola password. Questa modalità esiste dalla versione 2.1.0, solo su macOS, e
**solo da riga di comando**:

```sh
hirzla methods bind            # lega la cassaforte a questo Mac (richiede la password principale)
hirzla methods bind --sans-kit # accetta di perdere la cassaforte con il Mac se non c'è un kit
hirzla methods unbind          # scollega la cassaforte
```

Una volta legata la cassaforte, la si sblocca nell'applicazione con la password principale, come
prima; non è richiesto alcun gesto. Se il Mac viene perso o sostituito, solo il kit di recupero
riapre la cassaforte. Vedere [Casseforti, sblocco, recupero](../cli/coffre.md).

!!! warning "Limitazione"
    L'applicazione non ha una schermata per legare o scollegare una cassaforte. In
    **Impostazioni › Sicurezza › Sblocco**, una cassaforte legata compare come «Cassaforte
    legata al computer» («Metodo sconosciuto» nella 2.2.0 e precedenti). Né Windows né Linux
    offrono questa modalità.

## Blocco automatico { #verrouillage-automatique }

Le regole si trovano in **Impostazioni › Sicurezza**, scheda **Cassaforte**:

| Impostazione | Scelte | Predefinito |
| --- | --- | --- |
| Blocco automatico dopo inattività | 1, 2, 5, 10, 15 o 30 minuti, 1, 4 o 8 ore | 5 minuti |
| Bloccare la cassaforte anche «alla sospensione del computer» | Spuntato o no | Spuntato |
| Bloccare la cassaforte anche «al blocco della Sua sessione» | Spuntato o no | Spuntato |

Fare clic su **Salva le impostazioni**. Queste impostazioni sono
salvate nella cassaforte. La cassaforte viene bloccata anche quando si esce da Hirzla, e gli
appunti vengono allora svuotati se contengono ancora un segreto copiato. Mostrare un codice TOTP
non ritarda il blocco automatico.

In alto nella finestra, lo stato «Sbloccata» ricorda che la cassaforte è sbloccata. Il
pulsante **Blocca**, o ++ctrl+l++ (++cmd+l++ su macOS), la blocca subito.

Da riga di comando, `hirzla settings --verrouillage S` accetta da 30 secondi a 24 ore; un valore
impostato in questo modo compare così com'è nell'elenco dell'applicazione.

!!! warning "Limitazione"
    Su Linux, la sospensione e il blocco della sessione vengono rilevati dall'applicazione
    desktop: deve essere in esecuzione (anche a finestra chiusa, nell'area di notifica). Su
    Windows e macOS, queste notifiche non sono ancora state provate su postazioni reali. Il
    tempo di inattività, invece, è applicato dal nucleo.

## Area di notifica { #zone-de-notification }

Per impostazione predefinita, chiudere la finestra di Hirzla la **nasconde senza bloccare** la
cassaforte: resta sbloccata fino allo scadere del tempo di inattività, alla sospensione, al blocco
della sessione o a **Blocca**.

Il menu dell'icona contiene solo **Apri Hirzla**, **Blocca** e
**Esci**; non vi compare alcun titolo di segreto. Con più casseforti, elenca ogni
cassaforte e il suo stato, e **Blocca** diventa **Blocca tutto**. Il
suggerimento indica «Hirzla: cassaforte sbloccata» o «Hirzla: cassaforte bloccata», e l'icona diventa grigia quando nessuna cassaforte è
sbloccata.

**Esci** blocca la cassaforte e chiude Hirzla. Perché la chiusura della finestra faccia lo
stesso, togliere la spunta a **Mantieni Hirzla nell'area di notifica** in **Impostazioni › Generale › Su questo computer**. Su un desktop senza area di notifica (GNOME senza estensione, per esempio),
chiudere la finestra blocca la cassaforte e chiude sempre Hirzla.

!!! info "Dalla versione 2.6.0"

    Con la [ricerca rapida](raccourcis.md#depuis-une-autre-application), nascondere la finestra
    piccola conserva la password copiata fino alla sua scadenza, per poterla incollare. Chiudere
    la finestra grande la cancella sempre subito. Su macOS, una volta attivata questa scorciatoia,
    Hirzla lascia il Dock quando la sua finestra viene chiusa: la sua icona resta nella barra dei
    menu.

## Finestra di sblocco { #fenetre-de-deverrouillage }

La cassaforte si sblocca nella finestra principale di Hirzla, sulla schermata «Apri la cassaforte».
Con più casseforti, una barra di schede in alto nella finestra permette di scegliere quale
sbloccare: cambiare scheda non sblocca né blocca nulla. Vedere [Più casseforti](plusieurs-coffres.md).

Quando l'estensione del browser trova la cassaforte bloccata, il suo pulsante **Apri Hirzla**
porta questa finestra in primo piano se l'applicazione è in esecuzione. L'estensione non sblocca
mai la cassaforte da sé.

!!! warning "Non ancora disponibile"
    Specificata (ADR 0071) ma non ancora implementata: una finestra di sblocco in formato ridotto.

## Da riga di comando { #en-ligne-de-commande }

```sh
hirzla unlock                      # sblocca con la password principale
hirzla unlock --materiel           # con il primo metodo utilizzabile su questa postazione
hirzla unlock --materiel 2         # con il metodo in posizione 2
hirzla lock                        # blocca
hirzla methods                     # metodi della cassaforte e metodi aggiungibili
hirzla methods add fido2           # cassaforte sbloccata
hirzla methods add hello --accepter-risque-classique   # oppure touchid
hirzla methods remove 2            # solo l'ultimo metodo
hirzla settings --verrouillage 600 --veille oui --session oui
```

Il dettaglio dei comandi è in [Casseforti, sblocco, recupero](../cli/coffre.md). La progettazione
dello sblocco hardware è descritta
nell'[ADR 0075](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0075-deverrouillage-par-windows-hello-touch-id-et-fido2.md)
(in francese).
