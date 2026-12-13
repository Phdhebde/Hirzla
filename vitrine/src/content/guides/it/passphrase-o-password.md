---
title: "Passphrase o password: quale scegliere?"
h1: "Passphrase o password: quale scegliere?"
description: "Passphrase o password casuale: l’entropia spiegata in modo semplice, la digitazione su un’altra tastiera e quale formato scegliere secondo l’uso."
answer: "A parità di entropia, una passphrase e una password casuale resistono allo stesso modo; la differenza sta nell’uso. Scelga una passphrase per ciò che deve ricordare o digitare Lei stesso, e una password casuale di caratteri per ciò che il Suo gestore ricorda e compila al posto Suo."
datePublished: 2026-12-12
dateModified: 2026-12-12
order: 4
translationOf: phrase-de-passe-ou-mot-de-passe
productLinks:
  - href: "/it/generatore-di-password/"
    label: "Generatore di password e di passphrase"
  - href: "/it/gestore-di-password-open-source/"
    label: "Hirzla, gestore di password open source"
  - href: "/it/post-quantistico/"
    label: "Hirzla e la minaccia quantistica"
related:
  - it/creare-una-password-principale
  - it/scegliere-un-gestore-di-password
  - it/computer-quantistici-e-password
sources:
  - label: "CNIL, Mots de passe : recommandations pour maîtriser sa sécurité (2022) (in francese)"
    href: "https://www.cnil.fr/fr/mots-de-passe-une-nouvelle-recommandation-pour-maitriser-sa-securite"
  - label: "NIST SP 800-63B, Digital Identity Guidelines: Authentication"
    href: "https://pages.nist.gov/800-63-4/sp800-63b.html"
  - label: "Lista francese di BIP-39 (2.048 parole)"
    href: "https://github.com/bitcoin/bips/blob/master/bip-0039/french.txt"
  - label: "EFF, Dice-Generated Passphrases (lista di 7.776 parole)"
    href: "https://www.eff.org/dice"
  - label: "Hirzla, ADR 0068: generatore di password, modalità, regole, entropia, profili (in francese)"
    href: "https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0068-generateur-de-mots-de-passe.md"
---

## La differenza in una frase

Una password è una sequenza di caratteri; una passphrase è una sequenza di parole. Entrambe possono essere estratte a caso, ed è la casualità dell’estrazione, misurata in bit di entropia, a renderle robuste, non la loro forma.

| | Password casuale | Passphrase casuale |
| --- | --- | --- |
| Esempio | `q7#Vt2!mRz9kLp4w` | `marbre ruche tunnel girafe ozone cumuler` |
| Unità estratta | Un carattere | Una parola |
| Bit per unità | 6,55 (94 caratteri ASCII stampabili) | 11 (lista di 2.048 parole) |
| Lunghezza per circa 80 bit | 13 caratteri | 8 parole (88 bit); 7 parole danno 77 bit |
| Si ricorda | Con difficoltà | Facilmente |
| Si digita, si detta | Lentamente, con errori | In fretta, senza ambiguità |
| Accettata da tutti i siti | Quasi sempre | Non sempre (lunghezza massima, spazi) |

Gli esempi qui sopra sono stati pubblicati: non li usi.

## L’entropia, in parole semplici

L’entropia misura il numero di possibilità tra cui un segreto è stato estratto. Un segreto di *n* bit è un’estrazione tra 2*ⁿ* possibilità; ogni bit aggiunto raddoppia il numero di tentativi necessari per trovarlo.

Il calcolo è una moltiplicazione: per un’estrazione uniforme, l’entropia è la lunghezza moltiplicata per il logaritmo in base 2 della dimensione dell’insieme da cui viene estratta ogni unità.

- Un carattere tra 94: log₂(94) ≈ 6,55 bit. 16 caratteri: 104,9 bit.
- Un carattere tra 62 (lettere e cifre): 5,95 bit. 14 caratteri: 83,4 bit.
- Una parola tra 2.048: log₂(2.048) = esattamente 11 bit. 6 parole: 66 bit.
- Una parola tra 7.776: log₂(7.776) ≈ 12,9 bit. 6 parole: 77,5 bit.
- Una cifra: log₂(10) ≈ 3,32 bit. Un PIN di 6 cifre: 19,9 bit.

Questo calcolo presuppone che **ogni unità sia estratta a caso**. Non si applica a una password o a una frase inventata da Lei: un aggressore non prova tutte le combinazioni, prova prima le parole del dizionario, le date, le sostituzioni classiche e le password già trapelate. La CNIL (l’autorità francese per la protezione dei dati), che ragiona anch’essa in termini di entropia, indica circa 80 bit come livello minimo per una password usata da sola.

## Quando preferire una passphrase

La passphrase è la scelta giusta per qualsiasi segreto che una persona deve ricordare, digitare o dettare.

- **La password principale** del Suo gestore, che digita ogni giorno a memoria. Veda [creare una password principale robusta](/it/guide/creare-una-password-principale/).
- **La sessione della Sua postazione**, che il gestore non può compilare.
- **Un segreto che ci si trasmette a voce**, come la password di un file cifrato consegnato a un collega: le parole si dettano senza chiedersi «è uno zero o una O?».
- **Una console senza copia e incolla**: BIOS, console di una macchina virtuale, accesso remoto di emergenza.

## Quando preferire una password di caratteri

La password casuale di caratteri è la scelta giusta per tutto ciò che il Suo gestore ricorda e compila al posto Suo. Lei non la legge mai; il fatto che sia difficile da ricordare non ha importanza, e rientra nei limiti di lunghezza della maggior parte dei siti. Per un normale account online, da 20 a 24 caratteri casuali bastano ampiamente.

Alcuni servizi impongono ancora delle regole (lunghezza massima, simboli vietati od obbligatori). Il NIST chiede ai siti di non imporre più regole di composizione e di accettare almeno 64 caratteri, ma non tutti lo applicano: un buon generatore deve sapersi adattare senza indebolire il risultato di nascosto.

## Digitare un segreto su un’altra tastiera

Il layout della tastiera è una trappola reale: un segreto che si digita bene in AZERTY (il layout francese) può diventare impossibile da inserire in QWERTY, o viceversa. Il problema si presenta quando il layout attivo non corrisponde ai tasti stampati: console di avvio o del BIOS, macchina virtuale, controllo remoto, postazione all’estero.

- **Le lettere accentate** (é, è, ç) non esistono su tutte le tastiere e vengono rifiutate da alcuni siti. Una passphrase senza accenti evita il problema, senza perdita di entropia se la lista è costruita in questo modo.
- **Le lettere a, q, z, w e m** cambiano posizione tra AZERTY e QWERTY. Le altre 21 lettere di ogni tipo (minuscole e maiuscole) sono nello stesso posto.
- **Le cifre** richiedono il tasto maiuscolo in AZERTY, non in QWERTY.
- **I simboli** non sono nello stesso posto da un sistema all’altro.

Una passphrase senza accenti risolve il primo punto, non i successivi: contiene quasi sempre una *a* o una *m*. Per un segreto che deve potersi digitare correttamente con qualsiasi layout, serve una password limitata alle lettere che non cambiano posizione, e più lunga per compensare.

## Il generatore di Hirzla: cinque modalità

Il generatore di Hirzla offre cinque modalità, per scegliere la forma adatta a ogni uso. I valori sono estratti dal nucleo, a partire dalla sorgente casuale del sistema, in modo uniforme: un candidato che viola una regola viene scartato ed estratto di nuovo per intero, mai «corretto».

| Modalità | Unità estratte | Limiti | Bit per unità |
| --- | --- | --- | --- |
| Caratteri | Caratteri delle famiglie scelte (minuscole, maiuscole, cifre, simboli) | Da 8 a 256 caratteri | Secondo le famiglie |
| Passphrase | Parole della lista francese di BIP-39, senza accenti | Da 3 a 32 parole | 11 |
| Pronunciabile | Sillabe consonante-vocale, a blocchi di tre separati da `-` | Da 4 a 128 sillabe | 6,4 (85 sillabe) |
| PIN | Cifre | Da 4 a 12 cifre | 3,32 |
| Modello | Una posizione per ogni carattere del modello (`a`, `A`, `9`, `#`, `*`) | Al massimo 256 byte | Secondo la posizione |

Alcune precisazioni utili:

- **Passphrase.** La lista conta 2.048 parole da 5 a 8 lettere, distinte già dalle prime quattro lettere una volta tolti gli accenti. Il separatore, l’iniziale maiuscola e un numero da 1 a 4 cifre inserito in una posizione casuale sono configurabili.
- **Regole.** **Sans ambigus** (*senza caratteri ambigui*) toglie `0 O o 1 l I`. **Mêmes touches en AZERTY et en QWERTY** (*stessi tasti in AZERTY e in QWERTY*) conserva solo le 21 lettere di ogni tipo che non cambiano posizione e scarta tutte le cifre e i simboli. **Sans répétition** (*senza ripetizioni*), **commence par une lettre** (*inizia con una lettera*) e, per il PIN, **sans suite** (*senza sequenze*) completano l’elenco.
- **Entropia esatta.** L’entropia mostrata è calcolata su ciò che le regole lasciano effettivamente passare, non stimata. È indicata rispetto a una ricerca classica, e dimezzata rispetto a una ricerca quantistica (algoritmo di Grover).
- **Nessun aggiustamento silenzioso.** Un’impostazione contraddittoria viene rifiutata invece che corretta, così che il risultato non sia mai più debole di quanto lo schermo mostri.

## I profili integrati

Cinque profili compilano le impostazioni con un clic. La loro entropia è quella dell’estrazione reale, regole comprese (l’interfaccia dell’applicazione è in francese; i nomi dei profili sono tradotti tra parentesi):

| Profilo | Impostazioni | Entropia | Obiettivo |
| --- | --- | --- | --- |
| **Par défaut** (*Predefinito*) | 24 caratteri, quattro famiglie (almeno 2 di ciascuna), simboli `!#$%&*+-=?@^_`, senza caratteri ambigui, senza ripetizioni, lettera iniziale | 145,1 bit | 128 bit |
| **Longue durée** (*Lunga durata*) | 40 caratteri, quattro famiglie, simboli predefiniti, nessuna regola | 259,6 bit | 256 bit |
| **Site capricieux** (*Sito capriccioso*) | 16 caratteri, quattro famiglie, simboli `-_!`, senza ripetizioni, lettera iniziale | 94,6 bit | 80 bit |
| **Wi-Fi** | 20 lettere e cifre, senza caratteri ambigui | 116,0 bit | 80 bit |
| **Compte de service** (*Account di servizio*) | 32 caratteri, quattro famiglie, simboli `-_.+=^~`, senza ripetizioni | 194,7 bit | 128 bit |

Il profilo «lunga durata» punta a 256 bit perché ne restino 128 rispetto a una ricerca quantistica. In passphrase, lo stesso obiettivo richiede 24 parole (264 bit): è qui che la password di caratteri conserva il vantaggio della compattezza. Per la questione quantistica in generale, veda [computer quantistici e password](/it/guide/computer-quantistici-e-password/).

Il [generatore di password del sito](/it/generatore-di-password/) permette di provare questi formati. Nell’applicazione, il generatore è descritto nella [documentazione sui segreti](https://docs.hirzla.fr/it/utiliser/secrets/), e il dettaglio delle regole e del calcolo dell’entropia nell’ADR 0068, citato tra le fonti.

## Perché non una lista di parole più lunga?

Una lista più lunga dà più bit per parola: 12,9 bit per la lista di 7.776 parole dell’EFF, contro 11 per quella di 2.048 parole. Serve allora una parola in meno a parità di entropia. Hirzla usa la lista francese di BIP-39 perché nessuna lista francese di 7.776 parole ha, a oggi, una licenza e regole di costruzione altrettanto chiare. Con 2.048 parole, basta aggiungere una parola: 7 parole danno 77 bit, 8 parole 88 bit.

## In sintesi

- La forma non conta; conta l’entropia di un’estrazione casuale.
- Passphrase per ciò che ricorda, digita o detta; caratteri casuali per ciò che compila il gestore.
- Punti a circa 80 bit per un segreto che deve resistere da solo: 7-8 parole da una lista di 2.048 parole, 13 caratteri ASCII o più.
- Su una tastiera sconosciuta, eviti gli accenti, e per una sicurezza completa si limiti alle lettere che non cambiano posizione tra AZERTY e QWERTY.
