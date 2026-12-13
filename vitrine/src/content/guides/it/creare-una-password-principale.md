---
title: "Creare una password principale robusta"
h1: "Come creare una password principale robusta?"
description: "Lunghezza, passphrase casuale, entropia, Argon2id, kit di recupero: come scegliere la master password (password principale) del Suo gestore di password."
answer: "Una buona password principale è lunga, estratta a caso, non usata altrove e memorizzabile: una passphrase di 6-7 parole estratte da una lista di 2.048 parole dà da 66 a 77 bit di entropia. La affianchi con un kit di recupero, perché nessuno potrà reimpostarla."
datePublished: 2026-12-12
dateModified: 2026-12-12
order: 3
translationOf: creer-un-mot-de-passe-maitre
productLinks:
  - href: "/it/generatore-di-password/"
    label: "Generatore di password e di passphrase"
  - href: "/it/sicurezza/"
    label: "Argon2id e la cifratura della cassaforte Hirzla"
  - href: "/it/gestore-di-password-open-source/"
    label: "Hirzla, gestore di password open source"
related:
  - it/passphrase-o-password
  - it/dove-conservare-le-password
  - it/scegliere-un-gestore-di-password
sources:
  - label: "CNIL, Mots de passe : recommandations pour maîtriser sa sécurité (2022) (in francese)"
    href: "https://www.cnil.fr/fr/mots-de-passe-une-nouvelle-recommandation-pour-maitriser-sa-securite"
  - label: "ANSSI, Recommandations relatives à l’authentification multifacteur et aux mots de passe (2021) (in francese)"
    href: "https://messervices.cyber.gouv.fr/guides/recommandations-relatives-lauthentification-multifacteur-et-aux-mots-de-passe"
  - label: "NIST SP 800-63B, Digital Identity Guidelines: Authentication"
    href: "https://pages.nist.gov/800-63-4/sp800-63b.html"
  - label: "RFC 9106, Argon2 Memory-Hard Function for Password Hashing"
    href: "https://www.rfc-editor.org/rfc/rfc9106"
  - label: "EFF, Dice-Generated Passphrases (lista di 7.776 parole)"
    href: "https://www.eff.org/dice"
---

## Perché la password principale è un caso a parte

La password principale è l’unico segreto che il Suo gestore non può custodire per Lei: protegge tutti gli altri. Ha tre particolarità che cambiano il modo di sceglierla.

- **Protegge una copia che può essere rubata.** Se qualcuno copia il file della Sua cassaforte, può provare password sulla propria macchina, senza limite di tentativi né blocco dell’account. La password principale deve quindi resistere a un attacco offline, non solo a qualche tentativo su una pagina di accesso.
- **Deve ricordarla.** Non può essere conservata nel gestore che apre.
- **Non può essere reimpostata.** In un gestore cifrato end-to-end, nessuno detiene ciò che serve per ritrovarla. Una dimenticanza senza mezzo di recupero significa la perdita di tutti i segreti.

La CNIL (l’autorità francese per la protezione dei dati) fissa a circa 80 bit di entropia il livello minimo di una password usata da sola, senza limitazione dei tentativi. È un buon punto di riferimento per una password principale.

## Contano la lunghezza e il caso, non la complessità apparente

Ciò che rende una password difficile da indovinare è il numero di possibilità tra cui è stata estratta, non il suo aspetto. `P@ssw0rd!` sembra complicata, ma le sostituzioni di questo tipo sono le prime che gli strumenti di attacco provano.

Questo numero di possibilità si misura in bit di [entropia](/it/glossario/#entropie): una password di *n* bit è stata estratta tra 2*ⁿ* possibilità, e ogni bit in più raddoppia il lavoro dell’aggressore. Il calcolo vale solo per un’estrazione **casuale** (dadi, generatore). Una password inventata da Lei segue abitudini umane prevedibili e vale molto meno di quanto la sua lunghezza lasci pensare.

Il NIST, nella SP 800-63B, è giunto alla stessa conclusione per i siti: chiede di accettare le password lunghe (almeno 64 caratteri) e di non imporre più regole di composizione («almeno una maiuscola, una cifra…»).

## La passphrase: il miglior compromesso

Per un segreto da ricordare, una [passphrase](/it/glossario/#phrase-de-passe) di parole estratte a caso è la soluzione più pratica. Ogni parola aggiunge un numero fisso di bit, che dipende dalla dimensione della lista:

| Lista | Bit per parola | 5 parole | 6 parole | 7 parole | 8 parole |
| --- | --- | --- | --- | --- | --- |
| 2.048 parole (lista francese di BIP-39) | 11 | 55 bit | 66 bit | 77 bit | 88 bit |
| 7.776 parole (lista dell’EFF, in inglese) | 12,9 | 64,6 bit | 77,5 bit | 90,5 bit | 103,4 bit |

Una frase come `marbre ruche tunnel girafe ozone cumuler` (esempio da non riutilizzare) si ricorda in pochi giorni e si digita senza esitazioni. Con una lista di 2.048 parole, 7 parole danno 77 bit, vicino al riferimento di 80 bit della CNIL, che cita del resto la passphrase di almeno 7 parole come opzione. 8 parole lo superano.

Due condizioni sono indispensabili:

1. **Le parole devono essere estratte a caso**, da un generatore o con i dadi. Una frase composta da Lei («il gatto di mia nonna dorme») è una citazione, non un’estrazione, e la sua entropia è molto inferiore.
2. **Non ritocchi l’estrazione** per renderla più gradevole. Scartare le parole che non Le piacciono riduce la lista, e quindi l’entropia.

Il [generatore di password](/it/generatore-di-password/) estrae passphrase dalla lista francese di 2.048 parole, senza accenti. Per un confronto dettagliato tra passphrase e password casuali, veda [passphrase o password: quale scegliere?](/it/guide/passphrase-o-password/).

## E una password casuale di caratteri?

Una password di caratteri estratti a caso è altrettanto robusta, ma più difficile da ricordare. Con i 94 caratteri stampabili dell’ASCII, ogni carattere aggiunge 6,55 bit: 12 caratteri danno 78,7 bit, 16 caratteri 104,9 bit. È una buona scelta per le password che il gestore ricorda al posto Suo, meno per quella che deve digitare a memoria ogni giorno, a volte su un’altra tastiera.

## Che cosa apporta Argon2id

Argon2id non rende robusta una password debole; rende più costoso ogni tentativo. È una funzione di derivazione delle chiavi, descritta dalla RFC 9106, che trasforma la password principale in una chiave di cifratura consumando volutamente molta memoria e molto tempo. Un aggressore che prova miliardi di password al secondo contro un semplice hash ne prova soltanto una piccola frazione contro un Argon2id ben configurato, e il fabbisogno di memoria limita l’utilità delle schede grafiche e dei circuiti specializzati.

L’ordine di grandezza resta però dettato dall’entropia. La tabella seguente indica il tempo medio per trovare una passphrase (metà delle possibilità) secondo due ipotesi di velocità di attacco, scelte a scopo illustrativo e non misurate:

| Frase (lista di 2.048 parole) | Entropia | A 10.000 tentativi al secondo | A 1 milione di tentativi al secondo |
| --- | --- | --- | --- |
| 4 parole | 44 bit | circa 28 anni | circa 3 mesi |
| 5 parole | 55 bit | circa 57.000 anni | circa 570 anni |
| 6 parole | 66 bit | circa 117 milioni di anni | circa 1,2 milioni di anni |
| 7 parole | 77 bit | circa 240 miliardi di anni | circa 2,4 miliardi di anni |

Ogni parola aggiunta moltiplica il tempo per 2.048. Argon2id agisce sulla velocità dei tentativi; la lunghezza agisce sul numero di tentativi. Le due cose si combinano, ma solo la lunghezza dipende da Lei.

## Non riutilizzarla mai

La Sua password principale non deve servire da nessun’altra parte, nemmeno in una variante. Se è già stata usata su un sito, potrebbe comparire in una violazione, e gli elenchi di password trapelate sono i primi a essere provati da un aggressore. Non la invii a nessuno, non la digiti su una postazione che non Le appartiene e non la annoti in un file.

Non è necessario cambiarla regolarmente: la CNIL e il NIST hanno abbandonato il rinnovo periodico per gli account ordinari. La cambi se pensa che sia stata vista o digitata su una postazione dubbia.

## Prevedere la dimenticanza: il kit di recupero

Una password principale robusta e non reimpostabile impone una via d’uscita di emergenza, preparata prima di averne bisogno. Due soluzioni:

- **Un [kit di recupero](/it/glossario/#kit-de-recouvrement) in frammenti**, se il Suo gestore lo offre: una chiave di emergenza suddivisa in frammenti affidati a persone di fiducia, di cui un numero prestabilito basta a riaprire la cassaforte.
- **Una copia su carta** della password principale, custodita in un luogo sicuro, lontano dai Suoi dispositivi.

Nelle prime settimane, digiti ogni giorno la Sua nuova passphrase invece di usare una scorciatoia: è così che si fissa nella memoria.

## Windows Hello, Touch ID, chiave FIDO2: una comodità, non un sostituto

Lo sblocco con impronta digitale, volto o chiave di sicurezza evita di ridigitare la password principale, ma non la sostituisce. Nella maggior parte dei gestori, la password principale resta valida ed è lei a proteggere una copia rubata del file. Deve quindi restare altrettanto robusta, anche se la digita meno spesso. Il rischio di uno sblocco frequente con l’impronta è proprio quello di dimenticare la password principale: è allora che il kit di recupero acquista tutto il suo senso.

## Che cosa fa Hirzla

Hirzla applica questi principi, con alcune scelte da conoscere.

- **Lunghezza minima.** L’applicazione richiede una password principale di almeno 12 caratteri. È una soglia minima, non un obiettivo: punti a una passphrase di 7 parole o più.
- **Argon2id.** La password principale è derivata con Argon2id con almeno 64 MiB di memoria e 3 passaggi; i parametri sono calibrati sulla Sua postazione alla creazione della cassaforte, il che richiede qualche secondo.
- **Generatore.** Il generatore integrato, la cui estrazione avviene nel nucleo, offre una modalità passphrase sulla lista francese di 2.048 parole (11 bit per parola) e mostra l’entropia ottenuta.
- **Recupero.** Il kit di recupero suddivide una chiave di emergenza in 2-16 frammenti, con la soglia che sceglie Lei. Senza password principale e senza kit, la cassaforte è definitivamente illeggibile.
- **Sblocco hardware.** Una chiave FIDO2 con l’estensione `hmac-secret`, Windows Hello o Touch ID possono aprire la cassaforte; la password principale resta sempre valida. Windows Hello e Touch ID sono disattivati per impostazione predefinita, perché si basano su una crittografia classica che un futuro computer quantistico potrebbe attaccare; la loro attivazione passa per un avviso.

La documentazione descrive [la creazione del kit di recupero](https://docs.hirzla.fr/it/utiliser/recouvrement/) e [lo sblocco con Windows Hello, Touch ID o una chiave FIDO2](https://docs.hirzla.fr/it/utiliser/deverrouillage/). La pagina [sicurezza di Hirzla](/it/sicurezza/) descrive nel dettaglio la derivazione e la cifratura della cassaforte.

## In sintesi

- Estragga una passphrase a caso: 7 parole o più da una lista di 2.048 parole, 6 o più da una lista di 7.776 parole.
- Non la componga Lei stesso, non ritocchi l’estrazione, non la riutilizzi da nessuna parte.
- Argon2id rallenta i tentativi; la lunghezza resta la Sua vera protezione.
- Prepari un kit di recupero o una copia su carta custodita a parte.
- Lo sblocco con impronta o con chiave è una comodità; tenga a mente la password principale.
