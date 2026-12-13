---
title: Server cieco e trasparenza delle chiavi
description: "Cosa vede e cosa non vede il server hirzlad di Hirzla: cifratura end-to-end, ruoli legati a chiavi, registro di trasparenza delle chiavi."
---

# Server cieco e trasparenza delle chiavi

Questa pagina spiega che cosa vede il server `hirzlad`, che cosa non vede, e come le postazioni
rilevano un server che barasse. In sintesi: `hirzlad` inoltra operazioni cifrate e firmate sulle
postazioni; non detiene alcuna chiave di armadietto, non può né leggere un segreto né assegnarsi
un diritto, e un registro di trasparenza permette alle postazioni di individuare una chiave
sostituita.

## Che cosa vede `hirzlad`, e che cosa non vede { #ce-que-voit-hirzlad-et-ce-quil-ne-voit-pas }

| Il server vede | Il server non vede |
| --- | --- |
| Gli identificativi (casuali) dei membri, dei dispositivi e degli armadietti | Il contenuto dei segreti, la loro cronologia |
| Le dimensioni delle operazioni, con padding | I titoli, le credenziali, gli indirizzi, le note |
| Gli orari di connessione, la data dell'ultima autenticazione (al giorno) | I nomi degli armadietti |
| Il grafo delle operazioni (che cosa dipende da che cosa), le conferme di compattazione | Le chiavi di armadietto e le chiavi dei dati |
| Il nome visualizzato che ogni membro si è scelto (facoltativo) | La password principale, il kit di recupero |
| Le chiavi **pubbliche** dei membri e dei dispositivi | Le chiavi private |

Ogni record è inoltre sigillato una seconda volta da una chiave di archiviazione del server, a
sua volta protetta dal sigillo (condivisione di Shamir tra depositari, veda
[Sigillo e dissigillo](../administrer/sceau.md)). Un record spostato, riordinato o copiato da un
altro server non si apre. Questa seconda sigillatura non è ciò che protegge i segreti: sono già
cifrati sulla postazione. Il registro di audit del server, invece, è in chiaro per costruzione
(verificabile senza chiave) e non contiene alcun segreto.

Un test del repository simula una **compromissione totale** del server (accesso a tutto ciò che
conserva e alle sue chiavi) e verifica che non dissigilli alcun segreto e non falsifichi alcuna
assegnazione. Un altro test verifica, con `strace`, che `hirzlad` non apra alcuna connessione in
uscita.

## Ruoli legati a chiavi { #des-roles-portes-par-des-cles }

Un diritto non è una riga in un database del server: è una chiave o una firma.

- **Leggere** un armadietto presuppone di detenere un involucro della sua chiave, cifrato in modo
  ibrido (ML-KEM-1024 + P-384) per uno dei Suoi dispositivi.
- **Scrivere** presuppone una firma del dispositivo che le altre postazioni ammettono, in base
  alle assegnazioni già ricevute.
- Le **assegnazioni** sono firmate da un proprietario dell'armadietto. Il server non può
  fabbricarne.
- Esistono sei ruoli: `Owner` (proprietario), `Manager` (gestore), `Editor`, `Reader`,
  `BlindUser` (utente senza divulgazione, per il bastione Hornn) e `Auditor`, assegnati armadietto
  per armadietto. I livelli organizzazione e segreto e i gruppi sono specificati (ADR 0020) e
  compresi dal motore dei diritti, ma nessun client li assegna ancora.

Il nucleo verifica i diritti prima di emettere un'operazione; il server filtra a sua volta, ma
non è la sua decisione a proteggere. Veda
[Armadietti condivisi e ruoli](../equipe/casiers-partages.md).

!!! warning "Limitazione"
    Il criterio dell'organizzazione (tipi di account, regole) è firmato, ma applicato dal nucleo
    della postazione: un client modificato può ignorarlo.

## Il registro di trasparenza delle chiavi { #le-registre-de-transparence-des-cles }

In un sistema cifrato end-to-end, il server distribuisce le chiavi pubbliche. Se ne sostituisse
una, riceverebbe la condivisione successiva. Il registro rende rilevabile questa sostituzione.

### Come funziona { #comment-il-fonctionne }

- `hirzlad` tiene un registro **a sola aggiunta**: chiave di ogni membro, certificato di ogni
  dispositivo, ogni revoca di dispositivo, ogni rimozione di un membro da un armadietto, profilo
  (nome visualizzato) di ogni membro.
- Le voci formano un albero di Merkle (RFC 9162) in SHA-384. Dopo ogni aggiunta, il server firma
  una **testa** (dimensione e radice) con la propria chiave ibrida, fissata dalle postazioni.
- Ogni postazione della modalità Server **replica tutte le voci**, ricalcola da sé la radice e
  conserva l'ultima testa. Verifica che un destinatario sia iscritto, con la chiave corretta,
  prima di incapsulare per lui una chiave di armadietto.

### Che cosa rileva { #ce-quil-detecte }

| Situazione | Che cosa fa la postazione |
| --- | --- |
| Una chiave di membro usurpata, oppure un dispositivo, una revoca o un nome visualizzato iscritti a Suo nome a Sua insaputa | Avviso; l'applicazione propone di revocare il dispositivo sconosciuto |
| Una radice ricalcolata diversa, una dimensione che diminuisce, una voce modificata, una regola del registro violata, una testa di un pari incompatibile | Registro segnato come **sospetto**: nessuna nuova condivisione né nuova assegnazione, fino a una decisione dell'amministratore. Lettura e scrittura continuano |
| Un ritorno indietro del server (ripristino da backup) dopo un riavvio | Registro sospetto |
| Una chiave ricevuta diversa da quella iscritta | Involucro rifiutato, avviso |
| Una revoca annunciata ma trattenuta per più di un'ora | L'armadietto passa in sola lettura (congelamento) |
| Il Suo dispositivo non iscritto entro un'ora | Avviso «inscription retenue» (*iscrizione trattenuta*) |

Un registro sospetto non torna mai integro da solo. Veda
[Quarantena, congelamento, registro sospetto](../equipe/alertes.md).

### Che cosa non rileva { #ce-quil-ne-detecte-pas }

- **Prima della prima testa ricevuta**, la verifica si basa sulla fiducia al primo contatto:
  confronti fuori banda l'impronta del server al collegamento, e quella di un membro prima della
  prima condivisione sensibile.
- Una postazione nuova non rileva un server ripristinato da un backup.
- Il registro non dice che il titolare di una chiave è la persona che Lei crede: lo prova solo
  l'impronta confrontata fuori banda.
- Il registro è uno strumento di rilevamento, non di prevenzione: un dispositivo di
  certificazione rubato e sbloccato può iscrivere un dispositivo pirata; Lei ne viene avvisato.

!!! warning "Limitazione"
    **Scambio di teste tra postazioni: parziale.** La specifica prevede che ogni postazione
    pubblichi periodicamente la propria testa del registro in un'operazione `Checkpoint`, perché
    una biforcazione (due registri diversi mostrati a due postazioni) diventi dimostrabile. In
    2.2.0, il nucleo **verifica** le teste `Checkpoint` che riceve, ma **non ne emette alcuna**.
    Una vista divergente mostrata a lungo a due postazioni che non comunicano tra loro non viene
    quindi rilevata con questo mezzo. Nessun testimone esterno cofirma le teste.

Specifica completa:
[`docs/transparence.md`](https://github.com/Phdhebde/Hirzla/blob/main/docs/transparence.md)
(in francese).

## Quorum, quarantena e congelamento { #quorum-quarantaine-et-gel }

| Meccanismo | In sintesi |
| --- | --- |
| **Quorum** | Un proprietario può rimuovere da solo solo un proprietario più recente. Rimuovere un proprietario più anziano richiede l'approvazione di altri proprietari (2 per impostazione predefinita, da 2 a 16). Le richieste di approvazione passano per il server, sigillate; la persona interessata riceve un pacchetto esca della stessa dimensione, perché il server non possa sapere chi è interessato |
| **Quarantena** | Una scrittura concorrente a una rimozione (scritta «nello stesso momento») viene messa da parte. Un proprietario può accettarla; altrimenti viene rifiutata d'ufficio dopo 7 giorni |
| **Congelamento** | Se una revoca annunciata dal registro non arriva entro un'ora, la postazione sospende le proprie scritture nell'armadietto e non incapsula più chiavi per il membro interessato |

Dettagli: [Approvazioni e quorum](../equipe/accords.md) e
[Quarantena, congelamento, registro sospetto](../equipe/alertes.md).

## Revoca { #revocation }

- **Revocare un dispositivo**: la chiave di membro firma la revoca, la chiave di ogni armadietto
  interessato viene rinnovata, e l'elenco **Vos appareils** (*I Suoi dispositivi*) indica i
  segreti che il dispositivo poteva leggere e che occorre cambiare. Alla connessione successiva,
  il dispositivo revocato verifica la revoca e cancella i propri armadietti condivisi e il proprio
  collegamento. Questa cancellazione è cooperativa: un dispositivo rimasto offline o modificato
  non la applica. Il server non può attivarla senza una revoca firmata dalla chiave di membro.
- **Rimuovere un membro da un armadietto**: la chiave dell'armadietto viene rinnovata e i segreti
  vengono risigillati man mano che si scrive. Ciò che ha già letto resta in suo possesso.

Veda [I Suoi dispositivi: aggiungere, revocare, dispositivo perso](../equipe/appareils.md).
