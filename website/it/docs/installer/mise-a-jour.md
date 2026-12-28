---
title: Aggiornare Hirzla
description: "Aggiornare il gestore di password Hirzla senza Internet: nuovo installer, brew upgrade, prima il server poi le postazioni, pacchetto offline firmato."
---

# Aggiornare Hirzla

Per impostazione predefinita, Hirzla non cerca aggiornamenti online e non La avvisa
dell'uscita di una nuova versione. Per aggiornare una postazione, installi il file della nuova
versione sopra quello precedente, oppure esegua `brew upgrade` su macOS. Su Windows e macOS può
anche attivare l'[aggiornamento dall'applicazione](#mise-a-jour-depuis-une-source-configuree).
La Sua cassaforte viene conservata.

Le nuove versioni sono annunciate nella
[pagina delle versioni](https://github.com/Phdhebde/Hirzla/releases) del repository. Ne legga
le note: indicano se il server deve essere aggiornato prima.

## Aggiornare una postazione { #mettre-a-jour-un-poste }

1. Scarichi il file della nuova versione e lo verifichi
   ([Scaricare](index.md#verifier-le-fichier-telecharge)).
2. Blocchi la cassaforte e chiuda Hirzla (menu dell'area di notifica › **Esci**).
3. Installi la nuova versione:

    | Sistema | Comando o azione |
    | --- | --- |
    | Windows | Faccia doppio clic sul nuovo MSI (stesso avviso SmartScreen dell'installazione) |
    | macOS, pacchetto | Apra il nuovo `.pkg` (stessa procedura Gatekeeper dell'installazione) |
    | macOS, Homebrew | `brew upgrade --cask hirzla` |
    | Debian, Ubuntu | `sudo apt install ./Hirzla_<version>_amd64.deb` |
    | Fedora e distribuzioni rpm | `sudo dnf install ./Hirzla-<version>-1.x86_64.rpm` |
    | Archivio della riga di comando | Sostituisca i quattro file insieme, nella stessa cartella |

4. Avvii di nuovo Hirzla.

Su macOS, il pacchetto arresta da sé il nucleo, l'applicazione e l'host nativo della versione
precedente prima di sostituirli (dalla 1.1.2).

### Tutti gli eseguibili di una postazione vanno insieme { #tous-les-executables-dun-poste-vont-ensemble }

L'applicazione, la riga di comando, l'host nativo e il nucleo di una stessa postazione devono
avere la **stessa versione**: sono forniti nello stesso programma di installazione, e il
nucleo accetta solo gli eseguibili del proprio manifesto. Aggiorni anche l'estensione del
browser con lo zip della stessa versione
([Estensione](extension.md#mettre-a-jour-lextension)).

Se, subito dopo un aggiornamento, l'applicazione o `hirzla` mostra «Accesso negato: questo programma non è autorizzato a comunicare con il nucleo», significa che il nucleo della versione precedente è
ancora in esecuzione. Chiuda la sessione o riavvii la postazione.

!!! warning "Limitazione"
    I programmi di installazione (MSI, `.pkg`, deb, rpm) non impediscono di installare una
    versione più vecchia. Il nucleo verifica soltanto che gli eseguibili siano quelli della sua
    stessa versione.

!!! danger "2.6.0: aggiorni tutti i Suoi dispositivi"
    Il formato della cassaforte passa alla **versione 7** con il primo nome utente aggiuntivo di un
    segreto o con il primo profilo creato. Questo passaggio è **senza ritorno**: una versione 2.5.0
    o precedente non apre più quella cassaforte. In un armadietto sincronizzato non riceve più le
    modifiche di quei segreti, password compresa. Senza l'uno né l'altro, non cambia nulla.

    Faccia un backup, poi aggiorni le postazioni, il telefono e l'estensione prima di servirsene.

!!! danger "2.5.0: aggiorni tutte le postazioni di un armadietto condiviso"
    Il formato della cassaforte passa alla **versione 6** con il primo file allegato importato, e
    alla versione 5 con la prima applicazione salvata per un segreto (app Android, esclusa dai file
    pubblicati). Questo passaggio è **senza ritorno**: una versione 2.3.0 o precedente non apre più
    quella cassaforte. Una cassaforte senza l'uno né l'altra mantiene la propria versione.

    In un armadietto condiviso, una postazione meno recente non vede le modifiche di un segreto che
    contiene un file allegato o un'applicazione di questo tipo. Aggiorni tutte le postazioni prima
    di importarvi file allegati.

## Modalità Server: in quale ordine? { #mode-serveur-dans-quel-ordre }

1. **Prima il server**, quando le note di rilascio lo richiedono. Era il caso della 2.1.0
   (senza un server aggiornato, un dispositivo revocato non cancella nulla) e della 2.2.0
   (limiti di risorse del server). Per la 2.3.0, esegua un backup della directory dei dati del
   server prima di aggiornarlo: può passare alla versione 6, senza ritorno. Aggiorni
   `hirzla-audit-verify` insieme a `hirzlad`. Vedere
   [Aggiornare il server](../administrer/mise-a-jour.md).
2. **Poi le postazioni**, ciascuna con i propri tempi. Prima di impostare la regola 11 (chiave
   `source_maj`) in un criterio dell'organizzazione, aggiorni tutte le postazioni: una
   postazione 2.2.0 o precedente rifiuta di aprire una cassaforte il cui criterio contiene
   questa regola.

Il protocollo di sincronizzazione resta alla versione 1 dalla 1.0.0 alla 2.3.0 (la 2.3.0 vi
apporta solo aggiunte compatibili): una postazione e un
server di versioni diverse continuano a sincronizzarsi. In un armadietto condiviso che usa
cartelle, tutte le postazioni devono avere almeno la 1.1.0.

## Aggiornamento offline tramite pacchetto firmato { #mise-a-jour-hors-ligne-par-paquet-signe }

La riga di comando sa applicare un pacchetto di aggiornamento offline (`.hirzla-maj`), firmato
con la chiave dell'editore di Hirzla e trasportato per esempio su una chiavetta USB
(ADR 0043).

!!! warning "Limitazione"
    Ad oggi non è stato pubblicato alcun pacchetto `.hirzla-maj`: nessuna versione pubblicata
    ne contiene. Usi i programmi di installazione indicati sopra.

Per memoria, quando Le viene consegnato un pacchetto di questo tipo:

1. Arresti l'applicazione e il nucleo: `hirzla stop`.
2. Verifichi il pacchetto:

    ```sh
    hirzla mise-a-jour verifier FICHIER.hirzla-maj
    ```

3. Lo applichi, con i diritti di scrittura sulla cartella di installazione (`sudo` su Linux,
   terminale come amministratore su Windows):

    ```sh
    sudo hirzla mise-a-jour appliquer FICHIER.hirzla-maj
    ```

Un pacchetto alterato, firmato da un'altra chiave, destinato a un altro sistema, o di una
versione uguale o precedente a quella installata viene rifiutato, e nulla viene modificato.
Non esiste un'opzione per forzare un ritorno a una versione precedente. Su macOS, il pacchetto
viene rifiutato in `Hirzla.app`: passi dal `.pkg`. Con deb o rpm, preferisca il nuovo
pacchetto, affinché il gestore di pacchetti resti aggiornato. Dettagli:
[Aggiornamento offline](../cli/mise-a-jour.md).

## Aggiornamento da una fonte configurata { #mise-a-jour-depuis-une-source-configuree }

In **Impostazioni › Generali › Aggiornamento**, spunti **Cercare nuove versioni**. L'indirizzo
proposto è quello delle versioni pubblicate su GitHub. Può sostituirlo con un mirror della Sua
organizzazione: un indirizzo `https://` che termina con `/`.

- Finché la casella non è spuntata, Hirzla non contatta alcun server.
- Spuntata, Hirzla legge l'**avviso di versione** della fonte all'avvio, poi una volta al
  giorno. Non invia né un identificativo della postazione né un identificativo della
  cassaforte.
- L'avviso è firmato con la chiave dell'editore di Hirzla, con una firma ibrida classica e
  post-quantistica. Un avviso non firmato, modificato, scaduto o più vecchio di uno già
  ricevuto viene ignorato.
- Quando esiste una versione più recente, **Impostazioni** lo segnala. **Installa Hirzla … e
  riavvia** scarica il programma di installazione, confronta la sua dimensione e la sua
  impronta con l'avviso firmato, blocca le Sue casseforti, poi avvia il programma di
  installazione del sistema: `msiexec` su Windows (con la consueta richiesta di
  amministratore), Installer su macOS.
- Su Linux, l'applicazione segnala la versione: la installi con il Suo gestore di pacchetti.

Una fonte che non risponde per 30 giorni, o il cui avviso è scaduto, viene segnalata come
«muta»: la verifichi, potrebbe essere stata interrotta o dirottata.

### Per un amministratore { #pour-un-administrateur }

La fonte può essere imposta o vietata, al di sopra dell'impostazione dell'utente:

- **dalla politica dell'organizzazione**, in modalità Server: chiave `source_maj` del file di
  `hirzla organisation proposer` (`aucune` o un indirizzo). Aggiorni prima tutte le
  postazioni: una versione precedente non sa leggere questa regola e rifiuta di aprire la
  cassaforte;
- **dal file `mise-a-jour.conf`** della postazione, una sola riga `source = <indirizzo>` o
  `source = aucune`:

    | Sistema | Posizione |
    | --- | --- |
    | Windows | cartella di installazione di Hirzla (Program Files) |
    | macOS | `/Library/Application Support/Hirzla/` (file di root) |
    | Linux | `/etc/hirzla/` (file di root) |

    Un file malformato vale `aucune`.
