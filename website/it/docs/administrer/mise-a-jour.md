---
title: Aggiornare hirzlad
description: "Aggiornare hirzlad, server self-hosted del gestore di password Hirzla: ordine tra server e postazioni, hirzla-audit-verify, versione dei dati."
---

# Aggiornare `hirzlad`

Questa pagina descrive l'aggiornamento del server `hirzlad` e dello strumento
`hirzla-audit-verify`, e l'ordine da seguire tra il server e le postazioni.

`hirzlad` non si aggiorna da solo: non effettua alcuna connessione in uscita e non figura nei
pacchetti di aggiornamento offline delle postazioni (`.hirzla-maj`). Il binario lo sostituisce
Lei.

## In quale ordine { #dans-quel-ordre }

Il protocollo di sincronizzazione non è cambiato dalla versione 1.0.0: una postazione e un
server di versioni diverse continuano a capirsi. Alcune funzioni richiedono tuttavia un server
aggiornato. **Quando le note di rilascio chiedono di aggiornare il server, lo faccia prima delle
postazioni.**

| Versione | Indicazione per il server |
| --- | --- |
| 2.1.0 | **Aggiorni il server.** Avvisa un dispositivo revocato, che cancella allora la propria cassaforte alla connessione successiva. Un server precedente continua a rifiutare il dispositivo senza fargli cancellare nulla. |
| 2.2.0 | **Aggiorni il server.** Correzioni dei limiti sulle risorse emerse da una revisione interna (quota dei frammenti dei file allegati, dimensione dei frame prima dell'autenticazione, lock della directory dei dati, coda limitata degli eventi di amministrazione). |

Legga le note di ogni versione sulla
[pagina delle versioni](https://github.com/Phdhebde/Hirzla/releases/latest) prima di aggiornare.

## Aggiornare `hirzla-audit-verify` contemporaneamente { #mettre-a-jour-hirzla-audit-verify-en-meme-temps }

L'archivio del server contiene anche `hirzla-audit-verify`. Installi sempre i due insieme, sul
server e sulla postazione che verifica il registro di audit: una versione più vecchia dello
strumento rifiuta un registro che contiene un tipo di evento che non conosce
(`version ou type d'événement inconnu`).

- La versione 2.2.0 aggiunge l'evento 45 (`admin_events_dropped`): uno strumento precedente
  rifiuta il registro non appena questo evento vi compare.
- La prossima versione aggiunge gli eventi 26 e 27.

## Procedura { #procedure }

1. Legga le note di rilascio.
2. Scarichi e verifichi il nuovo archivio ([Installare](installer.md)).
3. Avvisi i depositari: occorrerà dissigillare il server dopo il riavvio.
4. Arresti il server: `hirzlad admin arreter $ADM` (o `systemctl stop hirzlad`).
5. Esegua un backup a freddo della directory dei dati ([Backup](sauvegarde.md)).
6. Sostituisca i due eseguibili:

    ```sh
    sudo install -m 0755 hirzlad-<version>-linux-x86_64/hirzlad \
        hirzlad-<version>-linux-x86_64/hirzla-audit-verify /opt/hirzlad/
    /opt/hirzlad/hirzlad --version
    ```

7. Riavvii il server, poi lo faccia dissigillare ([Sigillo](sceau.md)).
8. Verifichi lo stato con `hirzlad admin etat`, poi il registro di audit con la nuova versione
   di `hirzla-audit-verify`.
9. Aggiorni poi le postazioni ([Aggiornamento delle postazioni](../installer/mise-a-jour.md)).

## Tornare alla versione precedente { #revenir-a-la-version-precedente }

Fino alla versione 2.2.0, la directory dei dati resta alla versione 5: rimettere l'eseguibile
precedente è sufficiente. Il backup eseguito al passaggio 5 resta il ricorso se la directory ha
cambiato versione, ma un ripristino ha conseguenze per le postazioni
([Backup e ripristino](sauvegarde.md)).

## Prossima versione: directory dei dati alla versione 6 { #prochaine-version-repertoire-de-donnees-en-version-6 }

!!! info "Prossima versione"
    Disponibile sul ramo di sviluppo, non ancora in una versione pubblicata (2.2.0).

!!! danger "Modifica irreversibile"
    La prossima versione porta la directory dei dati alla **versione 6** alla prima
    registrazione che lo richiede: la registrazione dell'armadietto dei criteri
    dell'organizzazione (`hirzlad admin casier-de-politique`). Una directory creata da `init`
    con questa versione è alla versione 6 fin dall'inizio. Un `hirzlad` 2.2.0 o precedente
    **rifiuta** poi questa directory, e nessun comando la riporta alla versione 5.

    Prima di registrare l'armadietto dei criteri, esegua un backup a freddo e si assicuri che
    non tornerà a una versione precedente. Le postazioni in versione 2.2.0 o precedente
    rifiutano anche i link di invito versione 2; `hirzlad invitation --v1` produce ancora un
    link versione 1 ([Account e inviti](comptes.md)).
