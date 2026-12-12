---
title: Passare a Hirzla da KeePass o Bitwarden
h1: Come passare a Hirzla da KeePass, Bitwarden o dal browser?
description: Importare in Hirzla un database KeePass KDBX 3.1 o 4, o un export CSV di KeePassXC, Bitwarden, Firefox o Chrome. Che cosa viene ripreso e che cosa no.
answer: Hirzla importa direttamente un database KeePass o KeePassXC in formato KDBX 3.1 o 4, decifrato nel nucleo, nonché gli export CSV di KeePass, KeePassXC, Bitwarden, Firefox e Chrome. Il database KDBX è la via da preferire; un export CSV contiene le Sue password in chiaro e va eliminato non appena l’importazione è terminata.
datePublished: 2026-12-12
dateModified: 2026-12-12
order: 6
translationOf: migrer-vers-hirzla
productLinks:
  - href: /it/alternativa-a-keepass/
    label: Hirzla, un’alternativa a KeePass
  - href: /it/scarica/
    label: Scaricare Hirzla per Windows, macOS o Linux
  - href: /it/gestore-di-password-offline/
    label: Un gestore di password che funziona offline
related:
  - it/scegliere-un-gestore-di-password
  - it/creare-una-password-principale
  - it/totp-e-passkey
sources:
  - label: Documentazione di Hirzla, Importare da KeePass o da un file CSV
    href: https://docs.hirzla.fr/it/utiliser/importer/
  - label: ADR 0025, importazione dei database KeePass (KDBX) (in francese)
    href: https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0025-import-keepass.md
  - label: ADR 0078, codici TOTP (in francese)
    href: https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0078-codes-totp.md
  - label: ANSSI, Recommandations relatives à l’authentification multifacteur et aux mots de passe (ANSSI-PG-078, 2021) (in francese)
    href: https://messervices.cyber.gouv.fr/documents-guides/anssi-guide-authentification_multifacteur_et_mots_de_passe.pdf
---

Cambiare gestore di password si fa in una volta sola, a patto di sapere quale formato esportare. Hirzla accetta due formati, e due soltanto: il **database KeePass in formato KDBX** (versioni 3.1 e 4) e il **file CSV**. Questa guida La aiuta a scegliere la via giusta, a sapere che cosa verrà ripreso e a fare pulizia dopo. La procedura passo per passo, schermata per schermata, si trova nella [documentazione sull’importazione di Hirzla](https://docs.hirzla.fr/it/utiliser/importer/).

## Quali formati sa importare Hirzla?

Hirzla importa un database KDBX 3.1 o 4 e un file CSV la cui prima riga indica i nomi delle colonne. Nessun altro formato viene letto oggi: né l’export JSON cifrato di Bitwarden, né il formato di 1Password, né il formato di scambio FIDO CXF.

| Proviene da… | Formato da usare | Nota |
| --- | --- | --- |
| KeePass 2 | Database `.kdbx` direttamente | KDBX 3.1 o 4, AES-256 o ChaCha20 |
| KeePassXC | Database `.kdbx` direttamente | Impostazioni predefinite di KeePassXC accettate |
| Bitwarden | Export CSV | Il formato «.csv» di Bitwarden è riconosciuto |
| Firefox | Export CSV delle credenziali | Colonne riconosciute dal nome |
| Chrome (e browser Chromium) | Export CSV delle password | Colonne riconosciute dal nome |
| Un foglio di calcolo | CSV con una riga di intestazione | Titolo, nome utente, password, URL, note, gruppo; intestazioni in francese o in inglese |

Se il Suo gestore attuale non è nell’elenco, verifichi se sa produrre un CSV: è quasi sempre così. Le colonne sono riconosciute dal loro nome, non dalla loro posizione.

## Perché preferire l’importazione KDBX quando è possibile?

L’importazione KDBX non crea mai un file in chiaro sul Suo disco. Il database KeePass resta cifrato fino al nucleo di Hirzla, l’unico processo che detiene le chiavi: è il nucleo a leggere il file, a derivare la chiave dalla password del database (e dal file chiave, se presente), a verificarne l’integrità e poi a decifrarlo. L’applicazione e la riga di comando gli trasmettono solo il percorso del file e la password. Questa scelta è spiegata nell’[ADR 0025](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0025-import-keepass.md) (in francese).

Database accettati:

- KDBX 3.1 e KDBX 4 (KeePass 2, KeePassXC);
- protetti da una password, da un file chiave o da entrambi;
- cifrati in AES-256 o ChaCha20;
- derivazione AES-KDF o Argon2.

Un database cifrato in **Twofish** viene rifiutato. Se è il Suo caso, cambi prima l’algoritmo di cifratura in KeePass (impostazioni del database), salvi e poi importi.

L’importazione KDBX esiste anche da riga di comando, con `hirzla import-kdbx` (veda la [documentazione della riga di comando](https://docs.hirzla.fr/it/utiliser/ligne-de-commande/)).

## Che cosa viene ripreso da un database KeePass?

Da un database KDBX, Hirzla riprende quasi tutto ciò che contiene una voce, e conta ciò che non può conservare. Nulla va perso senza essere segnalato nel resoconto mostrato al termine dell’importazione.

| Elemento KeePass | In Hirzla |
| --- | --- |
| Titolo, nome utente, password, indirizzo, note | Ripresi (una voce senza password ma con un nome utente viene conservata) |
| Tag | Etichette |
| Gruppi | Cartelle dell’armadietto, nella stessa posizione |
| Campi personalizzati | Ripresi, riservati se erano protetti |
| Allegati | File allegati, cifrati nell’armadietto |
| Riferimenti tra voci (`{REF:…@I:…}`) | Sostituiti dal valore a cui puntano |
| TOTP (KeePassXC `otp`, KeePass 2 `TimeOtp-*`, KeeTrayTOTP) | Codici TOTP utilizzabili in Hirzla |
| Scadenza, digitazione automatica, HOTP, TOTP Steam | Conservati così come sono in campi personalizzati |
| Cronologia delle voci, cestino di KeePass | Non importati, conteggiati nel resoconto |

Due limiti da conoscere: Hirzla non calcola né i codici **HOTP** (a contatore) né i codici **Steam**. Questi valori restano nella voce, in un campo riservato, ma non producono codici.

## Che cosa viene ripreso da un file CSV?

Un CSV contiene solo colonne semplici: titolo, nome utente, password, indirizzo, note, gruppo o cartella, e a volte preferito e tipo. Hirzla riprende queste colonne, con tre differenze rispetto all’importazione KDBX:

- **Le cartelle o i gruppi diventano etichette**, non cartelle. Potrà sistemare i segreti in cartelle in un secondo momento.
- **I codici TOTP di un CSV non vengono importati.** Se il Suo export contiene una colonna TOTP (è il caso di Bitwarden, con `login_totp`), il resoconto indica quante righe ne avevano uno. Dovrà aggiungere questi TOTP a mano, incollando la chiave o l’indirizzo `otpauth://` nella scheda del segreto (veda la nostra guida sui [codici TOTP e le passkey](/it/guide/totp-e-passkey/)).
- **Gli allegati, la cronologia e le passkey non passano attraverso un CSV**, qualunque sia il gestore di origine. È un limite del formato stesso.

Il file viene rifiutato se supera 32 MiB, 100.000 righe o 64 colonne, o se non è codificato in UTF-8. L’importazione CSV si fa dall’applicazione; la riga di comando importa solo i database KDBX.

## Un export CSV è un file in chiaro: come sbarazzarsene?

Un export CSV contiene tutte le Sue password, leggibili da qualsiasi programma o persona che abbia accesso al file. Occorre quindi ridurre al minimo il tempo durante il quale esiste, e non lasciarlo mai in giro.

1. **Esporti all’ultimo momento**, subito prima dell’importazione, e in una cartella locale (non una cartella sincronizzata da un servizio online, non una chiavetta USB che presta ad altri).
2. **Importi subito**, poi verifichi il resoconto.
3. **Elimini il file** e **svuoti il cestino del sistema**. Pensi anche alla cartella «Download» se il browser vi ha salvato l’export.
4. Se il file è stato messo in una cartella sincronizzata o sottoposta a backup automatico, lo elimini anche dalle versioni precedenti e dal cestino del servizio in questione.

Su un disco SSD, la cancellazione «sicura» di un singolo file non è garantita: la cifratura completa del disco (BitLocker, FileVault, LUKS) resta la migliore protezione contro la lettura di dati eliminati. È un motivo in più per preferire l’importazione KDBX se proviene da KeePass.

## Che cosa fare dopo l’importazione?

Una migrazione è conclusa solo quando il vecchio strumento non è più il riferimento. Alcuni semplici passaggi evitano brutte sorprese:

- **Verifichi alcune voci** a caso: nome utente, password, indirizzo, TOTP.
- **Crei un kit di recupero** in frammenti, per non dipendere da un’unica password principale (veda la [documentazione sul recupero](https://docs.hirzla.fr/it/utiliser/recouvrement/)).
- **Conservi il vecchio database per qualche giorno**, il tempo di convalidare la migrazione, poi lo elimini. Per un servizio online come Bitwarden, decida se chiudere l’account o svuotarlo.
- **Disattivi il salvataggio delle password nel browser**, altrimenti continuerà a proporre vecchi valori. La compilazione passa allora dall’[estensione Hirzla](https://docs.hirzla.fr/it/installer/extension/), che compila solo su richiesta e solo sull’indirizzo esatto salvato.
- **Ne approfitti per sostituire le password deboli o riutilizzate.** L’ANSSI (l’agenzia nazionale francese per la cybersicurezza) raccomanda una password diversa per ogni servizio (raccomandazione R33 della sua guida sull’autenticazione); il [generatore di password](/it/generatore-di-password/) La aiuta a farlo.

## Che cosa sapere prima di cambiare strumento

Hirzla fa alcune cose in modo diverso da KeePass o da Bitwarden, ed è meglio saperlo prima di migrare:

- **Solo applicazioni desktop.** Hirzla funziona su Windows 10 e 11, macOS 11 e successivi (solo chip Apple) e Linux x86-64. Le applicazioni Android e iOS sono in sviluppo, non ancora pubblicate.
- **Estensione installata a mano.** L’estensione per Firefox e i browser Chromium non è negli store: si carica manualmente, con la dichiarazione di un host nativo.
- **Nessun servizio online.** In modalità Self, la Sua cassaforte resta sulla Sua postazione. Per sincronizzare più dispositivi o condividere in team, serve un server `hirzlad` ospitato da Lei (veda la pagina [Hirzla in modalità Server](/it/server/)).
- **Programmi di installazione non firmati da Microsoft né da Apple.** SmartScreen e Gatekeeper mostrano un avviso durante l’installazione; la pagina [Scarica](/it/scarica/) fornisce maggiori dettagli.

Se è ancora indeciso tra più strumenti, la nostra guida per [scegliere un gestore di password](/it/guide/scegliere-un-gestore-di-password/) descrive nel dettaglio i criteri che contano.
