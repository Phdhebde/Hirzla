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

!!! danger "2.3.0: esegua un backup della directory dei dati prima dell'aggiornamento"
    `hirzlad` 2.3.0 porta la directory dei dati alla **versione 6** non appena viene registrato
    un armadietto dei criteri dell'organizzazione (`hirzlad admin casier-de-politique`). Una
    directory creata da `init` nella 2.3.0 è alla versione 6 fin dall'inizio.

    Questo passaggio è **senza ritorno**: un `hirzlad` 2.2.0 o precedente **rifiuta** poi questa
    directory, e nessun comando la riporta alla versione 5. L'unico modo per tornare indietro è
    ripristinare il backup. Esegua quindi un backup a freddo della directory dei dati **prima**
    di installare la 2.3.0 ([Backup](sauvegarde.md)).

    Prima di impostare la regola 11 (chiave `source_maj`) in un criterio dell'organizzazione,
    aggiorni `hirzla-audit-verify` e tutte le postazioni: una postazione 2.2.0 o precedente
    rifiuta di aprire una cassaforte il cui criterio contiene questa regola.

## In quale ordine { #dans-quel-ordre }

Il protocollo di sincronizzazione resta alla versione 1 dalla versione 1.0.0 (la 2.3.0 vi
apporta solo aggiunte compatibili): una postazione e un server di versioni diverse continuano a
capirsi. Alcune funzioni richiedono tuttavia un server
aggiornato. **Quando le note di rilascio chiedono di aggiornare il server, lo faccia prima delle
postazioni.**

| Versione | Indicazione per il server |
| --- | --- |
| 2.1.0 | **Aggiorni il server.** Avvisa un dispositivo revocato, che cancella allora la propria cassaforte alla connessione successiva. Un server precedente continua a rifiutare il dispositivo senza fargli cancellare nulla. |
| 2.2.0 | **Aggiorni il server.** Correzioni dei limiti sulle risorse emerse da una revisione interna (quota dei frammenti dei file allegati, dimensione dei frame prima dell'autenticazione, lock della directory dei dati, coda limitata degli eventi di amministrazione). |
| 2.3.0 | **Esegua un backup della directory dei dati prima dell'aggiornamento** (passaggio alla versione 6, senza ritorno, vedere sopra). Aggiorni `hirzla-audit-verify` insieme al server. Aggiorni tutte le postazioni prima di impostare la regola 11 (chiave `source_maj`) in un criterio dell'organizzazione: una postazione 2.2.0 o precedente rifiuta di aprire una cassaforte il cui criterio la contiene. |
| 2.4.0 | **Aggiorni `hirzla-audit-verify` insieme al server**: uno strumento precedente rifiuta un registro che contiene gli eventi 4 o 46. Il registro di audit cambia file oltre 64 MiB: adatti gli script che leggono solo `server.log` e archivi i file chiusi, che il server non elimina mai. La quota dei file allegati passa a 1 GiB per armadietto e 4 GiB per tutto il server. |

Legga le note di ogni versione sulla
[pagina delle versioni](https://github.com/Phdhebde/Hirzla/releases/latest) prima di aggiornare.

## Aggiornare `hirzla-audit-verify` contemporaneamente { #mettre-a-jour-hirzla-audit-verify-en-meme-temps }

L'archivio del server contiene anche `hirzla-audit-verify`. Installi sempre i due insieme, sul
server e sulla postazione che verifica il registro di audit: una versione più vecchia dello
strumento rifiuta un registro che contiene un tipo di evento che non conosce
(`version ou type d'événement inconnu`).

- La versione 2.2.0 aggiunge l'evento 45 (`admin_events_dropped`): uno strumento precedente
  rifiuta il registro non appena questo evento vi compare.
- La versione 2.3.0 aggiunge gli eventi 26 (`account_kind_set`) e 27 (`org_policy_changed`):
  aggiorni lo strumento prima di registrare un armadietto dei criteri, assegnare un tipo a un
  account o pubblicare un criterio. Accetta anche così com'è il file di
  `hirzlad admin point-de-controle` passato a `--known-checkpoint`.
- La versione 2.4.0 aggiunge gli eventi 4 (`authentication_failures_grouped`) e 46
  (`admin_login_failures_grouped`): uno strumento precedente rifiuta un registro che li contiene.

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
   Imposti la regola 11 (chiave `source_maj`) nel criterio dell'organizzazione solo quando
   tutte le postazioni hanno la 2.3.0 o successiva.

## Tornare alla versione precedente { #revenir-a-la-version-precedente }

Fino alla versione 2.2.0, la directory dei dati resta alla versione 5: rimettere l'eseguibile
precedente è sufficiente. Con la 2.3.0 resta vero finché non è registrato alcun armadietto dei
criteri. Una volta che la directory è alla versione 6, un `hirzlad` 2.2.0 o precedente la
rifiuta: solo il backup eseguito prima dell'aggiornamento permette di tornare indietro, e un
ripristino ha conseguenze per le postazioni ([Backup e ripristino](sauvegarde.md)).

Le postazioni in versione 2.2.0 o precedente rifiutano anche i link di invito versione 2,
prodotti non appena è registrato un armadietto dei criteri; `hirzlad invitation --v1` produce
ancora un link versione 1 ([Account e inviti](comptes.md)).
