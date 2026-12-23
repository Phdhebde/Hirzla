---
title: Che cosa fare dopo una violazione di password
h1: Che cosa fare dopo una violazione di password?
description: I passi da seguire dopo una violazione di password, per Lei e per un team, con le risorse della CNIL e di cybermalveillance.gouv.fr.
answer: Dopo una violazione, cambi prima la password interessata e tutte quelle identiche, cominciando dalla Sua casella di posta, poi attivi l’autenticazione a due fattori e verifichi le sessioni aperte. Resti poi attento ai messaggi fraudolenti che sfruttano i dati rubati.
datePublished: 2026-12-12
dateModified: 2026-12-12
order: 9
translationOf: apres-une-fuite-de-mots-de-passe
productLinks:
  - href: /it/generatore-di-password/
    label: Generare una nuova password robusta
  - href: /it/aziende/
    label: Hirzla per i team e le aziende
  - href: /it/server/
    label: Revoca, rotazione delle chiavi e registro di audit con il server
related:
  - it/totp-e-passkey
  - it/condividere-password-in-team
  - it/raccomandazioni-anssi-cnil
sources:
  - label: Cybermalveillance.gouv.fr, Violation ou fuite de données personnelles, que faire ? (in francese)
    href: https://www.cybermalveillance.gouv.fr/tous-nos-contenus/fiches-reflexes/que-faire-en-cas-de-fuite-de-donnees-personnelles
  - label: Cybermalveillance.gouv.fr, Piratage de compte, que faire ? (in francese)
    href: https://www.cybermalveillance.gouv.fr/tous-nos-contenus/fiches-reflexes/piratage-de-compte
  - label: CNIL, Fuite ou vol de données, comment savoir si cela vous concerne et que pouvez-vous faire ? (in francese)
    href: https://www.cnil.fr/fr/conseils-fuite-vol-donnees
  - label: CNIL, Exposition de 16 milliards d’identifiants et de mots de passe, que faire ? (in francese)
    href: https://www.cnil.fr/fr/exposition-de-16-milliards-didentifiants-et-des-mots-de-passe-que-faire
  - label: ANSSI, Recommandations relatives à l’authentification multifacteur et aux mots de passe (ANSSI-PG-078, 2021) (in francese)
    href: https://messervices.cyber.gouv.fr/documents-guides/anssi-guide-authentification_multifacteur_et_mots_de_passe.pdf
  - label: Have I Been Pwned (servizio di terze parti)
    href: https://haveibeenpwned.com/
---

Ricevere un’e-mail che annuncia che un servizio «ha subito un incidente di sicurezza» non ha nulla di eccezionale: le violazioni di database sono frequenti. La buona notizia è che la risposta è nota e si riduce a pochi gesti. Questa guida li ordina per priorità, per una persona e poi per un team, e indica le risorse pubbliche da consultare.

## Da dove cominciare?

Cominci cambiando la password trapelata, poi tutte le password identiche o quasi identiche usate altrove. È il riutilizzo a trasformare la violazione di un piccolo sito in un accesso alla Sua casella di posta o alla Sua banca: gli aggressori provano automaticamente le coppie nome utente e password rubate su altri servizi.

L’elenco, nell’ordine:

1. **Cambi la password del servizio interessato**, passando dal sito o dall’applicazione ufficiali, mai da un link ricevuto in un messaggio.
2. **Cambi tutte le password identiche**, e quelle che ne differiscono solo per una cifra o un simbolo. Cominci dalla **casella di posta principale**: permette di reimpostare quasi tutti gli altri account.
3. **Attivi l’autenticazione a due fattori** dove è disponibile, preferibilmente tramite un’app o una chiave di sicurezza invece che via SMS (veda la nostra guida sui [codici TOTP e le passkey](/it/guide/totp-e-passkey/)).
4. **Verifichi le sessioni e i dispositivi connessi** nelle impostazioni dell’account, e disconnetta ciò che non riconosce. Altrimenti un aggressore già connesso può restarlo anche dopo il cambio di password.
5. **Controlli i mezzi di recupero**: indirizzo di riserva, numero di telefono, regole di inoltro della posta. Rimuova ciò che non è Suo.
6. **Aggiorni il Suo gestore di password** con i nuovi valori, per non tornare per errore a quello vecchio.

La nuova password deve essere **unica e casuale**. Un [generatore di password](/it/generatore-di-password/) lo fa meglio di Lei, e un gestore la ricorda al posto Suo.

## Come sapere se La riguarda?

La fonte più affidabile è l’organizzazione che ha subito la violazione. Quando una violazione dei dati La espone a un rischio elevato, è tenuta a informarLa. Può anche porle direttamente la domanda.

Alcuni servizi online indipendenti censiscono le violazioni pubblicate. Il più noto, [Have I Been Pwned](https://haveibeenpwned.com/), permette di cercare se un indirizzo e-mail compare nelle violazioni che ha caricato, e di iscriversi per essere avvisati di quelle successive. La sua sezione «Pwned Passwords» permette di verificare se una password è già circolata senza inviarla per intero: solo i primi caratteri della sua impronta SHA-1 lasciano il Suo browser (modello detto di k-anonimato).

Due precauzioni:

- La CNIL (l’autorità francese per la protezione dei dati) segnala che alcuni siti affermano di possedere i dati rubati e di poterLe dire se La riguardano, e **sconsiglia di usarli** ([consigli della CNIL dopo una violazione](https://www.cnil.fr/fr/conseils-fuite-vol-donnees), in francese). Se ricorre a un servizio di terze parti, lo scelga con cognizione di causa e non gli affidi mai una password in chiaro.
- Non comparire in un database di ricerca non prova nulla: non tutte le violazioni vengono pubblicate. Se un servizio che usa annuncia una violazione, agisca senza aspettare conferme.

## Perché diffidare dei messaggi nelle settimane successive?

Perché i dati rubati servono a rendere credibile il phishing. Un truffatore che conosce il Suo nome, il Suo indirizzo o i Suoi ultimi acquisti può spacciarsi per la Sua banca, per un corriere o per il servizio stesso, e spingerLa a «confermare» un codice o una password.

I riflessi raccomandati da [cybermalveillance.gouv.fr](https://www.cybermalveillance.gouv.fr/tous-nos-contenus/fiches-reflexes/que-faire-en-cas-de-fuite-de-donnees-personnelles) (il servizio pubblico francese di assistenza alle vittime di attacchi informatici, in francese):

- verifichi l’identità del Suo interlocutore ricontattandolo tramite i suoi recapiti ufficiali, non quelli del messaggio;
- si prenda il Suo tempo, soprattutto se Le mettono fretta;
- non comunichi mai un codice ricevuto via SMS o un codice di autenticazione a due fattori a qualcuno che La chiama.

Anche qui un gestore di password aiuta: se compila il nome utente solo sull’indirizzo esatto salvato, una pagina falsa su un dominio simile non riceverà nulla.

## Che cosa fare se sono trapelati dati bancari o d’identità?

Se le Sue coordinate bancarie fanno parte della violazione, avvisi la Sua banca, sorvegli i Suoi conti e contesti qualsiasi operazione che non riconosce. In caso di uso fraudolento dei Suoi dati, conservi le prove (messaggi, indirizzi di siti, schermate) e sporga denuncia presso la polizia, la gendarmeria o per iscritto al procuratore della Repubblica.

Se ritiene che l’organizzazione non abbia protetto a sufficienza i Suoi dati, può presentare un reclamo alla CNIL. Le schede pratiche di [cybermalveillance.gouv.fr sulla violazione dei dati](https://www.cybermalveillance.gouv.fr/tous-nos-contenus/fiches-reflexes/que-faire-en-cas-de-fuite-de-donnees-personnelles) e sulla [compromissione di un account](https://www.cybermalveillance.gouv.fr/tous-nos-contenus/fiches-reflexes/piratage-de-compte) (in francese) descrivono ogni procedura e i numeri di assistenza.

## Che cosa fare in un team o in un’azienda?

In un team, una violazione apre tre cantieri: rinnovare i segreti esposti, chiudere gli accessi che non dovrebbero più esistere e capire che cosa è successo. L’ANSSI (l’agenzia nazionale francese per la cybersicurezza) è esplicita sul primo punto: in caso di compromissione sospetta o accertata di un sistema di autenticazione, tutte le password interessate devono essere rinnovate immediatamente, «nell’ordine della giornata» (raccomandazione R26 della sua [guida sull’autenticazione](https://messervices.cyber.gouv.fr/documents-guides/anssi-guide-authentification_multifacteur_et_mots_de_passe.pdf), in francese).

| Cantiere | Che cosa fare |
| --- | --- |
| Rotazione | Cambiare, sui servizi stessi, ogni password condivisa che può essere stata esposta, cominciando dagli account privilegiati |
| Revoca | Rimuovere le persone e i dispositivi che non devono più accedere ai segreti; rinnovare le chiavi che proteggono i segreti condivisi |
| Audit | Ricostruire chi aveva accesso a che cosa, e da quando, a partire da un registro affidabile |
| Informazione | Avvisare le persone interessate; per un titolare del trattamento, valutare l’obbligo di notifica alla CNIL |

Un punto spesso dimenticato: **rimuovere qualcuno da uno strumento non gli toglie ciò che ha già letto.** Se una persona o un dispositivo compromesso ha potuto vedere una password, l’unica protezione reale è cambiare quella password sul servizio. La guida [condividere le password in team](/it/guide/condividere-password-in-team/) torna sull’organizzazione degli accessi.

## Come La aiuta Hirzla, e dove si ferma?

Hirzla facilita il riordino, ma non rileva le violazioni al posto Suo. Non effettua alcuna chiamata di rete in uscita non configurata: non interroga quindi alcun servizio di verifica online, il che è una scelta di progettazione, non una dimenticanza.

Che cosa offre nell’uso quotidiano:

- **Password uniche** grazie al generatore, il che limita una violazione al solo servizio colpito.
- **Una cronologia delle versioni** di ogni segreto, per ritrovare il vecchio valore il tempo necessario a cambiarlo ovunque.
- **Una compilazione limitata all’indirizzo esatto**, in `https`, e solo su Sua richiesta, tramite l’estensione del browser.

In team, con un server `hirzlad` self-hosted:

- **Rimuovere un membro** rinnova la chiave dell’armadietto e sigilla di nuovo i segreti con la nuova chiave. La documentazione lo ricorda: chi ha potuto leggere ha potuto copiare, occorre poi cambiare le password interessate sui servizi (veda la [documentazione sulla condivisione](https://docs.hirzla.fr/it/equipe/casiers-partages/)).
- **Revocare un dispositivo** smarrito o compromesso comporta anche la rotazione delle chiavi degli armadietti; dalla versione 2.1.0, il dispositivo revocato cancella i suoi armadietti condivisi alla connessione successiva. È una misura cooperativa: un dispositivo rimasto offline non la applica.
- **Il registro di trasparenza delle chiavi** segnala un dispositivo sconosciuto iscritto a Suo nome.
- **Il registro di audit**, concatenato e firmato, permette di ricostruire chi ha fatto che cosa, senza contenere alcun valore di segreto; il ruolo Revisore lo consulta senza vedere le password.

Se è la Sua password principale a poter essere stata esposta, la cambi nelle impostazioni dell’applicazione (veda la [documentazione sui segreti](https://docs.hirzla.fr/it/utiliser/secrets/)). Se è la Sua postazione a essere stata compromessa da un malware, cambiare la password principale non basta: consideri esposti i segreti aperti su quella postazione, e li cambi sui servizi.

Hirzla non impedisce nemmeno che un sito poco sicuro lasci trapelare la Sua password: nessun gestore può farlo. Garantisce soltanto che quella password valga solo per quel sito.
