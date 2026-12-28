---
title: Modello di minaccia e limiti
description: "Modello di minaccia del gestore di password Hirzla: risorse, attaccanti, ciò che è protetto e ciò che non lo è (postazione compromessa, SSD, revoca)."
---

# Modello di minaccia e limiti

Questa pagina indica da chi e da che cosa Hirzla 2.4.0 protegge i Suoi segreti, e soprattutto
da che cosa non li protegge. Il punto di partenza è pessimista: il disco, la rete, il server e un
singolo amministratore sono considerati ostili, e il traffico di oggi si presume registrato per
essere decifrato in futuro da un computer quantistico.

Il documento di riferimento è
[`docs/modele-de-menace.md`](https://github.com/Phdhebde/Hirzla/blob/main/docs/modele-de-menace.md)
(in francese), integrato dal
[traguardo di sicurezza](https://github.com/Phdhebde/Hirzla/blob/main/docs/cible-de-securite.md)
(in francese). Questi due documenti risalgono al 2026-11-15 e sono in ritardo rispetto al codice
su alcuni punti (sblocco hardware, congelamento, approvazioni e quarantena sono stati rilasciati
nel frattempo). Questa pagina riflette la versione 2.4.0.

## Ciò che è protetto (le risorse) { #ce-qui-est-protege-les-actifs }

- I segreti, i loro metadati (titoli, indirizzi, nomi degli armadietti) e la loro cronologia.
- Le chiavi: chiave del dispositivo, chiave di membro, chiavi dei dispositivi, chiavi di
  armadietto, chiavi del server, chiave dell'editore.
- I frammenti del kit di recupero e del sigillo del server.
- Il registro di audit e il registro di trasparenza.
- Le assegnazioni di ruolo e l'elenco dei dispositivi di ogni membro.
- Lo stato della modalità Server sulla postazione (chiave del server fissata, operazioni non
  inviate).
- La catena di distribuzione: binari, manifesto dei client, pacchetti di aggiornamento.

## Gli attaccanti considerati { #les-attaquants-consideres }

| Attaccante | Capacità | Contromisura principale |
| --- | --- | --- |
| Intercettazione di rete, con futura capacità quantistica | Registrare il traffico, decifrarlo in seguito | Cifratura ibrida end-to-end (ML-KEM-1024 + P-384), TLS 1.3 ibrido |
| Server compromesso, o ripristinato da un backup | Leggere e modificare tutto ciò che il server conserva; far dimenticare una revoca | Server cieco, operazioni firmate, registro di trasparenza replicato dalle postazioni |
| Amministratore del server malintenzionato | Assegnarsi un ruolo, sostituire una chiave pubblica | Assegnazioni firmate da un proprietario, chiave del server fissata, avviso al membro |
| Ladro di una postazione spenta | Copiare la cassaforte a freddo | Cassaforte sigillata, Argon2id; revoca del solo dispositivo interessato |
| Malware senza diritti di amministratore | Parlare al nucleo, sostituire un client | Canale locale autenticato, manifesto dei client firmato, nucleo irrobustito |
| Sito di phishing | Ottenere una compilazione | Compilazione sull'origine esatta, decisa dal nucleo |
| Membro o dispositivo rimosso | Continuare a leggere o scrivere | Rinnovo della chiave dell'armadietto, quarantena delle scritture concorrenti alla rimozione |
| Proprietario di armadietto malintenzionato | Rimuovere gli altri proprietari | Quorum per rimuovere un proprietario più anziano |
| Attaccante della catena di approvvigionamento | Distribuire un binario o un aggiornamento manomessi | Dipendenze fissate, `cargo deny`, manifesto e pacchetti firmati in modo ibrido, provenienza Sigstore |
| Autore di un file manomesso (KeePass, CSV, esportazione, cassaforte, frammento) | Mandare in crash o esaurire il nucleo | Decodificatori rigorosi e limitati, 17 obiettivi di fuzzing |
| Ladro di frammenti | Aprire una cassaforte o dissigillare il server | Soglia `t` di Shamir, frammenti firmati e verificati, tentativi rallentati |

## Ciò che Hirzla garantisce { #ce-que-hirzla-garantit }

- **Riservatezza rispetto al server e alla rete**, anche di fronte a un avversario quantistico
  per il contenuto dei segreti.
- **Integrità e autenticità** delle operazioni e delle assegnazioni di ruolo: un'operazione non
  firmata da un dispositivo ammesso viene rifiutata.
- **Rilevamento di una chiave sostituita** dal server, una volta ricevuto il registro di
  trasparenza.
- **Cassaforte copiata a freddo**: serve la password principale (Argon2id) o un altro metodo di
  sblocco registrato.
- **Client non firmato rifiutato** dal nucleo in una versione pubblicata.
- **Aggiornamenti offline firmati**, senza ritorno a una versione precedente per questa via.
- **Input malformati limitati** prima di qualsiasi calcolo oneroso.

## Ciò da cui Hirzla non protegge { #ce-que-hirzla-ne-protege-pas }

### La postazione compromessa mentre la cassaforte è aperta { #le-poste-compromis-pendant-que-le-coffre-est-ouvert }

Un attaccante con diritti di amministratore sulla postazione, o un malware attivo nella Sua
sessione mentre la cassaforte è aperta, legge ciò che legge Lei. Un software del Suo account può
anche avviare e pilotare un vero client firmato. L'isolamento del nucleo e il blocco automatico
riducono la finestra, senza chiuderla.

### Una password principale debole { #un-mot-de-passe-maitre-faible }

Al di fuori della cassaforte legata alla postazione (solo macOS), una cassaforte copiata è
protetta solo da Argon2id e dalla robustezza della Sua password. Anche una chiave FIDO2
registrata apre una copia della cassaforte su un'altra macchina, con la chiave fisica e il suo
PIN.

### Windows Hello e Touch ID { #windows-hello-et-touch-id }

Questi due metodi si basano su RSA e P-256, senza variante post-quantistica. Sono disattivati
per impostazione predefinita e richiedono un'accettazione esplicita del rischio. Veda
[Crittografia post-quantistica](cryptographie.md#ce-qui-nest-pas-post-quantique).

### La cancellazione fisica { #leffacement-physique }

Su un SSD o su un file system con journaling, la cancellazione fisica di un file non è
garantita. Eliminare una cassaforte dal dispositivo rimuove l'accesso tramite l'applicazione, ma
non sovrascrive il file. L'eliminazione definitiva cancella le chiavi dei dati (cancellazione
crittografica), senza garanzie sulle copie che il supporto conserva.

### La memoria { #la-memoire }

La memoria del nucleo non è bloccata su macOS, su Windows, e su Linux senza
`LimitMEMLOCK=infinity`. Durante un'importazione KeePass, i buffer interni di due librerie di
analisi (`flate2`, `quick-xml`) non vengono cancellati. La vista web dell'applicazione conserva
il segreto visualizzato finché è sullo schermo.

### Ciò che è già stato letto { #ce-qui-a-deja-ete-lu }

Un membro o un dispositivo rimosso conserva ciò che ha già letto o copiato. Una versione scritta
nel momento stesso della sua rimozione può restargli leggibile. Dopo una revoca, cambi le
password sensibili: l'applicazione elenca i segreti interessati.

### Il dispositivo revocato offline { #lappareil-revoque-hors-ligne }

La cancellazione di un dispositivo revocato (2.1.0) è **cooperativa**: il dispositivo cancella i
propri armadietti condivisi alla connessione successiva, dopo aver verificato la revoca firmata
dalla chiave di membro. Un dispositivo che resta offline, o un client modificato, non la applica.
La rimozione di un membro da un armadietto non cancella ancora questo armadietto dai suoi
dispositivi.

### La fiducia al primo contatto { #la-confiance-au-premier-contact }

Prima che la postazione abbia ricevuto la prima testa del registro di trasparenza, un server
malintenzionato può sostituire una chiave: solo un confronto dell'impronta fuori banda (a voce,
per telefono) lo rileva. Confronti l'impronta del server al collegamento, e quella di un membro
prima di affidargli un armadietto sensibile. Neanche una postazione nuova rileva un server
ripristinato da un backup.

### Il ritorno indietro di una cassaforte locale { #le-retour-en-arriere-dun-coffre-local }

Sostituire il file della cassaforte con una copia più vecchia non viene rilevato offline: non si
usa alcun contatore hardware. In modalità Server, la sincronizzazione lo rivela.

### I metadati visti dal server { #les-metadonnees-vues-par-le-serveur }

Identificativi degli armadietti e dei membri, dimensioni (con padding), orari di connessione,
grafo delle operazioni, conferme di compattazione, data dell'ultima autenticazione con
precisione al giorno. Veda [Server cieco](serveur-aveugle.md).

### I proprietari di armadietto { #les-proprietaires-de-casier }

Un proprietario anziano malintenzionato che agisce per primo ha la meglio. Con due proprietari e
il quorum predefinito di 2, il più recente non può rimuovere il più anziano.

### Un dispositivo di certificazione rubato e sbloccato { #un-appareil-de-certification-vole-et-deverrouille }

Può certificare dispositivi pirata a nome del membro. Ciò viene **rilevato** (avviso «appareil
inconnu inscrit à votre nom», *dispositivo sconosciuto registrato a Suo nome*), non impedito.
Revochi il dispositivo pirata.

### La catena di distribuzione { #la-chaine-de-livraison }

- La chiave dell'editore firma i manifesti dei client nella pipeline di integrazione di GitHub,
  dove è custodita come segreto (rischio accettato,
  [ADR 0073](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0073-signature-des-manifestes-dans-la-ci.md),
  in francese).
- Nessuna verifica online: un certificato o una chiave revocati restano accettati fino
  all'aggiornamento successivo.
- La ricerca delle nuove versioni dell'applicazione desktop
  ([ADR 0094](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0094-mise-a-jour-depuis-une-source-configuree.md),
  in francese) è disattivata per impostazione predefinita. Quando la attiva l'utente, il criterio
  dell'organizzazione o il file di amministrazione della postazione, si fida solo di un avviso di
  versione firmato con la chiave dell'editore e verifica l'impronta SHA-384 del programma di
  installazione prima di avviarlo. Una fonte interrotta o dirottata può trattenere i nuovi avvisi,
  ma non falsificarne uno: viene segnalata come «muta» dopo 30 giorni senza risposta o alla
  scadenza dell'avviso.
- Chi può scrivere nella directory di installazione può reinstallare una versione completa più
  vecchia. I programmi di installazione (MSI, deb, rpm, pkg) non impediscono un ritorno a una
  versione precedente.

### Esche e altre funzioni annunciate non implementate { #leurres-et-autres-fonctions-annoncees-non-codees }

!!! warning "Non ancora disponibile"
    Specificato ma non ancora implementato: le **credenziali esca** (trappole per i ladri),
    annunciate da `docs/architecture.md`, non esistono; è riservato solo un tipo di evento di
    audit, che non viene mai emesso. Allo stesso modo, l'approvazione di un dispositivo prima del
    dissigillo (ADR 0084, accettato) e l'allocatore bloccato (ADR 0060, proposto) non hanno alcun
    codice.

### Il resto { #le-reste }

- **Negazione del servizio**: limitata da quote e tempi massimi, senza garanzia di resistenza.
- **Canali laterali fisici** (emanazioni, consumo): fuori perimetro; il codice confronta i
  segreti a tempo costante.
- **Dipendenze senza audit pubblicato**: `argon2` e `vsss-rs`. SQLite, scritto in C, legge il
  file della cassaforte, che può provenire da terzi.
- **Applicazioni mobili**: escluse dai file pubblicati. Su iOS, il nucleo viene eseguito nel
  processo dell'applicazione (nessun isolamento per processo).

!!! note "In sviluppo"
    Escluse dai file pubblicati: applicazioni Android e iOS. Non sono coperte da questa pagina.

## Ipotesi d'uso { #hypotheses-dusage }

Queste protezioni reggono se:

- il sistema della postazione non è compromesso a livello di amministratore mentre la cassaforte
  è aperta;
- la directory degli eseguibili è scrivibile solo dall'amministratore;
- sceglie una password principale robusta;
- i depositari del kit o del sigillo custodiscono i propri frammenti separatamente e offline;
- le impronte vengono confrontate fuori banda prima della prima condivisione sensibile.

Veda anche [Quarantena, congelamento, registro sospetto](../equipe/alertes.md) e
[I Suoi dispositivi](../equipe/appareils.md).
