---
title: "Come scegliere un gestore di password"
h1: "Come scegliere un gestore di password?"
description: "I criteri che contano nella scelta di un gestore di password: codice aperto, locale o cloud, sincronizzazione, condivisione, audit, piattaforme, prezzo."
answer: "Scelga un gestore di password in base alla Sua minaccia e al Suo uso: dove sono conservati i segreti, chi detiene le chiavi, su quali dispositivi Le servono, se li condivide con altri e se il codice e gli audit sono pubblici. Nessuno strumento vince su tutti i criteri: quello giusto è quello i cui limiti non La ostacolano."
datePublished: 2026-12-12
dateModified: 2026-12-12
order: 1
translationOf: choisir-un-gestionnaire-de-mots-de-passe
productLinks:
  - href: "/it/gestore-di-password-open-source/"
    label: "Hirzla, gestore di password open source"
  - href: "/it/confronto/"
    label: "Confronto tra gestori di password"
  - href: "/it/gestore-di-password-offline/"
    label: "Una cassaforte che funziona offline"
  - href: "/it/server/"
    label: "La modalità Server self-hosted"
related:
  - it/dove-conservare-le-password
  - it/creare-una-password-principale
  - it/condividere-password-in-team
sources:
  - label: "ANSSI, Recommandations relatives à l’authentification multifacteur et aux mots de passe (2021) (in francese)"
    href: "https://messervices.cyber.gouv.fr/guides/recommandations-relatives-lauthentification-multifacteur-et-aux-mots-de-passe"
  - label: "CNIL, Mots de passe : recommandations pour maîtriser sa sécurité (2022) (in francese)"
    href: "https://www.cnil.fr/fr/mots-de-passe-une-nouvelle-recommandation-pour-maitriser-sa-securite"
  - label: "Cybermalveillance.gouv.fr, Pourquoi et comment bien gérer ses mots de passe ? (in francese)"
    href: "https://www.cybermalveillance.gouv.fr/tous-nos-contenus/bonnes-pratiques/mots-de-passe"
  - label: "NIST SP 800-63B, Digital Identity Guidelines: Authentication"
    href: "https://pages.nist.gov/800-63-4/sp800-63b.html"
---

## Perché usare un gestore di password?

Un gestore di password permette di avere una password lunga, casuale e diversa per ogni servizio senza doverla ricordare. È l’unico modo realistico per non riutilizzare mai una password, e il riutilizzo è proprio ciò che trasforma la violazione di un sito nella compromissione di tutti i Suoi account.

L’ANSSI (l’agenzia nazionale francese per la cybersicurezza) raccomanda esplicitamente di «utilizzare una cassaforte per password» nelle sue raccomandazioni sull’autenticazione. Anche Cybermalveillance.gouv.fr, il servizio pubblico francese di assistenza alle vittime di attacchi informatici, lo consiglia, invece di annotare le password o di tenerle in un file non protetto. Il NIST, nella pubblicazione SP 800-63B, chiede ai siti di accettare i gestori di password e l’incolla.

La domanda non è quindi «serve un gestore?», ma «quale, e per quale uso?».

## Partire dal proprio modello di minaccia

Il gestore giusto dipende da ciò da cui vuole proteggersi. Prima di confrontare le funzioni, risponda a quattro domande:

1. **Chi potrebbe volere le Sue password?** Un ladro occasionale, un malware sulla Sua postazione, un aggressore che prende di mira la Sua azienda, un fornitore di hosting che venisse compromesso.
2. **Dove deve usarle?** Un solo computer, più computer, un telefono, una postazione senza accesso a Internet.
3. **Con chi le condivide?** Nessuno, la Sua famiglia, un team, dei fornitori esterni.
4. **Che cosa sarebbe più grave?** Una fuga (qualcuno legge i Suoi segreti) o una perdita (Lei non può più accedervi).

Una persona sola su un computer non ha le stesse esigenze di un team operativo che condivide accessi di amministrazione. I criteri che seguono pesano in modo diverso secondo le Sue risposte.

## Locale o cloud: dove sono i Suoi segreti?

È il primo criterio, perché stabilisce chi detiene una copia dei Suoi dati cifrati. Esistono tre grandi architetture:

| Architettura | Dove si trova il database cifrato | Vantaggio | Punto di attenzione |
| --- | --- | --- | --- |
| Locale | Un file sulla Sua postazione | Nessun terzo ne detiene una copia; funziona senza rete | Backup e sincronizzazione a Suo carico |
| Servizio online (cloud) | Presso il fornitore, e in cache sui Suoi dispositivi | Sincronizzazione e accesso ovunque, senza sforzo | Dipende dal fornitore e dalla sua infrastruttura |
| Self-hosted | Su un server della Sua organizzazione | Sincronizzazione e condivisione senza terzi esterni | Un server da installare e gestire |

In tutti e tre i casi, un buon gestore cifra i segreti **sul dispositivo** prima di qualsiasi invio, con una chiave derivata dalla Sua password principale: è la [cifratura end-to-end](/it/glossario/#chiffrement-de-bout-en-bout). Lo verifichi nella documentazione tecnica, non solo nella pagina iniziale. Un servizio in grado di «reimpostare» la Sua password principale e di restituirLe i dati detiene, in un modo o nell’altro, ciò che serve per decifrarli.

## Sincronizzazione e dispositivi

La sincronizzazione è spesso il criterio che decide nella pratica. Si ponga tre domande:

- **Quali piattaforme?** Windows, macOS, Linux, Android, iOS. Verifichi le versioni minime e, per macOS, i processori supportati.
- **Come avviene la sincronizzazione?** Tramite il servizio del fornitore, tramite un Suo server, oppure copiando un file (cartella sincronizzata, chiavetta USB).
- **Che cosa succede offline?** Un buon gestore conserva una copia locale utilizzabile senza rete e unisce le modifiche al ritorno della connessione.

## Estensione del browser e compilazione

L’estensione del browser evita di copiare e incollare le password, ma è anche una superficie di attacco. Osservi come decide di compilare un campo:

- **Compilazione su richiesta o automatica?** La compilazione automatica al caricamento della pagina è più comoda ma più esposta: una pagina trappola o un campo invisibile può ricevere una password senza che Lei se ne accorga.
- **Corrispondenza dell’indirizzo.** Un’estensione che verifica l’origine esatta (host e `https`) protegge meglio dal phishing di una corrispondenza approssimativa sul nome di dominio.
- **Distribuzione.** Un’estensione pubblicata negli store dei browser si installa e si aggiorna facilmente; un’installazione manuale richiede più passaggi.

## Condivisione

Se deve condividere delle password, il gestore deve permetterlo senza esporre i segreti in chiaro. Verifichi che la condivisione resti cifrata end-to-end, che esistano dei ruoli (sola lettura, scrittura, amministrazione), che sia possibile revocare un accesso e che un registro indichi chi ha fatto che cosa. La guida [condividere le password in team senza esporle](/it/guide/condividere-password-in-team/) illustra questi principi nel dettaglio.

## Trasparenza: codice aperto e audit

Un gestore di password Le chiede una fiducia totale; la trasparenza permette di verificarla invece di presumerla. Contano tre elementi:

- **Il codice è pubblico?** Un codice sorgente aperto permette a chiunque di verificare la cifratura, l’assenza di telemetria e il comportamento reale del software. Non garantisce l’assenza di vulnerabilità, ma permette di cercarle.
- **Esistono audit esterni pubblicati?** Un audit condotto da una società indipendente, con un rapporto pubblico, è un segnale forte. Guardi la data e il perimetro: un audit di cinque anni fa su un’altra versione dice poco sulla situazione attuale.
- **Gli algoritmi sono standard?** Diffidi di qualsiasi «crittografia proprietaria». Cerchi primitive pubblicate e riconosciute: AES-256-GCM per la cifratura, [Argon2id](/it/glossario/#argon2id) o un equivalente per derivare la chiave dalla password principale.

Osservi anche la catena di distribuzione: checksum pubblicati, programmi di installazione firmati, attestazione di provenienza, distinta base del software (SBOM).

## Prezzo e durata nel tempo

Il prezzo conta meno della durata nel tempo dei Suoi dati. Gratuito, abbonamento o licenza: si chieda soprattutto che cosa succede se il fornitore scompare o cambia le sue condizioni. Può esportare i Suoi segreti in un formato aperto? Il software funziona ancora senza il servizio del fornitore? Un formato documentato e una funzione di importazione ed esportazione sono la Sua assicurazione.

## Recupero in caso di dimenticanza

Un gestore ben progettato non può recuperare la Sua password principale al posto Suo. Deve quindi offrire una via d’uscita che sia Lei a controllare: un kit o una chiave di recupero, idealmente ripartibile tra più persone di fiducia. Verifichi che esista prima di affidargli i Suoi segreti. Veda [creare una password principale robusta](/it/guide/creare-una-password-principale/).

## Lista di controllo

Questa tabella riassume le domande da porre a ogni gestore che sta valutando.

| Criterio | Domanda da porre | Perché |
| --- | --- | --- |
| Cifratura end-to-end | I segreti sono cifrati sul dispositivo prima di qualsiasi invio? | Altrimenti il fornitore di hosting può leggerli |
| Derivazione della password principale | Quale algoritmo (Argon2id, scrypt, PBKDF2) e con quali parametri? | Rallenta i tentativi su una copia rubata |
| Codice sorgente | È pubblico e con licenza libera? | Verificabile da altri oltre al fornitore |
| Audit | È pubblicato un audit esterno recente? | Sguardo indipendente |
| Archiviazione | Locale, cloud o self-hosted? | Chi detiene una copia |
| Offline | Funziona senza rete? | Disponibilità, postazioni isolate |
| Piattaforme | I Suoi sistemi e i Suoi telefoni sono supportati? | Uso quotidiano |
| Estensione | Compilazione su richiesta, sull’origine esatta? | Phishing, pagine trappola |
| Condivisione | Ruoli, revoca, registro? | Lavoro in team |
| Recupero | Quale via d’uscita se dimentica la password principale? | Altrimenti perdita definitiva |
| Importazione ed esportazione | Formati aperti (CSV, KDBX)? | Cambiare strumento un giorno |
| Telemetria | Il software invia dati al fornitore? | Riservatezza |

## Dove si colloca Hirzla

Hirzla è un gestore di password libero (AGPL-3.0) e gratuito per Windows, macOS (chip Apple) e Linux. Soddisfa bene alcuni criteri di questa guida e non ancora altri; ecco le due colonne.

**Che cosa fa Hirzla:**

- Cassaforte locale cifrata, senza account né telemetria, utilizzabile [interamente offline](/it/gestore-di-password-offline/) (modalità Self).
- Sincronizzazione e condivisione tramite un server ospitato da Lei, `hirzlad`, che non può dissigillare alcun segreto ([modalità Server](/it/server/)).
- Password principale derivata con Argon2id (almeno 64 MiB di memoria, calibrato per postazione), cifratura AES-256-GCM, scambi di chiavi ibridi classici e [post-quantistici](/it/post-quantistico/).
- Codice interamente pubblicato, primitive provenienti da librerie sottoposte ad audit, kit di recupero in frammenti, importazione KeePass (KDBX 3.1 e 4) e CSV.
- Estensione per Firefox e Chromium che compila su richiesta, sull’origine esatta.

**Che cosa Hirzla non fa oggi:**

- Le applicazioni mobili Android e iOS sono in sviluppo, non ancora pubblicate.
- L’estensione non è negli store dei browser: si installa a mano.
- Nessuna interfaccia web, nessun servizio ospitato dal fornitore.
- Nessun audit esterno indipendente pubblicato a oggi. Hirzla è progettato secondo le raccomandazioni dell’ANSSI. Né certificato né qualificato a oggi.
- I programmi di installazione non sono firmati Authenticode né Apple: Windows e macOS mostrano un avviso durante l’installazione.

Se Le serve un telefono fin da oggi, Hirzla non risponde ancora alla Sua esigenza. Se cerca una cassaforte locale o self-hosted, senza dipendere da un servizio online, merita di essere confrontato con gli altri. Il [confronto tra gestori di password](/it/confronto/) mette Hirzla a fianco di altri strumenti, e la pagina [Hirzla, gestore open source](/it/gestore-di-password-open-source/) descrive nel dettaglio che cosa contiene.

## E poi?

Una volta scelto lo strumento, restano due decisioni da prendere: dove tenere il database e i suoi backup, e quale password principale scegliere. Le guide [dove conservare le password in sicurezza](/it/guide/dove-conservare-le-password/) e [creare una password principale robusta](/it/guide/creare-una-password-principale/) rispondono a queste domande. Per installare Hirzla, la documentazione descrive [l’installazione su ogni sistema](https://docs.hirzla.fr/it/installer/).
