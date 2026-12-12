---
title: "Dove conservare le password in sicurezza"
h1: "Dove conservare le password in sicurezza?"
description: "Browser, taccuino, file, gestore di password online o locale: i rischi di ogni modo di conservare le password, i backup e il recupero."
answer: "La soluzione più sicura è un gestore di password che cifra i Suoi segreti sul dispositivo con una chiave derivata da una password principale robusta, affiancato da un backup della cassaforte e da un mezzo di recupero. Un taccuino custodito a casa è meglio del riutilizzo; un file di testo o un’e-mail non vanno bene."
datePublished: 2026-12-12
dateModified: 2026-12-12
order: 2
translationOf: ou-stocker-ses-mots-de-passe
productLinks:
  - href: "/it/gestore-di-password-offline/"
    label: "Una cassaforte locale che funziona offline"
  - href: "/it/sicurezza/"
    label: "Come Hirzla protegge i Suoi segreti"
  - href: "/it/gestore-di-password-open-source/"
    label: "Hirzla, gestore di password open source"
related:
  - it/scegliere-un-gestore-di-password
  - it/creare-una-password-principale
  - it/dopo-una-violazione-di-password
sources:
  - label: "CNIL, Les conseils de la CNIL pour un bon mot de passe (in francese)"
    href: "https://www.cnil.fr/fr/les-conseils-de-la-cnil-pour-un-bon-mot-de-passe"
  - label: "ANSSI, Recommandations relatives à l’authentification multifacteur et aux mots de passe (2021) (in francese)"
    href: "https://messervices.cyber.gouv.fr/guides/recommandations-relatives-lauthentification-multifacteur-et-aux-mots-de-passe"
  - label: "Cybermalveillance.gouv.fr, Pourquoi et comment bien gérer ses mots de passe ? (in francese)"
    href: "https://www.cybermalveillance.gouv.fr/tous-nos-contenus/bonnes-pratiques/mots-de-passe"
  - label: "RFC 9106, Argon2 Memory-Hard Function for Password Hashing"
    href: "https://www.rfc-editor.org/rfc/rfc9106"
---

## Che cosa deve garantire una buona conservazione

Un buon sistema di conservazione delle password protegge da due rischi opposti: la **fuga** (qualcun altro legge le Sue password) e la **perdita** (Lei non riesce più a leggerle). Un metodo che teme solo uno dei due non è sufficiente.

In concreto, un buon metodo:

- cifra le password in modo che una copia rubata sia inutilizzabile;
- non dipende da un solo dispositivo o da un solo file senza backup;
- Le permette di avere una password diversa per ogni servizio, il che presuppone di non doverle ricordare;
- resta pratico nell’uso quotidiano, altrimenti finirà per aggirarlo.

## Le opzioni più diffuse e i loro rischi

Ogni modo di conservare le password ha un profilo di rischio diverso. La tabella qui sotto le mette a confronto; le sezioni seguenti le descrivono nel dettaglio.

| Metodo | Fuga se il dispositivo o il supporto viene rubato | Fuga a distanza (malware, attacco informatico) | Perdita | Password uniche possibili |
| --- | --- | --- | --- | --- |
| Solo memoria | Nessuna | Bassa | Dimenticanze frequenti | No, in pratica |
| Taccuino di carta | Alta se il taccuino viene trovato | Nessuna | Smarrimento, incendio | Sì |
| File di testo o foglio di calcolo | Alta | Alta | Secondo i backup | Sì |
| E-mail o note del telefono | Alta | Alta (account online) | Bassa | Sì |
| Browser | Secondo la cifratura e la sessione | Media | Bassa se sincronizzato | Sì |
| Gestore online | Bassa (cifrato) | Dipende dal fornitore e dalla Sua password principale | Bassa | Sì |
| Gestore locale | Bassa (cifrato) | Dipende dalla Sua postazione e dalla Sua password principale | Secondo i Suoi backup | Sì |

Nessuna riga è a zero ovunque. La differenza la fa ciò che aggiunge intorno: una password principale robusta, dei backup, un mezzo di recupero.

## Ricordare a memoria

La sola memoria non subisce fughe, ma non regge la quantità. Nessuno ricorda cinquanta password lunghe e diverse; si finisce per riutilizzare la stessa con qualche variante, e a quel punto una sola violazione espone tutti gli account. Riservi la memoria a uno o due segreti: la password principale del Suo gestore e, eventualmente, quella della Sua sessione.

## Il taccuino di carta

Un taccuino custodito a casa resiste a tutti gli attacchi a distanza, il che non è poco. I suoi punti deboli sono fisici: si perde, si legge da sopra la spalla, non ha backup e si aggiorna male quando cambia una password. La CNIL (l’autorità francese per la protezione dei dati) ricorda che i foglietti adesivi tipo post-it non sono un mezzo sicuro. Un taccuino è meglio di una password riutilizzata ovunque; non sostituisce un gestore, soprattutto in ufficio.

## Il file di testo, il foglio di calcolo, l’e-mail

Un file `password.txt`, un foglio di calcolo o un’e-mail a sé stessi sono le opzioni peggiori. Non sono cifrati, o lo sono in modo debole, finiscono nei backup, nelle cartelle sincronizzate e nella casella di posta, e un malware li cerca per primi. La CNIL sconsiglia esplicitamente i file di testo, il telefono e la posta elettronica per questo uso. Se ne ha uno, lo importi in un gestore, poi lo elimini e svuoti il cestino.

## Il browser

Il gestore integrato nel browser è molto meglio del riutilizzo, e ha il vantaggio di essere già lì. I suoi limiti:

- la protezione dipende spesso dalla Sua sessione: chiunque usi la Sua sessione aperta può visualizzare le password salvate, a volte senza ulteriori richieste;
- gestisce solo i siti web, non gli accessi SSH, le chiavi del Wi-Fi o le note riservate;
- la condivisione con altre persone è limitata;
- è legato a un produttore di browser e, spesso, a un account online.

La CNIL sconsiglia di tenere le password nel browser di un computer condiviso.

## Il gestore di password

Un gestore di password conserva i Suoi segreti in un database cifrato, aperto da un’unica password principale. È ciò che raccomandano l’ANSSI (l’agenzia nazionale francese per la cybersicurezza) e Cybermalveillance.gouv.fr. Ne esistono due famiglie.

**Online.** Il database cifrato si trova presso il fornitore e sui Suoi dispositivi. La sincronizzazione è semplice e l’accesso è possibile ovunque. Lei si affida al fornitore perché cifri correttamente sul dispositivo, protegga la sua infrastruttura e duri nel tempo.

**Locale.** Il database è un file sulla Sua postazione. Nessun terzo ne detiene una copia e nulla passa dalla rete. In cambio, il backup e la sincronizzazione sono a Suo carico.

In entrambi i casi, la sicurezza di una copia rubata del database dipende dalla Sua password principale e dalla funzione che ne deriva la chiave. Una funzione come [Argon2id](/it/glossario/#argon2id) (RFC 9106) rende ogni tentativo costoso in memoria e in tempo, il che rallenta enormemente un attacco per tentativi successivi. Non salva però una password principale troppo corta: veda [creare una password principale robusta](/it/guide/creare-una-password-principale/).

Per scegliere tra le due famiglie e tra gli strumenti, veda [come scegliere un gestore di password](/it/guide/scegliere-un-gestore-di-password/).

## Fare il backup della cassaforte

Un gestore locale senza backup trasforma un guasto del disco nella perdita di tutte le Sue password. La regola è semplice: almeno una copia della cassaforte su un altro supporto, idealmente una seconda fuori casa.

- **Copi il file della cassaforte** con i Suoi backup abituali: disco esterno, backup di sistema, archiviazione online. È cifrato, quindi una copia è leggibile solo con la password principale o con il mezzo di recupero.
- **Verifichi il ripristino** almeno una volta: apra la copia su un’altra postazione o in un’altra cartella.
- **Rifaccia la copia** dopo modifiche importanti, oppure la automatizzi.

Un backup cifrato su un archivio online non annulla il vantaggio della cassaforte locale: il fornitore detiene una copia illeggibile, ma non detiene la Sua password principale.

## Prevedere la dimenticanza: il kit di recupero

Il backup protegge il file, non la password principale. Se un gestore è ben progettato, nessuno può reimpostare questa password al posto Suo: deve quindi prevedere Lei stesso una via d’uscita.

La più robusta è un [kit di recupero](/it/glossario/#kit-de-recouvrement) in frammenti: una chiave di emergenza suddivisa in più frammenti affidati a persone di fiducia, di cui un numero prestabilito basta a riaprire la cassaforte. Con 2 frammenti necessari su 3, la perdita di un frammento non La blocca, e nessun detentore può aprire la Sua cassaforte da solo. Questa tecnica si basa sulla [condivisione del segreto di Shamir](/it/glossario/#shamir).

In mancanza di meglio, annoti la password principale su carta e la custodisca in un luogo sicuro separato dai Suoi dispositivi (cassaforte, busta sigillata presso una persona cara). È meno flessibile di un kit in frammenti, ma molto meglio di nessuna via d’uscita.

## Che cosa fa Hirzla

Hirzla è un gestore locale: la Sua cassaforte è un file cifrato, `coffre.hirzla`, sulla Sua postazione, e l’applicazione non apre alcuna connessione di rete in modalità Self. Funziona [interamente offline](/it/gestore-di-password-offline/).

- La password principale è derivata con Argon2id, con almeno 64 MiB di memoria e parametri calibrati sulla Sua postazione. I segreti sono cifrati in AES-256-GCM.
- La cassaforte si salva come qualsiasi altro file. Non esiste un backup automatico verso un servizio del fornitore, perché non esiste un servizio del fornitore.
- Il kit di recupero suddivide una chiave di emergenza in 2-16 frammenti, con la soglia che sceglie Lei. I frammenti sono file da consegnare su supporti offline.
- Per ritrovare i Suoi segreti su più postazioni, la modalità Server sincronizza gli armadietti tramite un server ospitato dalla Sua organizzazione, senza che questo possa leggerli. In modalità Self non c’è sincronizzazione automatica.
- Le applicazioni mobili sono in sviluppo, non ancora pubblicate: oggi Hirzla non conserva le Sue password sul telefono.

La documentazione descrive [il backup della cassaforte e la creazione di un kit di recupero](https://docs.hirzla.fr/it/utiliser/recouvrement/), e [l’importazione da un browser, da KeePass o da un file CSV](https://docs.hirzla.fr/it/utiliser/importer/). La pagina [sicurezza di Hirzla](/it/sicurezza/) descrive nel dettaglio la cifratura e i suoi limiti.

## In sintesi

- Un gestore di password, con una password principale lunga e unica, è l’opzione migliore per la maggior parte delle persone.
- Un taccuino a casa è accettabile in mancanza di meglio; un file di testo, un foglio di calcolo o un’e-mail non lo sono.
- Faccia il backup della cassaforte su un altro supporto e verifichi il ripristino.
- Preveda la dimenticanza della password principale con un kit di recupero o una copia su carta custodita a parte.
- Se un servizio su cui aveva un account ha subito una violazione, veda [che cosa fare dopo una violazione di password](/it/guide/dopo-una-violazione-di-password/).
