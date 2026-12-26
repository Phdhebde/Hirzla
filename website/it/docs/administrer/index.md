---
title: Amministrare hirzlad, panoramica
description: Cosa fa e cosa non fa hirzlad, il server cieco self-hosted del gestore di password Hirzla, e i requisiti Linux per installarlo.
---

# Amministrare `hirzlad`: panoramica

`hirzlad` è il server della modalità Server di Hirzla, un gestore di password post-quantistico
self-hosted (ospitato in proprio). Inoltra e ordina operazioni già cifrate dalle postazioni,
tiene il registro delle chiavi pubbliche e un registro di audit firmato. È **cieco**: non
riceve, non conserva e non registra alcun segreto in chiaro né alcuna chiave in grado di
decifrarne uno.

Questa sezione si rivolge all'amministratore del server. Descrive la versione pubblicata 2.4.0;
ciò che esiste solo sul ramo di sviluppo è segnalato.

## Cosa fa `hirzlad` { #ce-que-fait-hirzlad }

| Funzione | Dettaglio |
| --- | --- |
| Sincronizzazione | Riceve, ordina e ridistribuisce le operazioni cifrate e firmate degli armadietti condivisi. L'armadietto personale di ogni postazione non viene mai sincronizzato. |
| Rubrica e registro di trasparenza | Tiene le chiavi pubbliche dei membri e dei loro dispositivi in un registro a sola aggiunta, di cui le postazioni verificano ogni testa firmata. |
| Posta tra postazioni | Trasporta le richieste di approvazione tra proprietari e i pacchetti di registrazione di un nuovo dispositivo, sigillati end-to-end. |
| Registro di audit | Scrive un registro concatenato e firmato delle connessioni, delle operazioni accettate e degli atti di amministrazione ([Registro di audit](audit.md)). |
| Sigillo a quorum | Protegge la propria chiave radice suddividendola tra depositari; si avvia sempre sigillato ([Sigillo](sceau.md)). |
| Limiti e quote | Limita le connessioni, la dimensione dei frame e il volume conservato per armadietto ([Limiti](limites.md)). |

## Cosa `hirzlad` non fa { #ce-que-hirzlad-ne-fait-pas }

| Cosa non fa | Conseguenza per Lei |
| --- | --- |
| Leggere un segreto | Nessuna chiave di armadietto gli arriva. Un server completamente compromesso non dissigilla nulla. |
| Aprire una connessione in uscita | Nessuna telemetria, nessuna verifica online, nessuna risoluzione dei nomi. Funziona in rete isolata (air gap). |
| Leggere un file di configurazione | Tutto passa per le opzioni della riga di comando. Non viene letta alcuna variabile d'ambiente. |
| Scegliere una porta predefinita | `--listen` e `--admin-listen` sono obbligatorie. |
| Generare certificati TLS | I certificati e le autorità in formato PEM li fornisce Lei ([Installare](installer.md)). |
| Creare il proprio utente di sistema o un'unità systemd | Non viene fornito alcuno script né alcuna unità. La pagina [Installare](installer.md) ne dà un esempio. |
| Disattivare o eliminare un account | Nessun comando lo consente ([Account](comptes.md)). |
| Esportare il registro verso un SIEM in continuo | L'esportazione avviene offline con `hirzla-audit-verify` ([Registro di audit](audit.md)). |
| Replicarsi | Un solo nodo, senza alta disponibilità ([Limiti](limites.md)). |
| Aggiornarsi | Il binario lo sostituisce Lei ([Aggiornamento](mise-a-jour.md)). |

## Schema di distribuzione { #schema-de-deploiement }

`hirzlad` è in ascolto su due porte TCP distinte, entrambe in TLS 1.3 con uno scambio di chiavi
ibrido (`SecP384r1MLKEM1024`, classico e post-quantistico):

| Chi si connette | Porta | Opzione | Autenticazione |
| --- | --- | --- | --- |
| Postazioni dei membri (applicazione, riga di comando, estensione tramite il nucleo) | Porta dei dispositivi | `--listen IP:PORT` | Certificato del server emesso dall'autorità del Suo sito; ogni dispositivo dimostra poi la propria chiave |
| Amministratori e depositari (`hirzlad admin`) | Porta di amministrazione | `--admin-listen IP:PORT` | Certificato del server, più un **certificato client** obbligatorio emesso da `--admin-client-ca` |

```text
 Postazioni dei membri                      Postazione di amministrazione
 (Windows, macOS, Linux)                    (hirzlad admin)
        |                                          |
        | TLS 1.3 ibrido                           | TLS 1.3 ibrido
        |                                          | + certificato client
        v                                          v
 +--------------------------------------------------------------+
 |  porta dei dispositivi         porta di amministrazione      |
 |  --listen 192.0.2.10:7443      --admin-listen 10.0.0.10:7444 |
 |                                                              |
 |                          hirzlad                             |
 |                                                              |
 |  directory dei dati (--data):                                |
 |  hirzlad.seal, records.log, audit/server.log, hirzlad.lock   |
 +--------------------------------------------------------------+
                nessuna connessione in uscita
```

Gli indirizzi di questo schema sono esempi. La postazione usa la porta 7443 quando il link
`hirzla://HÔTE` non ne indica una; scegliere 7443 per `--listen` evita quindi di scriverla nel
link di invito.

## Requisiti { #prerequis }

| Elemento | Requisito |
| --- | --- |
| Sistema | Linux x86-64 con la libreria C glibc. Il binario è compilato su Ubuntu 22.04 e collegato dinamicamente alla glibc: preveda una distribuzione almeno altrettanto recente. La versione minima esatta non è documentata. |
| File | `hirzlad-<version>-linux-x86_64.tar.gz`, dalla [pagina delle versioni](https://github.com/Phdhebde/Hirzla/releases/latest), [verificato](../securite/verifier.md). |
| Memoria RAM | Da dimensionare in base al volume conservato: al dissigillo, `hirzlad` rilegge tutto il proprio stato in memoria, compresi i frammenti dei file allegati. La quota è di 4 GiB di operazioni e 1 GiB di frammenti per armadietto ([Limiti](limites.md)). |
| Disco | Il volume dei dati, più altrettanto per la riscrittura periodica del registro (`records.log.tmp`, poi ridenominazione): calcoli circa il doppio della dimensione di `records.log`. |
| Rete | Un indirizzo IP raggiungibile dalle postazioni, un altro (o un'interfaccia dedicata) per l'amministrazione. Le opzioni di ascolto accettano solo **indirizzi IP letterali**. |
| Certificati | Un'autorità di certificazione per la porta dei dispositivi, una per l'amministrazione, in formato PEM ([Installare](installer.md)). |
| Depositari | Più persone di fiducia per custodire le parti del sigillo ([Sigillo](sceau.md)). |
| Accesso in uscita | Nessuno. |

!!! warning "Limitazione"
    Il server non ha un monitoraggio dedicato: niente metriche, niente sonda di stato, niente
    registro operativo. Le sue sole uscite sono due righe sullo standard error all'avvio,
    `hirzlad admin etat` e il registro di audit.

## Pagine di questa sezione { #pages-de-cette-partie }

1. [Installare e inizializzare `hirzlad`](installer.md)
2. [Sigillo, depositari e dissigillo](sceau.md)
3. [Account e inviti](comptes.md)
4. [Registro di audit e SIEM](audit.md)
5. [Backup e ripristino](sauvegarde.md)
6. [Aggiornare `hirzlad`](mise-a-jour.md)
7. [Limiti, quote e conservazione](limites.md)
8. [Riferimento dei comandi](reference.md)

Per il funzionamento lato membri, veda [Unirsi a un server](../equipe/index.md) e
[Server cieco e trasparenza delle chiavi](../securite/serveur-aveugle.md).
