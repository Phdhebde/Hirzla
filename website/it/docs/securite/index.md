---
title: Come Hirzla protegge i Suoi segreti
description: "Come il gestore di password Hirzla protegge i Suoi segreti: nucleo isolato, cifratura post-quantistica locale, server cieco, nessuna telemetria."
---

# Come Hirzla protegge i Suoi segreti

Questa pagina riassume le protezioni di Hirzla 2.3.0 e rimanda alle pagine di dettaglio. In
breve: i Suoi segreti vengono cifrati e decifrati sulla Sua postazione, da un processo separato
(il nucleo) che è l'unico a detenere le chiavi. Il server `hirzlad`, in modalità Server, inoltra
solo dati cifrati e non detiene alcuna chiave in grado di aprirli.

Progettato secondo le raccomandazioni dell'ANSSI (l'agenzia nazionale francese per la
cybersicurezza). Né certificato né qualificato a oggi. Non è stato condotto alcun audit di terze
parti (veda [Test, revisione e valutazione](evaluation.md)).

## Un nucleo isolato detiene le chiavi { #un-noyau-isole-detient-les-cles }

Il nucleo `hirzla-core` è un processo distinto dall'applicazione, dall'estensione e dalla riga
di comando. Dalla 2.1.0, ogni cassaforte aperta ha il proprio nucleo (al massimo 16 casseforti).

- I client gli parlano tramite un canale locale: socket Unix in una directory `0700` su Linux e
  macOS, named pipe su Windows. Non viene aperta alcuna porta TCP.
- Il nucleo verifica l'account del client, poi il suo eseguibile: in una versione pubblicata,
  ogni client deve figurare nel **manifesto dei client** firmato dalla chiave dell'editore.
  Ogni client verifica allo stesso modo il nucleo prima di inviargli qualsiasi cosa. Non si
  tratta di una firma Authenticode o Apple (veda [Verificare un download](verifier.md)).
- L'estensione del browser riceve un profilo ristretto: non può elencare il contenuto della
  cassaforte, legge solo le credenziali dell'origine esatta della pagina e non vede mai la
  password principale.
- Il processo è irrobustito in base al sistema:

| Sistema | Irrobustimento del nucleo |
| --- | --- |
| Linux | Dump della memoria vietato (`PR_SET_DUMPABLE` a 0, il che chiude anche `ptrace` allo stesso utente), file `core` disattivato, memoria bloccata con `mlockall` **solo se** il limite `RLIMIT_MEMLOCK` lo consente |
| macOS | Debug rifiutato (`PT_DENY_ATTACH`), file `core` disattivato, memoria non bloccata |
| Windows | Diritti di accesso al processo ristretti (lettura e scrittura della sua memoria negate agli altri processi), protezione parziale perché l'account proprietario può modificare questi diritti; memoria non bloccata, dump della memoria non vietato |

!!! warning "Limitazione"
    Su macOS, su Windows, e su Linux senza `LimitMEMLOCK=infinity` (o equivalente), la memoria
    del nucleo non è bloccata: un segreto può finire scritto nel file di paging (swap). Su Linux,
    `hirzla status` lo segnala. Usi un file di swap cifrato.

## La cifratura avviene sulla postazione { #le-chiffrement-se-fait-sur-le-poste }

Ogni versione di un segreto è cifrata in AES-256-GCM con una chiave propria, a sua volta
incapsulata dalla chiave del suo armadietto. Le chiavi di armadietto vengono trasmesse agli altri
dispositivi tramite una definizione delle chiavi **ibrida**: curva ellittica P-384 e ML-KEM-1024
(FIPS 203), combinate in modo che occorra violarle entrambe. Anche ogni firma è ibrida: ECDSA
P-384 e ML-DSA-87 (FIPS 204), ed entrambe devono essere valide.

La cassaforte locale è sigillata da una chiave protetta dalla Sua password principale, derivata
con Argon2id. Dettagli, librerie ed eccezioni classiche:
[Crittografia post-quantistica](cryptographie.md).

## Il server è cieco { #le-serveur-est-aveugle }

In modalità Server, `hirzlad` conserva e inoltra operazioni cifrate e firmate. Non detiene
alcuna chiave di armadietto: un server completamente compromesso non dissigilla alcun segreto e
non può assegnarsi un ruolo. Vede invece dei metadati (identificativi, dimensioni, orari, grafo
delle operazioni). Veda [Server cieco e trasparenza delle chiavi](serveur-aveugle.md).

## I diritti sono legati a chiavi { #les-droits-sont-portes-par-des-cles }

Leggere un armadietto presuppone di detenere un involucro della sua chiave, cifrato per il Suo
dispositivo. Scrivere presuppone una firma del dispositivo che gli altri membri accettano.
Rimuovere un membro fa rinnovare la chiave dell'armadietto. Un **registro di trasparenza**
permette a ogni postazione di rilevare una chiave pubblica sostituita dal server.

## Offline, senza telemetria { #hors-ligne-sans-telemetrie }

- La modalità Self funziona senza alcuna rete. La modalità Server contatta solo il server che ha
  configurato.
- Nessuna telemetria, nessun CDN, nessuna verifica dei certificati online.
- La ricerca delle nuove versioni dell'applicazione desktop (ADR 0094) è disattivata per
  impostazione predefinita: nulla esce dalla postazione finché l'utente, il criterio
  dell'organizzazione o il file di amministrazione della postazione non la attiva. L'avviso di
  versione è firmato con la chiave dell'editore e l'impronta SHA-384 del programma di
  installazione viene verificata prima di avviarlo. In rete isolata non cambia nulla: pacchetto
  di aggiornamento offline firmato e programma di installazione.
- `hirzlad` non apre alcuna connessione in uscita: un test lo esegue con `strace` per un ciclo
  di vita completo e fallisce al primo `connect`.
- Se indica il server con un nome, la postazione lo risolve tramite il DNS del sistema: la
  richiesta è visibile sulla rete. In una rete sensibile, usi un indirizzo IP.

## Cosa vede l'utente ogni giorno { #ce-que-lutilisateur-voit-au-quotidien }

| Protezione | Comportamento predefinito |
| --- | --- |
| Blocco automatico | Dopo 300 s di inattività (regolabile da 30 s a 24 h), alla sospensione, al blocco della sessione |
| Appunti | Cancellati dopo 30 s (regolabile da 5 a 600 s), solo se il loro contenuto non è cambiato nel frattempo |
| Tentativi di password | 3 errori liberi, poi un'attesa crescente fino a 300 s |
| Compilazione | Sull'origine esatta registrata, decisa dal nucleo |

!!! warning "Limitazione"
    Su Linux, il blocco alla sospensione e al blocco della sessione passa per l'applicazione
    desktop: deve essere avviata. Le notifiche di sospensione di Windows e macOS non sono state
    provate su un parco di postazioni reali.

## Per approfondire { #pour-aller-plus-loin }

| Pagina | Domanda |
| --- | --- |
| [Crittografia post-quantistica](cryptographie.md) | Quali algoritmi, quali librerie, che cosa non è post-quantistico? |
| [Modello di minaccia e limiti](modele-de-menace.md) | Da chi protegge Hirzla, e da che cosa non protegge? |
| [Server cieco e trasparenza delle chiavi](serveur-aveugle.md) | Che cosa vede `hirzlad`, che cosa rileva il registro? |
| [Verificare un download](verifier.md) | Come verificare che un file provenga davvero dall'editore? |
| [Test, revisione e valutazione](evaluation.md) | Che cosa è stato testato, revisionato, valutato? |
| [Segnalare una vulnerabilità](signaler.md) | Come segnalare una vulnerabilità? |

Presentazione generale del prodotto: [hirzla.fr](https://hirzla.fr/it/).
