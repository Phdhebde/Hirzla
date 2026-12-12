---
title: "Password: le raccomandazioni di ANSSI e CNIL"
h1: Che cosa raccomandano l’ANSSI e la CNIL per le password?
description: Sintesi delle raccomandazioni francesi sulle password dell’ANSSI (guida all’autenticazione 2021, igiene informatica) e della CNIL (delibera 2022-100).
answer: Dal 2022 la CNIL, l’autorità francese per la protezione dei dati, fissa un livello minimo equivalente a 80 bit di entropia per una password usata da sola, per esempio 12 caratteri di quattro tipi o una frase di 7 parole, e non chiede più il rinnovo periodico per gli account ordinari. L’ANSSI, l’agenzia nazionale francese per la cybersicurezza, raccomanda l’autenticazione a più fattori, una password diversa per ogni servizio e l’uso di una cassaforte per password.
datePublished: 2026-12-12
dateModified: 2026-12-12
order: 10
translationOf: recommandations-anssi-cnil
productLinks:
  - href: /it/sicurezza/
    label: Come Hirzla protegge i Suoi segreti
  - href: /it/generatore-di-password/
    label: Generatore di password e di passphrase
  - href: /it/aziende/
    label: Distribuire Hirzla in un’organizzazione
related:
  - it/creare-una-password-principale
  - it/passphrase-o-password
  - it/dopo-una-violazione-di-password
sources:
  - label: CNIL, Délibération n° 2022-100 du 21 juillet 2022 portant adoption d’une recommandation relative aux mots de passe et autres secrets partagés (PDF, in francese)
    href: https://www.cnil.fr/sites/default/files/atoms/files/deliberation-2022-100-du-21-juillet-2022_recommandation-aux-mots-de-passe.pdf
  - label: CNIL, Mots de passe, recommandations pour maîtriser sa sécurité (in francese)
    href: https://www.cnil.fr/fr/mots-de-passe-recommandations-pour-maitriser-sa-securite
  - label: ANSSI, Recommandations relatives à l’authentification multifacteur et aux mots de passe (ANSSI-PG-078, versione 2.0 dell’8 ottobre 2021) (in francese)
    href: https://messervices.cyber.gouv.fr/documents-guides/anssi-guide-authentification_multifacteur_et_mots_de_passe.pdf
  - label: ANSSI, Guide d’hygiène informatique, renforcer la sécurité de son système d’information en 42 mesures (versione 2.0, settembre 2017) (in francese)
    href: https://messervices.cyber.gouv.fr/documents-guides/guide_hygiene_informatique_anssi.pdf
  - label: ANSSI, Avis sur la migration vers la cryptographie post-quantique (aggiornamento 2023) (in francese)
    href: https://messervices.cyber.gouv.fr/documents-guides/Avis%20de%20l%27ANSSI%20sur%20la%20migration%20vers%20la%20cryptographie.pdf
---

In Francia, due istituzioni pubblicano raccomandazioni di riferimento sulle password: l’**ANSSI**, l’agenzia nazionale francese per la cybersicurezza (Agence nationale de la sécurité des systèmes d’information), e la **CNIL**, l’autorità francese per la protezione dei dati personali. I loro testi sono lunghi e si rivolgono innanzitutto alle organizzazioni. Questa guida ne riassume l’essenziale, con rimandi precisi ai testi ufficiali, che sono in francese. I riferimenti e i link sono stati verificati il 12 dicembre 2026.

Questa sintesi non sostituisce i testi: in caso di dubbio, fa fede la versione ufficiale.

## Quali sono i testi di riferimento?

Tre documenti coprono l’essenziale dell’argomento. Di per sé non hanno carattere vincolante, ma descrivono lo stato dell’arte su cui si basano le autorità.

| Testo | Autore | Versione | Destinatari |
| --- | --- | --- | --- |
| [Recommandations relatives à l’authentification multifacteur et aux mots de passe](https://messervices.cyber.gouv.fr/documents-guides/anssi-guide-authentification_multifacteur_et_mots_de_passe.pdf) (ANSSI-PG-078) | ANSSI, con il contributo della CNIL | 2.0, 8 ottobre 2021 | Sviluppatori, amministratori, responsabili della sicurezza (RSSI), direzioni dei sistemi informativi, utenti |
| [Délibération n° 2022-100 du 21 juillet 2022](https://www.cnil.fr/sites/default/files/atoms/files/deliberation-2022-100-du-21-juillet-2022_recommandation-aux-mots-de-passe.pdf), raccomandazione relativa alle password e ad altri segreti condivisi | CNIL | Abroga la delibera 2017-012 | Organizzazioni che trattano dati personali |
| [Guide d’hygiène informatique](https://messervices.cyber.gouv.fr/documents-guides/guide_hygiene_informatique_anssi.pdf), 42 misure | ANSSI | 2.0, settembre 2017 | Enti dotati di una direzione dei sistemi informativi o di un responsabile della sicurezza |

La CNIL presenta la sua raccomandazione anche in una forma più accessibile nell’articolo [Mots de passe, recommandations pour maîtriser sa sécurité](https://www.cnil.fr/fr/mots-de-passe-recommandations-pour-maitriser-sa-securite) (in francese).

## Che cosa dice la raccomandazione della CNIL?

La CNIL ragiona in termini di **entropia**, cioè di quantità di casualità, invece che di lunghezza fissa. Definisce tre casi, secondo le protezioni che circondano la password. I livelli indicati sono minimi: secondo i rischi, può essere necessario un livello più alto.

| Caso | Entropia minima | Esempi forniti dalla CNIL |
| --- | --- | --- |
| 1. Password da sola | 80 bit | 12 caratteri con maiuscole, minuscole, cifre e caratteri speciali (tra almeno 37); oppure 14 caratteri con maiuscole, minuscole e cifre; oppure una passphrase di almeno 7 parole francesi |
| 2. Password e restrizione dell’accesso all’account | 50 bit | 8 caratteri di 3 categorie su 4; oppure 5 parole francesi; oppure 16 cifre, con ritardo tra i tentativi, limitazione dei tentativi, captcha o blocco dopo al massimo 10 errori |
| 3. Codice di sblocco di un dispositivo in possesso della persona | 13 bit | Almeno 4 cifre, blocco dopo al massimo 3 errori |

Gli altri punti importanti della delibera:

- **Nessun rinnovo periodico imposto** a tutti gli utenti; resta necessario per gli account privilegiati (account di amministrazione), con una periodicità definita secondo i rischi.
- **Non vietare il copia e incolla** nei campi password, «al fine di incoraggiare l’uso dei gestori di password e di migliorare l’accessibilità digitale».
- **Mai conservare in chiaro**: una password conservata per la verifica deve essere trasformata da una funzione crittografica specializzata, non reversibile e sicura.
- **Nessun invio in chiaro** per e-mail; dovrebbero essere comunicate solo password temporanee o monouso.
- **Lunghezza massima ragionevole**: almeno 50 caratteri per i casi 1 e 2, per esempio qualche centinaio.
- **In caso di compromissione**, informare senza ritardo le persone e permettere loro di cambiare immediatamente la password, raccomandando di cambiare anche quella degli altri servizi su cui l’avessero riutilizzata.
- **Sensibilizzazione**: la formazione può utilmente incoraggiare l’uso dei gestori di password, con una password principale forte, di complessità superiore ai minimi della raccomandazione, e un backup regolare del database.

La delibera precisa anche che alcuni trattamenti, tra cui la fornitura di un gestore di password o di un servizio di posta elettronica, richiedono misure più stringenti di questi minimi, per esempio l’autenticazione a più fattori.

## Che cosa dice la guida dell’ANSSI sull’autenticazione?

La guida ANSSI-PG-078 copre tutta l’autenticazione, non solo le password. La sua prima raccomandazione (R1) è di **privilegiare l’autenticazione a più fattori**. Per le password vere e proprie, propone lunghezze minime secondo la sensibilità, per un insieme di circa 90 caratteri:

| Sensibilità | Lunghezza minima | Equivalente in bit |
| --- | --- | --- |
| Da bassa a media | Da 9 a 11 caratteri | 65 |
| Da media ad alta | Da 12 a 14 caratteri | 85 |
| Da alta a molto alta | 15 caratteri o più | 100 |

Per le password che non devono essere memorizzate, la guida raccomanda una lunghezza «molto grande (superiore a 20 caratteri, per esempio)». Nei contesti di sensibilità da alta a molto alta, raccomanda l’autenticazione a più fattori.

Le raccomandazioni più utili nella vita quotidiana:

- **R8**: non usare l’SMS come mezzo di ricezione di un fattore di autenticazione.
- **R22**: non imporre una lunghezza massima, per consentire le passphrase.
- **R24 e R25**: nessuna scadenza predefinita per gli account non sensibili se le password sono robuste; una scadenza per gli account privilegiati, per esempio tra 1 e 3 anni.
- **R26**: in caso di compromissione sospetta o accertata, rinnovare immediatamente tutte le password interessate, «nell’ordine della giornata».
- **R29**: conservare le password con una funzione di derivazione «memory-hard» come scrypt o Argon2 (in mancanza, PBKDF2).
- **R31**: che i responsabili del sistema informativo mettano a disposizione degli utenti una cassaforte per password e li formino.
- **Da R32 a R37**, destinate agli utenti: password robuste, una password diversa per ogni servizio, uso di una cassaforte per password, nessuna password annotata sotto la tastiera né inviata per e-mail, protezione rafforzata della posta elettronica, nessuna informazione personale nella password.

La guida ricorda anche i limiti di una cassaforte per password: non impedisce il phishing e resta vulnerabile ai malware della postazione. E mette in guardia contro i file d’ufficio protetti da password, «da proscrivere» come sostituto.

## Che cosa dice la guida all’igiene informatica?

La guida all’igiene informatica dell’ANSSI dedica quattro delle sue 42 misure all’autenticazione:

- **Misura 10**: definire e verificare regole di scelta e di dimensionamento delle password, sensibilizzando in particolare al riutilizzo tra caselle di posta personali e professionali.
- **Misura 11**: proteggere le password conservate, «in primo luogo» con l’uso di una cassaforte digitale e con la cifratura; la password della cassaforte deve essere robusta e memorizzata.
- **Misura 12**: cambiare le credenziali di autenticazione predefinite di apparati e servizi.
- **Misura 13**: privilegiare, quando possibile, un’autenticazione forte a due fattori.

Questa guida risale al 2017. Su lunghezze e scadenze, la guida all’autenticazione del 2021 e la raccomandazione della CNIL del 2022 sono più recenti e più dettagliate.

## Che cosa ricavarne per Lei?

Le due istituzioni convergono su cinque punti, applicabili da chiunque:

1. **Una password diversa per ogni servizio.**
2. **Password lunghe e casuali**, oppure passphrase di più parole estratte a caso (veda [passphrase o password](/it/guide/passphrase-o-password/)).
3. **Un gestore di password** per ricordarle, protetto da una password principale forte (veda [creare una password principale](/it/guide/creare-una-password-principale/)).
4. **L’autenticazione a due fattori** sugli account importanti, a cominciare dalla posta elettronica, e preferibilmente senza SMS.
5. **Un cambio immediato in caso di compromissione**, invece di un cambio periodico sistematico.

## Come si colloca Hirzla rispetto a queste raccomandazioni?

Hirzla è progettato secondo le raccomandazioni dell’ANSSI. Né certificato né qualificato a oggi. Un fascicolo di valutazione CSPN è in preparazione; nessuna valutazione è stata ottenuta.

La raccomandazione della CNIL si rivolge alle organizzazioni che **verificano** password per autenticare i propri utenti. Un gestore di password non la «rispetta» in quanto tale: aiuta i suoi utenti, e le organizzazioni che lo distribuiscono, a seguire le buone pratiche che descrive. Ecco come, in concreto:

| Raccomandazione | Che cosa fa Hirzla |
| --- | --- |
| Una password diversa per ogni servizio (ANSSI R33, R34) | Generatore integrato: caratteri, passphrase di parole francesi, PIN, modelli; indicatore di entropia rispetto a una ricerca classica e rispetto a una ricerca quantistica |
| Cassaforte per password (ANSSI R31, R34; igiene, misura 11) | Cassaforte cifrata, segreti sigillati finché non vengono richiesti, appunti cancellati dopo una copia, blocco automatico |
| Funzione memory-hard per derivare la password (ANSSI R29) | Argon2id, minimo 64 MiB, calibrato per postazione, per la password principale |
| Password principale forte (CNIL, sensibilizzazione) | Almeno 12 caratteri richiesti alla creazione; è una soglia minima, non una garanzia di 80 bit: una passphrase casuale fa di meglio |
| Backup del database (CNIL) | Kit di recupero in frammenti ed esportazione cifrata di un armadietto; il backup del file della cassaforte resta a Suo carico in modalità Self |
| Non annotare né inviare le password (ANSSI R35) | Condivisione cifrata end-to-end per armadietto, con un server self-hosted; nessun invio in chiaro |
| Rinnovo in caso di compromissione (ANSSI R26, CNIL) | Cronologia delle versioni; in team, rotazione delle chiavi alla rimozione di un membro o di un dispositivo, e registro di audit senza valori di segreti |
| Autenticazione a più fattori sugli account (ANSSI R1) | Codici TOTP dei siti calcolati nel nucleo; passkey nel browser, impostazione disattivata per impostazione predefinita |

I limiti, per completezza:

- Hirzla non può impedire il phishing telefonico né un malware installato sulla postazione, come l’ANSSI ricorda per qualsiasi cassaforte per password. L’estensione limita il rischio compilando solo sull’indirizzo esatto salvato.
- L’apertura della cassaforte nell’applicazione non è a più fattori: una chiave di sicurezza FIDO2, Windows Hello o Touch ID sono metodi di apertura alternativi, e la password principale resta sempre valida da sola. La sua robustezza è quindi decisiva.
- Conservare i codici TOTP nella stessa cassaforte delle password è un compromesso discusso (veda [codici TOTP e passkey](/it/guide/totp-e-passkey/)).

I dettagli tecnici sono pubblicati nel [dossier crittografico di Hirzla](https://github.com/Phdhebde/Hirzla/blob/main/docs/crypto.md) (in francese), e la pagina [Sicurezza](/it/sicurezza/) presenta l’architettura. Sulla transizione post-quantistica, l’ANSSI ha pubblicato un parere distinto, riassunto nella nostra guida su [computer quantistici e password](/it/guide/computer-quantistici-e-password/).
