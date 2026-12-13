---
title: Computer quantistici e password
h1: Che cosa cambia il computer quantistico per le Sue password?
description: Shor, Grover, «raccogli ora, decifra dopo», FIPS 203 e 204, cifratura ibrida secondo l’ANSSI. Che cosa cambia per un gestore di password e che cosa no.
answer: Un computer quantistico abbastanza potente romperebbe RSA e le curve ellittiche, che servono a scambiare chiavi e a firmare, ma si limiterebbe a indebolire la cifratura simmetrica come AES-256. Per un gestore di password, il rischio riguarda soprattutto la condivisione, la sincronizzazione e le firme; una password principale debole resta debole, computer quantistico o no.
datePublished: 2026-12-12
dateModified: 2026-12-12
order: 7
translationOf: ordinateur-quantique-et-mots-de-passe
productLinks:
  - href: /it/post-quantistico/
    label: La cifratura ibrida post-quantistica di Hirzla
  - href: /it/sicurezza/
    label: Architettura e modello di sicurezza di Hirzla
  - href: /it/server/
    label: Condivisione e sincronizzazione con il server cieco
related:
  - it/creare-una-password-principale
  - it/raccomandazioni-anssi-cnil
  - it/totp-e-passkey
sources:
  - label: NIST FIPS 203, Module-Lattice-Based Key-Encapsulation Mechanism Standard (ML-KEM, agosto 2024)
    href: https://csrc.nist.gov/pubs/fips/203/final
  - label: NIST FIPS 204, Module-Lattice-Based Digital Signature Standard (ML-DSA, agosto 2024)
    href: https://csrc.nist.gov/pubs/fips/204/final
  - label: NIST FIPS 205, Stateless Hash-Based Digital Signature Standard (SLH-DSA, agosto 2024)
    href: https://csrc.nist.gov/pubs/fips/205/final
  - label: ANSSI, Avis sur la migration vers la cryptographie post-quantique (aggiornamento 2023, 21 dicembre 2023) (in francese)
    href: https://messervices.cyber.gouv.fr/documents-guides/Avis%20de%20l%27ANSSI%20sur%20la%20migration%20vers%20la%20cryptographie.pdf
  - label: NIST, progetto Post-Quantum Cryptography
    href: https://csrc.nist.gov/projects/post-quantum-cryptography
  - label: RFC 9106, Argon2 Memory-Hard Function for Password Hashing
    href: https://www.rfc-editor.org/rfc/rfc9106
  - label: Hirzla, dossier crittografico (docs/crypto.md) (in francese)
    href: https://github.com/Phdhebde/Hirzla/blob/main/docs/crypto.md
---

Il computer quantistico ritorna spesso nelle discussioni sulla sicurezza, tra annunci spettacolari e preoccupazioni vaghe. Per le Sue password, la realtà è più sfumata: alcune protezioni cadrebbero, altre reggerebbero benissimo. Questa guida spiega quali, che cosa cambiano le norme pubblicate nel 2024 e che cosa ciò comporta concretamente per un gestore di password.

## Che cosa romperebbe un computer quantistico?

Un computer quantistico di grandi dimensioni romperebbe la crittografia **a chiave pubblica** usata oggi, ma non la crittografia **simmetrica**. La distinzione è essenziale.

- **L’algoritmo di Shor** risolve in modo efficiente la fattorizzazione e il logaritmo discreto. Sono i problemi su cui si basano RSA, Diffie-Hellman e le curve ellittiche (ECDH, ECDSA, Ed25519). Con una macchina abbastanza potente, un aggressore ricaverebbe la chiave privata dalla chiave pubblica. Sono colpiti lo **scambio di chiavi** (il modo in cui due dispositivi concordano un segreto comune) e le **firme** (il modo in cui si dimostra chi ha scritto che cosa).
- **L’algoritmo di Grover** accelera la ricerca esaustiva, ma solo in modo quadratico. In teoria, dimezza il numero di bit di sicurezza di una chiave simmetrica o di una funzione di hash: una chiave AES-256 conserverebbe un margine dell’ordine di 128 bit, che resta fuori portata. Per questo l’ANSSI (l’agenzia nazionale francese per la cybersicurezza) incoraggia, per prudenza, un livello almeno equivalente ad AES-256 per la cifratura a blocchi e a SHA2-384 per l’hash, nel suo [parere di aggiornamento del 2023](https://messervices.cyber.gouv.fr/documents-guides/Avis%20de%20l%27ANSSI%20sur%20la%20migration%20vers%20la%20cryptographie.pdf) (in francese).

Nessuna macchina in grado di rompere RSA o le curve ellittiche esiste pubblicamente oggi. Nessuno sa dire con certezza quando esisterà. La domanda non è quindi «bisogna farsi prendere dal panico?», ma «quali dati devono restare segreti abbastanza a lungo perché la cosa conti?».

## Perché preoccuparsene fin da ora?

Perché un aggressore può registrare oggi dati cifrati e aspettare di poterli decifrare. Questa minaccia ha un nome: [«raccogli ora, decifra dopo»](/it/glossario/#enregistrer-maintenant-dechiffrer-plus-tard) («harvest now, decrypt later»).

Non richiede alcun computer quantistico al momento della raccolta. Basta copiare un traffico di rete, un backup o i blocchi cifrati che transitano da un server di sincronizzazione. Se la protezione di questi dati si basa su uno scambio di chiavi classico, diventeranno leggibili il giorno in cui esisterà una macchina sufficiente.

Eppure molte password hanno una vita lunga: l’accesso a una casella di posta, a una banca, a un server di infrastruttura, una chiave Wi-Fi aziendale. Un segreto che avrà ancora valore tra dieci anni deve essere protetto da ciò che esisterà tra dieci anni. L’ANSSI raccomanda in particolare una protezione ibrida per i prodotti destinati a proteggere informazioni oltre il 2030, o che saranno ancora in uso dopo il 2030.

## Quali norme post-quantistiche esistono?

Nell’agosto 2024 il NIST ha pubblicato tre norme di crittografia post-quantistica, progettate per resistere agli algoritmi di Shor e di Grover.

| Norma | Algoritmo | Ruolo | Fondamento |
| --- | --- | --- | --- |
| [FIPS 203](https://csrc.nist.gov/pubs/fips/203/final) | ML-KEM (ex Kyber) | Definizione delle chiavi | Reticoli euclidei |
| [FIPS 204](https://csrc.nist.gov/pubs/fips/204/final) | ML-DSA (ex Dilithium) | Firma | Reticoli euclidei |
| [FIPS 205](https://csrc.nist.gov/pubs/fips/205/final) | SLH-DSA (ex SPHINCS+) | Firma | Funzioni di hash |

Questi algoritmi sono recenti sulla scala della crittografia. L’ANSSI ricorda che diversi candidati post-quantistici hanno subito attacchi classici negli ultimi anni, e ne trae una conclusione netta: bisogna **combinarli** con algoritmi classici collaudati.

## Che cosa raccomanda l’ANSSI?

L’ANSSI raccomanda l’**ibridazione**: combinare un algoritmo post-quantistico con un algoritmo classico ben studiato, in modo che sia necessario romperli entrambi. Nel suo parere di aggiornamento del 21 dicembre 2023, «insiste sempre fortemente sulla necessità dell’ibridazione ovunque sia necessaria una protezione post-quantistica, sia a breve sia a medio termine».

I punti chiave di questo parere:

- **Ibridazione** di ogni algoritmo post-quantistico asimmetrico, tranne le firme basate su hash (SLH-DSA, XMSS, LMS), per le quali può essere facoltativa.
- **Livelli di sicurezza elevati**: preferibilmente il livello 5 del NIST (equivalente ad AES-256), in mancanza il livello 3, sia per ML-KEM sia per ML-DSA.
- **Simmetrico ampiamente dimensionato**: almeno AES-256 e SHA2-384.
- **Transizione progressiva**, in via prioritaria per i prodotti che proteggono informazioni nel lungo periodo.

Il parere completo è pubblicato dall’ANSSI: [Avis de l’ANSSI sur la migration vers la cryptographie post-quantique (suivi 2023)](https://messervices.cyber.gouv.fr/documents-guides/Avis%20de%20l%27ANSSI%20sur%20la%20migration%20vers%20la%20cryptographie.pdf) (in francese).

## Che cosa cambia per un gestore di password?

Per un gestore di password, il rischio quantistico riguarda tutto ciò che usa una chiave pubblica, cioè tutto ciò che esce dalla Sua postazione. La cassaforte locale, invece, si basa soprattutto sulla crittografia simmetrica.

| Funzione del gestore | Meccanismo in gioco | Esposizione al quantistico |
| --- | --- | --- |
| Cifratura della cassaforte sul disco | Simmetrica (AES) e derivazione della password principale | Bassa con AES-256 e una password principale robusta |
| Condivisione di una password con un collega | Scambio di chiavi (cifrare per qualcuno) | Alta con il solo scambio classico |
| Sincronizzazione tra dispositivi | Scambio di chiavi, poi canale di trasporto | Alta se il contenuto è protetto solo da TLS classico |
| Prova dell’autore di una modifica, diritti di accesso | Firma | Alta con la sola firma classica |
| Aggiornamenti del software | Firma del fornitore | Alta con la sola firma classica |

In concreto, le domande da porre a un gestore sono: la condivisione e la sincronizzazione si basano su uno scambio di chiavi post-quantistico, o almeno ibrido? Le firme che proteggono i diritti e gli aggiornamenti sono ibride? La cifratura simmetrica è a 256 bit?

## Che cosa non cambia il computer quantistico?

Il computer quantistico non rende robusta una password debole e non rende fragile una password forte. La maggior parte dei rischi quotidiani non ha nulla di quantistico.

- **Una password principale debole resta debole.** Se qualcuno ottiene una copia della Sua cassaforte, cercherà di indovinare la password principale. Grover offre in teoria solo un’accelerazione quadratica, difficile da sfruttare contro una funzione come Argon2id ([RFC 9106](https://www.rfc-editor.org/rfc/rfc9106)) che richiede molta memoria a ogni tentativo. Ma una password presa da un dizionario cade già con un computer ordinario. La nostra guida per [creare una password principale](/it/guide/creare-una-password-principale/) spiega come sceglierne una che regga.
- **Il phishing, gli spyware e il riutilizzo** restano le cause più comuni di furto di account.
- **La sicurezza dei siti stessi** non dipende dal Suo gestore. Se un sito conserva male le sue password e subisce una violazione, l’unica difesa è avere una password unica per quel sito (veda [che cosa fare dopo una violazione di password](/it/guide/dopo-una-violazione-di-password/)).
- **I codici TOTP e le passkey** usano algoritmi classici scelti dal sito, non dal Suo gestore. La loro evoluzione dipende dai siti e dalle norme WebAuthn.

## Come applica Hirzla questi principi?

Per ogni operazione a chiave pubblica, Hirzla combina un algoritmo classico e un algoritmo post-quantistico normalizzato: bisogna romperli entrambi. La cifratura simmetrica è a 256 bit ovunque. I parametri sono pubblicati nel [dossier crittografico](https://github.com/Phdhebde/Hirzla/blob/main/docs/crypto.md) (in francese).

| Funzione | Meccanismo | Riferimento |
| --- | --- | --- |
| Definizione delle chiavi | ECDH P-384 + ML-KEM-1024, combinati con HKDF-SHA-512 | FIPS 203 |
| Firma | ECDSA P-384 + ML-DSA-87, entrambe devono essere verificate | FIPS 204 |
| Cifratura autenticata | AES-256-GCM, una chiave per versione di segreto | SP 800-38D |
| Incapsulamento delle chiavi | AES-256-KW con padding | RFC 5649 |
| Hash | SHA-384, SHA-512; SHA3-256 per il registro di audit | FIPS 180-4, FIPS 202 |
| Derivazione | HKDF-SHA-512 | RFC 5869 |
| Password principale | Argon2id, minimo 64 MiB, calibrato per postazione | RFC 9106 |

ML-KEM-1024 e ML-DSA-87 corrispondono al livello 5 del NIST, quello che l’ANSSI raccomanda preferibilmente. La crittografia post-quantistica si applica alla condivisione degli armadietti, alla firma di ogni modifica, all’assegnazione dei ruoli, al manifesto degli eseguibili e ai pacchetti di aggiornamento. Il trasporto verso il server usa TLS 1.3 con un gruppo ibrido, ma il contenuto è comunque cifrato end-to-end prima di partire.

Che cosa Hirzla non fa, o non fa ancora:

- **SLH-DSA (FIPS 205) non è usato oggi**: la libreria crittografica scelta non lo espone.
- **I codici TOTP, le passkey e l’agente SSH restano classici**: questi meccanismi sono imposti dal sito o dal server, e sono fuori dal perimetro post-quantistico di Hirzla. Non proteggono alcun dato di Hirzla (veda la guida [codici TOTP e passkey](/it/guide/totp-e-passkey/)).
- **Windows Hello e Touch ID si basano su una crittografia classica.** Per questo questi metodi di sblocco sono disattivati per impostazione predefinita, e si attivano solo dopo un avviso. Una chiave di sicurezza FIDO2 non presenta questo rischio, e la password principale resta sempre valida.
- **Nessuna certificazione.** Hirzla è progettato secondo le raccomandazioni dell’ANSSI. Né certificato né qualificato a oggi.

Il generatore di password dell’applicazione mostra l’entropia rispetto a una ricerca classica e rispetto a una ricerca quantistica, il che permette di vedere concretamente il margine di una password. Per approfondire, la pagina [Hirzla e il post-quantistico](/it/post-quantistico/) e la [documentazione sulla cifratura post-quantistica](https://docs.hirzla.fr/it/decouvrir/post-quantique/) descrivono nel dettaglio queste scelte.
