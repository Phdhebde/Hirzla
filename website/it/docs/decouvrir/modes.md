---
title: Modalità Self e modalità Server
description: Hirzla funziona da solo (modalità Self, offline) o collegato a un server hirzlad self-hosted (modalità Server) per condividere scomparti.
---

# Modalità Self e modalità Server

Hirzla ha due modalità. In **modalità Self**, la Sua cassaforte vive sulla Sua postazione,
senza server né account, e Hirzla non apre alcuna connessione di rete. In **modalità Server**,
la stessa cassaforte è collegata a un server `hirzlad` ospitato dalla Sua organizzazione, che
sincronizza e condivide scomparti senza poterne leggere il contenuto.

L'applicazione, il formato della cassaforte e la cifratura sono gli stessi nelle due modalità.

| | Modalità Self | Modalità Server |
| --- | --- | --- |
| Per chi | Una persona, una postazione isolata | Un team, un'organizzazione, un sito sensibile |
| Dove si trovano i segreti | Nella cassaforte locale della postazione | Nella cassaforte locale di ciascun dispositivo; gli **scomparti condivisi** hanno anche una copia cifrata sul server |
| Scomparto personale | Sulla postazione | Su ciascun dispositivo, mai inviato al server |
| Server | Nessuno | `hirzlad`, ospitato dalla Sua organizzazione (Linux x86-64) |
| Rete | Nessuna | Solo verso il server collegato, durante una sincronizzazione o un'azione di condivisione |
| Condivisione | No | Scomparti condivisi, sei ruoli, approvazioni a più persone |
| Amministrazione | Nessuna | Account, inviti, sigillo del server, registro di audit |

## Modalità Self: una cassaforte per Lei { #mode-self-un-coffre-pour-vous }

Si installa l'applicazione, si sceglie una password principale e la cassaforte diventa un file
cifrato sulla Sua postazione. Non ci sono né account né server. La si salva come qualsiasi
altro file e si prepara un kit di recupero per il giorno in cui la password principale venisse
dimenticata.

È la modalità da scegliere per un uso personale, o su una postazione che non deve comunicare.

[Primi passi](../utiliser/index.md){ .md-button }

## Modalità Server: condividere senza affidare i propri segreti { #mode-serveur-partager-sans-confier-ses-secrets }

La Sua organizzazione ospita un server `hirzlad`. Ogni dispositivo conserva la propria
cassaforte completa e sincronizza **scomparti condivisi** tramite questo server.

![Vista Server di Hirzla: l'elenco degli scomparti condivisi, con il Suo ruolo e lo stato di ciascuno scomparto](/assets/captures/casiers-partages-clair.webp){ .capture .clair width="1600" height="1030" loading="lazy" }
![Vista Server di Hirzla: l'elenco degli scomparti condivisi, con il Suo ruolo e lo stato di ciascuno scomparto](/assets/captures/casiers-partages-sombre.webp){ .capture .sombre width="1600" height="1030" loading="lazy" }

- **Il server è cieco.** Riceve operazioni cifrate e firmate, le archivia e le ridistribuisce.
  Non detiene alcuna chiave in grado di dissigillare un segreto. Vede invece dei metadati:
  dimensioni, date, identificativi dei membri e degli scomparti (vedere
  [Server cieco](../securite/serveur-aveugle.md)).
- **I diritti sono chiavi.** Dare accesso a uno scomparto significa cifrare la chiave dello
  scomparto per quella persona. Il server non può farlo al suo posto.
- **Prima di tutto offline.** Lei legge e modifica i Suoi scomparti senza rete. Le modifiche
  partono alla sincronizzazione successiva (ogni 5 minuti per impostazione predefinita) e
  vengono unite senza schermata di conflitto. Una scrittura concorrente a una revoca di diritti
  finisce in **quarantena**, in attesa della decisione di un proprietario.
- **Tutto viene tracciato.** Il server tiene un registro di audit concatenato e firmato, senza
  alcun valore di segreto, esportabile su file (CEF, JSON) e verificabile offline con
  `hirzla-audit-verify`.

### I ruoli di uno scomparto { #les-roles-dun-casier }

| Ruolo | Leggere | Scrivere | Condividere | Gestire i ruoli |
| --- | --- | --- | --- | --- |
| Proprietario | Sì | Sì | Tutti i ruoli | Sì: modifica, revoca, fissa il quorum |
| Gestore | Sì | Sì | Editor, Lettore, Utente senza divulgazione, Auditor | No, e non revoca nessuno |
| Editor | Sì | Sì | No | No |
| Lettore | Sì | No | No | No |
| Utente senza divulgazione | No | No | No | No |
| Auditor | No | No | No | No |

!!! warning "Limitazione"
    Il ruolo **Utente senza divulgazione** serve solo con il gateway del bastione Hornn, che
    non è ancora integrato. Il ruolo **Auditor** è previsto per consultare il registro dello
    scomparto senza alcun valore, ma nessuna schermata lo mostra ancora.

L'amministratore del server gestisce gli account e gli inviti. Non ha accesso ad alcuno
scomparto e non può concederselo. Vedere [Scomparti condivisi e ruoli](../equipe/casiers-partages.md).

### Più dispositivi per una stessa persona { #plusieurs-appareils-pour-une-meme-personne }

Dalla 2.1.0, un dispositivo in più (una seconda postazione, per esempio) può collegarsi al Suo
account: riceve i Suoi scomparti condivisi, non il Suo scomparto personale, e conserva la
propria password principale. Su una postazione, il dispositivo che si collega passa dalla riga
di comando (`hirzla coffres enroler`); l'approvazione avviene nell'applicazione, **Serveur ›
Ajouter un appareil** (*Server › Aggiungi un dispositivo*). Vedere
[I Suoi dispositivi](../equipe/appareils.md).

## Passare dall'una all'altra { #passer-de-lun-a-lautre }

Una cassaforte in modalità Self si collega a un server dall'applicazione (**Serveur ›
Rejoindre un serveur** (*Server › Collegati a un server*)), con il link di invito fornito
dall'amministratore. I Suoi segreti restano nel Suo scomparto personale, che non viene inviato
al server; gli scomparti condivisi si aggiungono. Vedere
[Collegarsi a un server](../equipe/index.md).

!!! warning "Limitazione"
    Non esiste un'operazione per lasciare un server e tornare alla modalità Self. Per tenere
    separati i due usi, registri una seconda cassaforte sullo stesso dispositivo
    ([Più casseforti](../utiliser/plusieurs-coffres.md)).

!!! info "Prossima versione"
    Disponibile sul ramo di sviluppo, non ancora in una versione pubblicata (2.2.0).
    Tipi di account (interno, fornitore esterno, macchina) e criterio dell'organizzazione
    firmato dai proprietari, solo da riga di comando. Vedere
    [Tipi di account e criterio dell'organizzazione](../equipe/organisation.md).

## Quale scegliere? { #lequel-choisir }

- È da solo, oppure la Sua postazione è isolata: **modalità Self**.
- Deve condividere credenziali con più persone, sapere chi ha accesso a che cosa e
  conservarne traccia: **modalità Server**.
- Ha entrambe le esigenze: una cassaforte di ciascun tipo sullo stesso dispositivo, ognuna con
  la propria password principale.
