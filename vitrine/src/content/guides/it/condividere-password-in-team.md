---
title: "Condividere le password in team"
h1: "Come condividere le password in team senza esporle?"
description: "Condividere le password in team senza e-mail né fogli di calcolo: cifratura end-to-end, privilegio minimo, ruoli, revoca, rotazione, registro."
answer: "Per condividere le password in team senza esporle, usi uno strumento che le cifra end-to-end per ogni persona autorizzata, con ruoli, revoca e registro di audit, mai un’e-mail, una chat o un foglio di calcolo. Quando una persona lascia il team, cambi sui servizi interessati le password che ha potuto leggere."
datePublished: 2026-12-12
dateModified: 2026-12-12
order: 5
translationOf: partager-des-mots-de-passe-en-equipe
productLinks:
  - href: "/it/server/"
    label: "La modalità Server: un server cieco self-hosted"
  - href: "/it/aziende/"
    label: "Hirzla per i team e le aziende"
  - href: "/it/sicurezza/"
    label: "Modello di sicurezza di Hirzla"
related:
  - it/scegliere-un-gestore-di-password
  - it/raccomandazioni-anssi-cnil
  - it/dopo-una-violazione-di-password
sources:
  - label: "ANSSI, Recommandations relatives à l’authentification multifacteur et aux mots de passe (2021) (in francese)"
    href: "https://messervices.cyber.gouv.fr/guides/recommandations-relatives-lauthentification-multifacteur-et-aux-mots-de-passe"
  - label: "Cybermalveillance.gouv.fr, Pourquoi et comment bien gérer ses mots de passe ? (in francese)"
    href: "https://www.cybermalveillance.gouv.fr/tous-nos-contenus/bonnes-pratiques/mots-de-passe"
  - label: "RFC 9162, Certificate Transparency Version 2.0 (albero di Merkle)"
    href: "https://www.rfc-editor.org/rfc/rfc9162"
  - label: "Hirzla, Ruoli e diritti (docs/roles.md) (in francese)"
    href: "https://github.com/Phdhebde/Hirzla/blob/main/docs/roles.md"
  - label: "Hirzla, Registro di trasparenza delle chiavi (docs/transparence.md) (in francese)"
    href: "https://github.com/Phdhebde/Hirzla/blob/main/docs/transparence.md"
---

## Perché la condivisione è un punto debole

La condivisione delle password è spesso l’anello più debole di un team, perché avviene in fretta con lo strumento più a portata di mano. Un accesso al router, all’account di un fornitore o a una console di amministrazione finisce in un’e-mail, in un messaggio istantaneo o in un foglio di calcolo, e ci resta per anni.

Molti accessi, però, non possono essere individuali: account unico di un servizio, apparato di rete, account di emergenza. Le guide per il grande pubblico ripetono «non condivida mai le Sue password»; è giusto per i Suoi account personali. Per gli account comuni, la questione è condividere **senza esporre**.

## Che cosa non fare

I canali ordinari lasciano copie in chiaro, fuori da qualsiasi controllo. La tabella riassume i più comuni.

| Canale | Perché è rischioso |
| --- | --- |
| E-mail | Copie presso il mittente, il destinatario, i server di posta e i backup; inoltri possibili; nessuna revoca |
| Messaggistica istantanea | Cronologia conservata e sincronizzata su più dispositivi, a volte presso il fornitore; ricerca facile |
| Foglio di calcolo o documento condiviso | Un unico file che contiene tutto, spesso condiviso con molte persone, senza traccia di chi ha letto che cosa |
| Post-it, lavagna | Leggibile da tutti i visitatori, fotografato per sbaglio |
| Password dettata al telefono, poi annotata | Copia non controllata presso il destinatario |

Anche se cifrato, un file inviato per e-mail con la sua password nello stesso messaggio non protegge nulla. E in tutti questi casi è impossibile revocare l’accesso di una persona: conserva la sua copia.

## I principi di una condivisione sicura

Una condivisione sicura si basa su cinque principi, validi qualunque sia lo strumento.

### Cifratura end-to-end

La password deve essere cifrata sulla postazione di chi la condivide e decifrata solo sulla postazione di chi ne ha diritto. Il server o il servizio che trasporta i dati non deve mai poterla leggere. È ciò che si chiama [cifratura end-to-end](/it/glossario/#chiffrement-de-bout-en-bout): un fornitore di hosting compromesso consegna allora soltanto dati illeggibili.

### Privilegio minimo

Ogni persona deve accedere solo alle password di cui ha bisogno. In pratica, si raggruppano i segreti per perimetro (rete, contabilità, produzione) e si dà accesso al gruppo, invece di mettere tutto in un’unica cassaforte comune.

### Ruoli distinti

Leggere una password, modificarla, condividerla con altri e gestire gli accessi sono quattro diritti diversi. Una persona che deve usare un accesso non ha bisogno di poterlo dare a qualcun altro. Un revisore può aver bisogno di sapere chi ha avuto accesso a che cosa senza vedere alcun segreto.

### Revoca e rotazione

Deve essere possibile revocare l’accesso di una persona in qualsiasi momento, e la revoca deve impedire la lettura dei segreti **futuri**. Ma nulla può cancellare ciò che ha già letto: chi ha potuto leggere una password ha potuto copiarla. L’unica protezione reale dopo un’uscita dal team è la **rotazione**: cambiare su ogni servizio la password che la persona conosceva.

### Un registro di audit

Un [registro di audit](/it/glossario/#journal-d-audit) indica chi ha aggiunto, modificato, condiviso o rimosso che cosa, e quando. Deve essere protetto contro modifiche a posteriori e non deve contenere alcun valore di segreto, altrimenti diventa esso stesso una fuga di dati.

## Come lo fa Hirzla: la modalità Server

Hirzla condivide le password per **armadietti** in modalità Server, con un server `hirzlad` ospitato dalla Sua organizzazione. Un armadietto è un gruppo di segreti che hanno gli stessi membri. La condivisione non passa da alcun servizio del fornitore.

### Un server cieco

Il server `hirzlad` non riceve, non conserva e non registra alcun segreto in chiaro né alcuna chiave in grado di decifrarne uno. Archivia e ridistribuisce blocchi cifrati e firmati. Ogni postazione conserva una copia completa dei propri armadietti e funziona offline; le modifiche vengono unite alla riconnessione, senza conflitti da risolvere a mano. Il server non apre alcuna connessione in uscita. Vede invece dei metadati: identificativi, dimensioni, orari di connessione, sequenza delle operazioni, ma nessun contenuto né nome di armadietto. Veda [il server cieco](/it/glossario/#serveur-aveugle).

### I diritti sono chiavi

In Hirzla, dare accesso a un armadietto significa cifrare la chiave di quell’armadietto per i dispositivi della persona. Il diritto di lettura non è una riga in un database che il server potrebbe modificare: senza la chiave non si legge. Il server non può quindi né attribuirsi un diritto né concederne uno. L’amministratore del server gestisce gli account e non ha accesso ad alcun armadietto.

Quando si aggiunge un membro, Hirzla Le fa confrontare a voce l’**impronta** della sua chiave, per assicurarsi che stia cifrando davvero per la persona giusta e non per una chiave sostituita.

### I ruoli di un armadietto

Cinque ruoli coprono le esigenze più comuni:

| Ruolo | Leggere | Scrivere | Condividere | Gestire i ruoli |
| --- | --- | --- | --- | --- |
| Proprietario | Sì | Sì | Sì | Sì |
| Gestore | Sì | Sì | Sì | No |
| Editor | Sì | Sì | No | No |
| Lettore | Sì | No | No | No |
| Revisore | No | No | No | No (vede il registro dell’armadietto, senza valori) |

Condividere significa assegnare i ruoli di editor, lettore o auditor; solo un proprietario nomina un proprietario o un gestore. Per condividere un solo segreto, lo si colloca in un armadietto dedicato: chi ha la chiave di un armadietto legge tutti i suoi segreti.

### Decisioni a più persone: il quorum

Alcune decisioni non possono essere prese da una sola persona. Un proprietario rimuove da solo un proprietario nominato dopo di lui; rimuovere o declassare un proprietario **con maggiore anzianità**, o cambiare la regola stessa, richiede l’approvazione firmata di più proprietari: un [quorum](/it/glossario/#quorum) di 2 per impostazione predefinita, configurabile per armadietto da 2 a 16. Con due proprietari e il quorum predefinito, il più recente non può rimuovere il più anziano: occorre nominarne un terzo.

### La quarantena

Una modifica scritta da un membro o da un dispositivo già rimosso può essere legittima (scritta offline prima della rimozione) oppure no. Hirzla non decide da solo: la modifica va in [quarantena](/it/glossario/#quarantaine), non viene né applicata né diffusa, e un proprietario la accetta o la rifiuta. Senza decisione entro il termine dell’armadietto, 7 giorni per impostazione predefinita, viene rifiutata.

### Il registro di trasparenza delle chiavi

In un sistema end-to-end, il server distribuisce le chiavi pubbliche; se ne sostituisse una, potrebbe intercettare la condivisione successiva. Hirzla si protegge con un [registro di trasparenza](/it/glossario/#registre-de-transparence) a sola aggiunta, costruito come albero di Merkle secondo la RFC 9162. Ogni postazione lo replica e lo verifica da sé, avvolge una chiave di armadietto solo per una chiave iscritta nel registro, e avvisa se un dispositivo sconosciuto viene iscritto a nome del suo membro. Una sostituzione di chiave o viste divergenti presentate a due postazioni diventano rilevabili.

### Revoca e registro di audit

Rimuovere un membro fa ruotare la chiave dell’armadietto: i segreti vengono sigillati di nuovo con una nuova chiave che la persona rimossa non riceve. Un dispositivo smarrito può essere revocato da solo, senza toccare gli altri dispositivi del suo proprietario. Il server tiene un registro di audit concatenato e firmato, esportabile verso il Suo strumento di monitoraggio, che non contiene alcun valore di segreto.

## I limiti da conoscere

Nessuno strumento di condivisione può riprendersi ciò che è già stato letto. Ecco che cosa Hirzla non fa, o non fa ancora:

- **Una persona rimossa conserva ciò che ha già letto.** La rotazione della chiave dell’armadietto protegge i valori futuri, non quelli che ha visto o copiato. Dopo una rimozione, cambi sui servizi interessati le password che ha potuto leggere.
- **La condivisione richiede un server.** Senza `hirzlad`, può soltanto consegnare a un collega una copia cifrata di un armadietto, puntuale e non sincronizzata, la cui password va trasmessa tramite un altro canale. Una copia consegnata non si può riprendere.
- **Il server lo gestisce Lei.** `hirzlad` funziona su Linux x86-64; la sua installazione, i suoi certificati e la custodia delle parti del suo sigillo sono a Suo carico.
- **Nessuna applicazione mobile pubblicata né interfaccia web.** I membri del team usano l’applicazione desktop (Windows, macOS con chip Apple, Linux), l’estensione o la riga di comando.
- **Nessun audit esterno indipendente pubblicato a oggi.** Hirzla è progettato secondo le raccomandazioni dell’ANSSI (l’agenzia nazionale francese per la cybersicurezza). Né certificato né qualificato a oggi.

## Da dove cominciare

Cominci col censire gli accessi condivisi del Suo team e i luoghi in cui sono sparsi (e-mail, fogli di calcolo, chat), poi li raggruppi per perimetro e decida chi deve leggere, modificare e amministrare ciascuno di essi. Una volta spostati i segreti in uno strumento adatto, cambi quelli che sono circolati in chiaro: vanno considerati esposti.

Per Hirzla, la pagina [modalità Server](/it/server/) presenta l’architettura, la pagina [Hirzla per le aziende](/it/aziende/) gli usi in team, e la documentazione descrive [la condivisione di un armadietto](https://docs.hirzla.fr/it/equipe/casiers-partages/) e [l’installazione del server](https://docs.hirzla.fr/it/administrer/). Le guide [raccomandazioni dell’ANSSI e della CNIL](/it/guide/raccomandazioni-anssi-cnil/) e [che cosa fare dopo una violazione di password](/it/guide/dopo-una-violazione-di-password/) completano questa.
