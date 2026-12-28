---
title: Codici TOTP per l'autenticazione a due fattori
description: "Sostituire l'app di autenticazione con Hirzla: aggiungere un codice TOTP per l'autenticazione a due fattori, visualizzarlo e copiarlo."
---

# Codici TOTP (autenticazione a due fattori)

Hirzla calcola i codici monouso da 6 a 8 cifre richiesti dai siti protetti da un'autenticazione a
due fattori TOTP, al posto di un'app di autenticazione. La chiave del TOTP resta sigillata nella
cassaforte: viene mostrato solo il codice. Disponibile dalla versione 1.1.0.

## Aggiungere un TOTP a una password { #ajouter-un-totp-a-un-mot-de-passe }

1. Sul sito, attivare l'autenticazione a due fattori. Sotto il codice QR, scegliere l'inserimento
   manuale: il sito fornisce una chiave segreta (in base32), o un indirizzo che inizia con
   `otpauth://totp/`.
2. In Hirzla, aprire la password del sito e fare clic su **Modifica**.
3. Incollare la chiave o l'indirizzo in **Autenticazione a due fattori (TOTP)**, poi fare clic su **Salva**.
4. Fornire al sito il codice mostrato sulla scheda per completare l'attivazione.

Su un computer, Hirzla non legge i codici QR: usare l'inserimento manuale.

## Leggere il codice QR con un telefono Android { #lire-le-qr-code-avec-android }

Questa funzione arriva con la versione successiva alla 2.5.0.

1. Aprire la fotocamera del telefono e inquadrare il codice QR mostrato sul computer.
2. Toccare il link proposto, poi scegliere **Hirzla**. Se è installata un'altra applicazione di
   autenticazione, Android chiede quale aprire.
3. Aprire la cassaforte, poi scegliere l'accesso che riceve il codice, o **Crea un nuovo segreto**.
4. Fornire al sito il codice mostrato per completare l'attivazione.

Hirzla dimentica il codice QR dopo due minuti se non è stato usato. Se l'accesso ha già un codice,
Hirzla chiede prima di sostituirlo. Le approvazioni tramite notifica di Microsoft Authenticator non
sono codici TOTP: Hirzla non le sostituisce.

## Riprendere i codici di Google Authenticator { #reprendre-google-authenticator }

Su Android, con la versione successiva alla 2.5.0.

1. In Google Authenticator, esportare gli account: l'applicazione mostra uno o più codici QR.
2. Leggere ogni codice QR con la fotocamera del telefono che ha Hirzla, poi scegliere **Hirzla**.
   Un telefono non può inquadrare il proprio schermo: mostrare il codice QR su un altro.
3. Toccare ogni account per scegliere il suo segreto, o **Crea tutti** per un nuovo
   segreto per ogni account rimanente.

!!! warning "Un codice QR di esportazione contiene tutte le chiavi"
    Se se ne fa uno screenshot, non inviarlo tramite messaggistica né a una libreria di foto online,
    ed eliminarlo poi, cestino compreso. Conservare Google Authenticator finché ogni codice di
    Hirzla non è stato accettato una volta.

## Creare un codice TOTP da solo { #creer-un-code-totp-seul }

Per un account la cui password non è in Hirzla, creare un segreto di tipo **Codice TOTP**: **Nuovo segreto**, tipo **Codice TOTP**, poi «Titolo»,
«Nome utente», **Autenticazione a due fattori (TOTP)** e, se lo si desidera, indirizzi
web, etichette e note.

## Leggere e copiare il codice { #lire-et-copier-le-code }

La scheda mostra il codice a gruppi di cifre, un anello che si svuota fino al cambio, i secondi
rimanenti, poi l'emittente, il numero di cifre e il periodo («6 chiffres · toutes les 30 s», *6
cifre · ogni 30 s*), e l'algoritmo se non è SHA-1. Il codice cambia da solo a ogni periodo.

**Copia il codice TOTP** lo copia: «Codice TOTP copiato. Gli appunti verranno cancellati tra 30 s.» Su una
password, questo pulsante segue **Copia la password** e **Copia il nome utente**; su un segreto di tipo Codice TOTP, è l'azione
principale.

![Scheda di una password con il suo codice TOTP, l'anello e i secondi rimanenti](/assets/captures/code-totp-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Scheda di una password con il suo codice TOTP, l'anello e i secondi rimanenti](/assets/captures/code-totp-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

![Scheda di un segreto di tipo Codice TOTP: codice a 8 cifre in SHA-256](/assets/captures/secret-totp-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Scheda di un segreto di tipo Codice TOTP: codice a 8 cifre in SHA-256](/assets/captures/secret-totp-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

Mostrare un codice non ritarda il blocco automatico della cassaforte.

## Sostituire o rimuovere un TOTP { #remplacer-ou-retirer-un-totp }

Aprire il segreto, poi **Modifica**. Il campo **Autenticazione a due fattori (TOTP)** è vuoto: la
chiave attuale non viene mai mostrata di nuovo.

- Lasciarlo vuoto per mantenere il TOTP attuale.
- Incollare una nuova chiave o un nuovo indirizzo per sostituirlo.
- Spuntare **Rimuovi il TOTP attuale** per eliminarlo.

## Che cosa è accettato { #ce-qui-est-accepte }

| Elemento | Accettato |
| --- | --- |
| Inserimento | Indirizzo `otpauth://totp/…`, o chiave base32 di almeno 16 caratteri (spazi e trattini ignorati) |
| Cifre | Da 6 a 8 |
| Periodo | Da 15 a 300 secondi |
| Algoritmo | HMAC-SHA-1, SHA-256, SHA-512 |
| Rifiutati | Codici HOTP (a contatore), codici Steam |

Un inserimento che non ha la forma corretta viene rifiutato prima del salvataggio: «Collez
l'adresse « otpauth://totp/… » ou la clé secrète en base32 (au moins 16 caractères) donnée par le
site.» (*Incolli l'indirizzo «otpauth://totp/…» o la chiave segreta in base32, di almeno 16
caratteri, fornita dal sito.*).

![Modulo di modifica con il messaggio di rifiuto di una chiave TOTP non valida](/assets/captures/totp-refuse-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Modulo di modifica con il messaggio di rifiuto di una chiave TOTP non valida](/assets/captures/totp-refuse-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

I TOTP importati da un database KeePass diventano utilizzabili così come sono; quelli che Hirzla
non sa convertire vengono segnalati nel resoconto dell'importazione. Vedere
[Importare](importer.md).

## Da sapere { #a-savoir }

- Il codice è calcolato dal nucleo secondo la RFC 6238. La chiave non lascia mai il nucleo; un
  codice non viene mai registrato nei log.
- Tenere la password e il TOTP nella stessa cassaforte è pratico, ma riunisce i due fattori nello
  stesso posto: chi sblocca la cassaforte ha entrambi. Per gli account più sensibili, è possibile
  tenere il TOTP altrove, o usare una chiave di sicurezza hardware.

!!! warning "Limitazione"
    L'estensione del browser non compila i codici TOTP, e la digitazione automatica nelle
    applicazioni non li digita: copiare il codice, poi incollarlo.

## Da riga di comando { #en-ligne-de-commande }

```sh
hirzla totp "Messagerie Proton"            # copia il codice attuale
hirzla totp "Messagerie Proton" --suivant  # il codice del periodo successivo
hirzla totp "Messagerie Proton" --definir  # aggiunge o sostituisce (chiave digitata senza eco)
hirzla totp "Messagerie Proton" --retirer
hirzla totp "Forge logicielle" --creer --identifiant marie
```

Vedere [Segreti, TOTP, connessioni, generatore](../cli/secrets.md) e
l'[ADR 0078](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0078-codes-totp.md)
(in francese).
