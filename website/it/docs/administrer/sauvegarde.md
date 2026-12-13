---
title: Backup e ripristino
description: Eseguire il backup del server hirzlad del gestore di password Hirzla e capire cosa comporta un ripristino per il registro di trasparenza delle chiavi.
---

# Backup e ripristino

Questa pagina indica cosa salvare sul server `hirzlad`, come ottenere una copia coerente, e
soprattutto cosa provoca un ripristino: le postazioni lo rilevano, e questo rilevamento ha
conseguenze durature.

## Cosa salvare { #quoi-sauvegarder }

| Elemento | Dove | Nota |
| --- | --- | --- |
| Directory dei dati completa | `--data`: `hirzlad.seal`, `records.log`, `audit/` | Indispensabile. `hirzlad.seal` e `audit/` sono in chiaro (metadati), `records.log` è sigillato. |
| Certificati e chiavi TLS del server | Ad esempio `/etc/hirzlad/tls/` | Le chiavi private sono sensibili: cifri il backup. |
| Certificati delle autorità | CA del sito, CA di amministrazione | Le loro chiavi private si conservano a parte, fuori dal server. |
| Punti di controllo di audit e chiave di verifica | Postazione di amministrazione | Servono a verificare il registro ripristinato ([Registro di audit](audit.md)). |
| Riga `fingerprint` di `hirzlad init` | La Sua documentazione operativa | Per trasmetterla ai membri ([Account](comptes.md)). |

`hirzlad.lock` è un file di lock vuoto: inutile salvarlo, `hirzlad` lo ricrea.
`records.log.tmp`, se esiste, è una riscrittura in corso: `hirzlad` lo elimina all'avvio.

**Le parti del sigillo non fanno parte del backup.** Restano presso i depositari. Senza il
quorum di parti, un backup non può essere dissigillato; con le parti e il backup riuniti,
chiunque può dissigillare il server. Non li conservi mai insieme.

## Ottenere una copia coerente { #obtenir-une-copie-coherente }

`hirzlad` riscrive `records.log` per intero al dissigillo e non appena ci sono 64 MiB da
eliminare (file temporaneo, poi ridenominazione), e scrive `hirzlad.seal` allo stesso modo. Una
copia a caldo può quindi catturare uno stato intermedio.

Il metodo sicuro è la copia **a freddo**:

1. Arresti il server: `hirzlad admin arreter $ADM` (o `systemctl stop hirzlad`).
2. Copi l'intera directory dei dati, ad esempio con `tar` o `rsync -a`.
3. Riavvii il server e lo faccia dissigillare dai depositari ([Sigillo](sceau.md)).

Ogni arresto impone quindi un dissigillo. Uno snapshot del file system (LVM, ZFS, Btrfs) preso
in un'unica volta sull'intera directory dei dati produce un'immagine equivalente a un arresto
brusco, da cui `hirzlad` sa ripartire (un record incompleto viene troncato all'avvio); questo
metodo non è descritto dal progetto, lo collaudi prima di farvi affidamento.

## Cosa comporta un ripristino { #ce-quimplique-une-restauration }

Le postazioni non si fidano del server sulla parola. Ciascuna replica il **registro di
trasparenza delle chiavi** e conserva l'ultima testa firmata che ha verificato. Ripristinare un
backup significa presentare un registro più corto di quello che queste postazioni hanno già
visto.

| Cosa succede | Dettaglio |
| --- | --- |
| Rilevamento | Ogni postazione che ha sincronizzato dopo la data del backup constata che il registro si è accorciato e lo segna come **sospetto**. |
| Effetto su queste postazioni | «Registre suspect : partage suspendu» (*Registro sospetto: condivisione sospesa*). Niente più nuovi armadietti condivisi, nuove assegnazioni di ruolo né nuovi involucri di chiave. La lettura e la scrittura negli armadietti esistenti continuano. |
| Durata | **Definitiva.** Un registro sospetto non torna integro da solo, e nessun comando né alcuna schermata permette oggi di uscirne. |
| Postazioni non interessate | Una postazione che non ha sincronizzato dopo il backup, o una postazione nuova che si unisce in seguito, non rileva nulla. |
| Dati persi | Le operazioni ricevute dopo il backup mancano sul server. Secondo il protocollo, ogni postazione rinvia le proprie operazioni pubblicate che il server ha perso: il recupero dipende dalle postazioni ancora in servizio, e il progetto non lo descrive come una procedura di ripristino collaudata. |

Anche il backup più recente fa scattare l'avviso non appena una postazione ha sincronizzato
dopo di esso. Inoltre, il server non rileva da sé che il suo `records.log` è stato troncato o
sostituito da una versione più vecchia: solo le postazioni lo vedono.

!!! warning "Limitazione"
    L'uscita dallo stato «registro sospetto» non è implementata. La specifica prevede una
    decisione esplicita dell'amministratore (cambio di server, o nuova chiave del server
    fissata) ma nessuno strumento la attua. Dopo un ripristino, le postazioni interessate
    restano con la condivisione sospesa.

## Raccomandazioni { #recommandations }

- **Eviti di dover ripristinare.** Collochi la directory dei dati su uno storage ridondante
  (RAID, volume replicato) e sorvegli lo spazio su disco: è la protezione principale, perché
  `hirzlad` non si replica.
- **Esegua comunque i backup**, a freddo, a intervalli regolari e prima di ogni aggiornamento:
  un backup resta l'unico ricorso in caso di perdita totale del disco.
- **Prima di ripristinare**, valuti la conseguenza: le postazioni che hanno sincronizzato nel
  frattempo segneranno il registro come sospetto, senza ritorno. Se il server originale è solo
  indisponibile, preferisca ripararlo.
- **Dopo un ripristino**, avvisi tutti i membri: spieghi l'avviso «Registre suspect», chieda
  loro di sincronizzare, e censisca le postazioni coinvolte. Annoti il ripristino (data del
  backup, data di rimessa in servizio) perché l'avviso possa essere ricondotto a un atto noto
  e non a un attacco.
- **Verifichi il registro di audit ripristinato** con i punti di controllo conservati: è
  anch'esso più corto, e un `--known-checkpoint` successivo al backup verrà rifiutato, come
  previsto.
- Se lo stato sospetto blocca il lavoro di squadra, l'unica via d'uscita oggi è installare un
  nuovo server. Una cassaforte già collegata a un server non può unirsi a un altro: ogni membro
  crea una nuova cassaforte collegata al nuovo server
  ([Più casseforti](../utiliser/plusieurs-coffres.md)), poi gli armadietti condivisi vengono
  ricreati, ricondivisi e i loro segreti reinseriti. L'esportazione cifrata non si applica
  ancora agli armadietti condivisi. Questa migrazione è onerosa: basta da sola a giustificare
  che si evitino i ripristini.

Veda anche [Quarantena, congelamento, registro sospetto](../equipe/alertes.md) per ciò che
vedono i membri, e [Modello di minaccia e limiti](../securite/modele-de-menace.md).
