---
title: Codici TOTP e passkey spiegati
h1: Codici TOTP e passkey, come funzionano e dove conservarli?
description: Codici TOTP (RFC 6238), passkey WebAuthn, resistenza al phishing e il dibattito sui TOTP conservati nel gestore di password.
answer: Un codice TOTP è un codice di 6 o 8 cifre calcolato ogni 30 secondi a partire da un segreto condiviso con il sito; una passkey è una coppia di chiavi legata al sito, che firma una sfida senza mai rivelare nulla di riutilizzabile. Entrambi rafforzano un account, ma solo la passkey resiste davvero al phishing.
datePublished: 2026-12-12
dateModified: 2026-12-12
order: 8
translationOf: totp-et-passkeys
productLinks:
  - href: /it/gestore-di-password-open-source/
    label: Hirzla, gestore di password libero
  - href: /it/sicurezza/
    label: Il nucleo isolato e il modello di sicurezza di Hirzla
  - href: /it/post-quantistico/
    label: Che cosa copre la cifratura post-quantistica di Hirzla
related:
  - it/dopo-una-violazione-di-password
  - it/computer-quantistici-e-password
  - it/raccomandazioni-anssi-cnil
sources:
  - label: RFC 6238, TOTP - Time-Based One-Time Password Algorithm (maggio 2011)
    href: https://www.rfc-editor.org/rfc/rfc6238
  - label: W3C, Web Authentication Level 3
    href: https://www.w3.org/TR/webauthn-3/
  - label: FIDO Alliance, Passkeys
    href: https://fidoalliance.org/passkeys/
  - label: ANSSI, Recommandations relatives à l’authentification multifacteur et aux mots de passe (ANSSI-PG-078, 2021) (in francese)
    href: https://messervices.cyber.gouv.fr/documents-guides/anssi-guide-authentification_multifacteur_et_mots_de_passe.pdf
  - label: ADR 0010, meccanismi crittografici imposti da terzi (in francese)
    href: https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0010-mecanismes-imposes-par-des-tiers.md
  - label: ADR 0078, codici TOTP (in francese)
    href: https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0078-codes-totp.md
  - label: ADR 0079, passkey (in francese)
    href: https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0079-cles-d-acces-passkeys.md
---

Una password da sola non basta più per gli account importanti. I siti offrono due rinforzi diffusi: il **codice TOTP**, quelle sei cifre che cambiano ogni 30 secondi, e la **passkey** (in francese *clé d’accès*), che sostituisce la password con una firma. Questa guida spiega come funziona ciascuno, che cosa protegge davvero e dove conservarlo.

## Che cos’è un codice TOTP?

Un codice TOTP è una password monouso calcolata a partire dall’ora e da un segreto che Lei condivide con il sito. Il meccanismo è descritto dalla [RFC 6238](https://www.rfc-editor.org/rfc/rfc6238), pubblicata nel 2011.

Il principio:

1. All’attivazione, il sito Le fornisce un **segreto**, sotto forma di codice QR o di chiave in base32 (una sequenza di lettere e cifre). Il sito ne conserva una copia.
2. La Sua applicazione calcola un codice a partire da questo segreto e dall’ora corrente, suddivisa in periodi di 30 secondi per impostazione predefinita (funzione HMAC, poi troncamento a 6-8 cifre).
3. Il sito esegue lo stesso calcolo e confronta. Di solito accetta anche il periodo precedente e quello successivo, per tollerare un leggero sfasamento dell’orologio.

Il codice viaggia una sola volta e scade presto: una password rubata non basta più per entrare. È un netto progresso rispetto alla sola password, e rispetto al codice ricevuto via SMS, che l’ANSSI (l’agenzia nazionale francese per la cybersicurezza) raccomanda di non usare come mezzo di ricezione di un fattore di autenticazione (raccomandazione R8 della sua [guida sull’autenticazione](https://messervices.cyber.gouv.fr/documents-guides/anssi-guide-authentification_multifacteur_et_mots_de_passe.pdf), in francese).

## Il TOTP protegge dal phishing?

No, non del tutto. Il codice TOTP non sa su quale sito lo sta digitando. Se una pagina falsa imita la Sua banca, Lei vi inserisce la password e il codice, e l’aggressore li riutilizza subito sul sito vero, entro la finestra di 30 secondi. Questi attacchi in tempo reale esistono e dispongono di strumenti pronti all’uso.

Il TOTP resta molto utile contro gli attacchi più frequenti: password provenienti da una violazione, riutilizzate o indovinate. Non sostituisce la prudenza di fronte a un link ricevuto per messaggio.

## Che cos’è una passkey?

Una passkey è una coppia di chiavi crittografiche creata per un sito preciso: la chiave privata resta presso di Lei, il sito conserva solo la chiave pubblica. Si basa sulle norme FIDO2 e WebAuthn ([W3C, Web Authentication Level 3](https://www.w3.org/TR/webauthn-3/)).

All’accesso, il sito invia una sfida casuale, e il Suo autenticatore la firma con la chiave privata. Non c’è **alcun segreto condiviso**: una violazione del database del sito consegna solo chiavi pubbliche, inutilizzabili per accedere.

Soprattutto, la chiave è **legata al sito**. Il browser trasmette l’origine reale della pagina, e l’autenticatore si rifiuta di firmare per un dominio diverso da quello per cui la chiave è stata creata. Una pagina falsa su un dominio simile non può ottenere nulla. È ciò che rende le passkey resistenti al phishing, cosa che il TOTP non è.

La [FIDO Alliance distingue due famiglie](https://fidoalliance.org/passkeys/):

| Tipo | Dove si trova la chiave privata | Vantaggio | Limite |
| --- | --- | --- | --- |
| Chiave legata a un dispositivo | Una chiave di sicurezza hardware (USB, NFC) o un chip dedicato | Garanzia più alta: la chiave non può essere copiata | Perdere il dispositivo significa perdere la chiave; ne serve una di riserva |
| Chiave sincronizzata | Un gestore (di sistema o di terze parti) che la copia tra i Suoi dispositivi | Disponibile ovunque, con backup | Esposta quanto il gestore che la custodisce |

## Dove conservare i codici TOTP?

Ci sono due risposte difendibili, e la scelta giusta dipende da ciò che teme di più.

**Argomento a favore di un dispositivo separato** (app di autenticazione sul telefono, chiave hardware): l’autenticazione a due fattori mira a richiedere due elementi **indipendenti**. Se la password e il segreto TOTP sono nella stessa cassaforte, chi ottiene la cassaforte aperta ottiene entrambi. È il classico «mettere tutte le uova nello stesso paniere». Per gli account più critici (la casella di posta principale, che permette di reimpostare tutto il resto, o l’account di amministrazione), tenere il secondo fattore a parte resta la posizione più prudente.

**Argomento a favore del gestore di password**: il TOTP protegge innanzitutto dalla password rubata altrove (violazione di un sito, riutilizzo, phishing semplice). Un segreto TOTP conservato in una cassaforte cifrata svolge benissimo questo ruolo. Viene salvato insieme alla cassaforte, mentre un telefono perso senza backup può lasciarLa fuori dai Suoi account. E un’autenticazione a due fattori attivata ovunque, perché è semplice, vale spesso più di un’autenticazione a due fattori perfetta attivata su tre account.

Una posizione intermedia, diffusa: i TOTP della maggior parte degli account nel gestore, e un fattore separato (chiave hardware o altro dispositivo) per la casella di posta principale, per il gestore stesso e per gli account di amministrazione. In ogni caso, conservi i **codici di riserva** che i siti forniscono all’attivazione in un luogo diverso dall’unico dispositivo che calcola i codici.

## Dove conservare le passkey?

Lo stesso compromesso vale per le passkey. Una chiave hardware offre la garanzia migliore, al prezzo di dover gestire una chiave di riserva. Una chiave sincronizzata in un gestore è più pratica e dotata di backup, ma non è mai protetta meglio della cassaforte che la contiene. La resistenza al phishing, invece, è la stessa nei due casi: deriva dal legame tra la chiave e il sito.

## Che cosa fa Hirzla con i codici TOTP?

Hirzla calcola i codici TOTP nel suo nucleo isolato, senza mai restituire il segreto all’interfaccia. Dalla versione 1.1.0, la scheda di un segreto mostra il codice, un anello che si svuota e i secondi rimanenti; **Copier le code TOTP** (*Copia il codice TOTP*) lo copia negli appunti, che vengono cancellati dopo il tempo impostato. L’interfaccia dell’applicazione è in francese.

- **Aggiunta**: incolla l’indirizzo `otpauth://totp/…` o la chiave base32 fornita dal sito nella scheda di una password o in un segreto di tipo **Code TOTP** (*Codice TOTP*). La lettura di un codice QR tramite fotocamera o schermata non è disponibile.
- **Importazione**: i TOTP di un database KeePass o KeePassXC vengono ripresi (veda [passare a Hirzla](/it/guide/migrare-a-hirzla/)).
- **Limiti**: i codici HOTP (a contatore) e Steam vengono rifiutati. Il codice dipende dall’orologio della postazione, senza sincronizzazione di rete da parte di Hirzla. L’estensione del browser oggi non fornisce codici TOTP: il codice si copia dall’applicazione o con `hirzla totp` da riga di comando.

La procedura è descritta nella [documentazione sui codici TOTP](https://docs.hirzla.fr/it/utiliser/secrets/).

## Che cosa fa Hirzla con le passkey?

Dalla versione 1.2.0, Hirzla crea e usa passkey nel browser, tramite la sua estensione. L’impostazione **Clés d’accès** (*Passkey*) dell’estensione è **disattivata per impostazione predefinita**. Una volta attivata, richiede l’accesso ai siti `https`, e ogni creazione o accesso si conferma in una finestra di Hirzla; **Un autre appareil** (*Un altro dispositivo*) restituisce il controllo all’autenticatore del browser.

- **Il nucleo verifica il sito**: firma solo per il dominio della pagina o per uno dei suoi domini superiori, mai per un suffisso pubblico (elenco compilato nel software, senza chiamate di rete). Un’estensione compromessa non può fargli firmare per un altro sito.
- **La chiave privata non lascia mai il nucleo** e non viene mai mostrata. La passkey è conservata nella cassaforte, sincronizzata e condivisibile come gli altri segreti.
- **Verifica dell’utente**: viene dichiarata al sito solo se la cassaforte è stata aperta meno di 5 minuti prima.

I limiti, detti con franchezza:

- **Una passkey in una cassaforte è meno protetta di una chiave hardware.** L’applicazione lo indica sulla scheda.
- **L’estensione si installa a mano** (non è negli store), per Firefox 128 e successivi e per i browser Chromium. Veda la [documentazione sull’installazione dell’estensione](https://docs.hirzla.fr/it/installer/extension/).
- **Nessuna importazione di passkey** da un altro gestore: Hirzla usa quelle che ha creato.
- **Nessuna applicazione mobile pubblicata**: le applicazioni Android e iOS sono in sviluppo.
- Questa funzione è esclusa dalla configurazione prevista per la valutazione CSPN (schema di valutazione francese gestito dall’ANSSI) in preparazione.

## Perché in Hirzla questi meccanismi non sono post-quantistici?

Perché è il sito a scegliere l’algoritmo, non il gestore. Un codice TOTP si basa su HMAC; una passkey su ECDSA P-256 o Ed25519, come richiesto dal sito. Hirzla non può renderli ibridi senza compromettere la compatibilità.

L’[ADR 0010](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0010-mecanismes-imposes-par-des-tiers.md) (in francese) li classifica come meccanismi di interoperabilità, fuori dal perimetro post-quantistico. Non servono mai a proteggere un dato di Hirzla: il segreto TOTP e la chiave privata sono a loro volta sigillati nella cassaforte, protetti come tutto il resto (veda [che cosa cambia il computer quantistico per le Sue password](/it/guide/computer-quantistici-e-password/)). Si noti infine che HMAC, essendo simmetrico, non è minacciato dall’algoritmo di Shor.
