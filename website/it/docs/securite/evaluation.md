---
title: Test, revisione e valutazione
description: "Sicurezza del gestore di password Hirzla: vettori NIST, test incrociati, fuzzing, revisione interna e stato reale della valutazione CSPN (rinviata)."
---

# Test, revisione e valutazione

Questa pagina indica che cosa è stato fatto per verificare la sicurezza di Hirzla, e che cosa
non lo è stato. In breve: le primitive sono testate con vettori ufficiali e confrontate con una
seconda implementazione, i decodificatori sono sottoposti a fuzzing, e il codice è stato oggetto
di una revisione di sicurezza **interna**. Non c'è stato alcun audit di terze parti, e la
valutazione CSPN è rinviata.

Progettato secondo le raccomandazioni dell'ANSSI (l'agenzia nazionale francese per la
cybersicurezza). Né certificato né qualificato a oggi.

## Vettori di test ufficiali { #vecteurs-de-test-officiels }

La cartella `crates/hirzla-crypto/tests/vectors/` contiene 19 file di vettori:

| Primitiva | Fonte dei vettori |
| --- | --- |
| ML-KEM-1024: generazione, incapsulamento, decapsulamento, controllo delle chiavi `ek` e `dk` | NIST ACVP |
| ML-DSA-87: generazione, verifica, firma | NIST ACVP |
| AES-256-GCM (cifratura, decifratura) | NIST CAVP |
| AES-256-KWP (incapsulamento, decapsulamento della chiave) | NIST CAVP |
| ECDH P-384; ECDSA P-384 (verifica, coppie di chiavi) | NIST CAVP |
| HKDF-SHA-512 | Wycheproof (il NIST non pubblica vettori per il solo HKDF) |
| Argon2id | RFC 9106 |
| Combinatore ibrido, derivazioni specifiche di Hirzla | Vettori fissati dal progetto (`hybrid-kem-v1.txt`, `hirzla-kdf-v1.txt`, quest'ultimo ricalcolato da un'implementazione indipendente) |

Altri test usano i vettori delle RFC 6238 e 4226 (TOTP), della RFC 8032 (Ed25519, passkey) e,
per l'importazione KeePass, delle RFC 8439 e 4231, di SP 800-38A, di FIPS 197 e di eSTREAM.

!!! note "Shamir"
    Non esistono vettori ufficiali per la condivisione di Shamir. È coperta da test basati su
    proprietà, da un test statistico del χ² e da un test di tempo costante di tipo dudect.

## Test incrociati { #tests-croises }

Solo come dipendenze di test, i risultati di AWS-LC vengono confrontati con quelli di una
seconda implementazione, nei due sensi:

- RustCrypto `ml-kem`, `ml-dsa`, `p384`, `aes-gcm`, `aes-kw` e `hkdf`;
- Argon2id con l'implementazione C di riferimento (`argon2-kdf`), su Linux e macOS.

## Fuzzing { #fuzzing }

17 obiettivi di fuzzing coprono i decodificatori che leggono un dato esterno:

| Ambito | Obiettivi |
| --- | --- |
| Cassaforte e armadietti | `decode_header`, `decode_locker_body`, `decode_secret_body`, `decode_locker_export`, `decode_recovery_share` |
| Sincronizzazione e server | `decode_operation`, `decode_sync_message`, `decode_server_annex`, `decode_keylog`, `decode_hornn_grant` |
| Canale locale | `decode_local_request`, `parse_native_json` |
| Rilascio e audit | `decode_release`, `decode_audit_log` |
| Importazione | `parse_csv`, `read_kdbx`, `read_kdbx_payload` |

!!! warning "Limitazione"
    Ogni obiettivo viene eseguito per 60 secondi, in un job di integrazione **informativo** (un
    fallimento non blocca), avviato a ogni push su `main` e una volta alla settimana. Non esiste
    un obiettivo per il contenitore SQLite di una cassaforte fornita da terzi.

## Criteri verificati da test { #politiques-verifiees-par-des-tests }

- `unsafe` vietato al di fuori del modulo di accesso all'hardware (`hirzla-keystore`) e di alcuni
  punti di ingresso mobili elencati: test `unsafe_policy.rs`.
- Nessun tipo che contiene un segreto può essere mostrato in `Debug`: test `debug_policy.rs`.
- `unwrap` ed `expect` vietati al di fuori dei test (regola dell'analizzatore `clippy`).
- Dipendenze fissate in `Cargo.lock`, licenze, sorgenti e bollettini di sicurezza controllati da
  `cargo deny` (un bollettino ignorato, RUSTSEC-2024-0370, che riguarda `proc-macro-error`, una
  dipendenza di compilazione non mantenuta).

## Revisione di sicurezza interna { #revue-de-securite-interne }

La [revisione interna](https://github.com/Phdhebde/Hirzla/blob/main/docs/evaluation/revue-interne.md)
(in francese) è svolta dal progetto stesso. **Non è un audit esterno.**

### Passaggio del 2026-11-15 (intero codice) { #passe-du-2026-11-15-ensemble-du-code }

| Rilievo | Gravità | Stato |
| --- | --- | --- |
| Da C1 a C4 (metadati in un `Debug`, file e dipendenza orfani) | Bassa, informativa | Corretti |
| R1: nessun tetto alle connessioni prima dell'autenticazione su `hirzlad` | Media | Risolto |
| R2: ciclo di accettazione senza pausa in caso di errore | Bassa | Risolto |
| R3: memoria del nucleo non bloccata su una postazione Linux ordinaria | Media | Risolto, **con rischio residuo** (avviso, impostazione a cura dell'amministratore) |
| R4: prototipo TPM collegato al nucleo senza essere usato | Bassa | Risolto |
| R5: libreria di tempo costante diversa da quella delle linee guida | Informativa | Invariato (stessa garanzia) |
| R6: rischio di fuga tramite `Debug` dei campi segreti | Bassa | Risolto |
| R7: impronte pubbliche confrontate senza tempo costante | Informativa | Invariato (nessun segreto) |
| R8: risoluzione DNS del nome del server visibile sulla rete | Informativa | Invariato (in una rete sensibile usi un indirizzo IP) |
| R9: client che non verificavano la firma del nucleo | Informativa | Risolto (versioni pubblicate) |
| R10: schema delle dipendenze inesatto nelle linee guida | Informativa | Invariato |
| R11: nessun obiettivo di fuzzing per SQLite | Bassa | Invariato |

### Passaggio del 2026-12-02 (server `hirzlad`) { #passe-du-2026-12-02-serveur-hirzlad }

| Rilievo | Gravità | Stato |
| --- | --- | --- |
| R12: frammenti dei file allegati senza quota | Alta | Risolto in 2.2.0 (4 GiB per armadietto) |
| R13: frammenti mai rimossi dal server | Media | **Aperto** (crescita limitata dalla quota di R12) |
| R14: frame da 16 MiB letti prima dell'autenticazione | Media | Risolto in 2.2.0 |
| R15: due server possibili sulla stessa directory dei dati | Media | Risolto in 2.2.0 |
| R16: arresto immediato su `SIGTERM`, senza evento di audit | Bassa | **Aperto** (nessuna scrittura confermata va persa) |
| R17: decodifica CBOR senza budget di elementi | Alta | Risolto in 2.2.0 |
| R18: coda di eventi senza limite durante lo stato sigillato | Media | Risolto in 2.2.0 |
| R19: operazione decodificata senza budget prima del controllo di accesso | Media | Risolto in 2.2.0 |
| R20: contenuto dissigillato decodificato senza budget dai dispositivi | Da bassa a media | **Aperto**: un membro che può scrivere in un armadietto può far consumare memoria ai dispositivi di quell'armadietto |

## Valutazione CSPN { #evaluation-cspn }

!!! warning "Limitazione"
    Hirzla **non è né certificato né qualificato**. La valutazione CSPN prevista è **rinviata**
    (decisione del 2026-11-15). La categoria, la piattaforma di riferimento e la versione da
    valutare non sono fissate.

- Il perimetro raccomandato è descritto
  dall'[ADR 0050](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0050-perimetre-et-configuration-evaluee-cspn.md)
  (in francese), con stato **proposto** (non ancora deciso): postazione e server su Linux x86-64
  (Debian 12 o Ubuntu 24.04), sblocco solo con password e kit di recupero (senza Windows Hello,
  Touch ID né FIDO2), senza passkey, TLS `X25519MLKEM768` dichiarato come scostamento, server a
  nodo singolo con sigillo a quorum, senza HSM né syslog TLS; l'applicazione e l'estensione fuori
  perimetro, tranne il canale locale, il profilo browser e la verifica dell'origine.
- Un [traguardo di sicurezza](https://github.com/Phdhebde/Hirzla/blob/main/docs/cible-de-securite.md)
  (in francese) e un fascicolo di valutazione (`docs/evaluation/`: guida di amministrazione,
  interfacce, dipendenze, revisione) sono stati preparati. Il traguardo risale al 2026-11-15 ed è
  in ritardo rispetto al codice.
- Il [piano di test manuali v1](https://github.com/Phdhebde/Hirzla/blob/main/docs/evaluation/plan-de-tests-v1.md)
  (in francese) conta 93 casi. **Nessuno è stato eseguito formalmente** (nessuna casella
  spuntata), sebbene siano state pubblicate versioni dalla 1.0.0.

## Audit di terze parti { #audits-tiers }

**Non c'è stato alcun audit di Hirzla da parte di terzi.** Alcune dipendenze hanno una propria
storia: AWS-LC dispone di un modulo validato FIPS 140-3, che Hirzla non usa (compilazione senza
la modalità FIPS); `chacha20`, usato solo per l'importazione KeePass, è coperto da un audit di
NCC Group (2020). `argon2` e `vsss-rs` non hanno audit pubblicati.

Vuole contribuire alla valutazione o segnalare un problema:
[Segnalare una vulnerabilità](signaler.md).
