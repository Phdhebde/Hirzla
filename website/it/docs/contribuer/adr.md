---
title: Decisioni di architettura (ADR)
description: "Tutte le decisioni di architettura (ADR) di Hirzla, gestore di password post-quantistico: numero, titolo, stato reale, link e riepilogo."
---

# Decisioni di architettura (ADR)

Questa pagina elenca tutte le decisioni di architettura (ADR) del repository Hirzla, con il loro
stato reale al 22 dicembre 2026 e un riepilogo di una riga. Ogni ADR è un file di
[`docs/adr/`](https://github.com/Phdhebde/Hirzla/tree/main/docs/adr) (in francese): contesto,
decisione, conseguenze e alternative scartate.

Un ADR «accettato» non è necessariamente implementato, né distribuito: lo
[stato delle funzioni](../decouvrir/fonctions.md) indica ciò che è disponibile in una versione
pubblicata.

## Stati { #statuts }

| Stato | Significato |
| --- | --- |
| proposto | Redatto, non ancora deciso dal manutentore. Nulla è garantito. |
| accettato | Decisione presa. Il testo talvolta precisa una riserva («in linea di principio», «da confermare»). |
| sostituito | Decisione abbandonata a favore di un ADR più recente, conservata per la cronologia. |

## Decisioni in sospeso { #decisions-en-attente }

Questi ADR non sono decisi, o non lo sono del tutto:

| ADR | Oggetto | Stato |
| --- | --- | --- |
| 0050 | Perimetro della valutazione CSPN | proposto |
| 0060 | Allocatore bloccato e azzerato per il nucleo | proposto, non è implementato nulla |
| 0083 | Firma dell'app Android | proposto |
| 0091 | Eliminare una cassaforte, parte B (uscita dal server) | parte A accettata e distribuita, parte B proposta |
| 0093 | Quote e arresto di `hirzlad` | proposto; punti da 1 a 3, 6 e 7 implementati, punti 4 e 5 da decidere |
| 0097 | Codice non collegato, prova di coerenza, lunghezza della password principale | punto 4 (12 caratteri, imposti dal nucleo) accettato e implementato; punti da 1 a 3 proposti |
| 0098 | Android: aprire «Collegarmi al mio account» dal link di invito letto in un codice QR | accettato e implementato; apertura dalla fotocamera e lettura di un codice denso **non verificate** su un telefono reale |

Accettati con riserva: 0011 e 0088 «in linea di principio»; da 0051 a 0056 e 0061
«raccomandazione implementata, da confermare da parte del manutentore». Accettati ma non
implementati: 0017, 0022 (trasporto TLS), 0029, 0030, 0084.

## Tutti gli ADR { #tous-les-adr }

| N. | Titolo | Stato | Riepilogo |
| --- | --- | --- | --- |
| [0000](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0000-modele.md) | Modello | modello | Da copiare per proporre una decisione. |
| [0001](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0001-rust-et-tauri.md) | Rust per tutto il prodotto, Tauri per l'interfaccia | accettato | Tutto il codice che tocca i segreti è in Rust; Tauri 2 per l'applicazione. |
| [0002](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0002-suite-hybride.md) | Suite crittografica ibrida V1 | accettato, da riconvalidare rispetto alle guide dell'ANSSI (l'agenzia nazionale francese per la cybersicurezza) prima del congelamento | P-384 + ML-KEM-1024, P-384 + ML-DSA-87, AES-256-GCM, HKDF-SHA-512, Argon2id. |
| [0003](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0003-serveur-aveugle.md) | Cifratura end-to-end, server cieco | accettato | Ogni cifratura e decifratura avviene nel nucleo; `hirzlad` non ha alcuna chiave utile. |
| [0004](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0004-roles-portes-par-des-cles.md) | I ruoli sono portati da chiavi | accettato | Leggere significa detenere la chiave dell'armadietto; scrivere e gestire significa firmare operazioni ammesse. |
| [0005](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0005-synchronisation-par-operations.md) | Sincronizzazione «prima in locale» tramite un registro di operazioni cifrate | accettato, protocollo da specificare | Operazioni cifrate e firmate, unione deterministica su ogni postazione. |
| [0006](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0006-deverrouillage-materiel.md) | Sblocco legato all'hardware | accettato, da prototipare; completato da 0011 | Chip della postazione o chiave FIDO2, password e Argon2id come ripiego. |
| [0007](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0007-noyau-isole.md) | Il nucleo gira nel proprio processo | accettato | Nucleo isolato, canale locale autenticato, memoria protetta. |
| [0008](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0008-transparence-des-cles.md) | Trasparenza delle chiavi | accettato, emendato | Registro in sola aggiunta, verificato prima di ogni incapsulamento di chiave. |
| [0009](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0009-bibliotheques-cryptographiques.md) | Librerie crittografiche | accettato | AWS-LC tramite `aws-lc-rs` come base. |
| [0010](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0010-mecanismes-imposes-par-des-tiers.md) | Meccanismi crittografici imposti da terze parti | accettato | TOTP, passkey e altri meccanismi di interoperabilità restano classici, per eccezione dichiarata. |
| [0011](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0011-cles-par-appareil.md) | Chiavi per dispositivo, certificate dalla chiave del membro | accettato in linea di principio, dettagli da rileggere | Ogni dispositivo ha le proprie coppie ibride, certificate dalla chiave del membro. |
| [0012](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0012-argon2id-et-partage-de-secret.md) | Librerie per Argon2id e la condivisione di segreti di Shamir | accettato | RustCrypto `argon2` e una libreria di Shamir. |
| [0013](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0013-dependances-du-coffre.md) | Dipendenze di `hirzla-vault`: SQLite, CBOR, Unicode e URL | accettato | SQLite incorporato, CBOR canonico, normalizzazione Unicode, analisi degli URL. |
| [0014](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0014-cle-materielle.md) | Custodia hardware della chiave del dispositivo e contatore monotono | accettato, emendato da 0075 | Regole di combinazione dell'hardware e della password. |
| [0015](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0015-canal-local-et-appels-systeme.md) | Canale locale del nucleo e chiamate di sistema di protezione | accettato | Socket Unix privato o named pipe con accesso limitato, protezione del processo. |
| [0016](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0016-presse-papiers-de-la-cli.md) | Appunti e inserimento da terminale nella CLI | accettato | Copia esclusa dalla cronologia, cancellata dopo un intervallo se invariata. |
| [0017](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0017-souches-et-passe-causal.md) | Residui e passato causale dopo la compattazione | accettato (il testo si dichiara non implementato) | Ciò che una compattazione conserva del passato eliminato. |
| [0018](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0018-frontiere-synchronisation-autorisation.md) | Confine tra sincronizzazione e autorizzazione, ancoraggio della genesi | accettato | Ripartizione dei controlli tra `hirzla-sync` e `hirzla-access`. |
| [0019](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0019-construction-du-registre-de-transparence.md) | Costruzione del registro di trasparenza | accettato | Albero di Merkle secondo la RFC 9162. |
| [0020](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0020-roles-a-trois-niveaux-et-groupes.md) | Ruoli a tre livelli, gruppi e azioni sensibili | accettato | Organizzazione, armadietto, segreto; gruppi; azioni a più persone. |
| [0021](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0021-journal-d-audit.md) | Registro di audit: catena, custodi, punti di controllo e uso dei segreti | accettato | Registro concatenato e firmato, punti di controllo verificabili offline. |
| [0022](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0022-transport-syslog-tls.md) | Trasporto syslog su TLS verso il SIEM | accettato, trasporto non implementato | Formato syslog scritto; l'invio TLS resta a carico del sito. |
| [0023](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0023-choix-du-lot-d-integration-sync-access.md) | Scelta del lotto di integrazione di `hirzla-sync` e `hirzla-access` | accettato | Ordine di integrazione, revoca del dispositivo monotona. |
| [0024](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0024-application-de-poste.md) | Applicazione desktop: involucro Tauri, interfaccia senza framework | accettato, emendato da 0071 | Processo Rust client del nucleo e vista web isolata. |
| [0025](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0025-import-keepass.md) | Importazione dei database KeePass (KDBX) | accettato | Importazione CSV nell'applicazione, database KDBX letto dal nucleo stesso. |
| [0026](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0026-extension-et-verification-de-l-origine.md) | Estensione del browser: gesto, frame principale e verifica dell'origine | accettato, § 1 emendato da 0079 | Compilazione solo su gesto dell'utente, frame principale, origine esatta in https. |
| [0027](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0027-json-de-l-hote-natif.md) | JSON dell'host di messaggistica nativa, scritto a mano | accettato | Sottoinsieme rigoroso di JSON, senza dipendenze. |
| [0028](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0028-serveur-hirzlad.md) | Server `hirzlad`: TLS, dipendenze, archiviazione, sigillo, amministrazione | accettato | Base del server; TLS ibrido in X25519MLKEM768, scostamento dichiarato. |
| [0029](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0029-replication-trois-noeuds.md) | Replica di `hirzlad` su tre nodi | accettato, non implementato | Replica Raft dei record. |
| [0030](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0030-transport-ssh-de-la-rotation.md) | Trasporto SSH dell'agente di rotazione | accettato (il testo si dichiara non implementato) | Interfaccia di trasporto della rotazione delle password. |
| [0031](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0031-membre-machine-et-autorisation-hornn.md) | Membro macchina e autorizzazione di sessione Hornn | accettato | Un agente è un membro ordinario, autorizzato da Hornn sessione per sessione. |
| [0032](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0032-client-serveur-du-noyau.md) | Client del server nel nucleo e API locale v4 | accettato | Il nucleo comunica direttamente con il server. |
| [0033](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0033-verrouillage-veille-et-session.md) | Blocco alla sospensione e al blocco della sessione | accettato | La cassaforte si blocca alla sospensione e al blocco della sessione. |
| [0034](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0034-kit-de-recouvrement.md) | Kit di recupero a quorum in modalità Self | accettato | Frammenti di Shamir firmati; una soglia riapre la cassaforte. |
| [0040](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0040-persistance-du-mode-serveur.md) | Persistenza della modalità Server: registro locale, passato eliminato, compattazione stabile | accettato | Ciò che la postazione conserva della modalità Server. |
| [0041](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0041-ecrans-du-mode-serveur.md) | Schermate della modalità Server: stato del registro, diritti visualizzati, API v4 estesa | accettato | I diritti visualizzati sono quelli calcolati dal nucleo. |
| [0042](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0042-signature-des-clients-du-noyau.md) | Verifica della firma dei client del nucleo | accettato | Il nucleo serve solo i client del manifesto firmato dall'editore. |
| [0043](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0043-mises-a-jour-hors-ligne-signees.md) | Aggiornamenti offline firmati | accettato | Pacchetto unico firmato con la chiave dell'editore ibrida, senza rete. |
| [0044](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0044-accords-et-quorum-du-mode-serveur.md) | Approvazioni e quorum della modalità Server | accettato | Richieste e approvazioni in forma testuale per rimuovere un proprietario più anziano. |
| [0045](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0045-quarantaine-gel-et-delais.md) | Quarantena, congelamento delle scritture e attese di un'ora nel nucleo | accettato | Operazioni sospette messe da parte, scritture congelate se manca una revoca. |
| [0046](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0046-lien-d-invitation.md) | Link di invito al server e busta testuale | accettato | Un link `hirzla-invitation:` contiene indirizzo, autorità e impronta. |
| [0047](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0047-purge-des-operations-tardives.md) | `hirzlad`: cancellazione del contenuto delle operazioni tardive dopo 30 giorni | accettato, durata resa configurabile da 0058 | Eliminazione delle operazioni arrivate troppo tardi. |
| [0048](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0048-synchronisation-de-fond-de-l-application.md) | Sincronizzazione in background nell'applicazione desktop | accettato | Sincronizzazione periodica gestita dall'applicazione. |
| [0050](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0050-perimetre-et-configuration-evaluee-cspn.md) | Perimetro e configurazione valutata della CSPN | **proposto** | Valutare ciò che esiste ed è testato, e dichiararlo. |
| [0051](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0051-bornes-de-connexion-de-hirzlad.md) | Limiti di connessione di `hirzlad` | accettato, da confermare | Limiti di connessioni per porta e per origine. |
| [0052](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0052-prototypes-materiels-hors-des-binaires-livres.md) | Prototipo TPM fuori dai binari distribuiti | accettato, da confermare | Il TPM resta un prototipo disattivato. |
| [0053](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0053-outil-d-administration-de-hirzlad.md) | Strumento di amministrazione di `hirzlad` da riga di comando | accettato, da confermare | Sottocomando `hirzlad admin`. |
| [0054](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0054-verrouillage-memoire-du-noyau-sous-linux.md) | Blocco della memoria del nucleo in Linux senza privilegi | accettato, da confermare | Memoria bloccata se il limite del sistema lo consente, altrimenti un avviso. |
| [0055](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0055-verification-du-noyau-par-ses-clients.md) | Verifica della firma del nucleo da parte dei suoi client | accettato, da confermare | Ogni client verifica il nucleo prima di comunicare con lui. |
| [0056](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0056-nomenclature-et-compilation-reproductible.md) | Distinta base del software (SBOM) e compilazione riproducibile | accettato, da confermare | CycloneDX e doppia compilazione confrontata. |
| [0057](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0057-stable-pousse-aux-sessions-ouvertes.md) | `hirzlad` invia `Stable` alle sessioni già aperte | accettato | Il server segnala lo stato stabile alle postazioni connesse. |
| [0058](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0058-retention-des-operations-tardives-configurable.md) | Durata di conservazione delle operazioni tardive configurabile | accettato | `--late-retention-days`, da 8 a 365 giorni, 30 per impostazione predefinita. |
| [0059](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0059-revocation-d-un-appareil-depuis-une-alerte.md) | Revocare un dispositivo da un avviso di sicurezza | accettato, parti 1 e 2; parte 3 rinviata | Pulsante di revoca dall'avviso del registro. |
| [0060](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0060-allocateur-verrouille.md) | Allocatore bloccato e azzerato per il nucleo | **proposto** | Scelta di un allocatore che blocca e azzera la memoria. |
| [0061](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0061-nomenclature-des-paquets-npm.md) | Distinta base dei pacchetti npm dell'interfaccia e dell'estensione | accettato, da confermare | SBOM dei pacchetti npm. |
| [0062](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0062-licence-apache-2.md) | Licenza del prodotto: Apache 2.0 | sostituito da 0074 | Apache 2.0 dal 2026-11-15 al 2026-11-17. |
| [0063](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0063-signature-des-livraisons-sans-certificat-payant.md) | Firma delle distribuzioni senza certificato a pagamento | accettato | La radice di fiducia è la chiave dell'editore ibrida, non un certificato commerciale. |
| [0064](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0064-flux-de-livraison-en-deux-temps.md) | Flusso di distribuzione in due fasi | accettato, in parte sostituito da 0073 | Compilazione, poi pubblicazione di una bozza di versione. |
| [0065](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0065-manifeste-des-clients-hors-du-paquet-macos.md) | Manifesto dei client fuori dal pacchetto dell'applicazione in macOS | accettato | Manifesto in `/Library/Application Support/Hirzla/`, solo pacchetto `.pkg`. |
| [0066](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0066-revocation-d-un-appareil-sans-casier-porteur.md) | Revocare un dispositivo che non compare in nessun armadietto detenuto dalla postazione | accettato (opzione B) | Messaggio della postazione che deposita la revoca. |
| [0067](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0067-connexions-ssh-et-rdp.md) | Connessioni SSH e RDP: formato della cassaforte v2 e API locale v6 | accettato | Segreti di tipo connessione, con host di salto e impronta dell'host. |
| [0068](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0068-generateur-de-mots-de-passe.md) | Generatore di password: modalità, regole, entropia, profili | accettato | Estrazione uniforme per rigetto, cinque modalità, profili, entropia visualizzata. |
| [0069](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0069-nom-affiche-des-membres.md) | Nome visualizzato di un membro | accettato | Profilo firmato iscritto nel registro; non prova nulla. |
| [0070](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0070-demandes-d-accord-transportees-par-le-serveur.md) | Richieste di approvazione trasportate sigillate dal server | accettato | Posta delle approvazioni sigillata, con pacchetti di copertura. |
| [0071](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0071-zone-de-notification-et-fenetre-de-deverrouillage.md) | Area di notifica e finestra di sblocco | accettato | Chiudere la finestra non blocca più; la finestra ridotta non è implementata. |
| [0072](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0072-saisie-automatique-dans-les-applications.md) | Digitazione automatica nelle applicazioni della postazione | accettato | Digitazione simulata nella finestra in primo piano (Windows, X11). |
| [0073](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0073-signature-des-manifestes-dans-la-ci.md) | Firma dei manifesti dei client nella CI | accettato, rischio accettato | La chiave dell'editore firma nel flusso GitHub, sul tag di versione. |
| [0074](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0074-double-licence-agpl-et-commerciale.md) | Doppia licenza: AGPL 3.0 o successiva, e licenza commerciale | sostituito da 0095 | In vigore dal 2026-11-17 al 2026-12-12. |
| [0075](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0075-deverrouillage-par-windows-hello-touch-id-et-fido2.md) | Sblocco tramite Windows Hello, Touch ID e chiave FIDO2 | accettato, emenda 0014 e 0071 | Metodi hardware; Windows Hello e Touch ID disattivati per impostazione predefinita. |
| [0076](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0076-dossiers-dans-les-casiers.md) | Cartelle negli armadietti: formato della cassaforte v3 e API locale v11 | accettato | Struttura ad albero per l'organizzazione, senza chiavi né diritti. |
| [0077](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0077-export-chiffre-d-un-casier.md) | Esportazione cifrata di un armadietto, senza modalità Server | accettato | File cifrato con password, importato come nuovo armadietto. |
| [0078](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0078-codes-totp.md) | Codici TOTP: calcolo nel nucleo e API locale v13 | accettato | Il nucleo calcola i codici; il seme non esce. |
| [0079](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0079-cles-d-acces-passkeys.md) | Passkey: calcolo nel nucleo, API locale v14 ed estensione | accettato | Il nucleo firma le sfide; modalità disattivata per impostazione predefinita nell'estensione. |
| [0080](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0080-application-android.md) | App Android | accettato | Tauri 2 e servizio `:core` separato; in sviluppo. |
| [0081](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0081-enrolement-d-un-appareil.md) | Registrazione di un dispositivo tramite il server | accettato | Punto d'incontro indirizzato dal codice di controllo; ogni dispositivo conserva il proprio armadietto personale. |
| [0082](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0082-modifier-les-adresses-et-les-etiquettes.md) | Modificare gli indirizzi e le etichette di un segreto: API locale v15 | accettato (funzione distribuita nella 1.2.0) | Indirizzi web ed etichette modificabili. |
| [0083](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0083-signature-de-l-application-android.md) | Firma e distribuzione dell'app Android | **proposto** | Chiave di firma Android dedicata. |
| [0084](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0084-accord-d-un-appareil-avant-descellement.md) | Approvazione da parte di un dispositivo prima del dissigillo, risveglio tramite il server | accettato, non è implementato nulla | Un secondo dispositivo approva ogni dissigillo. |
| [0085](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0085-plusieurs-coffres-par-appareil.md) | Più casseforti per dispositivo, un nucleo per cassaforte | accettato | Fino a 16 casseforti, ciascuna con il proprio nucleo. |
| [0086](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0086-types-de-compte-et-politique-d-organisation.md) | Tipi di account, criterio dell'organizzazione, dispositivi di approvazione | accettato (2026-12-03) | Tipi di account e criterio firmati dai proprietari dell'organizzazione; lotto A rilasciato nella 2.3.0. |
| [0087](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0087-coffre-lie-au-poste.md) | Cassaforte legata alla postazione: password combinata con l'hardware | accettato (opzione C) | La sola password non apre più la cassaforte; prima macOS e Android. |
| [0088](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0088-une-version-d-api-locale-par-livraison.md) | Una sola versione dell'API locale per distribuzione | accettato in linea di principio, non applicato | Un numero di API unico per versione pubblicata. |
| [0089](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0089-effacement-d-un-appareil-revoque.md) | Cancellazione di un dispositivo revocato | accettato | Il dispositivo revocato cancella i propri armadietti condivisi dopo la verifica. |
| [0090](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0090-application-ios.md) | App iOS | accettato | SwiftUI nativo, nucleo su un thread, ABI C; in sviluppo. |
| [0091](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0091-suppression-d-un-coffre.md) | Eliminare una cassaforte dal dispositivo | parte A accettata; **parte B proposta** | Eliminazione locale distribuita nella 2.2.0; uscita dal server non implementata. |
| [0092](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0092-memoriser-la-cible-d-un-remplissage.md) | Memorizzare la destinazione di una compilazione confermata | accettato | Armadietti condivisi proposti alla compilazione. |
| [0093](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0093-quotas-des-morceaux-trames-et-arret-de-hirzlad.md) | Quote dei frammenti, frame prima dell'autenticazione, lock e arresto di `hirzlad` | **proposto** (punti da 1 a 3, 6 e 7 implementati) | Limiti di risorse del server; arresto pulito ed eliminazione da decidere. |
| [0094](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0094-mise-a-jour-depuis-une-source-configuree.md) | Aggiornamento da una fonte configurata | accettato (2026-12-08) | Disattivato per impostazione predefinita; avviso di versione firmato con la chiave dell'editore; rilasciato nella 2.3.0. |
| [0095](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0095-licence-agpl-seule.md) | Licenza: solo AGPL 3.0 o successiva, fine della licenza commerciale | accettato (2026-12-12), sostituisce 0074 | Una sola licenza; CLA mantenuto. |
| [0096](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0096-langues-de-l-interface.md) | Lingue dell'interfaccia | accettato (2026-12-12) | Francese, inglese, spagnolo, italiano e tedesco; rilasciato nella 2.3.0, app mobili in francese. |
| [0097](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0097-code-non-branche-et-longueur-du-mot-de-passe-maitre.md) | Codice specificato ma non collegato, prova di coerenza e lunghezza della password principale | **accettato in parte** | Togliere dalle build il codice senza chiamanti e imporre almeno 12 caratteri nel nucleo. |
| [0098](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0098-ouvrir-rejoindre-par-le-lien-d-invitation.md) | Android: aprire «Collegarmi al mio account» dal link di invito letto in un codice QR | accettato | La fotocamera legge il codice QR del computer e apre Hirzla con il link già inserito. |
| [0099](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0099-lecture-de-la-boite-aux-lettres-avant-auth.md) | Leggere la casella postale prima di `Auth` senza svuotarla | accettato (2026-12-23) | Un peer non autenticato non può più ritirare il messaggio di un dispositivo. |
| [0102](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0102-journal-d-audit-du-serveur-rotation-et-echecs-regroupes.md) | Registro di audit del server: rotazione e fallimenti raggruppati | accettato (2026-12-23) | Il registro cambia file oltre una certa dimensione; uno sconosciuto non può più riempirlo. |

## Lacune nella numerazione { #trous-de-numerotation }

I numeri **da 0035 a 0039** e **0049** non sono mai stati usati: non ne resta traccia né nella
cronologia né nei documenti. Sono stati semplicemente saltati.

## Proporre un ADR { #proposer-un-adr }

La procedura da seguire si trova in [Contribuire](index.md#quand-proposer-un-adr).
