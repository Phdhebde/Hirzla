---
title: Stato delle funzioni, versione per versione
description: Tutte le funzioni del gestore di password Hirzla, con la versione di ciascuna, ciò che arriverà, ciò che non è ancora sviluppato e i limiti noti.
---

# Stato delle funzioni, versione per versione

Questa pagina indica, per ogni funzione di Hirzla, se è disponibile e da quale versione, se
arriva nella prossima versione o se non esiste ancora. È redatta a partire dal codice e dai
file pubblicati della versione **2.6.1** (29 dicembre 2026).

## Come leggere gli stati { #comment-lire-les-statuts }

| Stato | Significato |
| --- | --- |
| **Disponibile (vX.Y)** | Presente nei file pubblicati dalla versione X.Y |
| **Prossima versione** | Sviluppata sul ramo di sviluppo (`dev`), assente dalla 2.6.1 |
| **Non ancora disponibile** | Specificata (ADR o specifica), non ancora sviluppata o non ancora integrata |
| **In sviluppo** | Sviluppata, ma esclusa dai file pubblicati (app Android e iOS) |

Le versioni pubblicate sono 1.0.0, 1.1.0, 1.1.1, 1.1.2, 1.2.0, 2.1.0, 2.2.0, 2.3.0, 2.5.0, 2.6.0 e 2.6.1. La 2.0.0 non è
mai stata pubblicata: le funzioni descritte nelle sue note di rilascio sono arrivate con la
**2.1.0**, e la tabella lo indica con «v2.1 (note 2.0)».

## Cassaforte e segreti { #coffre-et-secrets }

| Funzione | Stato | Note |
| --- | --- | --- |
| Cassaforte locale cifrata, password principale | Disponibile (v1.0) | Argon2id calibrato sulla postazione |
| Procedura di creazione in quattro passaggi, schermata iniziale «Per iniziare» | Disponibile (v2.1) | |
| Tipo Password, tipo Nota | Disponibile (v1.0) | |
| Connessioni SSH e RDP (archiviazione) | Disponibile (v1.0) | Le note di rilascio le collocano nella 1.1.0, ma i file 1.0.0 le contengono. Hirzla non apre la sessione |
| Chiave SSH (da un file OpenSSH) | Disponibile (v1.0) | La chiave privata non viene mai restituita; non modificabile dopo la creazione |
| Codici TOTP (autenticazione a due fattori) | Disponibile (v1.1) | Tipo «Codice TOTP» o TOTP associato a una password |
| Indirizzi web ed etichette modificabili dopo la creazione | Disponibile (v1.2) | |
| Scheda «Passkey» | Disponibile (v1.2) | Creata solo dall'estensione |
| File allegati: visualizzazione, aggiunta, download | Non ancora disponibile | Importati da KeePass o da un'esportazione di armadietto, poi soltanto conteggiati; nessuna interfaccia né comando |
| Impronta del contenuto dei file allegati | Disponibile (v2.5) | La cassaforte passa al formato 6 con il primo file allegato importato, senza ritorno |
| Preferiti, cestino, cronologia delle versioni e ripristino | Disponibile (v1.0) | |
| Ricerca, palette ++ctrl+k++ | Disponibile (v1.0) | Palette raggruppata nella v2.1 |
| Scorciatoie ++ctrl+n++, ++ctrl+l++, ++ctrl+g++, ++ctrl+f++ | Disponibile (v1.0) | ++cmd++ su macOS |
| Doppio clic su un segreto: apre il suo sito | Disponibile (v2.3) | Primo indirizzo `http` o `https`, nel browser del sistema |
| Siti cliccabili nella scheda di un segreto | Disponibile (v2.5) | Apre il primo indirizzo `http` o `https` del segreto su quel sito |
| Più nomi utente per uno stesso segreto | Disponibile (v2.6) | La cassaforte passa al formato 7 alla prima aggiunta, senza ritorno |
| Profili: nome, e-mail, telefono e indirizzo di una persona | Disponibile (v2.6) | La cassaforte passa al formato 7 con il primo profilo, senza ritorno |
| Spostare un segreto in un altro armadietto | Disponibile (v2.6) | La finestra indica chi potrà leggere il segreto prima della conferma |
| Ricerca rapida da un'altra applicazione | Disponibile (v2.6) | Disattivata per impostazione predefinita; non disponibile su Wayland |
| Cartelle negli armadietti | Disponibile (v1.1) | Corretto nella v1.1.2 («Erreur inattendue» (*Errore imprevisto*) al clic) |
| Armadietto personale | Disponibile (v1.0) | L'applicazione non crea né rinomina armadietti non condivisi |
| Generatore: cinque modalità (caratteri, passphrase, pronunciabile, codice PIN, modello) e cinque profili | Disponibile (v1.0) | Generatore rapido sotto il campo della password nella v2.1 |
| Importazione CSV (KeePass, KeePassXC, Bitwarden, Firefox, Chrome, fogli di calcolo) | Disponibile (v1.0) | Sempre nell'armadietto personale |
| Importazione KeePass KDBX 4 | Disponibile (v1.0) | KDBX 3.1 e file chiave dalla v1.1 |
| Esportazione cifrata di un armadietto (`.hirzla-export`) e importazione | Disponibile (v1.1) | Solo armadietti della cassaforte |
| Kit di recupero (frammenti *t* su *n*) | Disponibile (v1.0) | |
| Modifica della password principale | Disponibile (v1.0) | |
| Impostazioni in tre schede (Général, Sécurité, Données) | Disponibile (v2.1) | |
| Interfaccia in francese, inglese, spagnolo, italiano e tedesco | Disponibile (v2.3) | Impostazione «Lingua» («Sistema» per impostazione predefinita); estensione: lingua del browser; righe di comando: `HIRZLA_LANG`, poi le variabili POSIX; inglese se nessuna delle cinque lingue viene trovata. App iOS ed elenco di parole del generatore in francese |
| Più casseforti su un dispositivo: schede, palette comune | Disponibile (v2.1, note 2.0) | Fino a 16 casseforti, un nucleo per cassaforte |
| Più casseforti: registrare, rinominare, rimuovere, scegliere la cassaforte predefinita | Disponibile (v2.1, note 2.0) | Solo da riga di comando (`hirzla coffres`) |
| Eliminare una cassaforte dal dispositivo | Disponibile (v2.2) | Applicazione e `hirzla coffres supprimer` |
| Copiare un segreto da una cassaforte all'altra | Non ancora disponibile | Nessuna specifica della copia stessa |

## Sblocco e protezione della postazione { #deverrouillage-et-protection-du-poste }

| Funzione | Stato | Note |
| --- | --- | --- |
| Blocco automatico, alla sospensione e al blocco della sessione | Disponibile (v1.0) | 5 min per impostazione predefinita; su Linux, la sospensione è rilevata dall'applicazione |
| Appunti cancellati dopo un intervallo, esclusi dalla cronologia e dal cloud | Disponibile (v1.0) | 30 s per impostazione predefinita, se il contenuto non è cambiato |
| Windows Hello, Touch ID | Disponibile (v1.1) | Disattivati per impostazione predefinita (crittografia classica); Touch ID corretto nella v1.1.1 |
| Chiave di sicurezza FIDO2 (`hmac-secret`) | Disponibile (v1.1) | Windows, macOS, Linux; corretta su Windows 11 nella v1.1.2 |
| Cassaforte legata alla postazione (Secure Enclave) | Disponibile (v2.1) | macOS, solo da riga di comando (`hirzla methods bind`); mostrata come «Cassaforte legata al computer» nell'applicazione dalla 2.3.0 («Metodo sconosciuto» nella 2.2.0) |
| Chip TPM | Non ancora disponibile | Specificato (ADR 0014, 0052), prototipo escluso dai file pubblicati |
| Area di notifica | Disponibile (v1.0) | Stato di ciascuna cassaforte e «Blocca tutto» nella v2.1 |
| Finestra di sblocco in formato ridotto | Non ancora disponibile | Specificata (ADR 0071 § 3) |
| Digitazione automatica in un'applicazione | Disponibile (v1.0) | Solo Windows e Linux X11 |
| Digitazione automatica su macOS | Disponibile (v2.6) | Con il consenso dell'utente, chiesto da macOS |
| Digitazione automatica di un codice TOTP | Non ancora disponibile | Specificata (ADR 0072 § 3) |
| Nucleo isolato e rafforzato (tracciamento e dump di memoria vietati) | Disponibile (v1.0) | Memoria bloccata solo su Linux, se il limite `memlock` lo consente |

## Browser { #navigateur }

| Funzione | Stato | Note |
| --- | --- | --- |
| Estensione Firefox e Chromium: compilazione su richiesta sul sito `https` esatto | Disponibile (v1.0) | Installazione manuale (vedere [Estensione](../installer/extension.md)) |
| Salvare le credenziali digitate in una pagina | Disponibile (v1.0) | Mai sostituzione di credenziali esistenti |
| Generatore dell'estensione | Disponibile (v1.0) | Solo lunghezza e simboli |
| Passkey | Disponibile (v1.2) | Disattivate per impostazione predefinita; ES256 o Ed25519 |
| Segnale «Usa Hirzla» nelle pagine di accesso | Disponibile (v2.6) | Disattivato per impostazione predefinita; un clic apre la finestra dell'estensione, senza compilare nulla |
| Scorciatoie da tastiera dell'estensione: compilare la pagina, aprire il generatore | Disponibile (v2.6.1) | Alt+Maiusc+F e Alt+Maiusc+G, modificabili nel browser |
| Proporre di salvare una password digitata | Disponibile (v2.6.1) | Disattivato per impostazione predefinita; nulla viene salvato senza un clic |
| Credenziali e passkey di ogni cassaforte sbloccata | Disponibile (v2.1, note 2.0) | |
| Credenziali degli armadietti condivisi proposte per la compilazione | Disponibile (v2.2) | |
| Scelta dell'armadietto e della cartella al salvataggio (credenziali e passkey) | Disponibile (v2.3) | |
| «Salva e compila» una password generata | Disponibile (v2.3) | |
| Attivazione affidabile delle passkey quando il browser chiude la finestra | Disponibile (v2.3) | |
| Estensione negli store, pacchetto Firefox firmato, host nativo installato dal programma di installazione | Non ancora disponibile | Nessuno di questi elementi esiste oggi |

## Modalità Server, lato utente { #mode-serveur-cote-utilisateur }

| Funzione | Stato | Note |
| --- | --- | --- |
| Collegarsi a un server tramite link di invito o tramite indirizzo e impronta | Disponibile (v1.0) | |
| Sincronizzazione manuale e automatica, prima di tutto offline | Disponibile (v1.0) | Ogni 5 min per impostazione predefinita |
| Armadietti condivisi, sei ruoli, membri, quorum di proprietari | Disponibile (v1.0) | |
| Approvazioni tra proprietari, trasportate dal server o per copia | Disponibile (v1.0) | |
| Quarantena, congelamento delle scritture, registro di trasparenza delle chiavi | Disponibile (v1.0) | |
| Nome visualizzato dei membri, confronto dell'impronta | Disponibile (v1.0) | |
| Revocare il proprio dispositivo da un avviso | Disponibile (v1.0) | |
| Aggiungere un dispositivo al proprio account (registrazione del dispositivo) | Disponibile (v2.1, note 2.0) | Su una postazione, il dispositivo che si collega passa da `hirzla coffres enroler` |
| «I Suoi dispositivi», revoca, elenco dei segreti da cambiare | Disponibile (v2.1) | |
| Cancellazione degli armadietti condivisi di un dispositivo revocato | Disponibile (v2.1) | Misura cooperativa: un dispositivo rimasto offline non la applica |
| Tipi di account e criterio dell'organizzazione | Disponibile (v2.3) | Riga di comando (`hirzla organisation`); schermate nell'applicazione dalla v2.5 |
| Schermata «Organizzazione» nell'applicazione | Disponibile (v2.5) | Pagina Server; la creazione dell'armadietto del criterio resta da riga di comando |
| Gruppi e diritti per segreto | Non ancora disponibile | Specificati (ADR 0020), senza interfaccia né comando |
| Registro dell'armadietto visibile al Revisore | Non ancora disponibile | Nessuna schermata |
| Approvazione di un dispositivo prima della dissigillatura | Non ancora disponibile | ADR 0084 accettato, non ancora implementato |
| Cancellare un armadietto presso un membro rimosso | Non ancora disponibile | Punto aperto dell'ADR 0089 |
| Lasciare il server quando si elimina la cassaforte | Non ancora disponibile | ADR 0091, parte B |
| Esportazione cifrata di un armadietto condiviso | Non ancora disponibile | Rifiutata dal nucleo |

## Server `hirzlad` { #serveur-hirzlad }

| Funzione | Stato | Note |
| --- | --- | --- |
| Server cieco: relay di sincronizzazione, directory delle chiavi | Disponibile (v1.0) | Linux x86-64 |
| Sigillo a quorum (Shamir), dissigillo, porta di amministrazione | Disponibile (v1.0) | `hirzlad admin` |
| Account e link di invito | Disponibile (v1.0) | |
| Registro di audit concatenato e firmato, esportazione su file, `hirzla-audit-verify` | Disponibile (v1.0) | |
| Limiti di connessione, conservazione configurabile delle operazioni tardive | Disponibile (v1.0) | |
| Quote di risorse, blocco `hirzlad.lock` | Disponibile (v2.2) | |
| Link di invito versione 2, armadietto del criterio | Disponibile (v2.3) | Una postazione 2.2.0 rifiuta un link v2; la directory dei dati passa alla versione 6, senza ritorno |
| TLS `SecP384r1MLKEM1024` (P-384 + ML-KEM-1024) | Disponibile (v2.5) | `X25519MLKEM768` ancora accettato per le versioni 2.3.0 e precedenti |
| Rotazione del registro di audit, errori di autenticazione raggruppati | Disponibile (v2.5) | I file chiusi non vengono mai eliminati; aggiorni `hirzla-audit-verify` insieme al server |
| Trasporto syslog TLS verso un SIEM | Non ancora disponibile | Specificato (ADR 0022); esiste solo il formato |
| Replica su tre nodi | Non ancora disponibile | Specificata (ADR 0029); un solo nodo |
| Sigillo tramite HSM o TPM | Non ancora disponibile | Solo interfaccia (ADR 0028) |

## Installazione e aggiornamenti { #installation-et-mises-a-jour }

| Funzione | Stato | Note |
| --- | --- | --- |
| MSI Windows x64, `.pkg` macOS Apple Silicon, deb e rpm Linux x86-64 | Disponibile (v1.0) | Vedere [Scaricare](../installer/index.md) |
| Archivio della riga di comando e archivio del server (Linux x86-64) | Disponibile (v1.0) | |
| Homebrew (cask) | Disponibile (v1.1.1) | |
| `SHA256SUMS`, provenienza Sigstore, distinte base CycloneDX | Disponibile (v1.0) | |
| Manifesto degli eseguibili firmato con la chiave dell'editore | Disponibile (v1.0) | Verificato dal nucleo e da ciascun client |
| Comando di aggiornamento offline (`hirzla mise-a-jour`) | Disponibile (v1.0) | Nessun pacchetto `.hirzla-maj` pubblicato ad oggi |
| Aggiornamento dall'applicazione | Disponibile (v2.3) | Disattivato per impostazione predefinita; avviso firmato con la chiave dell'editore, impronta SHA-384 del programma di installazione verificata; su Linux, la versione viene solo segnalata. Vedere [Aggiornamenti](../installer/mise-a-jour.md) |
| Solo licenza AGPL-3.0-or-later, senza opzione commerciale | In vigore dalla 2.3.0; i file dalla 1.0.0 alla 2.2.0 dichiarano ancora la doppia licenza | ADR 0095; vedere [Licenza](../aide/licence.md) |

## App mobili { #applications-mobiles }

| Funzione | Stato | Note |
| --- | --- | --- |
| App Android | In sviluppo | Esclusa dai file pubblicati (ADR 0080) |
| App iOS | In sviluppo | Esclusa dai file pubblicati (ADR 0090) |

!!! note "In sviluppo"
    Escluse dai file pubblicati: le app Android e iOS si compilano dai sorgenti, su una
    postazione di sviluppo. Vedere [Hirzla su un telefono](../installer/telephones.md).

## Limiti noti { #limites-connues }

!!! warning "Limitazione"
    Questi limiti valgono per la 2.6.1. Riprendono le note di rilascio e ciò che mostra il
    codice.

- **Firma dei programmi di installazione**: né Authenticode su Windows, né firma Apple su
  macOS. SmartScreen e Gatekeeper mostrano un avviso all'installazione. La firma GPG di
  `SHA256SUMS` è allegata solo alla 1.0.0.
- **Nessuna AppImage** è mai stata pubblicata. Linux: deb, rpm o archivio della riga di
  comando.
- **Architetture**: niente Windows ARM64, niente Mac Intel, niente Linux ARM.
- **Estensione**: nessuna compilazione in un frame, in uno shadow DOM o in una pagina `http`;
  nessun aggiornamento di una password esistente; nessun inserimento di codice TOTP. Firefox
  non è coperto dai test automatizzati.
- **Rimozione di un membro**: i suoi dispositivi conservano la propria copia degli armadietti
  da cui è stato rimosso. Cambi le password che ha potuto leggere.
- **Cancellazione alla revoca**: cooperativa; un dispositivo che resta offline, o un client
  modificato, non la applica.
- **Eliminazione di una cassaforte**: non garantisce la cancellazione fisica su un SSD; una
  cassaforte collegata a un server resta registrata sul server.
- **Server**: i frammenti di un file allegato rimosso non vengono ancora cancellati (quota di
  1 GiB per armadietto); `hirzlad` si arresta immediatamente su `SIGTERM`, senza evento di
  arresto nel registro; nessun comando elimina un account.
- **Numero unico di API locale per rilascio** (ADR 0088): non ancora applicato.
- **Windows Hello e Touch ID** si basano su una crittografia classica: per questo sono
  disattivati per impostazione predefinita.

Per i limiti di sicurezza, vedere [Modello di minaccia e limiti](../securite/modele-de-menace.md).
