---
title: Limiti, quote e conservazione
description: Limiti di connessione, quote per armadietto, conservazione delle operazioni tardive e limiti noti di hirzlad, server del gestore di password Hirzla.
---

# Limiti, quote e conservazione

Questa pagina riunisce i limiti che `hirzlad` applica, quelli che può regolare, la durata di
conservazione dei dati e i limiti noti della versione 2.4.0.

## Limiti di connessione regolabili { #bornes-de-connexion-reglables }

Queste opzioni di `hirzlad serve` esistono dalla versione 1.0.0 (ADR 0051). Un valore nullo,
fuori dai limiti o non intero, un limite per sorgente superiore al totale, un'opzione
sconosciuta o ripetuta arrestano l'avvio con il codice 2, prima di qualsiasi lettura di chiavi.

| Opzione | Porta | Predefinito | Valori ammessi |
| --- | --- | --- | --- |
| `--max-connections N` | Dispositivi, connessioni simultanee | 1.024 | da 1 a 65.536 |
| `--max-per-source N` | Dispositivi, per sorgente (indirizzo IPv4 o prefisso IPv6 /64) | 32 | da 1 a 65.536, al massimo il totale |
| `--auth-timeout SECONDES` | Dispositivi, tempo per autenticarsi | 60 | da 10 a 3.600 |
| `--admin-max-connections N` | Amministrazione, connessioni simultanee | 16 | da 1 a 65.536 |
| `--admin-max-per-source N` | Amministrazione, per sorgente | 4 | da 1 a 65.536, al massimo il totale |

Un sito in cui molte postazioni escono dallo stesso indirizzo (traduzione degli indirizzi, NAT)
alza `--max-per-source`. `hirzlad` crea un thread per connessione: alzi anche i limiti di
descrittori e di task del sistema (`LimitNOFILE`, `TasksMax` con systemd) se aumenta
`--max-connections`. I limiti applicati vengono mostrati all'avvio (`bounds: …`).

## Limiti fissi { #bornes-fixes }

| Limite | Valore | Da |
| --- | --- | --- |
| Handshake TLS | 10 secondi | 1.0.0 |
| Connessione inattiva | Chiusa dopo 15 minuti | 1.0.0 |
| Pausa dopo un'accettazione fallita | Progressiva, da 50 ms a 1 secondo | 1.0.0 |
| Frame prima dell'autenticazione (porta dei dispositivi) | 64 KiB; oltre, la connessione viene chiusa prima della lettura | 2.2.0 |
| Frame sulla porta di amministrazione | 128 KiB | 2.2.0 |
| Frame dopo l'autenticazione | 16 MiB | 1.0.0 |
| Decodifica di un frame ricevuto da un dispositivo | Al massimo 2^19 elementi CBOR | 2.2.0 |
| Parte del sigillo, file di chiave di membro, certificato della CA del link | 64 KiB ciascuno | 1.0.0 |

## Quote per armadietto { #quotas-par-casier }

Non regolabili. Oltre, la postazione riceve il rifiuto «quota superata» (codice 8).

| Quota | Valore | Da |
| --- | --- | --- |
| Operazioni nel registro di un armadietto | 1.000.000 | 1.0.0 |
| Byte di operazioni nel registro di un armadietto | 4 GiB | 1.0.0 |
| Frammenti dei file allegati, conteggiati a parte | 1 GiB per armadietto e 4 GiB per tutto il server; oltre, l'invio di un file allegato viene rifiutato, le scritture di segreti continuano | 2.4.0 (4 GiB per armadietto, senza totale, nella 2.2.0 e nella 2.3.0) |
| Posta delle approvazioni tra proprietari | 256 pacchetti per dispositivo destinatario, conservati al massimo 30 giorni | 1.0.0 |

Tutto lo stato, compresi i frammenti dei file allegati, viene riletto in memoria al dissigillo:
la memoria RAM si dimensiona in base al volume effettivamente conservato, limitato da queste
quote.

## Conservazione ed eliminazione { #retention-et-purge }

| Dato | Durata | Impostazione |
| --- | --- | --- |
| Operazioni tardive (scritte da un membro o da un dispositivo già rimosso) | Corpo conservato 30 giorni, poi non più servito e cancellato alla riscrittura successiva del registro | `--late-retention-days`: da 8 a 365 giorni, scritto solo in cifre (ADR 0047, ADR 0058) |
| Corpi delle operazioni sfoltite dopo una compattazione stabile | Cancellati dalla riscrittura completa del registro, al dissigillo e non appena ci sono 64 MiB da eliminare | Nessuna (ADR 0040) |
| Dispositivo inattivo | Non più atteso da una compattazione dopo 90 giorni senza connessione | Nessuna |
| Pacchetti di registrazione di un nuovo dispositivo | 10 minuti; 8 KiB per pacchetto, 256 in totale | Nessuna |

Scelga `--late-retention-days` **più lungo del più lungo periodo di quarantena** impostato nei
Suoi armadietti (7 giorni per impostazione predefinita). Il server non può leggere questo
periodo, sigillato negli armadietti. La durata applicata viene mostrata all'avvio
(`late operations kept N days`), ma non in `hirzlad admin etat`.

La riscrittura del registro passa per un file temporaneo: preveda circa il doppio della
dimensione di `records.log` sul disco.

## Limiti noti { #limites-connues }

!!! warning "Limitazione"
    **Arresto su `SIGTERM` senza evento.** `hirzlad` non intercetta né `SIGTERM` né `SIGINT`:
    si arresta immediatamente. Le scritture già confermate non vanno perse, ma nessun evento di
    arresto viene iscritto nel registro di audit (ADR 0093, punto 5, da decidere).
    `hirzlad admin arreter` arresta in modo ordinato.

!!! warning "Limitazione"
    **Frammenti dei file allegati mai cancellati.** I frammenti di un file allegato rimosso da
    un segreto restano sul server; solo la quota di 1 GiB per armadietto ne limita la crescita
    (ADR 0093, punto 4, da decidere). Sorvegli la dimensione della directory dei dati.

!!! warning "Limitazione"
    **Né replica né alta disponibilità.** `hirzlad` funziona su un solo nodo. Un guasto rende
    la sincronizzazione indisponibile fino al riavvio e al dissigillo; le postazioni continuano
    a lavorare sulla loro copia locale. La replica su tre nodi è specificata (ADR 0029) ma non
    implementata.

!!! warning "Limitazione"
    **Sigillo su HSM o TPM non implementato.** Esiste solo il sigillo a quorum di depositari.
    Le varianti PKCS#11 e TPM esistono solo come interfaccia, senza opzioni per sceglierle
    (ADR 0028).

!!! warning "Limitazione"
    **I registri di audit chiusi non vengono mai eliminati.** Dalla versione 2.4.0,
    `audit/server.log` cambia file oltre 64 MiB, ma il server non elimina mai un file chiuso. Li
    archivi fuori dal server e sorvegli lo spazio su disco ([Registro di audit](audit.md)). Non
    tronchi mai un registro a mano: la catena verrebbe spezzata.

!!! warning "Limitazione"
    **Nessuna gestione degli account dopo la creazione.** Nessun comando elenca, disattiva o
    elimina un account ([Account e inviti](comptes.md)).

!!! warning "Limitazione"
    **Nessun monitoraggio né esportazione continua.** Niente metriche, niente sonda di stato;
    il registro di audit si esporta a lotti con `hirzla-audit-verify`, senza invio syslog su TLS
    ([Registro di audit](audit.md)).

!!! warning "Limitazione"
    **Ripristino rilevato senza via d'uscita implementata.** Ripristinare un backup fa segnare
    il registro come sospetto dalle postazioni che hanno visto uno stato più recente, senza
    procedura di uscita ([Backup e ripristino](sauvegarde.md)).

!!! warning "Limitazione"
    **Solo indirizzi IP.** `--listen`, `--admin-listen` e `hirzlad admin --serveur` non
    accettano nomi host: `hirzlad` non effettua alcuna risoluzione dei nomi.

## Vedere anche { #voir-aussi }

- [ADR 0051, limiti di connessione](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0051-bornes-de-connexion-de-hirzlad.md) (in francese)
- [ADR 0093, quote, frame, lock e arresto](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0093-quotas-des-morceaux-trames-et-arret-de-hirzlad.md) (in francese)
- [ADR 0058, conservazione delle operazioni tardive](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0058-retention-des-operations-tardives-configurable.md) (in francese)
