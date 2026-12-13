---
title: Architettura del codice
description: "Architettura del gestore di password Hirzla: crate Rust, applicazioni, dipendenze, nucleo isolato, server cieco e confini di fiducia."
---

# Architettura del codice

Questa pagina presenta l'organizzazione del repository Hirzla: le librerie Rust (crate), le
applicazioni che le assemblano, il verso delle dipendenze tra di esse, i processi in esecuzione su
una postazione e sul server, e i confini di fiducia che li separano.

In una frase: le chiavi e i segreti in chiaro esistono solo in un processo, il nucleo
`hirzla-core`, sulla postazione; l'interfaccia, l'estensione e la riga di comando comunicano con lui
senza vederne le chiavi, e il server `hirzlad` riceve solo blocchi cifrati.

## Librerie (`crates/`) { #bibliotheques-crates }

| Crate | Ruolo |
| --- | --- |
| `hirzla-crypto` | Suite ibride, buste, derivazione, condivisione di segreti di Shamir, TOTP. Pura, senza input né output, e senza dipendenze verso altri moduli del repository. |
| `hirzla-vault` | Formato della cassaforte `.hirzla` (SQLite), armadietti, segreti, cartelle, cronologia, lettura dei database KeePass. |
| `hirzla-access` | Ruoli, assegnazioni firmate, registro di trasparenza delle chiavi. Riutilizza il CBOR canonico e le strutture di `hirzla-vault` (ADR 0020). |
| `hirzla-sync` | Operazioni cifrate, unione deterministica, protocollo di sincronizzazione; client di rete TLS 1.3 ibrido dietro la feature `net`. |
| `hirzla-keystore` | Accesso all'hardware: Windows Hello, Secure Enclave e Touch ID, FIDO2, protezione dei processi, prototipi TPM. Unico crate in cui `unsafe` è consentito. |
| `hirzla-audit` | Registro di audit concatenato e firmato, punti di controllo, esportazione, strumento `hirzla-audit-verify`. |
| `hirzla-core` | Il nucleo: assembla il tutto, gira in un processo isolato, è l'unico detentore delle chiavi, fornisce l'API locale. |

## Applicazioni (`apps/`) e altre cartelle { #applications-apps-et-autres-dossiers }

| Cartella | Prodotto | Ruolo |
| --- | --- | --- |
| `apps/cli` | `hirzla` | Riga di comando, client del nucleo. |
| `apps/server` | `hirzlad` | Server cieco: inoltro delle operazioni, rubrica, registro, criteri, registro di audit, amministrazione (`hirzlad admin`). |
| `apps/desktop` | applicazione desktop | Tauri 2. Un processo Rust client del nucleo e una vista web isolata in HTML, CSS e JavaScript senza framework. |
| `apps/extension` | estensione | Firefox e browser Chromium, Manifest V3, senza content script per impostazione predefinita. |
| `apps/native-host` | `hirzla-native-host` | Host di messaggistica nativa: traduce i messaggi dell'estensione per il nucleo, con un profilo limitato «browser». |
| `apps/release-signer` | `hirzla-signer` | Strumento dell'editore: chiave dell'editore, manifesti dei client, pacchetti di aggiornamento. Mai distribuito alle postazioni (ADR 0043). |
| `apps/mobile` | app Android | In sviluppo (ADR 0080): `core` (nucleo per il servizio `:core`), `src-tauri` (interfaccia), `vaults` (casseforti dello smartphone, condiviso con iOS). |
| `apps/ios` | app iOS | In sviluppo (ADR 0090): `core` (nucleo su un thread dell'applicazione e ABI C `hirzla.h`), interfaccia SwiftUI. |
| `sdk/go` | client Go | Client per l'agent gateway del bastione Hornn (membro macchina), senza crittografia né dipendenze. |
| `fuzz/` | target `cargo-fuzz` | Fuori dal workspace. |
| `docs/` | specifiche e ADR | Vedere [Specifiche](specifications.md) e [Decisioni di architettura](adr.md). |
| `website/`, `brand/` | questo sito, l'identità visiva | Vedere [Linee guida e vocabolario](charte.md). |

!!! note "In sviluppo"
    Fuori dai file pubblicati: le app Android (`apps/mobile`) e iOS (`apps/ios`) non fanno parte di
    alcuna versione pubblicata.

## Verso delle dipendenze { #sens-des-dependances }

Una freccia `A ← B` si legge «B dipende da A».

```text
crypto ← vault ← access ← sync ← core ← apps/*
crypto ← audit ← apps/server
crypto ← keystore ← core
```

Regole:

- `hirzla-crypto` non dipende da nessun altro modulo del repository;
- `hirzla-access` riutilizza il CBOR canonico di `hirzla-vault` (ADR 0020);
- `hirzlad` (`apps/server`) dipende da `access`, `audit`, `crypto`, `sync` e `vault`, ma **non**
  dal nucleo: non ha alcun modo di dissigillare un segreto;
- i client (`apps/cli`, `apps/desktop`, `apps/native-host`) passano per `hirzla-core` e la sua
  API locale.

## Processi di una postazione { #processus-dun-poste }

| Processo | Vede dati in chiaro | Comunica con |
| --- | --- | --- |
| `hirzla-core`, uno per ogni cassaforte aperta (al massimo 16, ADR 0085) | Sì, in memoria | I suoi client locali; il server collegato, durante una sincronizzazione |
| Applicazione desktop: processo Rust | Il segreto richiesto, il tempo necessario per copiarlo o visualizzarlo | Il nucleo |
| Applicazione desktop: vista web | Solo il segreto visualizzato | Il proprio processo Rust, tramite comandi dichiarati |
| `hirzla` (CLI) | Il segreto richiesto | Il nucleo |
| `hirzla-native-host` | Il segreto compilato, per l'origine verificata | Il nucleo (profilo browser) e l'estensione |
| Estensione | Il segreto compilato nella pagina | L'host nativo |

Il nucleo gira nel proprio processo (ADR 0007). Si protegge in base al sistema: in Linux, nessun
dump della memoria né tracciamento da parte dello stesso utente, e memoria bloccata se il limite lo
consente; in macOS, rifiuto del debugger; in Windows, un elenco di controllo di accesso restrittivo
sul processo. I dettagli e i limiti si trovano in
[Modello di minaccia](../securite/modele-de-menace.md).

!!! note "In sviluppo"
    In iOS il nucleo gira su un thread dell'applicazione e non in un processo separato
    (ADR 0090). In Android gira in un servizio `:core` separato (ADR 0080).

## Confini di fiducia { #frontieres-de-confiance }

| Confine | Protezione |
| --- | --- |
| Client ↔ nucleo | Canale locale: socket Unix in una directory `0700` in Linux e macOS, named pipe in Windows, mai TCP. Il nucleo verifica l'utente del peer, poi il suo eseguibile rispetto al manifesto dei client firmato con la chiave dell'editore (ADR 0015, 0042). Anche ogni client verifica il nucleo prima di inviare qualsiasi cosa (ADR 0055). |
| Estensione ↔ nucleo | In più: l'host nativo riceve un profilo limitato. Nessun elenco della cassaforte, nessuna lettura al di fuori dell'origine esatta della pagina, nessuna password principale (ADR 0026). |
| Postazione ↔ server | TLS 1.3 con scambio di chiavi ibrido, poi autenticazione tramite le chiavi ibride del server e del dispositivo, legata alla sessione. Ogni contenuto è già cifrato end-to-end prima di entrare nel canale (ADR 0003, 0032). |
| Amministrazione del server | Porta distinta, certificato client obbligatorio, strumento `hirzlad admin` (ADR 0028, 0053). |
| Server ↔ sigillo | La chiave radice del server è suddivisa tra i depositari con Shamir; il server si avvia sigillato e attende un quorum di quote. |
| Editore ↔ postazione | Manifesto dei client, pacchetti di aggiornamento e avvisi di versione firmati con la chiave dell'editore ibrida; nessuna verifica online della revoca. La ricerca delle nuove versioni dell'applicazione è disattivata per impostazione predefinita (ADR 0042, 0043, 0063, 0094). |

## Per approfondire { #pour-aller-plus-loin }

- [`docs/architecture.md`](https://github.com/Phdhebde/Hirzla/blob/main/docs/architecture.md)
  (in francese), il documento di architettura di riferimento;
- [`docs/api-locale.md`](https://github.com/Phdhebde/Hirzla/blob/main/docs/api-locale.md)
  (in francese), il protocollo tra i client e il nucleo;
- [Server cieco e trasparenza delle chiavi](../securite/serveur-aveugle.md).

!!! warning "Limitazione"
    `docs/architecture.md` descrive anche il traguardo completo del prodotto. Alcuni elementi non
    sono ancora implementati: credenziali esca, replica di `hirzlad` su tre nodi, sigillo del server
    tramite HSM o TPM, trasporto syslog TLS verso un SIEM. Consultate
    [Stato delle funzioni](../decouvrir/fonctions.md) prima di farvi affidamento.
